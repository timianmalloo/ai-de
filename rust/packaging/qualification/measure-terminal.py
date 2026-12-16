"""Measure native command readiness, first echo and resize in a private ConPTY.

Install pywinpty==3.1.2 and psutil==7.2.2 in a test-only Python environment.
Run with --binary PATH --count 30 --output NEW_FILE. For a matched direct
PowerShell run, supply the path to pwsh.exe. Never logs the terminal stream.
"""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
from queue import Empty, Queue
import re
import sys
import tempfile
from threading import Thread
import time

import psutil
from winpty import Backend, PtyProcess


VT = re.compile(r"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07\x1b]*(?:\x07|\x1b\\)|[()][A-Z0-9])")


class Terminal:
    def __init__(self, binary, directory):
        # No provider, secret or shell-integration variables from the calling process.
        allowed = {"SYSTEMROOT", "WINDIR", "COMSPEC", "SYSTEMDRIVE", "USERPROFILE",
                   "PATH", "TEMP", "TMP", "APPDATA", "LOCALAPPDATA", "PROGRAMFILES",
                   "PROGRAMDATA", "PROGRAMFILES(X86)", "PATHEXT", "USERNAME"}
        env = {k: v for k, v in os.environ.items() if k.upper() in allowed}
        env["POWERSHELL_TELEMETRY_OPTOUT"] = "1"
        for key in ("APPDATA", "LOCALAPPDATA"):
            private = Path(directory, key)
            private.mkdir(exist_ok=True)
            env[key] = str(private)
        args = [str(binary)]
        if binary.name.lower() == "pwsh.exe":
            args.append("-NoProfile")
        self.buffer = ""
        self.queue = Queue(maxsize=256)
        self.started = time.perf_counter()
        self.pty = PtyProcess.spawn(args, cwd=str(directory), env=env,
                                    dimensions=(30, 120), backend=Backend.ConPTY)
        Thread(target=self.read_loop, daemon=True).start()

    def read_loop(self):
        try:
            while True:
                self.queue.put(self.pty.read(8192))
        except (EOFError, OSError):
            self.queue.put(None)

    def expect(self, pattern, timeout=15):
        deadline = time.monotonic() + timeout
        while True:
            cleaned = VT.sub("", self.buffer)
            match = re.search(pattern, cleaned)
            if match:
                self.buffer = cleaned[match.end():]
                return time.perf_counter()
            if len(self.buffer) > 256_000 or time.monotonic() >= deadline:
                raise TimeoutError(f"did not observe {pattern!r}")
            try:
                text = self.queue.get(timeout=max(.001, deadline - time.monotonic()))
            except Empty as error:
                raise TimeoutError(f"did not observe {pattern!r}") from error
            if text is None:
                raise RuntimeError(f"child exited before {pattern!r}")
            self.buffer += text

    def close(self):
        try:
            self.pty.close(force=True)
        except (OSError, EOFError):
            if self.pty.isalive():
                raise


def exercise_tools(term):
    # Preserve an unsent expression and an interior caret through a real trip to Tools.
    term.pty.write("40+0")
    term.expect(r"40\+0")
    term.pty.write("\x1b[D")
    time.sleep(.1)
    term.pty.write("\x1b[24;3~")
    term.expect("aide> ")
    started = time.perf_counter()
    term.pty.write("view source\r")
    selected = term.expect(r"aide \[source\]>")
    term.pty.write(". inspect probe.rs\r")
    term.expect("Snapshot:")
    term.expect(r"aide \[source\]>")
    term.pty.write("compare draft offline\r")
    term.expect("Draft updated")
    term.pty.write("compare append second line\r")
    term.expect("Draft updated")
    term.pty.write("quit\r")
    term.expect(r"PS [^\r\n]*> ?")
    # 40+0 with the caret before zero becomes 40+20, not 40+02.
    term.pty.write("2\r")
    term.expect(r"(?:\r|\n)60(?:\r|\n)")
    term.expect(r"PS [^\r\n]*> ?")
    return 1000 * (selected - started)


def sample(binary, directory, journey):
    term = Terminal(binary, directory)
    try:
        ready = term.expect(r"PS [^\r\n]*> ?")
        sent = time.perf_counter()
        term.pty.write("z")
        echo = term.expect("z")
        term.pty.write("\x7f8*8\r")
        term.expect(r"(?:\r|\n)64(?:\r|\n)")
        term.expect(r"PS [^\r\n]*> ?")
        term.pty.setwinsize(33, 92)
        term.pty.write("[Console]::WindowWidth\r")
        term.expect(r"(?:\r|\n)92(?:\r|\n)")
        term.expect(r"PS [^\r\n]*> ?")
        term.pty.write("([int][char]'λ')\r")
        term.expect(r"(?:\r|\n)955(?:\r|\n)")
        term.expect(r"PS [^\r\n]*> ?")
        extras = {"tool_focus_ms": exercise_tools(term)} if journey else {}
        proc = psutil.Process(term.pty.pid)
        owned = [proc] + proc.children(recursive=True)
        memory = sum(p.memory_info().private for p in owned if p.is_running())
        term.pty.write("exit\r")
        deadline = time.monotonic() + 8
        while term.pty.isalive() and time.monotonic() < deadline:
            time.sleep(.05)
        if term.pty.isalive() or term.pty.exitstatus != 0:
            raise RuntimeError("terminal did not exit cleanly")
        if any(p.is_running() for p in owned):
            raise RuntimeError("an owned process survived exit")
        return {"ready_ms": 1000 * (ready - term.started),
                "echo_ms": 1000 * (echo - sent), "private_bytes": memory, **extras}
    finally:
        term.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--count", type=int, default=30)
    parser.add_argument("--journey", action="store_true",
                        help="Exercise desktop tools, multiline draft and native caret restoration")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    if args.count < 1 or binary.name.lower() not in ("pwsh.exe", "aide-desktop.exe"):
        parser.error("choose pwsh.exe or aide-desktop.exe and a positive count")
    if args.journey and binary.name.lower() != "aide-desktop.exe":
        parser.error("the Tools journey requires aide-desktop.exe")
    fingerprint = hashlib.sha256(binary.read_bytes()).hexdigest()
    samples = []
    with tempfile.TemporaryDirectory(prefix="aide-console-") as directory:
        Path(directory, "probe.rs").write_text(
            "fn first() { second(); }\nfn second() {}\n", encoding="utf-8", newline="\n")
        for _ in range(args.count):
            samples.append(sample(binary, directory, args.journey))
    if hashlib.sha256(binary.read_bytes()).hexdigest() != fingerprint:
        raise RuntimeError("binary changed during qualification")
    stats = {}
    for metric in samples[0]:
        ordered = sorted(row[metric] for row in samples)
        stats[metric] = {f"p{p}": ordered[math.ceil(len(ordered)*p/100)-1] for p in (50, 95)}
    receipt = {"binary": binary.name, "sha256": fingerprint, "count": len(samples),
               "method": "ConPTY 120x30 then 92x33, new processes, uncontrolled OS cache",
               "stats": stats, "samples": samples}
    with args.output.open("x", encoding="utf-8", newline="\n") as output:
        json.dump(receipt, output, indent=2)
    print(json.dumps(stats))


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8", errors="replace")
    main()
