# Veldra Linux 1.1.0 - RAM-Aware Developer & Compiler Environment
# Prevents OOM freezes when compiling Rust/C++ on 8GB RAM + high-thread CPUs (e.g. Ryzen 5 1600 12T)

if [ -z "${CARGO_BUILD_JOBS:-}" ] || [ -z "${MAKEFLAGS:-}" ]; then
    if command -v veldra-ctl >/dev/null 2>&1; then
        _veldra_jobs=$(veldra-ctl jobs 2>/dev/null || echo "")
    else
        _veldra_ram_gb=$(awk '/^MemTotal:/ {printf "%d", $2/1048576}' /proc/meminfo 2>/dev/null || echo 8)
        _veldra_cpus=$(nproc 2>/dev/null || echo 4)
        if [ "$_veldra_ram_gb" -le 8 ] && [ "$_veldra_cpus" -gt 6 ]; then
            _veldra_jobs=6
        else
            _veldra_jobs="$_veldra_cpus"
        fi
    fi

    if [ -n "${_veldra_jobs:-}" ] && [ "$_veldra_jobs" -ge 1 ] 2>/dev/null; then
        [ -z "${CARGO_BUILD_JOBS:-}" ] && export CARGO_BUILD_JOBS="$_veldra_jobs"
        [ -z "${MAKEFLAGS:-}" ] && export MAKEFLAGS="-j${_veldra_jobs}"
    fi
    unset _veldra_jobs _veldra_ram_gb _veldra_cpus
fi

# Automatically use fast low-memory linker (mold or lld) for Rust if installed
if [ -z "${RUSTFLAGS:-}" ]; then
    if command -v mold >/dev/null 2>&1; then
        export RUSTFLAGS="-C link-arg=-fuse-ld=mold"
    elif command -v ld.lld >/dev/null 2>&1; then
        export RUSTFLAGS="-C link-arg=-fuse-ld=lld"
    fi
fi
