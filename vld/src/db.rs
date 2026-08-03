/// Local package database backed by SQLite.
///
/// The database lives at `{root}/var/lib/vld/vld.db` and tracks
/// all installed packages, their files, and transaction history.
use std::path::{Path, PathBuf};

use rusqlite::{Connection, params};

use crate::error::VldError;

pub struct Database {
    conn: Connection,
}

/// A record for an installed package.
#[derive(Debug, Clone)]
pub struct PackageRecord {
    pub name: String,
    pub version: String,
    pub epoch: i64,
    pub description: String,
    pub license: String,
    pub architecture: String,
    pub maintainer: String,
    pub install_size: i64,
    pub install_date: String,
    pub source: String,
}

/// A file record belonging to a package.
#[derive(Debug, Clone)]
pub struct FileRecord {
    pub path: String,
    pub checksum: String,
    pub file_type: String,
}

impl Database {
    /// Open or create the database at `{root}/var/lib/vld/vld.db`.
    pub fn open(root: &Path) -> Result<Self, VldError> {
        let db_dir = root.join("var/lib/vld");
        std::fs::create_dir_all(&db_dir)?;

        let db_path = db_dir.join("vld.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| VldError::Database(format!("cannot open {}: {e}", db_path.display())))?;

        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    /// Open an in-memory database (for tests).
    #[cfg(test)]
    pub fn open_memory() -> Result<Self, VldError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| VldError::Database(format!("cannot open in-memory db: {e}")))?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), VldError> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode=WAL;
            PRAGMA foreign_keys=ON;

            CREATE TABLE IF NOT EXISTS packages (
                name         TEXT NOT NULL PRIMARY KEY,
                version      TEXT NOT NULL,
                epoch        INTEGER NOT NULL DEFAULT 0,
                description  TEXT NOT NULL DEFAULT '',
                license      TEXT NOT NULL DEFAULT '',
                architecture TEXT NOT NULL DEFAULT 'x86_64',
                maintainer   TEXT NOT NULL DEFAULT '',
                install_size INTEGER NOT NULL DEFAULT 0,
                install_date TEXT NOT NULL,
                source       TEXT NOT NULL DEFAULT 'local'
            );

