#!/usr/bin/env bash
set -euo pipefail

source_dir=$(cd -- "$(dirname -- "$0")" && pwd)
fixture=$(mktemp -d)
trap 'rm -rf -- "$fixture"' EXIT
mkdir -p "$fixture"/{bin,scripts,target/coverage}
cp "$source_dir/coverage.sh" "$fixture/scripts/"
printf 'default evidence\n' > "$fixture/target/coverage/report.json"

cat > "$fixture/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
set -euo pipefail
printf '%s | %s | %s | %s | %s\n' "${CARGO_TARGET_DIR-unset}" \
    "${CARGO_BUILD_BUILD_DIR-unset}" "${CARGO_LLVM_COV_TARGET_DIR-unset}" \
    "${CARGO_LLVM_COV_BUILD_DIR-unset}" "$*" >> "$COVERAGE_FIXTURE_LOG"
if [[ $* == *'--fail-under-lines 100'* ]]; then
    exit "${COVERAGE_FIXTURE_STATUS:-0}"
fi
CARGO
chmod +x "$fixture/bin/cargo"
export PATH="$fixture/bin:$PATH"
export COVERAGE_FIXTURE_LOG="$fixture/cargo.log"
cd "$fixture"

fail() {
    printf 'Coverage fixture failed: %s\n' "$*" >&2
    exit 1
}

CARGO_TARGET_DIR="$fixture/inherited-target" \
    CARGO_BUILD_BUILD_DIR="$fixture/inherited-build" \
    CARGO_LLVM_COV_TARGET_DIR="$fixture/inherited-llvm-target" \
    CARGO_LLVM_COV_BUILD_DIR="$fixture/inherited-llvm-build" \
    bash scripts/coverage.sh --intel-macos
[[ $(cat target/coverage/report.json) == 'default evidence' ]] || fail 'default report was overwritten'
[[ $(wc -l < "$COVERAGE_FIXTURE_LOG" | tr -d ' ') == 7 ]] || fail 'unexpected command count'
[[ $(rg -c -- '--target x86_64-apple-darwin' "$COVERAGE_FIXTURE_LOG") == 6 ]] ||
    fail 'Intel target did not reach test and report commands'
[[ $(rg -c 'coverage-intel-macos/build' "$COVERAGE_FIXTURE_LOG") == 7 ]] ||
    fail 'Intel commands share the default build root'
rg -q 'coverage-intel-macos/report/report.json' "$COVERAGE_FIXTURE_LOG" || fail 'Intel report path missing'
if rg -q 'inherited-' "$COVERAGE_FIXTURE_LOG"; then
    fail 'Intel run inherited a build or profile directory override'
fi
rg -q -- '--fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100' "$COVERAGE_FIXTURE_LOG" ||
    fail 'strict coverage thresholds were omitted'

: > "$COVERAGE_FIXTURE_LOG"
bash scripts/coverage.sh
rg -q 'target/coverage/report.json' "$COVERAGE_FIXTURE_LOG" || fail 'default report path changed'
if rg -q -- '--target ' "$COVERAGE_FIXTURE_LOG"; then
    fail 'default gate acquired an explicit target'
fi

: > "$COVERAGE_FIXTURE_LOG"
if bash scripts/coverage.sh --unexpected; then
    fail 'unexpected option was accepted'
fi
[[ ! -s $COVERAGE_FIXTURE_LOG ]] || fail 'invalid invocation ran Cargo'

status=0
COVERAGE_FIXTURE_STATUS=7 bash scripts/coverage.sh --intel-macos || status=$?
[[ $status == 7 ]] || fail 'threshold failure did not propagate'
printf 'Coverage target routing passed.\n'
