# Manual Windows release: build the static-CRT x64 MSVC app from the tagged
# version commit, package it, verify the extracted package and its native
# smoke, then attach it to the draft GitHub Release for that tag. Publishes the
# release once both platform zips are attached. Runs no tests. Run from an
# interactive desktop session (the smoke opens a window and tray icon). See
# docs/releasing.md.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$macosPrefix = 'RustyJenkinsTray-macos-'
$windowsPrefix = 'RustyJenkinsTray-windows-x64-'

function Fail([string]$Message) {
    [Console]::Error.WriteLine("release-windows: $Message")
    exit 1
}

function Invoke-Checked([string]$What, [scriptblock]$Command) {
    & $Command
    if ($LASTEXITCODE -ne 0) { Fail "$What failed" }
}

Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)

if (-not $IsWindows -and $env:OS -ne 'Windows_NT') { Fail 'run this on Windows' }

# --- Preconditions -----------------------------------------------------------
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { Fail 'cargo is required on PATH' }
if (git status --porcelain) { Fail 'working tree is not clean; commit or stash first' }

$metadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { Fail 'could not read the Cargo package version' }
$version = $metadata.packages[0].version
$tag = "v$version"

$headTag = git describe --exact-match --tags HEAD 2>$null
if ($LASTEXITCODE -ne 0) { $headTag = '' }
if ($headTag -cne $tag) {
    Fail "HEAD must be exactly tag $tag (Cargo version $version); found '$(if ($headTag) { $headTag } else { 'no tag' })'"
}

if (-not (Get-Command gh -ErrorAction SilentlyContinue)) { Fail 'the GitHub CLI (gh) is required' }
gh auth status *> $null
if ($LASTEXITCODE -ne 0) { Fail 'gh is not authenticated; run: gh auth login' }

$headCommit = git rev-parse HEAD
$remote = git ls-remote --tags origin "refs/tags/$tag^{}"
if (-not $remote) { $remote = git ls-remote --tags origin "refs/tags/$tag" }
if (-not $remote) { Fail "tag $tag is not on origin; run: git push origin $tag" }
if (($remote -split "`t")[0] -cne $headCommit) { Fail "tag $tag on origin points at a different commit" }

$asset = "$windowsPrefix$version.zip"

# Returns the release object, or $null when no release exists for the tag.
function Get-ReleaseState {
    $output = gh release view $tag --json isDraft,assets 2>&1
    if ($LASTEXITCODE -eq 0) { return ($output | Out-String | ConvertFrom-Json) }
    if (($output | Out-String) -match 'release not found') { return $null }
    Fail "could not query release ${tag}: $output"
}

$state = Get-ReleaseState
if ($state) {
    if (-not $state.isDraft) { Fail 'release is already published; refusing to change it' }
    if (@($state.assets | Where-Object { $_.name -ceq $asset }).Count -gt 0) {
        Fail "$asset is already attached; refusing to replace it"
    }
}

$outDir = "target/release-out/$version"
$zipPath = "$outDir/$asset"
$captures = "$outDir/windows-smoke"
if ((Test-Path -LiteralPath $zipPath) -or (Test-Path -LiteralPath $captures)) {
    Fail "$outDir already holds Windows output; remove it to rebuild"
}
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

# --- Build, package and verify (no fmt, clippy, tests or coverage) -----------
$exe = 'target/x86_64-pc-windows-msvc/release/rusty-jenkins-tray.exe'
$env:RUSTFLAGS = '-C target-feature=+crt-static'
try {
    Invoke-Checked 'release build' {
        cargo build --release --bin rusty-jenkins-tray --target x86_64-pc-windows-msvc --locked
    }
} finally {
    Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
}
Invoke-Checked 'packaging' { cargo run --release --bin package-windows --locked -- $exe $zipPath }
& "$PSScriptRoot/verify-windows-package.ps1" -Executable $exe -Archive $zipPath -Version $version -Captures $captures
Write-Host "Built and verified $zipPath (smoke captures in $captures)"

# --- Publish -----------------------------------------------------------------
if (-not (Get-ReleaseState)) {
    Invoke-Checked 'creating the draft release' {
        gh release create $tag --draft --verify-tag --title $tag --notes ''
    }
}
Invoke-Checked 'uploading the asset' { gh release upload $tag $zipPath }

$names = @((Get-ReleaseState).assets | ForEach-Object { $_.name })
$hasMac = @($names | Where-Object { $_.StartsWith($macosPrefix, [StringComparison]::Ordinal) }).Count -gt 0
$hasWin = @($names | Where-Object { $_.StartsWith($windowsPrefix, [StringComparison]::Ordinal) }).Count -gt 0
if ($hasMac -and $hasWin) {
    Invoke-Checked 'publishing the release' { gh release edit $tag --draft=false }
    Write-Host "Published release $tag with both platform zips."
} else {
    Write-Host "Attached $asset to draft $tag. Run scripts/release-macos.sh on the Mac to finish."
}
