# Portable contract tests for the Windows acceptance entry point.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'accept-windows.ps1')

function Assert-True([bool]$Condition, [string]$Reason) {
    if (-not $Condition) { throw $Reason }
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
    }
}

$project = Join-Path ([IO.Path]::GetTempPath()) ('rusty-accept-test-' + [guid]::NewGuid())
$script:Trace = [Collections.Generic.List[object]]::new()
$originalLocation = (Get-Location).Path
try {
    New-Item -ItemType Directory -Path (Join-Path $project 'scripts') | Out-Null
    Set-Content -LiteralPath (Join-Path $project '.gitignore') -Value '/target/'
    Set-Content -LiteralPath (Join-Path $project 'scripts/verify-windows-package.ps1') -Value @'
param($Executable, $Archive, $Version, $Captures)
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
    Assert-True (Test-Path -LiteralPath (Join-Path $output 'package-smoke/verified.txt')) 'verifier was skipped'
    Assert-True ((Get-Location).Path -ceq $originalLocation) 'location leaked'
    $calls = @($script:Trace | ForEach-Object { $_.args -join ' ' })
    Assert-True ((@($calls | Where-Object { $_ -match '--fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100' })).Count -eq 1) 'strict thresholds missing'
    foreach ($target in @('desktop_shell', 'credentials_native', 'native_alerts')) {
        Assert-True ((@($calls | Where-Object { $_ -match "--test $target .*--ignored" })).Count -eq 1) "missing instrumented fixture $target"
    }
    Assert-True ($calls[-2].StartsWith('build --release')) 'release build order'
    Assert-True ($calls[-1].Contains('package-windows')) 'packaging order'
    $build = $script:Trace[$script:Trace.Count - 2]
    Assert-True ($build.flags -ceq '-C target-feature=+crt-static') 'static CRT missing'
    Assert-True ($build.target -ceq (Join-Path $output 'build')) 'release artifacts escaped'
    Write-Host 'Windows acceptance contracts passed.'
} finally {
    Remove-Item -LiteralPath $project -Recurse -Force
}
