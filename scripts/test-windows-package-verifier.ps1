# Portable contract tests for the verifier. Process methods are simulated;
# these tests do not run a native Windows app or establish Windows support.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
class VerifierFixtureProcess {
    [string]$Mode
    [bool]$HasExited = $false
    [int]$ExitCode = 0
    [bool]$Killed = $false
    [bool]$Disposed = $false
    VerifierFixtureProcess([string]$mode) { $this.Mode = $mode; if ($mode -eq 'exit') { $this.ExitCode = 1 } }
    [bool]WaitForExit([int]$milliseconds) {
        if ($milliseconds -ne 60000) { throw 'Missing bounded wait.' }
        if ($this.Mode -eq 'timeout') { return $false }
        $this.HasExited = $true
        return $true
    }
    [void]WaitForExit() { $this.HasExited = $true }
    [void]Kill([bool]$tree) { if (-not $tree) { throw 'Expected process tree cleanup.' }; $this.Killed = $true; $this.HasExited = $true }
    [void]Dispose() { $this.Disposed = $true }
}
function Start-Process {
    param($FilePath, $WorkingDirectory, [switch]$PassThru, [string[]]$ArgumentList, $RedirectStandardOutput, $RedirectStandardError)
    if (-not $PassThru -or $ArgumentList[0] -cne '--smoke' -or $ArgumentList[1] -cne '--smoke-output') { throw 'Expected fixture-only smoke.' }
    if ((Split-Path $FilePath) -ceq $WorkingDirectory) { throw 'Working directory must be unrelated to app folder.' }
    $global:RustyVerifierWorkingDirectory = $WorkingDirectory
    $global:RustyVerifierObservedProcess = [VerifierFixtureProcess]::new($global:RustyVerifierMode)
    if ($global:RustyVerifierMode -ne 'capture') {
        $capture = $ArgumentList[2].Trim('"')
        foreach ($name in @('desktop-smoke-light.png', 'desktop-smoke-dark.png')) {
            [IO.File]::WriteAllBytes((Join-Path $capture $name), [byte[]]::new(9))
        }
    }
    return $global:RustyVerifierObservedProcess
}
function Assert([bool]$condition, [string]$message) { if (-not $condition) { throw $message } }
$root = Join-Path ([IO.Path]::GetTempPath()) ('rusty-verifier-test-' + [guid]::NewGuid())
$priorSystemRoot = $env:SystemRoot
$priorProcessDirectory = [Environment]::CurrentDirectory
try {
    New-Item -ItemType Directory -Path $root | Out-Null
    if (-not $IsWindows) {
        $system = Join-Path $root 'system/System32'
        New-Item -ItemType Directory -Path $system | Out-Null
        $fc = Join-Path $system 'fc.exe'
        [IO.File]::WriteAllText($fc, "#!/bin/sh`n/usr/bin/cmp -s `"`$2`" `"`$3`"`n")
        & chmod +x $fc
        if ($LASTEXITCODE -ne 0) { throw 'Unable to prepare byte-comparison fixture.' }
        $env:SystemRoot = Split-Path $system
    }
    foreach ($global:RustyVerifierMode in @('success', 'relative', 'entries', 'identity', 'digest', 'bytes', 'exit', 'timeout', 'capture', 'stale', 'corrupt', 'case')) {
        $case = Join-Path $root $global:RustyVerifierMode
        New-Item -ItemType Directory -Path $case | Out-Null
        $built = Join-Path $case 'built.exe'
        $archive = Join-Path $case 'app.zip'
        $captures = Join-Path $case 'captures with spaces'
        $payload = [byte[]]@(1, 2, 3)
        [IO.File]::WriteAllBytes($built, $payload)
        $hash = (Get-FileHash -LiteralPath $built -Algorithm SHA256).Hash.ToLowerInvariant()
        $manifest = @{ application_id = 'org.rustyjenkinstray.app'; product = 'Rusty Jenkins Tray'; version = '0.1.0'; architecture = 'x86_64'; executable = 'rusty-jenkins-tray.exe'; sha256 = $hash }
        if ($global:RustyVerifierMode -eq 'identity') { $manifest.version = '9.9.9' }
        if ($global:RustyVerifierMode -eq 'digest') { $manifest.sha256 = 'invalid' }
        $zip = [IO.Compression.ZipFile]::Open($archive, [IO.Compression.ZipArchiveMode]::Create)
        try {
            $entries = @{ 'rusty-jenkins-tray.exe' = $payload; 'manifest.json' = [Text.Encoding]::UTF8.GetBytes(($manifest | ConvertTo-Json)); 'README.txt' = [Text.Encoding]::UTF8.GetBytes('fixture') }
            if ($global:RustyVerifierMode -eq 'case') { $entries.Remove('README.txt'); $entries['Readme.txt'] = [Text.Encoding]::UTF8.GetBytes('fixture') }
            if ($global:RustyVerifierMode -eq 'entries') { $entries['unexpected.txt'] = [byte[]]@(4) }
            foreach ($name in $entries.Keys) {
                $stream = $zip.CreateEntry('RustyJenkinsTray/' + $name).Open()
                try { $stream.Write($entries[$name], 0, $entries[$name].Length) } finally { $stream.Dispose() }
            }
        } finally { $zip.Dispose() }
        if ($global:RustyVerifierMode -eq 'bytes') { [IO.File]::WriteAllBytes($built, [byte[]]@(4, 5, 6)) }
        if ($global:RustyVerifierMode -eq 'stale') { New-Item -ItemType Directory -Path $captures | Out-Null }
        if ($global:RustyVerifierMode -eq 'corrupt') { [IO.File]::WriteAllBytes($archive, [byte[]]@(1,2,3)) }
        $global:RustyVerifierObservedProcess = $null
        $global:RustyVerifierWorkingDirectory = $null
        $failed = $false
        $captureArgument = $captures
        if ($global:RustyVerifierMode -eq 'relative') {
            [Environment]::CurrentDirectory = $root
            $captureArgument = 'captures with spaces'
        }
        Push-Location -LiteralPath $case
        try { & "$PSScriptRoot/verify-windows-package.ps1" -Executable $built -Archive $archive -Version '0.1.0' -Captures $captureArgument }
        catch { $failed = $true; Write-Output "$global:RustyVerifierMode rejected: $($_.Exception.Message)" }
        finally { Pop-Location }
        $shouldPass = $global:RustyVerifierMode -in @('success', 'relative')
        Assert ($failed -ne $shouldPass) "Unexpected result for $global:RustyVerifierMode"
        if ($shouldPass) {
            Assert (Test-Path -LiteralPath (Join-Path $captures 'desktop-smoke-light.png')) 'Expected capture under the PowerShell location.'
            Assert (-not (Test-Path -LiteralPath (Join-Path $root 'captures with spaces'))) 'Unexpected capture under the process directory.'
        }
        if ($null -ne $global:RustyVerifierObservedProcess) {
            Assert $global:RustyVerifierObservedProcess.Disposed 'Process handle leaked.'
            Assert (-not (Test-Path -LiteralPath $global:RustyVerifierWorkingDirectory)) 'Extraction directory leaked.'
            if ($global:RustyVerifierMode -eq 'timeout') { Assert $global:RustyVerifierObservedProcess.Killed 'Timed-out process not stopped.' }
        } else {
            Assert ($global:RustyVerifierMode -in @('entries', 'identity', 'digest', 'bytes', 'stale', 'corrupt', 'case')) 'Expected smoke process to start.'
        }
    }
    Write-Output 'Windows package verifier contract tests passed (simulated process).'
} finally {
    $env:SystemRoot = $priorSystemRoot
    [Environment]::CurrentDirectory = $priorProcessDirectory
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
