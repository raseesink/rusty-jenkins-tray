# Windows development cross-link review

The script fixture first failed because the source-check command accepted
only a toolchain path. The new opt-in mode uses the pinned Windows LLVM
standard library, the matching llvm-mingw Clang wrapper and the supplied
archiver. The default GNU mode still runs source checks. Failures from
check, Clippy, build and no-run tests propagate without advancing to a
later command.

Review reproduced caller-provided C tool overrides even though the
underscored variables were set. The C build helper reads the hyphenated
target variables first. Both spellings now point at the selected tools for
the lifetime of each Cargo command. The fixture passes deliberately wrong
compiler and archiver values to verify which settings Cargo sees.

The Rust sources, tests, compiler pin and coverage machinery match the
revision that passed both macOS suites. Each gate ran 653 test executions
with all 10,869 lines, 1,157 functions and 16,566 regions covered. The Intel
suite ran under Rosetta.

ShellCheck and the script contracts passed. On the reviewed script, both
source modes passed with deliberately invalid inherited hyphenated tool
overrides. The LLVM mode linked the app and 66 distinct test executables.
The app and every listed test passed independent x64 PE32+ header checks.
The linked library test contains the fully qualified interactive toast test
name. The Windows runtime, MSVC release gate and actual toast clicks still
need a Windows desktop.
