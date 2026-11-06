-- Preserve all available clipboard formats, even when the child regression fails.
on run arguments
    set projectDirectory to item 1 of arguments
    set savedClipboard to the clipboard as record
    try
        set the clipboard to "https://clipboard-fixture.invalid/jenkins/"
        set testCommand to "cd " & quoted form of projectDirectory & " && export CARGO_HOME=\"$PWD/.toolchain/cargo\" RUSTUP_HOME=\"$PWD/.toolchain/rustup\" && export PATH=\"$CARGO_HOME/bin:$PATH\" && cargo test --test clipboard_paste native_clipboard_reaches_url_draft --locked -- --ignored"
        set testResult to do shell script (testCommand & " 2>&1")
    on error errorMessage number errorNumber
        set the clipboard to savedClipboard
        error errorMessage number errorNumber
    end try
    set the clipboard to savedClipboard
    return testResult
end run
