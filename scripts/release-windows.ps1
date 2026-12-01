# Manual Windows release: build the static-CRT x64 MSVC app from the tagged
# version commit, package it, verify the extracted package and its native
# smoke, then attach it to the draft GitHub Release for that tag. Publishes the
# release once both platform zips are attached. Runs no tests. Run from an
# interactive desktop session (the smoke opens a window and tray icon). See
# docs/releasing.md.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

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

function Get-CleanHead {
    $worktree = git status --porcelain --untracked-files=all
    if ($LASTEXITCODE -ne 0) { Fail 'could not verify a clean working tree' }
    if ($worktree) { Fail 'working tree is not clean; commit or stash first' }
    $head = git rev-parse --verify 'HEAD^{commit}'
    if ($LASTEXITCODE -ne 0 -or $head -isnot [string] -or -not $head) {
        Fail 'could not resolve HEAD'
    }
    return $head
}

$headCommit = Get-CleanHead

$metadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { Fail 'could not read the Cargo package version' }
$version = $metadata.packages[0].version
$tag = "v$version"

function Get-OriginUrl {
    $url = git remote get-url origin 2>$null
    if ($LASTEXITCODE -ne 0 -or $url -isnot [string] -or -not $url) {
        Fail 'could not resolve the origin fetch URL'
    }
    return $url
}

function Confirm-OriginUrl {
    if ((Get-OriginUrl) -cne $originUrl) { Fail 'origin fetch URL changed since release started' }
}

function Confirm-ReleaseSource {
    Confirm-OriginUrl
    $remoteRef = "refs/tags/$tag^{}"
    $remote = git ls-remote --tags origin $remoteRef
    if ($LASTEXITCODE -ne 0) { Fail "could not query origin tag $tag" }
    if (-not $remote) {
        $remoteRef = "refs/tags/$tag"
        $remote = git ls-remote --tags origin $remoteRef
        if ($LASTEXITCODE -ne 0) { Fail "could not query origin tag $tag" }
    }

    # Check the checkout and origin again after the network round trip.
    Confirm-OriginUrl
    if ((Get-CleanHead) -cne $headCommit) { Fail 'HEAD changed since release started' }
    $tagCommit = git rev-parse --verify "refs/tags/${tag}^{commit}" 2>$null
    if ($LASTEXITCODE -ne 0) { Fail "could not resolve local tag $tag" }
    if ($tagCommit -cne $headCommit) {
        Fail "HEAD must be at the commit tagged $tag (Cargo version $version)"
    }
    if (-not $remote) { Fail "tag $tag is not on origin; push it to the origin fetch repository" }
    if ($remote -isnot [string] -or $remote -cne "$headCommit`t$remoteRef") {
        Fail "origin tag $tag does not match HEAD"
    }
}

if (-not (Get-Command gh -ErrorAction SilentlyContinue)) { Fail 'the GitHub CLI (gh) is required' }
$originUrl = Get-OriginUrl
$originPattern = '\A(?:https://github\.com(?::443)?/|git@github\.com:|ssh://git@github\.com(?::22)?/|ssh://git@ssh\.github\.com:443/)([A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.-]+)/?\z'
if ($originUrl -cnotmatch $originPattern) {
    Fail 'origin fetch URL must be a GitHub.com HTTPS or SSH clone URL'
}
$repoPath = $Matches[1] -creplace '\.git\z', ''
if ($repoPath -cmatch '/(?:\.{1,2})?\z') {
    Fail 'origin fetch URL must name a GitHub.com repository'
}
$releaseRepository = "github.com/$repoPath"

gh auth status --hostname github.com *> $null
if ($LASTEXITCODE -ne 0) { Fail 'gh is not authenticated; run: gh auth login --hostname github.com' }
Confirm-ReleaseSource

function Invoke-ReleaseCommand {
    gh release @args --repo $releaseRepository
}

$asset = "RustyJenkinsTray-windows-x64-$version.zip"
$macosAssets = @(
    "RustyJenkinsTray-macos-arm64-$version.zip"
    "RustyJenkinsTray-macos-x86_64-$version.zip"
)

