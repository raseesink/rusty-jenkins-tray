#!/usr/bin/env bash
# Manual macOS release: build, bundle and zip the app from the tagged version
# commit, then attach it to the draft GitHub Release for that tag. Publishes the
# release once both platform zips are attached. Runs no tests. See
# docs/releasing.md.
set -euo pipefail

fail() {
    echo "release-macos: $*" >&2
    exit 1
}

project_root=$(cd -- "$(dirname -- "$0")/.." && pwd)
cd -- "$project_root"

[[ $(uname -s) == Darwin ]] || fail 'run this on macOS'

# --- Preconditions -----------------------------------------------------------
command -v cargo > /dev/null || fail 'cargo is required on PATH'

clean_head() {
    local worktree head
    worktree=$(git status --porcelain --untracked-files=all) ||
        fail 'could not verify a clean working tree'
    [[ -z $worktree ]] || fail 'working tree is not clean; commit or stash first'
    head=$(git rev-parse --verify 'HEAD^{commit}') || fail 'could not resolve HEAD'
    [[ -n $head ]] || fail 'could not resolve HEAD'
    printf '%s\n' "$head"
}

head_commit=$(clean_head)

version=$(cargo metadata --no-deps --format-version 1 --locked |
    python3 -c 'import json,sys; print(json.load(sys.stdin)["packages"][0]["version"])')
[[ -n $version ]] || fail 'could not read the Cargo package version'
tag="v$version"

get_origin_url() {
    local url
    url=$(git remote get-url origin 2> /dev/null) || fail 'could not resolve the origin fetch URL'
    [[ -n $url ]] || fail 'could not resolve the origin fetch URL'
    printf '%s\n' "$url"
}

check_origin_url() {
    local current_url
    current_url=$(get_origin_url) || exit 1
    [[ $current_url == "$origin_url" ]] || fail 'origin fetch URL changed since release started'
}

check_source() {
    local current_head tag_commit remote_ref remote
    check_origin_url
    remote_ref="refs/tags/$tag^{}"
    remote=$(git ls-remote --tags origin "$remote_ref") ||
        fail "could not query origin tag $tag"
    if [[ -z $remote ]]; then
        remote_ref="refs/tags/$tag"
        remote=$(git ls-remote --tags origin "$remote_ref") ||
            fail "could not query origin tag $tag"
    fi

    # Check the checkout and origin again after the network round trip.
    check_origin_url
    current_head=$(clean_head) || exit 1
    [[ $current_head == "$head_commit" ]] || fail 'HEAD changed since release started'
    tag_commit=$(git rev-parse --verify "refs/tags/${tag}^{commit}" 2> /dev/null) ||
        fail "could not resolve local tag $tag"
    [[ $tag_commit == "$head_commit" ]] ||
        fail "HEAD must be at the commit tagged $tag (Cargo version $version)"
    [[ -n $remote ]] || fail "tag $tag is not on origin; push it to the origin fetch repository"
    [[ $remote == "$head_commit"$'\t'"$remote_ref" ]] ||
        fail "origin tag $tag does not match HEAD"
}

command -v gh > /dev/null || fail 'the GitHub CLI (gh) is required'
origin_url=$(get_origin_url)
origin_pattern='^(https://github\.com(:443)?/|git@github\.com:|ssh://git@github\.com(:22)?/|ssh://git@ssh\.github\.com:443/)([A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.-]+)/?$'
[[ $origin_url =~ $origin_pattern ]] || fail 'origin fetch URL must be a GitHub.com HTTPS or SSH clone URL'
repo_path=${BASH_REMATCH[4]%.git}
case "$repo_path" in
    */|*/.|*/..) fail 'origin fetch URL must name a GitHub.com repository' ;;
esac
release_repo="github.com/$repo_path"

gh auth status --hostname github.com > /dev/null 2>&1 ||
    fail 'gh is not authenticated; run: gh auth login --hostname github.com'
check_source

github_release() {
    gh release "$@" --repo "$release_repo"
}

