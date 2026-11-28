# Windows GUI launcher review

The prior linked app failed the new PE check because its subsystem was
Windows CUI. The desktop entry point now declares Windows GUI. It keeps
the fixed launch message and failing exit status. Redirected stderr tests
exercise malformed settings and invalid arguments. The GUI fallback uses
the Windows-only safe rfd API when there is no standard error handle.

Review found that the subsystem attribute also reached Cargo's test
harness for the main executable. It is now scoped to the runnable
desktop image. The routine smoke captures stderr so launch failures
remain visible to the test runner. The detached fixture uses the Windows
shell, finds the native dialog by its owning process and title, checks
the exact error and dismisses the owned process window. The fixture
supplies executable and settings paths as environment data.

The reviewed Windows LLVM build linked the app and all 66 test executables.
Independent PE checks found GUI subsystem 2 on the app and console subsystem
3 on the main test harness, packager and manifest command. The linked image
imports the standard-handle accessor and native message box. PowerShell
syntax, the acceptance contracts and the package-verifier contracts pass.
The ignored dialog fixture is included in the signed-in Windows desktop
gate and still needs execution on that OS.

Formatting and strict Clippy passed. Both macOS gates passed 654 test
executions with all 10,873 lines, 1,158 functions and 16,573 regions covered.
An existing Intel headless smoke test timed out during the concurrent
Windows link and passed on the complete Rosetta retry after linking ended.
