#!/usr/bin/env python3
"""DC-147's control: a headless sweep over every reviewable mockup's own console.

WHAT THIS GUARDS. Several `docs/mockups/*.html` files carry an in-artifact measurement (a
`#verdict` strip: contrast pairs, target sizes, tier fields) so the hub document can say
"measured, not asserted". `docs/lessons/defect-classes.md` DC-147 recorded the failure mode this
produces: a script error before the audit runs (a stray-quote typo; a bare identifier that never
bound to its element) throws before the strip's update line executes. Nothing errors VISIBLY --
the page still opens, `verify-ui-craft-floor.py` still reports the file clean (it reads markup and
computed style; it never executes the page the way a browser does), and the strip is left reading
its placeholder ("measuring...") forever. The claim survives because the only reader that could
refute it is a browser console nobody opened.

This IS that reader, run in CI. It opens every mockup in a real, headless, Chromium-family browser
and fails on either half of DC-147's signature:

  1. AN UNCAUGHT ERROR IN THE PAGE'S OWN CONSOLE. `ReferenceError`, `SyntaxError` inside an inline
     handler, `TypeError` -- anything the browser itself reports as uncaught.
  2. A `#verdict` STRIP STILL READING ITS PLACEHOLDER after the page has had time to run. Every
     mockup that carries one starts it as `measuring...` and a later script line replaces it; if
     the dumped DOM still shows the placeholder, that line never ran.

HOW IT RENDERS, stdlib only, no third-party imports. This project already treats a real browser
engine as ambient infrastructure it does not vendor (`tools/verify-embedded-scripts.py` shells out
to `node --check`, announcing when Node is absent rather than silently skipping). The same shape
here: shell out to whatever Chromium-family browser is already installed (Microsoft Edge, Google
Chrome or Chromium -- GitHub's own `ubuntu-latest` image ships all three; Windows ships Edge) with
`--headless=new --dump-dom` to read the final DOM and `--enable-logging=stderr --v=1` to capture
the same "Uncaught ..." console line a developer would see in DevTools. No CDP client, no
websocket, no installed package.

WHY IT FAILS CLOSED WHEN NO BROWSER IS FOUND. "No browser was available, so nothing was checked"
is the exact shape DC-016 names: a skip and a clean run print the same thing. If this cannot run,
it says so on stderr and exits 1 -- never a quiet 0.

Usage:
    python tools/verify-mockup-audits.py                # sweep docs/mockups/*.html
    python tools/verify-mockup-audits.py <dir-or-file>   # sweep a specific target
    python tools/verify-mockup-audits.py --self-test     # plants a broken strip; must fail red
"""

from __future__ import annotations

import argparse
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch

for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        try:
            _stream.reconfigure(encoding="utf-8", errors="replace")
        except (ValueError, OSError):
            pass

ROOT = Path(__file__).resolve().parent.parent
MOCKUPS_DIR = ROOT / "docs" / "mockups"

# Virtual time given to the page to finish its own synchronous setup script. Every mockup's audit
# runs on load with no timers, so this is generous headroom, not a tuned budget.
VIRTUAL_TIME_BUDGET_MS = 4000
RENDER_TIMEOUT_S = 30

# Checked in order; the first one found on PATH wins. GitHub's `ubuntu-latest` image ships all
# three (verified against actions/runner-images' Ubuntu 24.04 software manifest); a Windows
# checkout ships Edge. Named, not guessed -- if the local names ever change, `find_browser`
# below still tries the well-known Windows install paths before giving up.
BROWSER_CANDIDATES = (
    "microsoft-edge-stable",
    "microsoft-edge",
    "google-chrome-stable",
    "google-chrome",
    "chromium-browser",
    "chromium",
    "msedge",
)

WINDOWS_EDGE_PATHS = (
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
)

CONSOLE_UNCAUGHT = re.compile(r"CONSOLE.*?\"(Uncaught[^\"]*)\"")
VERDICT_PLACEHOLDER = re.compile(r'id="verdict"[^>]*>\s*measuring', re.I)
# DC-200: the in-page audit measures its frame's page box FIRST and, at 0x0, writes "page not
# rendered" with NO number (the pack mockup-harness template, rev 70). A strip that says so is a
# finding here too - otherwise a hidden page passes this sweep exactly as it passed the placeholder
# half before: the strip was updated, so the "update line ran" check is satisfied.
VERDICT_NOT_RENDERED = re.compile(r'id="(?:verdict|h-audit)"[^>]*>(?:(?!</span>).)*?page not rendered', re.I | re.S)