            CREATE TABLE IF NOT EXISTS files (
                package_name TEXT NOT NULL,
                path         TEXT NOT NULL PRIMARY KEY,
                checksum     TEXT NOT NULL,
                file_type    TEXT NOT NULL DEFAULT 'f',
                FOREIGN KEY (package_name) REFERENCES packages(name) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS dependencies (
                package_name TEXT NOT NULL,
                dep_name     TEXT NOT NULL,
                dep_constraint TEXT,
                dep_type     TEXT NOT NULL DEFAULT 'runtime',
                FOREIGN KEY (package_name) REFERENCES packages(name) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS transaction_log (
                id        INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                operation TEXT NOT NULL,
                packages  TEXT NOT NULL,
                user      TEXT NOT NULL,
                outcome   TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    /// Record an installed package and its files.
    pub fn insert_package(
        &self,
        pkg: &PackageRecord,
        files: &[FileRecord],
    ) -> Result<(), VldError> {
        let mut stmt = self.conn.prepare(
            "INSERT OR REPLACE INTO packages
             (name, version, epoch, description, license, architecture, maintainer, install_size, install_date, source)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        )?;
        stmt.execute(params![
            pkg.name,
            pkg.version,
            pkg.epoch,
            pkg.description,
            pkg.license,
            pkg.architecture,
            pkg.maintainer,
            pkg.install_size,
            pkg.install_date,
            pkg.source,
        ])?;

        // Delete old file records for this package before inserting new ones
        self.conn.execute(
            "DELETE FROM files WHERE package_name = ?1",
            params![pkg.name],
        )?;

        let mut file_stmt = self.conn.prepare(
            "INSERT OR REPLACE INTO files (package_name, path, checksum, file_type)
             VALUES (?1, ?2, ?3, ?4)",
        )?;
        for f in files {
            file_stmt.execute(params![pkg.name, f.path, f.checksum, f.file_type])?;
        }

        Ok(())
    }

    /// Remove a package record (cascade deletes its files).
    pub fn remove_package(&self, name: &str) -> Result<(), VldError> {
        let rows = self
            .conn
            .execute("DELETE FROM packages WHERE name = ?1", params![name])?;
        if rows == 0 {
            return Err(VldError::NotInstalled(name.to_string()));
        }
        Ok(())
    }

    /// Look up an installed package by name.
    pub fn get_package(&self, name: &str) -> Result<PackageRecord, VldError> {
        let mut stmt = self.conn.prepare(
            "SELECT name, version, epoch, description, license, architecture, maintainer, install_size, install_date, source
             FROM packages WHERE name = ?1",
        )?;
        stmt.query_row(params![name], |row| {
            Ok(PackageRecord {
                name: row.get(0)?,
                version: row.get(1)?,
                epoch: row.get(2)?,
                description: row.get(3)?,
                license: row.get(4)?,
                architecture: row.get(5)?,
                maintainer: row.get(6)?,
                install_size: row.get(7)?,
                install_date: row.get(8)?,
                source: row.get(9)?,
            })
        })
        .map_err(|_| VldError::NotInstalled(name.to_string()))
    }

    /// List all installed packages.
    pub fn list_packages(&self) -> Result<Vec<PackageRecord>, VldError> {
        let mut stmt = self.conn.prepare(
            "SELECT name, version, epoch, description, license, architecture, maintainer, install_size, install_date, source
             FROM packages ORDER BY name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(PackageRecord {
                name: row.get(0)?,
                version: row.get(1)?,
                epoch: row.get(2)?,
                description: row.get(3)?,
                license: row.get(4)?,
                architecture: row.get(5)?,
                maintainer: row.get(6)?,
                install_size: row.get(7)?,
                install_date: row.get(8)?,
                source: row.get(9)?,
            })
        })?;

        let mut packages = Vec::new();
        for row in rows {
            packages.push(row?);
        }
        Ok(packages)
    }

    /// List files installed by a package.
    pub fn list_files(&self, package_name: &str) -> Result<Vec<FileRecord>, VldError> {
        // Verify the package exists first
        self.get_package(package_name)?;

        let mut stmt = self.conn.prepare(
            "SELECT path, checksum, file_type FROM files WHERE package_name = ?1 ORDER BY path",
        )?;
        let rows = stmt.query_map(params![package_name], |row| {
            Ok(FileRecord {
                path: row.get(0)?,
                checksum: row.get(1)?,
                file_type: row.get(2)?,
            })
        })?;

        let mut files = Vec::new();
        for row in rows {
            files.push(row?);
        }
        Ok(files)
    }

    /// Find which package owns a file path.
    pub fn owner_of(&self, path: &str) -> Result<String, VldError> {
        let mut stmt = self
            .conn
            .prepare("SELECT package_name FROM files WHERE path = ?1")?;
        stmt.query_row(params![path], |row| row.get::<_, String>(0))
            .map_err(|_| VldError::PackageNotFound(format!("no package owns {path}")))
    }

    /// Check whether a package is installed.
    pub fn is_installed(&self, name: &str) -> bool {
        self.get_package(name).is_ok()
    }

    /// Record a transaction in the log.
    pub fn log_transaction(
        &self,
        operation: &str,
        packages: &str,
        outcome: &str,
    ) -> Result<(), VldError> {
        let user = std::env::var("USER").unwrap_or_else(|_| "unknown".into());
        let timestamp = chrono::Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO transaction_log (timestamp, operation, packages, user, outcome) VALUES (?1,?2,?3,?4,?5)",
            params![timestamp, operation, packages, user, outcome],
        )?;
        Ok(())
    }

    /// Return recent transaction log entries.
    pub fn transaction_history(&self, limit: u32) -> Result<Vec<TransactionEntry>, VldError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, timestamp, operation, packages, user, outcome
             FROM transaction_log ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(TransactionEntry {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                operation: row.get(2)?,
                packages: row.get(3)?,
                user: row.get(4)?,
                outcome: row.get(5)?,
            })
        })?;
        let mut entries = Vec::new();
        for r in rows {
            entries.push(r?);
        }
        Ok(entries)
    }
}

