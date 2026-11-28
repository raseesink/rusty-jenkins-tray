# Local Windows acceptance

The initial PowerShell fixture failed because the entry point was missing.
The implemented gate uses a fresh run directory, pins Cargo to the x64 MSVC
target, runs the automated native fixtures under the same coverage profile
and hands the static-CRT ZIP to the existing extracted-package verifier.
The foreground Rust smoke test now uses its own temporary capture directory.

Review reproduced missing failure details after package verification threw
an error. The run record now retains the failing stage and its exception
message. The automated audio stage selects only the silent WAV test.
Contract tests use a real disposable Git repository and controlled Cargo
and verifier calls. They cover stage ordering, artifact routing, native
and threshold failure, verifier rejection, a moved HEAD, dirty and reused
run refusal, and restoration of the caller's environment and directory.
The actual entry point refused the macOS host before creating evidence.

The PowerShell orchestration and existing package-verifier contract suites
passed on macOS. Formatting, strict Clippy and Windows GNU source checks
also passed. The native macOS coverage gate passed 623 executions with
100% of 10,276 production lines, 1,092 functions and 15,578 regions.
These results verify the runner contract and the macOS baseline. The
actual x64 MSVC acceptance run remains open.
