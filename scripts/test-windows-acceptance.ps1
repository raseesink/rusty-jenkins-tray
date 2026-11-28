# Portable contract tests for the Windows acceptance entry point.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'accept-windows.ps1')

function Assert-True([bool]$Condition, [string]$Reason) {
    if (-not $Condition) { throw $Reason }
}

if (-not $IsWindows) {
    $blocked = $false
    try { Assert-InteractiveWindows } catch { $blocked = $_.Exception.Message -like '*interactive Windows desktop*' }
    Assert-True $blocked 'the actual entry point must refuse a non-Windows host'
}

function Assert-InteractiveWindows {
    # Native Windows execution is outside these orchestration fixtures.
}

function cargo {
    $command = @($args)
    $script:Trace.Add([pscustomobject]@{
        args = $command
        flags = $env:RUSTFLAGS
        target = $env:CARGO_TARGET_DIR
        coverage = $env:CARGO_LLVM_COV_TARGET_DIR
    })
    $global:LASTEXITCODE = 0
    if ($script:Failure -and $command -contains $script:Failure) {
        Write-Output 'fixture stage failure'
        $global:LASTEXITCODE = 37
        return
    }
    if ($command[0] -ceq 'test') {
        if ($script:ToastOutput -ceq 'source-change') {
            & git -c user.name=Fixture -c user.email=fixture@example.test -c commit.gpgsign=false commit --quiet --allow-empty -m 'source changed during probe'
            if ($LASTEXITCODE -ne 0) { throw 'fixture could not move HEAD' }
        }
        if ($script:ToastOutput -ceq 'empty') {
            Write-Output 'running 0 tests', 'test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 120 filtered out'
            return
        }
        Write-Output 'running 1 test', 'PASS Live registration', 'PASS Retired registration'
        if ($script:ToastOutput -cne 'partial') { Write-Output 'PASS Closed session' }
        Write-Output 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 119 filtered out'
        return
    }
    if ($command[0] -ne 'metadata') { Write-Output 'fixture output' }
    if ($command[0] -eq 'metadata') {
        '{"packages":[{"name":"rusty-jenkins-tray","version":"0.1.0"}]}'
    } elseif ($command -contains '--output-path') {
        $path = $command[[Array]::IndexOf($command, '--output-path') + 1]
        Set-Content -LiteralPath $path -Value '{"data":[]}'
    } elseif ($command -contains '--output-dir') {
        $path = $command[[Array]::IndexOf($command, '--output-dir') + 1]
        New-Item -ItemType Directory -Path $path | Out-Null
    } elseif ($command[0] -eq 'build') {
        $release = Join-Path $env:CARGO_TARGET_DIR 'x86_64-pc-windows-msvc/release'
        New-Item -ItemType Directory -Path $release | Out-Null
        Set-Content -LiteralPath (Join-Path $release 'rusty-jenkins-tray.exe') -Value 'fixture exe'
    } elseif ($command[0] -eq 'run') {
        Set-Content -LiteralPath $command[-1] -Value 'fixture archive'
        if ($script:Failure -ceq 'source-change') {
            & git -c user.name=Fixture -c user.email=fixture@example.test -c commit.gpgsign=false commit --quiet --allow-empty -m 'source changed'
        }
    }
}

