param(
    [Parameter(Mandatory)][string]$Executable,
    [Parameter(Mandatory)][string]$Archive,
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Captures
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$built = (Resolve-Path -LiteralPath $Executable).Path
$archivePath = (Resolve-Path -LiteralPath $Archive).Path
$capturePath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Captures)
if (Test-Path -LiteralPath $capturePath) { throw 'Choose a new captures directory.' }
$temporary = Join-Path ([IO.Path]::GetTempPath()) ('rusty-package-' + [guid]::NewGuid())
$process = $null
try {
    New-Item -ItemType Directory -Path $temporary | Out-Null
    $zip = [IO.Compression.ZipFile]::OpenRead($archivePath)
    try {
        $expected = @('RustyJenkinsTray/README.txt', 'RustyJenkinsTray/manifest.json', 'RustyJenkinsTray/rusty-jenkins-tray.exe')
        $actual = @($zip.Entries | ForEach-Object { $_.FullName } | Sort-Object)
        if ($actual.Count -ne 3 -or @(Compare-Object $expected $actual -CaseSensitive).Count -ne 0) {
            throw 'Unexpected archive contents.'
        }
    } finally { $zip.Dispose() }
    Expand-Archive -LiteralPath $archivePath -DestinationPath $temporary
    $app = Join-Path $temporary 'RustyJenkinsTray/rusty-jenkins-tray.exe'
    $manifest = Get-Content -Raw -LiteralPath (Join-Path $temporary 'RustyJenkinsTray/manifest.json') | ConvertFrom-Json
    if ($manifest.application_id -cne 'org.rustyjenkinstray.app' -or
        $manifest.product -cne 'Rusty Jenkins Tray' -or $manifest.version -cne $Version -or
        $manifest.architecture -cne 'x86_64' -or $manifest.executable -cne 'rusty-jenkins-tray.exe') {
        throw 'Unexpected package identity.'
    }
    $digest = (Get-FileHash -LiteralPath $app -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($manifest.sha256 -cne $digest) { throw 'Executable digest mismatch.' }
    & "$env:SystemRoot/System32/fc.exe" /b $built $app *> $null
    if ($LASTEXITCODE -ne 0) { throw 'Extracted executable bytes differ.' }
    New-Item -ItemType Directory -Path $capturePath | Out-Null
    # Launch outside both the checkout and product folder. Smoke uses no user state.
    $process = Start-Process -FilePath $app -WorkingDirectory $temporary -PassThru `
        -ArgumentList @('--smoke', '--smoke-output', ('"{0}"' -f $capturePath)) `
        -RedirectStandardOutput (Join-Path $capturePath 'stdout.log') `
        -RedirectStandardError (Join-Path $capturePath 'stderr.log')
    if (-not $process.WaitForExit(60000)) { throw 'Extracted native smoke timed out.' }
    if ($process.ExitCode -ne 0) { throw 'Extracted native smoke failed.' }
    foreach ($name in @('desktop-smoke-light.png', 'desktop-smoke-dark.png')) {
        if ((Get-Item -LiteralPath (Join-Path $capturePath $name)).Length -le 8) {
            throw 'Native smoke capture is missing or empty.'
        }
    }
} finally {
    if ($null -ne $process) {
        if (-not $process.HasExited) { $process.Kill($true); $process.WaitForExit() }
        $process.Dispose()
    }
    if (Test-Path -LiteralPath $temporary) { Remove-Item -LiteralPath $temporary -Recurse -Force }
}
