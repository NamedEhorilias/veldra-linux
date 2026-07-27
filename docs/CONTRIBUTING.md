# Contributing to Veldra Linux

Thanks for your interest in contributing. Veldra Linux is in early development (Phase 1), so things move fast and contributions have real impact. Read this before opening a PR.

## Project Status

Phase 1 is underway. The `vapp` prototype is functional with 42 tests passing. `vld` and `vsvc` are in active development. Expect rough edges, API churn, and incomplete documentation. That's normal — this is not a mature project yet.

## Getting Started

### Prerequisites

- Rust toolchain (stable, via `rustup`)
- `cargo`, `cargo fmt`, `cargo clippy`
- Git

### Clone and Build

```sh
git clone https://github.com/veldra/veldra.git
cd veldra
cargo build --workspace
```

### Run Tests

```sh
cargo test --workspace
```

All 42 current tests must pass before you submit anything.

## Project Structure

```
veldra/
├── vapp/        # App launcher — Phase 1, prototype done
├── vld/         # Package manager
├── vsvc/        # Service management frontend (wraps OpenRC)
├── docs/        # Project documentation
└── .github/     # CI workflows (GitHub Actions, planned)
```

Key facts:
- **No systemd**. The init system is OpenRC. `vsvc` is a frontend to OpenRC, not a replacement.
- **Rust everywhere**. All tools (`vapp`, `vld`, `vsvc`) are written in Rust.
- **glibc with multilib**. We support 32-bit compatibility libraries.
- **License**: MIT or Apache-2.0 (your choice per file/crate, SPDX header required).

## Code Style

### Formatting

```sh
cargo fmt --all
```

No exceptions. Unformatted code will fail CI.

### Lints

```sh
cargo clippy --workspace -- -W clippy::all
```

All warnings are errors. Fix them, don't suppress them unless you have a documented reason.

### General Guidelines

- Write `unsafe` only when unavoidable. Explain why in a comment directly above the block.
- Prefer explicit error handling (`Result`, `?`) over `unwrap()` in library code. `unwrap()` in test code is fine.
- Keep functions small and focused. If a function needs a long comment to explain what it does, it probably needs to be split.
- No dead code in commits. Use `#[allow(dead_code)]` only with a TODO comment explaining when it will be used.

## How to Contribute

### Reporting Issues

Open an issue on [GitHub](https://github.com/veldra/veldra/issues) with:
- A clear title describing the problem
- Steps to reproduce
- Expected vs. actual behavior
- Relevant output or error messages
- Your OS and Rust toolchain version (`rustc --version`)

### Submitting a Pull Request

1. Fork the repo and create a branch from `main`.
2. Branch naming: `<type>/<short-description>` — e.g., `fix/vapp-crash-on-empty-config`, `feat/vld-remove-command`.
3. Make your changes. Write tests.
4. Run the full test suite: `cargo test --workspace`
5. Run fmt and clippy: `cargo fmt --all && cargo clippy --workspace -- -W clippy::all`
6. Open a PR against `main` with a clear description.

Keep PRs focused. One logical change per PR. A PR that fixes a bug and adds an unrelated feature will be asked to split.

### Commit Message Format

```
<type>(<scope>): <short summary>

<optional body — what and why, not how>

<optional footer — issue references, breaking change notes>
```

Types: `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `ci`

Scopes: `vapp`, `vld`, `vsvc`, `ci`, `docs`

Examples:

```
feat(vld): add remove subcommand

fix(vapp): handle missing config file gracefully

Closes #12
```

- Subject line: 72 characters max, imperative mood ("add" not "added"), no period at end.
- Body: explain the motivation, not the mechanics. The diff shows the mechanics.
- Reference issues with `Closes #N` or `Refs #N` in the footer.

## What We Need Help With Right Now

- **`vld` package manager**: core install/remove/update logic, dependency resolution, local package database.
- **`vsvc` service frontend**: wrapping OpenRC commands (`rc-service`, `rc-update`) in a clean Rust API.
- **Error messages**: our error output is still rough. Better user-facing messages across all tools are welcome.
- **Test coverage**: edge cases in `vapp` argument parsing and config loading.
- **CI setup**: GitHub Actions workflows for build, test, fmt, clippy on push and PR.
- **Documentation**: man pages, usage examples, and inline `///` doc comments.

## What Not to Contribute

The following will be rejected without further discussion:

- **Anything that depends on systemd**. We use OpenRC. This is a firm design decision.
- **Fake or joke features** — no Roblox support, no Easter eggs, no novelty commands.
- **New dependencies without justification**. Adding a crate to `Cargo.toml` must be explained in the PR. Prefer the standard library or well-established crates in the Rust ecosystem.
- **Platform-specific code for non-Linux targets** without prior discussion. Veldra is a Linux distribution.
- **Code that disables or works around lints** without a documented reason.
- **Whitespace-only or trivially mechanical commits** — "fix typo" PRs are fine, but don't reformat files you didn't otherwise change.

## Testing Requirements

- All existing tests must pass: `cargo test --workspace`
- New features require new tests. No exceptions.
- Bug fixes should include a regression test that would have caught the bug.
- Tests must be deterministic. No tests that depend on timing, network access, or external state unless explicitly mocked.
- Unit tests go in the same file as the code under test (`#[cfg(test)]` module at the bottom). Integration tests go in `tests/`.

## Documentation Requirements

- Public API items (`pub fn`, `pub struct`, etc.) require `///` doc comments.
- Document the "why" in comments, not the "what". The code shows what; comments explain intent.
- If you add a new subcommand or CLI flag, update the relevant usage text in the source.
- Do not open documentation-only PRs for things you plan to implement later. Document what exists.

## Code of Conduct

We follow the [Contributor Covenant](https://www.contributor-covenant.org/version/2/1/code_of_conduct/). Be direct, be respectful, stay on topic. Technical disagreements are resolved by discussion and, when needed, maintainer decision. Personal attacks, harassment, and bad-faith behavior will result in removal from the project.

---

Questions? Open an issue or start a discussion on GitHub.
