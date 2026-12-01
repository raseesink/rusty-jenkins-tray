"""Exercise both manual release scripts in a disposable macOS-hosted fixture."""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parent.parent
MAC = "RustyJenkinsTray-macos-arm64-0.1.0.zip"
INTEL = "RustyJenkinsTray-macos-x86_64-0.1.0.zip"
WIN = "RustyJenkinsTray-windows-x64-0.1.0.zip"
PAIR = {"macos": (MAC, WIN), "windows": (WIN, MAC)}
ORIGIN_URL = "git@github.com:ReleaseOwner/Rusty.Tray.git"
RELEASE_REPO = "github.com/ReleaseOwner/Rusty.Tray"
APP_NAME = "Rusty Jenkins Tray.app"
APP_ID = "org.rustyjenkinstray.app"


def sign_app(app, identifier):
    subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", "--identifier", identifier, app],
                   capture_output=True, check=True)


def draft(*names):
    return {"isDraft": True, "assets": [{"name": name, "state": "uploaded"} for name in names]}


def attachment_states(release):
    return {**release, "assets": [
        {"name": asset["name"], "state": asset["state"]} for asset in release["assets"]
    ]}


def run_fixture(tool, args):
    directory = Path(os.environ["RELEASE_FIXTURE"])
    trace = directory / "trace"
    with trace.open("a") as log:
        log.write(json.dumps([tool, *args]) + "\n")
    state_file = directory / "state.json"
    state = json.loads(state_file.read_text())
    source_file = directory / "source.json"

    def advance_source(stage):
        source = os.environ.get(f"FIXTURE_SOURCE_AFTER_{stage}")
        if source is not None:
            source_file.write_text(source)

    if tool == "uname":
        print({"-s": "Darwin", "-m": "arm64"}[args[0]])
    elif tool == "git":
        source = dict(os.environ)
        if source_file.exists():
            source.update(json.loads(source_file.read_text()))
        if args[0] == "status" and source.get("FIXTURE_STATUS_ERROR"):
            return 128
        if args[0] == "rev-parse":
            output = source.get("FIXTURE_HEAD_COMMIT", "fake-commit")
            if args[-1].startswith("refs/tags/"):
                output = source.get("FIXTURE_LOCAL_TAG_COMMIT", "fake-commit")
            if not output:
                return 128
        elif args == ["remote", "get-url", "origin"]:
            if source.get("FIXTURE_ORIGIN_ERROR"):
                return 128
            output = source.get("FIXTURE_ORIGIN_URL", ORIGIN_URL)
        elif args == ["remote", "get-url", "--push", "origin"]:
            output = source.get("FIXTURE_PUSH_URL", ORIGIN_URL)
        elif args[0] == "ls-remote":
            ref = args[-1]
            peeled = ref.endswith("^{}")
            mode = source.get("FIXTURE_REMOTE_TAG", "annotated")
            if mode == "failed" or (mode == "failed-lightweight" and not peeled):
                return 128
            if mode == "missing" or (mode in ("lightweight", "failed-lightweight") and peeled):
                return 0
            if state == draft():
                advance_source("DRAFT_ORIGIN_QUERY")
            output = {
                "malformed": "fake-commit",
                "wrong-ref": "fake-commit\trefs/tags/marker",
                "mismatch": f"other-commit\t{ref}",
            }.get(mode, f"{source.get('FIXTURE_REMOTE_TAG_COMMIT', 'fake-commit')}\t{ref}")
        else:
            output = {
                "status": source.get("FIXTURE_DIRTY", ""),
                "describe": source.get("FIXTURE_TAG", "v0.1.0"),
            }[args[0]]
        if output:
            print(output)
    elif tool == "cargo":
        if args[0] == "metadata":
            print('{"packages":[{"version":"0.1.0"}]}')
        elif args[0] == "build":
            if "FIXTURE_BUILD_STATE" in os.environ:
                state_file.write_text(os.environ["FIXTURE_BUILD_STATE"])
            advance_source("BUILD")
        elif "bundle-app" in args:
            app = Path(args[-1])
            shutil.copytree(os.environ["RELEASE_FIXTURE_APP"], app)
            overrides = json.loads(os.environ.get("FIXTURE_PLIST", "{}"))
            signing_id = os.environ.get("FIXTURE_SIGNING_ID", APP_ID)
            if overrides or signing_id != APP_ID:
                plist_path = app / "Contents/Info.plist"
                plist = plistlib.loads(plist_path.read_bytes())
                plist_path.write_bytes(plistlib.dumps({**plist, **overrides}))
                sign_app(app, signing_id)
            if os.environ.get("FIXTURE_DROP_EXECUTE_BITS"):
                (app / "Contents/MacOS/rusty-jenkins-tray").chmod(0o644)
        elif "package-windows" in args:
            Path(args[-1]).write_bytes(b"fixture Windows package")
        else:
            raise AssertionError(args)
    elif tool == "python3":
        from zipfile import ZipFile

        # Intervene on the completed ZIP, after the release script has signed
        # and packed its source app. Keep extraction and signature checks real.
        if len(args) > 1 and args[1].endswith(".zip"):
            archive = Path(args[1])
            mode = os.environ.get("FIXTURE_MAC_ARCHIVE")
            if mode == "damaged":
                archive.write_bytes(b"damaged ZIP")
            if mode == "missing app":
                with ZipFile(archive, "w") as replacement:
                    replacement.writestr("not-an-app.txt", "missing app")
            if mode == "invalid signature":
                with ZipFile(archive, "a") as replacement:
                    replacement.writestr(f"{APP_NAME}/Contents/Resources/unsealed.txt", "unexpected")
            if mode == "changes during verification" and args[0] != "-":
                import runpy
                from unittest.mock import patch

                run = subprocess.run

                def change_after_extract(command, **kwargs):
                    result = run(command, **kwargs)
                    if command[:3] == ["/usr/bin/ditto", "-x", "-k"]:
                        with archive.open("ab") as output:
                            output.write(b"changed after extraction")
                    return result

                sys.argv = args
                with patch.object(subprocess, "run", change_after_extract):
                    runpy.run_path(args[0], run_name="__main__")
                return 0
        os.execv(sys.executable, [sys.executable, *args])
    elif args[0] == "release":
        action = args[1]
        if action == "view":
            if "FIXTURE_VIEW_OUTPUT" in os.environ:
                print(os.environ["FIXTURE_VIEW_OUTPUT"])
            elif state is None:
                print("release not found", file=sys.stderr)
                return 1
            else:
                print(json.dumps(state))
        elif action == "create":
            assert state is None and "--draft" in args and "--verify-tag" in args
            state_file.write_text(json.dumps(draft()))
            advance_source("CREATE")
        elif action == "upload":
            assert state["isDraft"] and "--clobber" not in args
            artifact = Path(args[3])
            assert artifact.is_file()
            data = artifact.read_bytes()
            if os.environ.get("FIXTURE_REPLACE_UPLOAD"):
                data = bytes([data[0] ^ 1]) + data[1:]
                artifact.write_bytes(data)
            attachment = {"name": artifact.name, "state": "uploaded", "size": len(data),
                          "digest": "sha256:" + hashlib.sha256(data).hexdigest()}
            for key, value in json.loads(os.environ.get("FIXTURE_UPLOADED_METADATA", "{}")).items():
                if value == "missing":
                    del attachment[key]
                elif value == "wrong size":
                    attachment[key] += 1
                elif value == "string size":
                    attachment[key] = str(attachment[key])
                elif value == "decimal size":
                    attachment[key] = float(attachment[key])
                elif value == "array digest":
                    attachment[key] = [attachment[key]]
                else:
                    attachment[key] = value
            state["assets"].append(attachment)
            state_file.write_text(os.environ.get("FIXTURE_UPLOADED_STATE", json.dumps(state)))
            advance_source("UPLOAD")
        elif action == "edit":
            assert state["isDraft"] and "--draft=false" in args
            state["isDraft"] = False
            state_file.write_text(json.dumps(state))
        else:
            raise AssertionError(args)
    elif args in (["auth", "status"], ["auth", "status", "--hostname", "github.com"]):
        if os.environ.get("FIXTURE_AUTH_ERROR"):
            return 1
    else:
        raise AssertionError(args)
    return 0


class ReleaseTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        root = tempfile.TemporaryDirectory(prefix="release-app-fixture-")
        cls.addClassCleanup(root.cleanup)
        cls.app = Path(root.name, APP_NAME)
        executable = cls.app / "Contents/MacOS/rusty-jenkins-tray"
        executable.parent.mkdir(parents=True)
        shutil.copy("/usr/bin/true", executable)
        resources = cls.app / "Contents/Resources"
        resources.mkdir()
        (resources / "fixture.txt").write_text("sealed fixture")
        (cls.app / "Contents/Info.plist").write_bytes(plistlib.dumps({
            "CFBundleExecutable": executable.name,
            "CFBundleIdentifier": APP_ID,
            "CFBundlePackageType": "APPL",
            "CFBundleShortVersionString": "0.1.0",
            "CFBundleVersion": "0.1.0",
        }))
        sign_app(cls.app, APP_ID)
        cls.pwsh = os.environ.get("PWSH") or shutil.which("pwsh")
        if not cls.pwsh:
            raise RuntimeError("Put pwsh on PATH or set PWSH to its absolute path")

    def run_release(self, platform, state, *, expect_zip=False, windows_legacy=False, **fixture):
        with tempfile.TemporaryDirectory(prefix="manual-release-test-") as temporary:
            directory = Path(temporary)
            scripts = directory / "scripts"
            scripts.mkdir()
            for script in ("release-macos.sh", "release-windows.ps1"):
                shutil.copy2(ROOT / "scripts" / script, scripts)
            verifier = ROOT / "scripts/verify-macos-package.py"
            if verifier.exists():
                shutil.copy2(verifier, scripts)
            (scripts / "verify-windows-package.ps1").write_text(
                "if ($env:FIXTURE_VERIFY_ERROR) { throw 'fixture package verifier failed' }\n"
            )
            commands = directory / "bin"
            commands.mkdir()
            tools = ["git", "cargo", "gh", "uname"]
            if "FIXTURE_MAC_ARCHIVE" in fixture:
                tools.append("python3")
            for tool in tools:
                entry = commands / tool
                command = shlex.join([sys.executable, str(Path(__file__).resolve()), "--tool", tool])
                entry.write_text(f'#!/bin/bash\nexec {command} "$@"\n')
                entry.chmod(0o755)
            state_file = directory / "state.json"
            state_file.write_text(json.dumps(state))
            env = dict(os.environ, PATH=f"{commands}:{os.environ['PATH']}",
                       RELEASE_FIXTURE=str(directory), RELEASE_FIXTURE_APP=str(self.app))
            env.update(fixture)
            if platform == "macos":
                scratch = directory / "scratch"
                scratch.mkdir()
                env["TMPDIR"] = str(scratch)
                argv = ["/bin/bash", scripts / "release-macos.sh"]
            else:
                env["OS"] = "Windows_NT"
                argv = [self.pwsh, "-NoProfile", "-NonInteractive"]
                if windows_legacy:
                    env["RELEASE_FIXTURE_SCRIPT"] = str(scripts / "release-windows.ps1")
                    argv += ["-Command", "$PSNativeCommandArgumentPassing = 'Legacy'; "
                             "& $env:RELEASE_FIXTURE_SCRIPT"]
                else:
                    argv += ["-File", scripts / "release-windows.ps1"]
            result = subprocess.run(argv, env=env, capture_output=True, text=True, timeout=30)
            if platform == "macos":
                self.assertEqual(list(scratch.glob("rusty-jenkins-release-*")), [], result.stderr)
            if expect_zip:
                self.assertTrue((directory / "target/release-out/0.1.0" / PAIR[platform][0]).is_file())
            trace_file = directory / "trace"
            trace = [json.loads(line) for line in trace_file.read_text().splitlines()] if trace_file.exists() else []
            writes = [row[2] for row in trace if row[:2] == ["gh", "release"] and row[2] != "view"]
            return result, trace, writes, json.loads(state_file.read_text())

    def assert_status(self, result, success, message=""):
        output = result.stdout + result.stderr
        self.assertEqual(result.returncode == 0, success, output)
        self.assertIn(message, output)

    def test_single_zip_stays_draft_and_second_publishes(self):
        for platform, (own, other) in PAIR.items():
            for starting, actions, expected in (
                (None, ["create", "upload"], draft(own)),
                (draft(), ["upload"], draft(own)),
                (draft(other), ["upload", "edit"], dict(draft(other, own), isDraft=False)),
            ):
                with self.subTest(platform=platform, starting=starting):
                    result, _, writes, state = self.run_release(platform, starting)
                    self.assert_status(result, True)
                    self.assertEqual(writes, actions)
                    self.assertEqual(attachment_states(state), expected)

    def test_bad_macos_archive_blocks_all_writes_and_keeps_local_output(self):
        cases = (
            ("damaged", "could not extract macOS ZIP"),
            ("missing app", "expected app bundle is missing"),
            ("invalid signature", "extracted macOS app failed signature or identity verification"),
            ("changes during verification", "macOS ZIP changed during verification"),
        )
        for mode, message in cases:
            for starting in (None, draft(WIN)):
                with self.subTest(mode=mode, starting=starting):
                    result, _, writes, state = self.run_release(
                        "macos", starting, expect_zip=True, FIXTURE_MAC_ARCHIVE=mode)
                    self.assert_status(result, False, message)
                    self.assertEqual(writes, [])
                    self.assertEqual(state, starting)

    def test_signed_macos_app_with_wrong_identity_or_version_blocks_all_writes(self):
        cases = (
            {"FIXTURE_PLIST": '{"CFBundleIdentifier": "org.invalid.app"}'},
            {"FIXTURE_SIGNING_ID": "org.invalid.app"},
            {"FIXTURE_PLIST": '{"CFBundleShortVersionString": "0.2.0"}'},
            {"FIXTURE_PLIST": '{"CFBundleVersion": 100}'},
        )
        for fixture in cases:
            with self.subTest(fixture=fixture):
                starting = draft(WIN)
                result, _, writes, state = self.run_release(
                    "macos", starting, expect_zip=True, **fixture)
                self.assert_status(result, False, "extracted macOS app failed signature or identity verification")
                self.assertEqual(writes, [])
                self.assertEqual(state, starting)

    def test_signed_macos_app_without_execute_permission_blocks_all_writes(self):
        starting = draft(WIN)
        result, _, writes, state = self.run_release(
            "macos", starting, expect_zip=True, FIXTURE_DROP_EXECUTE_BITS="1")
        self.assert_status(result, False, "extracted macOS app has no usable main executable")
        self.assertEqual(writes, [])
        self.assertEqual(state, starting)

    def test_competing_tag_uses_the_exact_version_ref(self):
        for platform in PAIR:
            with self.subTest(platform=platform):
                result, trace, writes, _ = self.run_release(
                    platform, None, FIXTURE_TAG="build-marker")
                self.assert_status(result, True)
                self.assertIn(["git", "rev-parse", "--verify", "refs/tags/v0.1.0^{commit}"], trace)
                self.assertEqual(writes, ["create", "upload"])

    def test_release_commands_use_the_origin_fetch_repository(self):
        remotes = (
            "https://github.com/ReleaseOwner/Rusty.Tray.git",
            "https://github.com:443/ReleaseOwner/Rusty.Tray/",
            ORIGIN_URL,
            "ssh://git@github.com/ReleaseOwner/Rusty.Tray.git",
            "ssh://git@github.com:22/ReleaseOwner/Rusty.Tray",
            "ssh://git@ssh.github.com:443/ReleaseOwner/Rusty.Tray.git",
        )
        for platform, (_, other) in PAIR.items():
            for remote in remotes:
                actions = set()
                for starting in (None, draft(other)):
                    with self.subTest(platform=platform, remote=remote, starting=starting):
                        result, trace, _, _ = self.run_release(
                            platform, starting, FIXTURE_ORIGIN_URL=remote,
                            FIXTURE_PUSH_URL="git@github.com:other/push.git",
                            GH_REPO="example.com/other/default", GH_HOST="example.com")
                        self.assert_status(result, True)
                        self.assertIn(["gh", "auth", "status", "--hostname", "github.com"], trace)
                        for row in trace:
                            if row[:2] == ["gh", "release"]:
                                self.assertEqual(row.count("--repo"), 1, row)
                                self.assertEqual(row[row.index("--repo") + 1], RELEASE_REPO)
                                actions.add(row[2])
                with self.subTest(platform=platform, remote=remote):
                    self.assertEqual(actions, {"view", "create", "upload", "edit"})

    def test_unusable_origin_fetch_url_stops_before_release_operations(self):
        cases = (
            {"FIXTURE_ORIGIN_ERROR": "1"},
            {"FIXTURE_ORIGIN_URL": ""},
            {"FIXTURE_ORIGIN_URL": "git@other.example:ReleaseOwner/Rusty.Tray.git"},
            {"FIXTURE_ORIGIN_URL": "https://github.com.other.example/owner/repo.git"},
            {"FIXTURE_ORIGIN_URL": "https://github.com/owner/repo/extra"},
            {"FIXTURE_ORIGIN_URL": "https://github.com/owner/.git"},
            {"FIXTURE_ORIGIN_URL": "https://github.com/owner/..git"},
            {"FIXTURE_ORIGIN_URL": "https://github.com/owner/...git"},
            {"FIXTURE_ORIGIN_URL": "https://user:fixture-secret@github.com/owner/repo.git"},
        )
        for platform in PAIR:
            for fixture in cases:
                with self.subTest(platform=platform, fixture=fixture):
                    result, trace, writes, state = self.run_release(platform, None, **fixture)
                    self.assert_status(result, False, "origin fetch URL")
                    self.assertNotIn("fixture-secret", result.stdout + result.stderr)
                    commands = [row[:2] for row in trace]
                    self.assertNotIn(["cargo", "build"], commands)
                    self.assertNotIn(["gh", "release"], commands)
                    self.assertEqual(writes, [])
                    self.assertIsNone(state)

    def test_origin_fetch_url_changes_stop_release_writes(self):
        change = json.dumps({"FIXTURE_ORIGIN_URL": "git@github.com:other/repo.git"})
        for platform, (own, other) in PAIR.items():
            for stage, starting, expected_writes, expected_state in (
                ("BUILD", None, [], None),
                ("DRAFT_ORIGIN_QUERY", None, ["create"], draft()),
                ("UPLOAD", draft(other), ["upload"], draft(other, own)),
            ):
                with self.subTest(platform=platform, stage=stage):
                    result, _, writes, state = self.run_release(
                        platform, starting, expect_zip=True, **{f"FIXTURE_SOURCE_AFTER_{stage}": change})
                    self.assert_status(result, False, "origin fetch URL changed")
                    self.assertEqual(writes, expected_writes)
                    self.assertEqual(attachment_states(state) if state is not None else None, expected_state)

    def test_windows_legacy_native_mode_keeps_empty_draft_notes(self):
        result, trace, writes, _ = self.run_release("windows", None, windows_legacy=True)
        self.assert_status(result, True)
        self.assertEqual(writes, ["create", "upload"])
        create = next(row for row in trace if row[:3] == ["gh", "release", "create"])
        self.assertIn("--notes=", create)

    def test_failed_git_status_refuses_before_packaging(self):
        for platform in PAIR:
            with self.subTest(platform=platform):
                result, trace, writes, state = self.run_release(
                    platform, None, FIXTURE_STATUS_ERROR="1")
                self.assert_status(result, False, "could not verify a clean working tree")
                self.assertNotIn(["cargo", "build"], [row[:2] for row in trace])
                self.assertEqual(writes, [])
                self.assertIsNone(state)

    def test_lightweight_tag_uses_the_exact_origin_ref(self):
        for platform in PAIR:
            with self.subTest(platform=platform):
                result, trace, writes, _ = self.run_release(
                    platform, None, FIXTURE_REMOTE_TAG="lightweight")
                self.assert_status(result, True)
                self.assertIn(["git", "ls-remote", "--tags", "origin", "refs/tags/v0.1.0"], trace)
                self.assertEqual(writes, ["create", "upload"])

    def test_authentication_failure_refuses_before_origin_query(self):
        for platform in PAIR:
            with self.subTest(platform=platform):
                result, trace, writes, state = self.run_release(
                    platform, None, FIXTURE_AUTH_ERROR="1")
                self.assert_status(result, False, "gh is not authenticated")
                self.assertNotIn(["git", "ls-remote"], [row[:2] for row in trace])
                self.assertEqual(writes, [])
                self.assertIsNone(state)

    def test_invalid_release_source_refuses_before_packaging(self):
        for platform in PAIR:
            for fixture, message in (
                ({"FIXTURE_DIRTY": "?? local-file"}, "working tree is not clean"),
                ({"FIXTURE_LOCAL_TAG_COMMIT": ""}, "could not resolve local tag"),
                ({"FIXTURE_LOCAL_TAG_COMMIT": "other-commit"}, "HEAD must be at the commit tagged"),
                ({"FIXTURE_REMOTE_TAG": "missing"}, "is not on origin"),
                ({"FIXTURE_REMOTE_TAG": "mismatch"}, "origin tag v0.1.0 does not match HEAD"),
                ({"FIXTURE_REMOTE_TAG": "failed"}, "could not query origin tag"),
                ({"FIXTURE_REMOTE_TAG": "failed-lightweight"}, "could not query origin tag"),
                ({"FIXTURE_REMOTE_TAG": "malformed"}, "origin tag v0.1.0 does not match HEAD"),
                ({"FIXTURE_REMOTE_TAG": "wrong-ref"}, "origin tag v0.1.0 does not match HEAD"),
            ):
                with self.subTest(platform=platform, fixture=fixture):
                    result, trace, writes, state = self.run_release(platform, None, **fixture)
                    self.assert_status(result, False, message)
                    self.assertNotIn(["cargo", "build"], [row[:2] for row in trace])
                    self.assertEqual(writes, [])
                    self.assertIsNone(state)

    def test_unexpected_drafts_stop_before_build(self):
        for platform, (own, other) in PAIR.items():
            for state in (draft(own), draft(other.replace("0.1.0", "0.0.9")),
                          draft(other + ".txt"), draft(other.lower()), draft(other, other),
                          draft(other, "notes.txt"), draft(MAC, INTEL),
                          dict(draft(other), isDraft=False)):
                with self.subTest(platform=platform, state=state):
                    result, trace, writes, final = self.run_release(platform, state)
                    self.assert_status(result, False)
                    self.assertNotIn(["cargo", "build"], [row[:2] for row in trace])
                    self.assertEqual(writes, [])
                    self.assertEqual(final, state)

    def test_changes_during_build_stop_before_upload(self):
        for platform, (_, other) in PAIR.items():
            for changed in (draft("notes.txt"), dict(draft(other), isDraft=False)):
                with self.subTest(platform=platform, changed=changed):
                    result, trace, writes, final = self.run_release(
                        platform, draft(), FIXTURE_BUILD_STATE=json.dumps(changed))
                    self.assert_status(result, False)
                    self.assertIn(["cargo", "build"], [row[:2] for row in trace])
                    self.assertEqual(writes, [])
                    self.assertEqual(final, changed)

    def test_source_changes_during_build_stop_before_release_writes(self):
        for platform, (_, other) in PAIR.items():
            scenarios = (
                (None, {"FIXTURE_DIRTY": " M Cargo.toml"}, "working tree is not clean"),
                (draft(other), {"FIXTURE_DIRTY": "?? added.rs"}, "working tree is not clean"),
                (draft(other), {"FIXTURE_STATUS_ERROR": "1"}, "could not verify a clean working tree"),
                (draft(other), {"FIXTURE_HEAD_COMMIT": ""}, "could not resolve HEAD"),
                (draft(other), {"FIXTURE_LOCAL_TAG_COMMIT": ""}, "could not resolve local tag"),
                (draft(other), {"FIXTURE_LOCAL_TAG_COMMIT": "other-commit"}, "HEAD must be at the commit tagged"),
                (draft(other), {"FIXTURE_REMOTE_TAG": "missing"}, "is not on origin"),
                (draft(other), {"FIXTURE_REMOTE_TAG": "mismatch"}, "origin tag v0.1.0 does not match HEAD"),
                (draft(other), {"FIXTURE_REMOTE_TAG": "failed"}, "could not query origin tag"),
                (draft(other), {
                    "FIXTURE_HEAD_COMMIT": "new-commit",
                    "FIXTURE_LOCAL_TAG_COMMIT": "new-commit",
                    "FIXTURE_REMOTE_TAG_COMMIT": "new-commit",
                }, "HEAD changed since release started"),
            )
            for starting, change, message in scenarios:
                with self.subTest(platform=platform, change=change):
                    result, _, writes, final = self.run_release(
                        platform, starting, expect_zip=True, FIXTURE_SOURCE_AFTER_BUILD=json.dumps(change))
                    self.assert_status(result, False, message)
                    self.assertEqual(writes, [])
                    self.assertEqual(final, starting)

    def test_source_change_after_draft_creation_stops_upload(self):
        for platform in PAIR:
            with self.subTest(platform=platform):
                result, _, writes, final = self.run_release(
                    platform, None, expect_zip=True,
                    FIXTURE_SOURCE_AFTER_CREATE=json.dumps({"FIXTURE_DIRTY": "?? added.rs"}))
                self.assert_status(result, False, "working tree is not clean")
                self.assertEqual(writes, ["create"])
                self.assertEqual(final, draft())

    def test_edit_during_origin_query_stops_upload(self):
        for platform in PAIR:
            with self.subTest(platform=platform):
                result, _, writes, final = self.run_release(
                    platform, None, expect_zip=True,
                    FIXTURE_SOURCE_AFTER_DRAFT_ORIGIN_QUERY=json.dumps({"FIXTURE_DIRTY": " M Cargo.toml"}))
                self.assert_status(result, False, "working tree is not clean")
                self.assertEqual(writes, ["create"])
                self.assertEqual(final, draft())

    def test_source_change_after_upload_leaves_both_assets_in_draft(self):
        for platform, (own, other) in PAIR.items():
            with self.subTest(platform=platform):
                result, _, writes, final = self.run_release(
                    platform, draft(other), expect_zip=True,
                    FIXTURE_SOURCE_AFTER_UPLOAD=json.dumps({"FIXTURE_REMOTE_TAG": "failed-lightweight"}))
                self.assert_status(result, False, "could not query origin tag")
                self.assertEqual(writes, ["upload"])
                self.assertEqual(attachment_states(final), draft(other, own))

    def test_unverifiable_own_zip_is_preserved_in_draft(self):
        for platform, (own, other) in PAIR.items():
            scenarios = (
                (draft(), {"digest": "missing"}, "SHA-256"),
                (draft(other), {"digest": None}, "SHA-256"),
                (draft(other), {"digest": "array digest"}, "SHA-256"),
                (draft(other), {"digest": "sha1:" + "0" * 40}, "SHA-256"),
                (draft(other), {"digest": "sha256:" + "0" * 64}, "SHA-256"),
                (draft(other), {"size": "missing"}, "byte size"),
                (draft(other), {"size": "wrong size"}, "byte size"),
                (draft(other), {"size": "string size"}, "byte size"),
                (draft(other), {"size": "decimal size"}, "byte size"),
            )
            for starting, metadata, field in scenarios:
                with self.subTest(platform=platform, metadata=metadata):
                    result, _, writes, final = self.run_release(
                        platform, starting, expect_zip=True,
                        FIXTURE_UPLOADED_METADATA=json.dumps(metadata))
                    self.assert_status(result, False, f"could not verify uploaded ZIP {field}")
                    self.assertNotIn(f"Attached {own}", result.stdout)
                    self.assertEqual(writes, ["upload"])
                    self.assertEqual(attachment_states(final), draft(
                        *(asset["name"] for asset in starting["assets"]), own))

    def test_same_size_replacement_during_upload_fails_verification(self):
        for platform, (own, other) in PAIR.items():
            with self.subTest(platform=platform):
                result, _, writes, state = self.run_release(
                    platform, draft(other), expect_zip=True, FIXTURE_REPLACE_UPLOAD="1")
                self.assert_status(result, False, "could not verify uploaded ZIP SHA-256")
                self.assertEqual(writes, ["upload"])
                self.assertEqual(attachment_states(state), draft(other, own))

    def test_bad_post_upload_observations_never_publish(self):
        for platform, (own, other) in PAIR.items():
            for observed in (draft(own, other + ".txt"), draft(own, other, "notes.txt"),
                             draft(other), draft(own, own)):
                with self.subTest(platform=platform, observed=observed):
                    result, _, writes, final = self.run_release(
                        platform, draft(), FIXTURE_UPLOADED_STATE=json.dumps(observed))
                    self.assert_status(result, False)
                    self.assertEqual(writes, ["upload"])
                    self.assertEqual(final, observed)

    def test_malformed_release_queries_fail_closed(self):
        for platform in PAIR:
            for output in ("", "null", '{"isDraft": true, "assets": null}',
                           '{"isDraft": "false", "assets": []}'):
                with self.subTest(platform=platform, output=output):
                    result, trace, writes, _ = self.run_release(
                        platform, None, FIXTURE_VIEW_OUTPUT=output)
                    self.assert_status(result, False, "invalid release data")
                    self.assertNotIn(["cargo", "build"], [row[:2] for row in trace])
                    self.assertEqual(writes, [])

    def test_package_verifier_failure_stops_windows_upload(self):
        result, trace, writes, state = self.run_release(
            "windows", draft(MAC), FIXTURE_VERIFY_ERROR="1")
        self.assert_status(result, False, "fixture package verifier failed")
        self.assertIn(["cargo", "build"], [row[:2] for row in trace])
        self.assertEqual(writes, [])
        self.assertEqual(state, draft(MAC))

    def test_placeholder_assets_cannot_complete_release(self):
        for platform, (own, other) in PAIR.items():
            partial = draft(own, other)
            partial["assets"][1]["state"] = "starter"
            with self.subTest(platform=platform):
                result, _, writes, state = self.run_release(
                    platform, draft(), FIXTURE_UPLOADED_STATE=json.dumps(partial))
                self.assert_status(result, False, "incomplete upload")
                self.assertEqual(writes, ["upload"])
                self.assertEqual(state, partial)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--tool"]:
        sys.exit(run_fixture(sys.argv[2], sys.argv[3:]))
    unittest.main()