# Returns the release object, or $null when no release exists for the tag.
function Get-ReleaseState {
    $output = Invoke-ReleaseCommand view $tag --json 'isDraft,assets' 2>&1
    if ($LASTEXITCODE -eq 0) {
        $invalid = 'invalid release data; inspect the release before retrying'
        try { $state = $output | Out-String | ConvertFrom-Json -AsHashtable -NoEnumerate }
        catch { Fail $invalid }
        if ($state -isnot [System.Collections.IDictionary] -or
            $state['isDraft'] -isnot [bool] -or $state['assets'] -isnot [array]) {
            Fail $invalid
        }
        foreach ($attachment in $state['assets']) {
            if ($attachment -isnot [System.Collections.IDictionary] -or
                $attachment['name'] -isnot [string] -or $attachment['state'] -isnot [string]) {
                Fail $invalid
            }
        }
        return $state
    }
    if (($output | Out-String).Trim() -ceq 'release not found') { return $null }
    Fail "could not query release ${tag}: $output"
}

function Check-Release([switch]$AfterUpload, [long]$ZipSize, [string]$ZipDigest) {
    $state = Get-ReleaseState
    if ($null -eq $state) {
        if ($AfterUpload) { Fail 'could not find the draft after upload' }
        return 'missing'
    }
    if (-not $state.isDraft) { Fail 'release is already published; refusing to change it' }
    foreach ($attachment in $state.assets) {
        if ($attachment.state -cne 'uploaded') {
            Fail 'draft has an incomplete upload; inspect the release before retrying'
        }
    }
    $names = @($state.assets | ForEach-Object { $_.name })
    if (-not $AfterUpload) {
        if ($names -ccontains $asset) { Fail "$asset is already attached; refusing to replace it" }
        if ($names.Count -eq 0 -or ($names.Count -eq 1 -and $macosAssets -ccontains $names[0])) {
            return
        }
    } else {
        $other = $names -cne $asset
        $onlyOwn = $names.Count -eq 1 -and $names[0] -ceq $asset
        $pair = $names.Count -eq 2 -and $names -ccontains $asset -and
            $other.Count -eq 1 -and $macosAssets -ccontains $other[0]
        if ($onlyOwn -or $pair) {
            $own = $state.assets | Where-Object { $_.name -ceq $asset }
            $size = $own['size']
            $digest = $own['digest']
            if (($size -isnot [int] -and $size -isnot [long]) -or $size -ne $ZipSize) {
                Fail 'could not verify uploaded ZIP byte size; inspect the draft before retrying'
            }
            if ($digest -isnot [string] -or $digest -cne $ZipDigest) {
                Fail 'could not verify uploaded ZIP SHA-256; inspect the draft before retrying'
            }
            if ($pair) { return 'ready' }
            return
        }
    }
    Fail 'unexpected draft assets; inspect the release before retrying'
}

Check-Release | Out-Null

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

try {
    $zip = [IO.File]::OpenRead((Convert-Path -LiteralPath $zipPath))
    try {
        $zipSize = $zip.Length
        $hash = (Get-FileHash -InputStream $zip -Algorithm SHA256).Hash
        $zipDigest = "sha256:$($hash.ToLowerInvariant())"
    } finally {
        $zip.Dispose()
    }
} catch {
    Fail "could not fingerprint $zipPath"
}

# --- Publish -----------------------------------------------------------------
if ((Check-Release) -ceq 'missing') {
    Confirm-ReleaseSource
    Invoke-Checked 'creating the draft release' {
        Invoke-ReleaseCommand create $tag --draft --verify-tag --title $tag --notes ''
    }
}
Confirm-ReleaseSource
Invoke-Checked 'uploading the asset' { Invoke-ReleaseCommand upload $tag $zipPath }

if ((Check-Release -AfterUpload -ZipSize $zipSize -ZipDigest $zipDigest) -ceq 'ready') {
    Confirm-ReleaseSource
    Invoke-Checked 'publishing the release' { Invoke-ReleaseCommand edit $tag --draft=false }
    Write-Host "Published release $tag with both platform zips."
} else {
    Write-Host "Attached $asset to draft $tag. Run scripts/release-macos.sh on the Mac to finish."
}
