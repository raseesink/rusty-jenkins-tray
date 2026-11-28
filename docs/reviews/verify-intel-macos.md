# Intel macOS runtime and coverage review

The first routing fixture reproduced the Intel invocation deleting the default
coverage report and using the host target. The explicit mode now builds and
runs x86_64 tests in its own directory. The default command still runs the
host gate and writes its existing report paths.

Review reproduced inherited Cargo and llvm-cov directory settings routing
Intel output outside the intended directory. The Intel invocation now sets
its Cargo, instrumentation and profile roots explicitly. Fixtures verify
that unexpected arguments do not invoke Cargo and that coverage failure
propagates to the caller.

The translated Intel environment also passed the disposable native Keychain
round trip, including deletion of the generated fixture entry.

On macOS 26.7.3, the Apple silicon host reported translation for the x86_64
process. The executable was identified as x86_64 Mach-O. The Intel run passed
633 tests, including the real tray, signed development bundle and ZIP
round-trip smokes, with 100% coverage of 10,514 production lines, 1,118
functions and 15,912 regions. All three disposable Jenkins profiles also
passed using the translated Intel client against a local Jenkins 2.580.2
controller.

The default Apple silicon run passed the same 633 tests and coverage
thresholds. Its JSON report had the same SHA-256 before and after the Intel
run. Formatting, strict Clippy and Windows GNU source checks passed.
Physical Intel hardware, older macOS versions and current native Windows
execution remain separate verification work.
