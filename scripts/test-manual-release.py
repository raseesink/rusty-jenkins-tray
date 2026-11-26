"""Exercise both manual release scripts in a disposable macOS-hosted fixture."""
import json
import os
from pathlib import Path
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


def draft(*names):
    return {"isDraft": True, "assets": [{"name": name} for name in names]}


def run_fixture(tool, args):
    directory = Path(os.environ["RELEASE_FIXTURE"])
    trace = directory / "trace"
    with trace.open("a") as log:
        log.write(json.dumps([tool, *args]) + "\n")
    state_file = directory / "state.json"
    state = json.loads(state_file.read_text())

    if tool == "uname":
        print({"-s": "Darwin", "-m": "arm64"}[args[0]])
    elif tool == "git":
        output = {
            "status": os.environ.get("FIXTURE_DIRTY", ""),
            "describe": os.environ.get("FIXTURE_TAG", "v0.1.0"),
            "rev-parse": "fake-commit",
            "ls-remote": "fake-commit\trefs/tags/v0.1.0^{}",
        }[args[0]]
        if output:
            print(output)
    elif tool == "cargo":
        if args[0] == "metadata":
            print('{"packages":[{"version":"0.1.0"}]}')
        elif args[0] == "build":
            if "FIXTURE_BUILD_STATE" in os.environ:
                state_file.write_text(os.environ["FIXTURE_BUILD_STATE"])
        elif "bundle-app" in args:
            shutil.copytree(os.environ["RELEASE_FIXTURE_APP"], args[-1])
        elif "package-windows" in args:
            Path(args[-1]).touch()
        else:
            raise AssertionError(args)
    elif args[0] == "release":
        action = args[1]
        if action == "view":
            if state is None:
                print("release not found", file=sys.stderr)
                return 1
            print(json.dumps(state))
        elif action == "create":
            assert state is None and "--draft" in args and "--verify-tag" in args
            state_file.write_text(json.dumps(draft()))
        elif action == "upload":
            assert state["isDraft"] and "--clobber" not in args
            artifact = Path(args[3])
            assert artifact.is_file()
            state["assets"].append({"name": artifact.name})
            state_file.write_text(os.environ.get("FIXTURE_UPLOADED_STATE", json.dumps(state)))
        elif action == "edit":
            assert state["isDraft"] and "--draft=false" in args
            state["isDraft"] = False
            state_file.write_text(json.dumps(state))
        else:
            raise AssertionError(args)
    elif args != ["auth", "status"]:
        raise AssertionError(args)
    return 0


class ReleaseTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        root = tempfile.TemporaryDirectory(prefix="release-app-fixture-")
        cls.addClassCleanup(root.cleanup)
        cls.app = Path(root.name, "Fixture.app")
        executable = cls.app / "Contents/MacOS/Fixture"
        executable.parent.mkdir(parents=True)
        shutil.copy("/usr/bin/true", executable)
        (cls.app / "Contents/Info.plist").write_text(
            '<?xml version="1.0"?><plist version="1.0"><dict>'
            '<key>CFBundleExecutable</key><string>Fixture</string>'
            '<key>CFBundleIdentifier</key><string>org.rustyjenkinstray.fixture</string>'
            '<key>CFBundlePackageType</key><string>APPL</string></dict></plist>'
        )
        subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", cls.app],
                       capture_output=True, check=True)
        cls.pwsh = os.environ.get("PWSH") or shutil.which("pwsh")
        if not cls.pwsh:
            raise RuntimeError("Put pwsh on PATH or set PWSH to its absolute path")

    def run_release(self, platform, state, **fixture):
        with tempfile.TemporaryDirectory(prefix="manual-release-test-") as temporary:
            directory = Path(temporary)
            scripts = directory / "scripts"
            scripts.mkdir()
            for script in ("release-macos.sh", "release-windows.ps1"):
                shutil.copy2(ROOT / "scripts" / script, scripts)
            (scripts / "verify-windows-package.ps1").write_text(
                "if ($env:FIXTURE_VERIFY_ERROR) { throw 'fixture package verifier failed' }\n"
            )
            commands = directory / "bin"
            commands.mkdir()
            for tool in ("git", "cargo", "gh", "uname"):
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
                argv = ["/bin/bash", scripts / "release-macos.sh"]
            else:
                env["OS"] = "Windows_NT"
                argv = [self.pwsh, "-NoProfile", "-NonInteractive", "-File",
                        scripts / "release-windows.ps1"]
            result = subprocess.run(argv, env=env, capture_output=True, text=True, timeout=30)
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
                    self.assertEqual(state, expected)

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


if __name__ == "__main__":
    if sys.argv[1:2] == ["--tool"]:
        sys.exit(run_fixture(sys.argv[2], sys.argv[3:]))
    unittest.main()