class RenderUnavailable(Exception):
    """The browser did not produce an inspectable render."""


def find_browser() -> str | None:
    for name in BROWSER_CANDIDATES:
        found = shutil.which(name)
        if found:
            return found

    for candidate in WINDOWS_EDGE_PATHS:
        if Path(candidate).exists():
            return candidate

    return None


def render(browser: str, html_path: Path) -> tuple[str, str]:
    """Boots the page headless once. Returns (dumped DOM, stderr log)."""
    with tempfile.TemporaryDirectory(prefix="verify-mockup-audits-") as profile:
        cmd = [
            browser,
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--hide-scrollbars",
            f"--user-data-dir={profile}",
            f"--virtual-time-budget={VIRTUAL_TIME_BUDGET_MS}",
            "--dump-dom",
            "--enable-logging=stderr",
            "--v=1",
            html_path.resolve().as_uri(),
        ]
        try:
            proc = subprocess.run(
                cmd, capture_output=True, text=True, timeout=RENDER_TIMEOUT_S, encoding="utf-8", errors="replace"
            )
        except subprocess.TimeoutExpired as exc:
            raise RenderUnavailable(f"browser exceeded {RENDER_TIMEOUT_S}s") from exc
        except OSError as exc:
            raise RenderUnavailable(f"cannot start browser: {exc.strerror}") from exc
        if proc.returncode != 0:
            raise RenderUnavailable(f"browser exited with code {proc.returncode}")
        if not proc.stdout.strip():
            raise RenderUnavailable("browser produced no DOM")
        return proc.stdout, proc.stderr


def findings_for(browser: str, html_path: Path) -> list[str]:
    """DC-147's two failure signatures, read from one headless render. Never asserts what it did
    not observe: a page with no #verdict element is simply not checked for the placeholder half."""
    try:
        dom, log = render(browser, html_path)
    except RenderUnavailable as exc:
        return [f"render not checked: {Path(browser).name}: {exc}"]

    problems = [f"console: {m.group(1)}" for m in CONSOLE_UNCAUGHT.finditer(log)]

    if 'id="verdict"' in dom and VERDICT_PLACEHOLDER.search(dom):
        problems.append("the #verdict strip still reads its placeholder (\"measuring...\") after render — its update line never ran")

    if VERDICT_NOT_RENDERED.search(dom):
        problems.append("the verdict strip reports \"page not rendered\" — a gating selector is hiding the frame; no number was measured (DC-200)")

    return problems


def sweep(browser: str, targets: list[Path]) -> int:
    failed: dict[Path, list[str]] = {}

    for page in targets:
        problems = findings_for(browser, page)
        if problems:
            failed[page] = problems

    if failed:
        print(f"{len(failed)} of {len(targets)} mockup(s) failed the headless sweep (DC-147):")
        for page, problems in failed.items():
            print(f"- {page.relative_to(ROOT) if page.is_relative_to(ROOT) else page}")
            for problem in problems:
                print(f"    {problem}")
        return 1

    print(f"{len(targets)} mockup(s) swept headless, 0 findings (DC-147's control)")
    return 0


# ─────────────────────────────────────────────────────────────────────── self-test ──

BROKEN_FIXTURE = """<!doctype html><html><body>
<span class="checks" id="verdict">measuring&hellip;</span>
<script>
  // Planted DC-147 instance: a bare identifier that never bound to an element (the exact shape
  // of the four legacy mockups' h_theme bug) throws before the line below ever runs.
  h_theme.onchange = () => {};
  document.getElementById('verdict').innerHTML = 'audit: 0 contrast fail';
</script>
</body></html>
"""

HIDDEN_FIXTURE = """<!doctype html><html><head><style>[data-restore]{display:none}</style></head>
<body data-restore="none">
<span class="checks" id="verdict">measuring&hellip;</span>
<main class="frame"><button>a control</button></main>
<script>
  // Planted DC-200 instance: the gating selector matches <body>, so the frame's page box is
  // 0x0 while every computed-style number would still report. The ported audit() writes the
  // "not rendered" verdict and no number; the sweep must read that as red, not as "updated".
  var box = document.querySelector('.frame').getBoundingClientRect();
  document.getElementById('verdict').innerHTML = (!box.width || !box.height)
    ? 'audit: <b class="bad">page not rendered (' + (box.width|0) + 'x' + (box.height|0) + ' page box) — no number is reported</b>'
    : 'audit: 0 contrast fail';
</script>
</body></html>
"""

