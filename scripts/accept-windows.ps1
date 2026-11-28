#Requires -Version 7.0
# Local Windows x64 desktop acceptance. Keeps evidence without publishing.
[CmdletBinding()]
param(
    [string]$RunName = 'local',
    [switch]$InteractiveToast
)

function Assert-InteractiveWindows {
    if (-not $IsWindows -or -not [Environment]::UserInteractive -or
        [Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0) {
        throw 'Run Windows acceptance from an interactive Windows desktop.'
    }
}

function Get-AcceptanceCommit {
    $commit = & git rev-parse --verify 'HEAD^{commit}'
    if ($LASTEXITCODE -ne 0 -or $commit -isnot [string] -or
        $commit -cnotmatch '^(?:[0-9a-f]{40}|[0-9a-f]{64})$') {
        throw 'Could not resolve the acceptance commit.'
    }
    $changes = & git status --porcelain --untracked-files=all
    if ($LASTEXITCODE -ne 0) { throw 'Could not check the working tree.' }
    if ($changes) { throw 'Windows acceptance requires a clean working tree.' }
    return $commit
}

function Invoke-WindowsAcceptance {
    [CmdletBinding()]
    param(
        [ValidatePattern('\A[A-Za-z0-9][A-Za-z0-9_-]{0,63}\z')]
        [string]$RunName,
        [string]$Repository = (Split-Path -Parent $PSScriptRoot),
        [switch]$InteractiveToast
    )

    $ErrorActionPreference = 'Stop'
    $PSNativeCommandUseErrorActionPreference = $false
    Set-StrictMode -Version Latest
    Assert-InteractiveWindows
    $target = 'x86_64-pc-windows-msvc'
    $settings = [ordered]@{
        CARGO_TARGET_DIR = $null
        CARGO_BUILD_BUILD_DIR = $null
        CARGO_LLVM_COV_TARGET_DIR = $null
        CARGO_LLVM_COV_BUILD_DIR = $null
        LLVM_PROFILE_FILE_NAME = $null
        CARGO_ENCODED_RUSTFLAGS = $null
        RUSTFLAGS = $null
    }
    $original = @{}
    foreach ($name in $settings.Keys) {
        $original[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
    }

    Push-Location -LiteralPath $Repository
    try {
        $commit = Get-AcceptanceCommit
        $runRoot = Join-Path (Get-Location).Path "target/windows-acceptance/$RunName"
        if (Test-Path -LiteralPath $runRoot) { throw 'Choose a fresh acceptance run name.' }
        New-Item -ItemType Directory -Path $runRoot | Out-Null
        $recordPath = Join-Path $runRoot 'result.json'
        $record = [ordered]@{
            commit = $commit
            target = $target
            toast_probe_requested = [bool]$InteractiveToast
            result = 'running'
            current_stage = $null
            failure = $null
            completed_stages = @()
        }

        function Write-Record {
            $record | ConvertTo-Json | Set-Content -LiteralPath $recordPath -Encoding utf8
        }

        function Start-Stage([string]$Stage) {
            $record.current_stage = $Stage
            Write-Record
            Write-Host "Windows acceptance: $Stage"
        }

        function Complete-Stage {
            $record.completed_stages += $record.current_stage
            $record.current_stage = $null
            Write-Record
        }

        function Invoke-CargoStage([string]$Stage, [string[]]$Arguments, [switch]$ToastProbe) {
            Start-Stage $Stage
            if ($ToastProbe -and (Get-AcceptanceCommit) -cne $commit) {
                throw 'Source commit changed before the toast probe.'
            }
            $log = Join-Path $runRoot "$Stage.log"
            & cargo @Arguments 2>&1 | Tee-Object -LiteralPath $log | Out-Host
            if ($LASTEXITCODE -ne 0) { throw "Windows acceptance stage failed: $Stage." }
            if ($ToastProbe) {
                $lines = @(Get-Content -LiteralPath $log)
                if ($lines -cnotcontains 'running 1 test' -or
                    $lines -cnotcontains 'PASS Live registration' -or
                    $lines -cnotcontains 'PASS Retired registration' -or
                    $lines -cnotcontains 'PASS Closed session' -or
                    @($lines -cmatch '^test result: ok\. 1 passed; 0 failed; 0 ignored;').Count -ne 1) {
                    throw 'Native toast probe evidence was incomplete.'
                }
            }
            Complete-Stage
        }

        try {
            $settings.CARGO_TARGET_DIR = Join-Path $runRoot 'build'
            $settings.CARGO_BUILD_BUILD_DIR = $settings.CARGO_TARGET_DIR
            $settings.CARGO_LLVM_COV_TARGET_DIR = Join-Path $runRoot 'coverage-build'
            $settings.CARGO_LLVM_COV_BUILD_DIR = $settings.CARGO_LLVM_COV_TARGET_DIR
            foreach ($name in $settings.Keys) {
                [Environment]::SetEnvironmentVariable($name, $settings[$name], 'Process')
            }

            $targetArgs = @('--locked', '--target', $target)
            $testArgs = $targetArgs + @('--all-features', '--no-report')
            Invoke-CargoStage 'format' @('fmt', '--all', '--', '--check')
            Invoke-CargoStage 'clippy' (@('clippy', '--all-targets', '--all-features') + $targetArgs + @('--', '-D', 'warnings'))
            Invoke-CargoStage 'coverage-tests' (@('llvm-cov', '--all-targets') + $testArgs)
            Invoke-CargoStage 'desktop-smoke' (@('llvm-cov', '--test', 'desktop_shell') + $testArgs + @('--', '--ignored'))
            Invoke-CargoStage 'credentials-smoke' (@('llvm-cov', '--test', 'credentials_native') + $testArgs + @('--', '--ignored'))
            Invoke-CargoStage 'audio-smoke' (@('llvm-cov', '--test', 'native_alerts') + $testArgs + @('--', '--ignored', '--exact', 'native_preview_plays_a_literal_wav_path'))
            Invoke-CargoStage 'coverage-json' (@('llvm-cov', 'report', '--json', '--output-path', (Join-Path $runRoot 'coverage.json')) + $targetArgs)
            Invoke-CargoStage 'coverage-text' (@('llvm-cov', 'report', '--text', '--output-dir', (Join-Path $runRoot 'coverage-text')) + $targetArgs)
            Invoke-CargoStage 'coverage-thresholds' (@('llvm-cov', 'report', '--fail-under-lines', '100', '--fail-under-functions', '100', '--fail-under-regions', '100') + $targetArgs)

            Start-Stage 'metadata'
            $metadata = & cargo metadata --no-deps --format-version 1 --locked 2> (Join-Path $runRoot 'metadata.log')
            if ($LASTEXITCODE -ne 0) { throw 'Could not read Windows package metadata.' }
            $packages = @(($metadata -join "`n" | ConvertFrom-Json).packages | Where-Object { $_.name -ceq 'rusty-jenkins-tray' })
            if ($packages.Count -ne 1) { throw 'Could not identify the Windows package.' }
            $version = $packages[0].version
            Complete-Stage

            $env:RUSTFLAGS = '-C target-feature=+crt-static'
            $executable = Join-Path $settings.CARGO_TARGET_DIR "$target/release/rusty-jenkins-tray.exe"
            $archive = Join-Path $runRoot 'RustyJenkinsTray-windows-x64-dev.zip'
            Invoke-CargoStage 'release-build' (@('build', '--release', '--bin', 'rusty-jenkins-tray') + $targetArgs)
            Invoke-CargoStage 'package' (@('run', '--release', '--bin', 'package-windows') + $targetArgs + @('--', $executable, $archive))

            Start-Stage 'package-smoke'
            $verifier = Join-Path (Get-Location).Path 'scripts/verify-windows-package.ps1'
            & $verifier -Executable $executable -Archive $archive -Version $version -Captures (Join-Path $runRoot 'package-smoke') *>&1 |
                Tee-Object -LiteralPath (Join-Path $runRoot 'package-smoke.log') | Out-Host
            Complete-Stage
            if ($InteractiveToast) {
                $env:RUSTFLAGS = $null
                $probe = 'alerts::native::windows::interactive_tests::interactive_owned_toast_activation'
                Invoke-CargoStage 'interactive-toast' (@('test', '--lib') + $targetArgs +
                    @('--', '--ignored', '--exact', '--nocapture', '--color', 'never', $probe)) -ToastProbe
            }
            Start-Stage 'source'
            if ((Get-AcceptanceCommit) -cne $commit) { throw 'Source commit changed during Windows acceptance.' }
            Complete-Stage
            $record.result = 'passed'
            Write-Record
        } catch {
            $record.result = 'failed'
            $record.failure = $_.Exception.Message
            Write-Record
            throw
        }
    } finally {
        foreach ($name in $original.Keys) {
            [Environment]::SetEnvironmentVariable($name, $original[$name], 'Process')
        }
        Pop-Location
    }
}

if ($MyInvocation.InvocationName -ne '.') {
    Invoke-WindowsAcceptance -RunName $RunName -InteractiveToast:$InteractiveToast
}