arch=$(uname -m)
case "$arch" in
    arm64|x86_64) ;;
    *) fail "unsupported macOS architecture: $arch" ;;
esac
asset="RustyJenkinsTray-macos-$arch-$version.zip"
counterpart="RustyJenkinsTray-windows-x64-$version.zip"

check_release() {
    local phase=$1 state
    if ! state=$(github_release view "$tag" --json isDraft,assets 2>&1); then
        [[ $state == 'release not found' ]] || fail "could not query release $tag: $state"
        [[ $phase == before ]] || fail 'could not find the draft after upload'
        printf 'missing'
        return
    fi
    python3 - "$phase" "$state" "$asset" "$counterpart" "${2:-}" "${3:-}" << 'PY'
import json, sys

phase, raw, own, other, zip_size, zip_digest = sys.argv[1:]
try:
    state = json.loads(raw)
    if type(state["isDraft"]) is not bool or not isinstance(state["assets"], list):
        raise ValueError()
    names = [asset["name"] for asset in state["assets"]]
    states = [asset["state"] for asset in state["assets"]]
    if any(not isinstance(value, str) for value in names + states):
        raise ValueError()
except (ValueError, KeyError, TypeError):
    sys.exit("release-macos: invalid release data; inspect the release before retrying")

if not state["isDraft"]:
    sys.exit("release-macos: release is already published; refusing to change it")
if any(status != "uploaded" for status in states):
    sys.exit("release-macos: draft has an incomplete upload; inspect the release before retrying")
if phase == "before":
    if own in names:
        sys.exit(f"release-macos: {own} is already attached; refusing to replace it")
    if names in ([], [other]):
        sys.exit(0)
elif names == [own] or sorted(names) == sorted([own, other]):
    attachment = state["assets"][names.index(own)]
    size = attachment.get("size")
    if type(size) is not int or size != int(zip_size):
        sys.exit("release-macos: could not verify uploaded ZIP byte size; inspect the draft before retrying")
    if attachment.get("digest") != zip_digest:
        sys.exit("release-macos: could not verify uploaded ZIP SHA-256; inspect the draft before retrying")
    if len(names) == 2:
        print("ready")
    sys.exit(0)
sys.exit("release-macos: unexpected draft assets; inspect the release before retrying")
PY
}

check_release before > /dev/null

out_dir="target/release-out/$version"
zip_path="$out_dir/$asset"
app_path="$out_dir/Rusty Jenkins Tray.app"
[[ ! -e $zip_path && ! -e $app_path ]] ||
    fail "$out_dir already holds macOS output; remove it to rebuild"
mkdir -p "$out_dir"

# --- Build (no fmt, clippy, tests or coverage) -------------------------------
cargo build --release --bin rusty-jenkins-tray --locked
cargo run --release --bin bundle-app --locked -- target/release/rusty-jenkins-tray "$app_path"
/usr/bin/codesign --verify --strict "$app_path"
/usr/bin/ditto -c -k --sequesterRsrc --keepParent "$app_path" "$zip_path"
echo "Built $zip_path"

fingerprint=$(python3 - "$zip_path" << 'PY'
import hashlib, sys

digest = hashlib.sha256()
size = 0
with open(sys.argv[1], "rb") as archive:
    for chunk in iter(lambda: archive.read(1024 * 1024), b""):
        size += len(chunk)
        digest.update(chunk)
print(size, f"sha256:{digest.hexdigest()}")
PY
) || fail "could not fingerprint $zip_path"
read -r zip_size zip_digest <<< "$fingerprint"

# --- Publish -----------------------------------------------------------------
status=$(check_release before)
if [[ $status == missing ]]; then
    check_source
    github_release create "$tag" --draft --verify-tag --title "$tag" --notes ''
fi
check_source
github_release upload "$tag" "$zip_path"

status=$(check_release after "$zip_size" "$zip_digest")
if [[ $status == ready ]]; then
    check_source
    github_release edit "$tag" --draft=false
    echo "Published release $tag with both platform zips."
else
    echo "Attached $asset to draft $tag. Run scripts/release-windows.ps1 on Windows to finish."
fi
