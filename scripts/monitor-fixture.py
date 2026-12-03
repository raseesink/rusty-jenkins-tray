#!/usr/bin/env python3
"""Run the release monitor against disposable loopback Jenkins controllers."""

import argparse
import collections
import contextlib
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import platform
import subprocess
import sys
import threading
import time
from urllib.parse import urlsplit


class ControllerFixture:
    def __init__(self, total, activity):
        self.total = total
        self.activity = activity
        self.epoch_ms = int(time.time()) * 1_000
        self.reads = collections.Counter()
        self.routes = {}
        self.lock = threading.Lock()
        self.settings = []

    def configure(self, port):
        self.settings = []
        for controller, name in enumerate(("Atlas", "Boreal", "Cobalt", "Delta")):
            prefix = f"/{name.lower()}/"
            server = {"url": f"http://127.0.0.1:{port}{prefix}", "display_name": name, "selected": []}
            for job in range(controller, self.total, 4):
                folder = ("Application", "Build", "Infrastructure", "Release")[(job // 4) % 4]
                name = f"Pipeline {job // 4:03d}"
                # Equal hierarchical names across controllers exercise identity.
                path = f"job/{folder}/job/pipeline-{job // 4:03d}/"
                self.routes[f"{prefix}{path}api/json"] = (job, name, server["url"] + path)
                server["selected"].append({"relative_url": path, "path": [folder, name]})
            self.settings.append(server)

    def reply(self, request_path):
        route = self.routes.get(urlsplit(request_path).path)
        if route is None:
            return 404, b"{}"
        job, name, url = route
        with self.lock:
            self.reads[job] += 1
            poll = self.reads[job]
        if job % 19 == 3 and poll > 1:
            return 503, b"{}"
        group = job % 11
        result, color = {
            1: ("FAILURE", "red"),
            2: ("UNSTABLE", "yellow"),
            5: ("ABORTED", "aborted"),
        }.get(group, ("SUCCESS", "blue"))

        def build(number, timestamp, outcome):
            return {
                "number": number,
                "timestamp": timestamp,
                "duration": 62_000 if outcome else 0,
                "estimatedDuration": 92_000,
                "result": outcome,
                "building": outcome is None,
                "url": f"{url}{number}/",
            }

        dated = self.epoch_ms - (job // 16 + 1) * 3_600_000
        running = self.activity and group == 4
        latest = 100 + poll * int(job % 13 == 0)
        data = {
            "name": name,
            "displayName": f"{name} · Build and test",
            "color": f"{color}_anime" if running else color,
            "buildable": True,
            "queueItem": (
                {"id": job + 1, "stuck": True, "why": "Waiting for a test executor"}
                if group == 6 else None
            ),
            "lastBuild": (
                None if group == 7 else build(
                    latest, self.epoch_ms - 20_000 if running else dated,
                    None if running else result,
                )
            ),
            "lastSuccessfulBuild": None if group == 8 else build(latest - 1, dated - 86_400_000, "SUCCESS"),
            "lastFailedBuild": None if group == 9 else build(
                latest - 2, None if group == 10 else dated - 172_800_000, "FAILURE",
            ),
        }
        return 200, json.dumps(data).encode()

    def completed_polls(self):
        with self.lock:
            return min(self.reads.values()) if len(self.reads) == self.total else 0


@contextlib.contextmanager
def serve(fixture):
    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"
        disable_nagle_algorithm = True

        def do_GET(self):
            status, body = fixture.reply(self.path)
            self.send_response_only(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_):
            pass

    class Server(ThreadingHTTPServer):
        def handle_error(self, request, address):
            # The disposable app can close keep-alive sockets during shutdown.
            if not isinstance(sys.exc_info()[1], (BrokenPipeError, ConnectionResetError)):
                super().handle_error(request, address)

    with Server(("127.0.0.1", 0), Handler) as server:
        fixture.configure(server.server_port)
        thread = threading.Thread(target=server.serve_forever)
        thread.start()
        try:
            yield
        finally:
            server.shutdown()
            thread.join()


def process_metrics(pid):
    fields = subprocess.check_output(
        ["/bin/ps", "-o", "rss=,time=", "-p", str(pid)], text=True,
    ).split()
    rss, cpu_time = fields
    seconds = 0.0
    for part in cpu_time.split(":"):
        seconds = seconds * 60 + float(part)
    return int(rss) * 1024, seconds


def window_info(helper, pid, visible):
    output = subprocess.check_output([helper, str(pid)], text=True)
    windows = json.loads(output)
    # A background launch can poll with no normal window registered in WindowServer.
    if not windows and not visible:
        return {"onscreen": False, "registered": False}
    if len(windows) != 1:
        raise RuntimeError(f"Expected one fixture window for PID {pid}; found {windows}")
    window = windows[0]
    if visible and (window["width"] < 640 or window["height"] < 420):
        raise RuntimeError(f"Fixture window is smaller than the monitor minimum: {window}")
    return {**window, "registered": True}


def run(args, jobs, phase, seconds, visible):
    key = f"{jobs}-{phase}"
    print(f"{key}: starting", flush=True)
    fixture = ControllerFixture(jobs, activity=False)
    with serve(fixture):
        config = args.output / f"{key}.json"
        write_settings(args, fixture, config)

        with (args.output / f"{key}.log").open("w") as log:
            command = [str(args.binary), "--config", str(config)]
            if not visible:
                command.append("--background")
            app = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT)
            try:
                started = time.monotonic()
                # Two polls supply stale snapshots as well as fresh observations.
                deadline = started + 75
                while fixture.completed_polls() < 2:
                    if app.poll() is not None or time.monotonic() > deadline:
                        raise RuntimeError(
                            f"Fixture completed {fixture.completed_polls()} warm-up polls"
                            f" (app exit: {app.poll()}). See {key}.log"
                        )
                    time.sleep(0.1)
                time.sleep(1)
                window = window_info(args.window_helper, app.pid, visible)
                if window["onscreen"] != visible:
                    raise RuntimeError(f"Fixture viewport visibility differs from requested state: {window}")
                print(f"{key}: sampling for {seconds:g} seconds", flush=True)
                begin = time.monotonic()
                samples = []
                while True:
                    if app.poll() is not None:
                        raise RuntimeError(f"Fixture exited during {key}: {app.returncode}")
                    rss, cpu = process_metrics(app.pid)
                    if rss == 0:
                        raise RuntimeError(f"Fixture {key} has zero RSS")
                    elapsed = time.monotonic() - begin
                    samples.append({
                        "elapsed_seconds": elapsed,
                        "rss_bytes": rss,
                        "cpu_seconds": cpu,
                        "completed_polls": fixture.completed_polls(),
                    })
                    if elapsed >= seconds:
                        break
                    time.sleep(min(args.sample_interval, seconds - elapsed))
                measurement = {
                    "jobs": jobs,
                    "phase": phase,
                    "window": window,
                    "samples": samples,
                }
                samples_path = args.output / f"{key}-samples.json"
                samples_path.write_text(json.dumps(measurement, indent=2) + "\n")
                final_window = window_info(args.window_helper, app.pid, visible)
                measurement["final_window"] = final_window
                measurement["visibility_verified"] = final_window["onscreen"] == visible
                samples_path.write_text(json.dumps(measurement, indent=2) + "\n")
                if not measurement["visibility_verified"]:
                    raise RuntimeError(f"Fixture viewport visibility changed: {final_window}")
                first, last = samples[0], samples[-1]
                cpu_percent = 100 * (last["cpu_seconds"] - first["cpu_seconds"]) / (last["elapsed_seconds"] - first["elapsed_seconds"])
                print(
                    f"{key}: {cpu_percent:.2f}% CPU, RSS {first['rss_bytes'] / 2**20:.1f}"
                    f"–{last['rss_bytes'] / 2**20:.1f} MiB, "
                    f"{last['completed_polls'] - first['completed_polls']} sampled polls",
                    flush=True,
                )
                if args.profile_seconds:
                    profile = args.output / f"{key}-profile.txt"
                    subprocess.run(
                        ["/usr/bin/sample", str(app.pid), str(args.profile_seconds),
                         "10", "-file", str(profile)],
                        check=False,
                    )
            finally:
                if app.poll() is None:
                    app.terminate()
                    try:
                        app.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        app.kill()
                        app.wait()


def write_observations(args):
    for total in args.jobs:
        # The interaction harness consumes these observations without opening a socket.
        fixture = ControllerFixture(total, activity=True)
        fixture.epoch_ms = 1_767_225_600_000
        fixture.configure(49_100)
        write_settings(args, fixture, args.output / f"{total}-settings.json")
        observations = {}
        for path, (_, _, url) in fixture.routes.items():
            status, body = fixture.reply(path)
            assert status == 200
            current_status, current_body = fixture.reply(path)
            observations[url] = {
                "initial": json.loads(body),
                "current": json.loads(current_body) if current_status == 200 else None,
            }
        (args.output / f"{total}-observations.json").write_text(json.dumps(observations) + "\n")


def write_settings(args, fixture, path):
    settings = {
        "version": 2,
        "automatic_update_checks": False,
        "refresh_interval_seconds": 15,
        "dark_theme": args.dark,
        "servers": fixture.settings,
        "notifications": {"enabled": False, "muted": []},
    }
    if args.layout == "compact":
        settings["compact_monitor"] = True
    elif args.layout != "detailed":
        settings["monitor_layout"] = args.layout
    path.write_text(json.dumps(settings, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--observations", action="store_true")
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--jobs", nargs="+", type=int, default=[50, 250, 1_000])
    parser.add_argument("--phase", choices=["hidden", "visible", "sustained"], nargs="+",
                        default=["hidden", "visible", "sustained"])
    parser.add_argument("--layout", choices=["detailed", "compact", "table"], default="detailed")
    parser.add_argument("--dark", action="store_true")
    parser.add_argument("--idle-seconds", type=float, default=30)
    parser.add_argument("--sustained-seconds", type=float, default=305)
    parser.add_argument("--sample-interval", type=float, default=1)
    parser.add_argument("--profile-seconds", type=int, default=0)
    args = parser.parse_args()
    if args.sample_interval <= 0 or args.idle_seconds <= 0 or args.sustained_seconds <= 0:
        parser.error("sampling intervals and measurement durations must be positive")
    if args.profile_seconds < 0:
        parser.error("profile duration cannot be negative")
    if min(args.jobs) < 4:
        parser.error("use at least one job per controller")
    args.output = args.output.resolve()
    args.output.mkdir(parents=True, exist_ok=False)
    if args.observations:
        write_observations(args)
        return
    if args.binary is None:
        parser.error("--binary is required for native sampling")
    if platform.system() != "Darwin":
        parser.error("native process sampling requires macOS; --observations is portable")
    args.binary = args.binary.resolve(strict=True)
    args.window_helper = args.output / "fixture-window"
    subprocess.run(
        ["swiftc", "-module-cache-path", str(args.output / "swift-cache"),
         str(Path(__file__).with_name("monitor-fixture-window.swift")), "-o", str(args.window_helper)],
        check=True,
    )
    settings = {
        "platform": platform.platform(),
        "binary_sha256": hashlib.sha256(args.binary.read_bytes()).hexdigest(),
        "binary": str(args.binary),
        "layout": args.layout,
        "dark": args.dark,
        "jobs": args.jobs,
        "idle_seconds": args.idle_seconds,
        "sustained_seconds": args.sustained_seconds,
        "sample_interval": args.sample_interval,
        "profile_seconds": args.profile_seconds,
    }
    (args.output / "run.json").write_text(json.dumps(settings, indent=2) + "\n")
    for jobs in args.jobs:
        if "hidden" in args.phase:
            run(args, jobs, "hidden", args.idle_seconds, False)
        if "visible" in args.phase:
            run(args, jobs, "visible", args.idle_seconds, True)
        if "sustained" in args.phase and jobs == max(args.jobs):
            run(args, jobs, "sustained", args.sustained_seconds, False)


if __name__ == "__main__":
    main()