/// Transaction log entry (user field reserved for audit trail in Phase 3).
#[derive(Debug)]
pub struct TransactionEntry {
    pub id: i64,
    pub timestamp: String,
    pub operation: String,
    pub packages: String,
    #[allow(dead_code)]
    pub user: String,
    pub outcome: String,
}

/// Return the default database path for the given root.
pub fn db_path(root: &Path) -> PathBuf {
    root.join("var/lib/vld/vld.db")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_package(name: &str) -> PackageRecord {
        PackageRecord {
            name: name.to_string(),
            version: "1.0.0".to_string(),
            epoch: 0,
            description: "A test package".to_string(),
            license: "MIT".to_string(),
            architecture: "x86_64".to_string(),
            maintainer: "Test <test@veldra.org>".to_string(),
            install_size: 1024,
            install_date: "2026-01-01T00:00:00+00:00".to_string(),
            source: "local".to_string(),
        }
    }

    fn sample_files() -> Vec<FileRecord> {
        vec![
            FileRecord {
                path: "/usr/bin/hello-veldra".to_string(),
                checksum: "abc123".to_string(),
                file_type: "f".to_string(),
            },
            FileRecord {
                path: "/usr/share/doc/hello-veldra/README".to_string(),
                checksum: "def456".to_string(),
                file_type: "f".to_string(),
            },
        ]
    }

    #[test]
    fn test_insert_and_get_package() {
        let db = Database::open_memory().unwrap();
        let pkg = sample_package("hello-veldra");
        db.insert_package(&pkg, &sample_files()).unwrap();

        let found = db.get_package("hello-veldra").unwrap();
        assert_eq!(found.name, "hello-veldra");
        assert_eq!(found.version, "1.0.0");
    }

    #[test]
    fn test_list_packages() {
        let db = Database::open_memory().unwrap();
        db.insert_package(&sample_package("pkg-a"), &[]).unwrap();
        db.insert_package(&sample_package("pkg-b"), &[]).unwrap();
        let list = db.list_packages().unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "pkg-a");
        assert_eq!(list[1].name, "pkg-b");
    }

    #[test]
    fn test_remove_package() {
        let db = Database::open_memory().unwrap();
        db.insert_package(&sample_package("hello-veldra"), &sample_files())
            .unwrap();
        assert!(db.is_installed("hello-veldra"));

        db.remove_package("hello-veldra").unwrap();
        assert!(!db.is_installed("hello-veldra"));
    }

    #[test]
    fn test_remove_nonexistent_package() {
        let db = Database::open_memory().unwrap();
        let result = db.remove_package("does-not-exist");
        assert!(result.is_err());
    }

    #[test]
    fn test_list_files() {
        let db = Database::open_memory().unwrap();
        db.insert_package(&sample_package("hello-veldra"), &sample_files())
            .unwrap();

        let files = db.list_files("hello-veldra").unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].path, "/usr/bin/hello-veldra");
    }

    #[test]
    fn test_owner_of() {
        let db = Database::open_memory().unwrap();
        db.insert_package(&sample_package("hello-veldra"), &sample_files())
            .unwrap();

        let owner = db.owner_of("/usr/bin/hello-veldra").unwrap();
        assert_eq!(owner, "hello-veldra");
    }

    #[test]
    fn test_owner_of_unknown_file() {
        let db = Database::open_memory().unwrap();
        let result = db.owner_of("/usr/bin/nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_transaction_log() {
        let db = Database::open_memory().unwrap();
        db.log_transaction("install", "hello-veldra", "ok").unwrap();
        let history = db.transaction_history(10).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].operation, "install");
        assert_eq!(history[0].packages, "hello-veldra");
    }
}