$project = Join-Path ([IO.Path]::GetTempPath()) ('rusty-accept-test-' + [guid]::NewGuid())
$script:Trace = [Collections.Generic.List[object]]::new()
$script:Failure = $null
$script:ToastOutput = $null
$callerEnvironment = @{
    CARGO_TARGET_DIR = 'caller build'
    CARGO_LLVM_COV_TARGET_DIR = 'caller coverage'
    CARGO_ENCODED_RUSTFLAGS = 'caller encoded flags'
    RUSTFLAGS = 'caller flags'
}
$savedEnvironment = @{}
foreach ($name in $callerEnvironment.Keys) {
    $savedEnvironment[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
    [Environment]::SetEnvironmentVariable($name, $callerEnvironment[$name], 'Process')
}

function Assert-CallerRestored {
    Assert-True ((Get-Location).Path -ceq $originalLocation) 'location leaked'
    foreach ($name in $callerEnvironment.Keys) {
        Assert-True ([Environment]::GetEnvironmentVariable($name, 'Process') -ceq $callerEnvironment[$name]) "$name leaked"
    }
}

function Invoke-ExpectedFailure([string]$Name, [string]$Message, [switch]$InteractiveToast) {
    $script:Trace.Clear()
    $errorText = ''
    $options = @{}
    if ($InteractiveToast) { $options.InteractiveToast = $true }
    try { Invoke-WindowsAcceptance -Repository $project -RunName $Name @options } catch { $errorText = $_.Exception.Message }
    Assert-True ($errorText -like $Message) "unexpected result for $Name ($errorText)"
    Assert-CallerRestored
}

function Read-Record([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $project "target/windows-acceptance/$Name/result.json") | ConvertFrom-Json
}
$originalLocation = (Get-Location).Path
try {
    New-Item -ItemType Directory -Path (Join-Path $project 'scripts') | Out-Null
    Set-Content -LiteralPath (Join-Path $project '.gitignore') -Value '/target/'
    Set-Content -LiteralPath (Join-Path $project 'scripts/verify-windows-package.ps1') -Value @'
param($Executable, $Archive, $Version, $Captures)
if ($Captures -like '*package-fails*') { throw 'fixture verifier rejection' }
if (-not (Test-Path -LiteralPath $Executable -PathType Leaf) -or
    -not (Test-Path -LiteralPath $Archive -PathType Leaf) -or $Version -cne '0.1.0') {
    throw 'wrong package passed to verifier'
}
New-Item -ItemType Directory -Path $Captures | Out-Null
Set-Content -LiteralPath (Join-Path $Captures 'verified.txt') -Value "$Archive"
'@
    & git -C $project init --quiet
    & git -C $project add -- .
    & git -C $project -c user.name=Fixture -c user.email=fixture@example.test -c commit.gpgsign=false commit --quiet -m 'fixture'
    Assert-True ($LASTEXITCODE -eq 0) 'fixture commit failed'

    Invoke-WindowsAcceptance -Repository $project -RunName 'success'
    $output = Join-Path $project 'target/windows-acceptance/success'
    $record = Get-Content -Raw -LiteralPath (Join-Path $output 'result.json') | ConvertFrom-Json
    Assert-True ($record.result -ceq 'passed') 'a passing run must have success evidence'
    Assert-True ($record.commit -ceq (& git -C $project rev-parse HEAD)) 'wrong commit'
    Assert-True ($record.target -ceq 'x86_64-pc-windows-msvc') 'wrong target'
    Assert-True ($record.toast_probe_requested -ceq $false) 'automated evidence must identify the skipped manual probe'
    Assert-True (Test-Path -LiteralPath (Join-Path $output 'package-smoke/verified.txt')) 'verifier was skipped'
    Assert-True ((Get-Location).Path -ceq $originalLocation) 'location leaked'
    $calls = @($script:Trace | ForEach-Object { $_.args -join ' ' })
    Assert-True ((@($calls | Where-Object { $_ -match '--fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100' })).Count -eq 1) 'strict thresholds missing'
    foreach ($target in @('desktop_shell', 'credentials_native', 'native_alerts')) {
        Assert-True ((@($calls | Where-Object { $_ -match "--test $target .*--ignored" })).Count -eq 1) "missing instrumented fixture $target"
    }
    foreach ($call in $script:Trace) {
        if ($call.args[0] -notin @('fmt', 'metadata')) {
            Assert-True ($call.args -contains '--target' -and $call.args -contains 'x86_64-pc-windows-msvc') 'command bypassed the pinned Windows target'
        }
    }
    Assert-True ((@($calls | Where-Object { $_ -match '--exact native_preview_plays_a_literal_wav_path' })).Count -eq 1) 'audio smoke is not isolated from manual tests'
    Assert-True ($calls[-2].StartsWith('build --release')) 'release build order'
    Assert-True ($calls[-1].Contains('package-windows')) 'packaging order'
    $build = $script:Trace[$script:Trace.Count - 2]
    Assert-True ($build.flags -ceq '-C target-feature=+crt-static') 'static CRT missing'
    Assert-True ($build.target -ceq (Join-Path $output 'build')) 'release artifacts escaped'
    Assert-CallerRestored
    Assert-True (($record.completed_stages -join ',') -ceq 'format,clippy,coverage-tests,desktop-smoke,credentials-smoke,audio-smoke,coverage-json,coverage-text,coverage-thresholds,metadata,release-build,package,package-smoke,source') 'wrong completion order'
    Assert-True (Test-Path -LiteralPath (Join-Path $output 'coverage.json')) 'coverage JSON missing'
    Assert-True (Test-Path -LiteralPath (Join-Path $output 'coverage-text') -PathType Container) 'coverage text missing'
    Assert-True (-not $script:Trace[1].flags) 'caller Rust flags leaked into analysis'
    Assert-True ($script:Trace[2].coverage -ceq (Join-Path $output 'coverage-build')) 'instrumented output escaped'

    $script:Trace.Clear()
    Invoke-WindowsAcceptance -Repository $project -RunName 'toast-success' -InteractiveToast
    $toast = Read-Record 'toast-success'
    Assert-True ($toast.result -ceq 'passed' -and $toast.toast_probe_requested -ceq $true) 'successful toast request missing from evidence'
    Assert-True ($toast.commit -ceq $record.commit) 'toast evidence lost the source revision'
    Assert-True (($toast.completed_stages[-3..-1] -join ',') -ceq 'package-smoke,interactive-toast,source') 'toast stage order'
    $command = $script:Trace[-1]
    Assert-True (($command.args -join ' ') -ceq 'test --lib --locked --target x86_64-pc-windows-msvc -- --ignored --exact --nocapture --color never alerts::native::windows::interactive_tests::interactive_owned_toast_activation') 'wrong native probe command'
    Assert-True (-not $command.flags) 'the manual probe inherited release flags'
    $toastLog = Join-Path $project 'target/windows-acceptance/toast-success/interactive-toast.log'
    $observed = Get-Content -LiteralPath $toastLog
    foreach ($marker in @('PASS Live registration', 'PASS Retired registration', 'PASS Closed session')) {
        Assert-True ($observed -ccontains $marker) "missing $marker"
    }
    Assert-CallerRestored

    foreach ($mode in @('empty', 'partial', 'failed')) {
        $script:ToastOutput = $mode
        $message = '*toast probe evidence was incomplete*'
        if ($mode -ceq 'failed') {
            $script:Failure = '--nocapture'
            $message = '*stage failed: interactive-toast*'
        }
        $name = "toast-$mode"
        Invoke-ExpectedFailure $name $message -InteractiveToast
        $failed = Read-Record $name
        Assert-True ($failed.toast_probe_requested -ceq $true -and $failed.result -ceq 'failed') 'toast failure was reported as success'
        Assert-True ($failed.current_stage -ceq 'interactive-toast') 'toast failure stage missing'
        Assert-True ($failed.completed_stages -contains 'package-smoke') 'toast failure lost package evidence'
        Assert-True ($failed.completed_stages -notcontains 'source') 'toast failure reached the final source check'
        Assert-True (Test-Path -LiteralPath (Join-Path $project "target/windows-acceptance/$name/coverage.json")) 'toast failure lost coverage evidence'
        Assert-True (Test-Path -LiteralPath (Join-Path $project "target/windows-acceptance/$name/interactive-toast.log")) 'toast failure lost probe output'
    }
    $script:ToastOutput = $null
    $script:Failure = $null

    $script:Failure = 'clippy'
    Invoke-ExpectedFailure 'toast-request-with-early-failure' '*stage failed: clippy*' -InteractiveToast
    $failed = Read-Record 'toast-request-with-early-failure'
    Assert-True ($failed.toast_probe_requested -ceq $true -and $failed.current_stage -ceq 'clippy') 'early failure lost probe request'
    Assert-True ((@($script:Trace | Where-Object { $_.args[0] -ceq 'test' })).Count -eq 0) 'early failure started the probe'
    $script:Failure = $null

    $existing = Get-Content -Raw -LiteralPath (Join-Path $output 'result.json')
    Invoke-ExpectedFailure 'success' '*fresh acceptance run name*'
    Assert-True ($script:Trace.Count -eq 0) 'reuse ran Cargo'
    Assert-True ((Get-Content -Raw -LiteralPath (Join-Path $output 'result.json')) -ceq $existing) 'reuse overwrote evidence'

    $dirty = Join-Path $project 'untracked'
    Set-Content -LiteralPath $dirty -Value 'dirty fixture'
    Invoke-ExpectedFailure 'dirty' '*clean working tree*'
    Assert-True ($script:Trace.Count -eq 0) 'dirty preflight ran Cargo'
    Assert-True (-not (Test-Path -LiteralPath (Join-Path $project 'target/windows-acceptance/dirty'))) 'dirty preflight wrote evidence'
    Remove-Item -LiteralPath $dirty

    $cases = @(
        @{ name = 'audio-fails'; token = 'native_alerts'; stage = 'audio-smoke' }
        @{ name = 'threshold-fails'; token = '--fail-under-lines'; stage = 'coverage-thresholds' }
    )
    foreach ($case in $cases) {
        $script:Failure = $case.token
        Invoke-ExpectedFailure $case.name "*stage failed: $($case.stage)*"
        $failed = Read-Record $case.name
        Assert-True ($failed.result -ceq 'failed' -and $failed.current_stage -ceq $case.stage) 'failure stage missing'
        Assert-True ($failed.completed_stages -notcontains 'release-build') 'failure reached packaging'
        $log = Join-Path $project "target/windows-acceptance/$($case.name)/$($case.stage).log"
        Assert-True ((Get-Content -Raw -LiteralPath $log) -match 'fixture stage failure') 'failure output missing'
    }
    Assert-True (Test-Path -LiteralPath (Join-Path $project 'target/windows-acceptance/threshold-fails/coverage.json')) 'coverage failure lost JSON'

    $script:Failure = $null
    Invoke-ExpectedFailure 'package-fails' '*fixture verifier rejection*'
    $rejected = Read-Record 'package-fails'
    Assert-True ($rejected.result -ceq 'failed' -and $rejected.current_stage -ceq 'package-smoke') 'verifier rejection reported success'
    Assert-True ($rejected.failure -ceq 'fixture verifier rejection') 'verifier failure reason missing'

    $script:Failure = 'source-change'
    Invoke-ExpectedFailure 'source-changes' '*Source commit changed*'
    $drifted = Read-Record 'source-changes'
    Assert-True ($drifted.result -ceq 'failed' -and $drifted.current_stage -ceq 'source') 'source movement reported success'
    Assert-True ($drifted.commit -ceq $record.commit) 'source movement lost original commit'
    Assert-True ($drifted.completed_stages -contains 'package-smoke') 'source movement lost completed evidence'

    $beforeToast = & git -C $project rev-parse HEAD
    Invoke-ExpectedFailure 'source-changed-before-toast' '*Source commit changed before the toast probe*' -InteractiveToast
    $drifted = Read-Record 'source-changed-before-toast'
    Assert-True ($drifted.commit -ceq $beforeToast -and $drifted.current_stage -ceq 'interactive-toast') 'pre-probe drift lost its original commit or stage'
    Assert-True ($drifted.completed_stages -contains 'package-smoke') 'pre-probe drift lost package evidence'
    Assert-True ($script:Trace[-1].args[0] -ceq 'run') 'pre-probe source drift ran the toast test'

    $script:Failure = $null
    $script:ToastOutput = 'source-change'
    $beforeToast = & git -C $project rev-parse HEAD
    Invoke-ExpectedFailure 'source-changed-during-toast' '*Source commit changed during Windows acceptance*' -InteractiveToast
    $drifted = Read-Record 'source-changed-during-toast'
    Assert-True ($drifted.commit -ceq $beforeToast -and $drifted.current_stage -ceq 'source') 'in-probe drift lost its original commit or stage'
    Assert-True ($drifted.completed_stages -contains 'interactive-toast') 'in-probe drift lost toast log evidence'

    Write-Host 'Windows acceptance contracts passed.'
} finally {
    foreach ($name in $savedEnvironment.Keys) {
        [Environment]::SetEnvironmentVariable($name, $savedEnvironment[$name], 'Process')
    }
    Remove-Item -LiteralPath $project -Recurse -Force
}
