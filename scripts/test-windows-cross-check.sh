#!/usr/bin/env bash
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "$0")" && pwd)
fixture=$(mktemp -d)
trap 'rm -rf -- "$fixture"' EXIT
compiler_dir="$fixture/compiler tools"
mkdir -p "$compiler_dir" "$fixture/bin" "$fixture/caller"
export CROSS_CHECK_TRACE="$fixture/commands"
export PATH="$fixture/bin:$PATH"

for tool in gcc clang ar; do
    cat > "$compiler_dir/x86_64-w64-mingw32-$tool" <<'TOOL'
#!/usr/bin/env bash
printf '%s %s\n' "${0##*/}" "$*" >> "$CROSS_CHECK_TRACE"
TOOL
    chmod +x "$compiler_dir/x86_64-w64-mingw32-$tool"
done

cat > "$fixture/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "$CROSS_CHECK_TRACE"
printf '%s\n' "$PWD" >> "$CROSS_CHECK_TRACE"
case " $* " in
    *" --target x86_64-pc-windows-gnullvm "*)
        printf '%s\n' "$CC_x86_64_pc_windows_gnullvm" "$AR_x86_64_pc_windows_gnullvm" "$CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER" >> "$CROSS_CHECK_TRACE"
        printf 'exact CC=%s\n' "$(printenv CC_x86_64-pc-windows-gnullvm || true)" >> "$CROSS_CHECK_TRACE"
        printf 'exact AR=%s\n' "$(printenv AR_x86_64-pc-windows-gnullvm || true)" >> "$CROSS_CHECK_TRACE"
        ;;
    *" --target x86_64-pc-windows-gnu "*)
        printf '%s\n' "$CC_x86_64_pc_windows_gnu" "$AR_x86_64_pc_windows_gnu" "$CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER" >> "$CROSS_CHECK_TRACE"
        printf 'exact CC=%s\n' "$(printenv CC_x86_64-pc-windows-gnu || true)" >> "$CROSS_CHECK_TRACE"
        printf 'exact AR=%s\n' "$(printenv AR_x86_64-pc-windows-gnu || true)" >> "$CROSS_CHECK_TRACE"
        ;;
    *) exit 91 ;;
esac
if [[ "$1" == "${CROSS_CHECK_FAIL_STAGE-}" ]]; then
    exit 37
fi
CARGO
chmod +x "$fixture/bin/cargo"

require_line() {
    if ! rg -x -F --quiet -- "$1" "$CROSS_CHECK_TRACE"; then
        printf 'Missing fixture command or environment value: %s\n' "$1" >&2
        cat "$CROSS_CHECK_TRACE" >&2
        exit 1
    fi
}

project_root=$(cd -- "$script_dir/.." && pwd)
cd "$fixture/caller"
check() {
    bash "$script_dir/check-windows-from-macos.sh" "$compiler_dir" "$@"
}

check
require_line 'x86_64-w64-mingw32-gcc --version'
require_line 'check --target x86_64-pc-windows-gnu --all-targets --all-features --locked'
require_line 'clippy --target x86_64-pc-windows-gnu --all-targets --all-features --locked -- -D warnings'
require_line "$compiler_dir/x86_64-w64-mingw32-gcc"
require_line "$project_root"
if rg -q '^(build|test) ' "$CROSS_CHECK_TRACE"; then
    printf 'Default source check started linking.\n' >&2
    exit 1
fi
: > "$CROSS_CHECK_TRACE"

env CC_x86_64-pc-windows-gnullvm=caller-compiler AR_x86_64-pc-windows-gnullvm=caller-archiver \
    bash "$script_dir/check-windows-from-macos.sh" "$compiler_dir" --link
require_line 'x86_64-w64-mingw32-clang --version'
require_line 'check --target x86_64-pc-windows-gnullvm --all-targets --all-features --locked'
require_line 'clippy --target x86_64-pc-windows-gnullvm --all-targets --all-features --locked -- -D warnings'
require_line 'build --target x86_64-pc-windows-gnullvm --all-features --locked --bin rusty-jenkins-tray'
require_line 'test --target x86_64-pc-windows-gnullvm --all-targets --all-features --locked --no-run'
require_line "$compiler_dir/x86_64-w64-mingw32-clang"
require_line "$compiler_dir/x86_64-w64-mingw32-ar"
require_line "exact CC=$compiler_dir/x86_64-w64-mingw32-clang"
require_line "exact AR=$compiler_dir/x86_64-w64-mingw32-ar"

for stage in check clippy build test; do
    : > "$CROSS_CHECK_TRACE"
    status=0
    CROSS_CHECK_FAIL_STAGE="$stage" check --link || status=$?
    [[ "$status" == 37 ]]
    [[ $(rg '^(check|clippy|build|test) ' "$CROSS_CHECK_TRACE" | tail -1) == "$stage "* ]]
done

: > "$CROSS_CHECK_TRACE"
if check --unknown; then
    printf 'Unknown option was accepted.\n' >&2
    exit 1
fi
[[ ! -s "$CROSS_CHECK_TRACE" ]]
rm "$compiler_dir/x86_64-w64-mingw32-clang"
if check --link; then
    printf 'Missing Clang was accepted.\n' >&2
    exit 1
fi
[[ ! -s "$CROSS_CHECK_TRACE" ]]
printf 'Windows cross-check contracts passed.\n'