HEALTHY_FIXTURE = """<!doctype html><html><body>
<span class="checks" id="verdict">measuring&hellip;</span>
<script>
  document.getElementById('verdict').innerHTML = 'audit: 0 contrast fail';
</script>
</body></html>
"""


def run_self_test(browser: str) -> int:
    with tempfile.TemporaryDirectory(prefix="verify-mockup-audits-selftest-") as tmp:
        tmp_path = Path(tmp)
        broken = tmp_path / "broken.html"
        healthy = tmp_path / "healthy.html"
        hidden = tmp_path / "hidden.html"
        broken.write_text(BROKEN_FIXTURE, encoding="utf-8", newline="\n")
        healthy.write_text(HEALTHY_FIXTURE, encoding="utf-8", newline="\n")
        hidden.write_text(HIDDEN_FIXTURE, encoding="utf-8", newline="\n")

        with patch.object(subprocess, "run", return_value=subprocess.CompletedProcess(
            args=[], returncode=0, stdout="", stderr=""
        )):
            empty_problems = findings_for(browser, healthy)
        with patch.object(subprocess, "run", return_value=subprocess.CompletedProcess(
            args=[], returncode=7, stdout=HEALTHY_FIXTURE, stderr=""
        )):
            failed_problems = findings_for(browser, healthy)
        broken_problems = findings_for(browser, broken)
        healthy_problems = findings_for(browser, healthy)
        hidden_problems = findings_for(browser, hidden)

    ok = True

    if not any("no DOM" in p for p in empty_problems):
        print("SELF-TEST FAILED: an empty browser result was treated as clean.", file=sys.stderr)
        ok = False
    if not any("exited with code 7" in p for p in failed_problems):
        print("SELF-TEST FAILED: a browser failure with output was treated as a render.", file=sys.stderr)
        ok = False

    if not any("Uncaught ReferenceError: h_theme is not defined" in p for p in broken_problems) or not any(
        "still reads its placeholder" in p for p in broken_problems
    ):
        print(
            "SELF-TEST FAILED: did not observe both the planted ReferenceError and the stuck "
            f"verdict. Findings: {broken_problems}",
            file=sys.stderr,
        )
        ok = False
    else:
        print(f"planted breakage caught, as it must be (red observed): {broken_problems}")

    if not any("page not rendered" in p for p in hidden_problems):
        print(
            "SELF-TEST FAILED: the planted DC-200 shape (a gating selector hiding the frame, the "
            f"strip reading \"page not rendered\") was NOT caught: {hidden_problems}",
            file=sys.stderr,
        )
        ok = False
    else:
        print(f"planted hidden frame caught, as it must be (red observed): {hidden_problems}")

    if healthy_problems:
        print(
            f"SELF-TEST FAILED: the healthy fixture was flagged with no bug planted: {healthy_problems}",
            file=sys.stderr,
        )
        ok = False
    else:
        print("healthy fixture measured clean, as it must be")

    if ok:
        print("self-test passed: the gate fires on the planted DC-147 and DC-200 shapes and stays quiet when clean.")
        return 0

    return 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true", help="plant a broken verdict strip; must fail (red first)")
    parser.add_argument("path", nargs="?", default=str(MOCKUPS_DIR), help="a mockup file or a directory of them")
    args = parser.parse_args(argv)

    browser = find_browser()
    if browser is None:
        print(
            "verify-mockup-audits: no Chromium-family browser found on PATH or at the well-known "
            "Windows Edge install paths (looked for: " + ", ".join(BROWSER_CANDIDATES) + "). "
            "DC-147's control cannot run here — failing closed rather than reporting a skip as a "
            "pass (DC-016).",
            file=sys.stderr,
        )
        return 1

    if args.self_test:
        return run_self_test(browser)

    target = Path(args.path)
    if target.is_dir():
        mockups = sorted(target.glob("*.html"))
    elif target.is_file():
        mockups = [target]
    else:
        print(f"verify-mockup-audits: no such file or directory: {target}", file=sys.stderr)
        return 1

    if not mockups:
        print(f"verify-mockup-audits: no .html files found under {target}", file=sys.stderr)
        return 1

    return sweep(browser, mockups)


if __name__ == "__main__":
    sys.exit(main())
