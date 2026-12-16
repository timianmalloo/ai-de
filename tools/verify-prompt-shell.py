"""Verify the shell-first workbench fixture offline in Edge."""
import argparse
from pathlib import Path
import sys
import tempfile

from playwright.sync_api import expect, sync_playwright


ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "previews" / "workbench" / "prompt-shell" / "index.html"


def use_tool(page, mode):
    page.locator("#tools-trigger").press("Enter")
    page.locator(f'[data-open="{mode}"]').press("Enter")
    expect(page.locator("#inspector-title")).to_be_focused()


def prove_entry(page):
    assert page.evaluate("document.activeElement.id") == "terminal-input", "first keystroke is not native input"
    expect(page.locator("#inspector")).to_be_hidden()
    terminal = page.locator("#terminal-input")
    terminal.fill("Follow-up line")
    terminal.press("Shift+Enter")
    terminal.press_sequentially("second line")
    terminal.dispatch_event("compositionstart")
    terminal.press("Enter")
    expect(page.locator("#scrollback")).not_to_contain_text("Follow-up line")
    terminal.dispatch_event("compositionend")
    terminal.press("Enter")
    expect(page.locator("#scrollback")).to_contain_text("Follow-up line\nsecond line")
    expect(terminal).to_have_value("")
    for line in ("/exit", "pwd", "copilot"):
        terminal.fill(line)
        terminal.press("Enter")
    expect(page.locator("#scrollback")).to_contain_text(r"C:\src\parcel-worker")
    expect(page.locator("#owner")).to_have_text("Input to Copilot CLI")


def prove_comparison(page):
    terminal = page.locator("#terminal-input")
    terminal.fill("Unsent terminal line")
    use_tool(page, "preview")
    expect(page.locator("#draft")).to_have_value("")
    page.locator("#copy-input").click()
    expect(terminal).to_have_value("Unsent terminal line")
    page.locator("#prepare").click()
    expect(page.locator("#effective")).to_contain_text("Unsent terminal line")
    page.locator("#show-compare").click()
    page.locator("#draft").fill("Revised prompt")
    page.locator("#run").press("Enter")
    expect(page.locator("#attempt")).to_be_hidden()
    page.locator("#prepare").click()
    page.locator("#route-b").select_option("claude")
    expect(page.locator("#run-help")).to_have_attribute("role", "status")
    expect(page.locator("#run-help")).to_have_text("Choose two different routes.")
    page.locator("#route-b").select_option("agy")
    page.locator("#run").press("Enter")
    page.locator("#run").press("Enter")
    expect(page.locator("#run-status")).to_contain_text("Comparison 1. Running")
    page.locator("#route-b").select_option("copilot")
    page.locator("#stop").focus()
    page.clock.run_for(900)
    expect(page.locator("#snapshot-label")).to_be_focused()
    expect(page.locator("#snapshot")).to_have_text(
        "Repository: C:\\src\\parcel-worker\nBranch: main\n\nRevised prompt"
    )
    expect(page.locator("#results")).to_contain_text("Antigravity / Gemini")
    expect(page.locator("#results")).not_to_contain_text("Copilot CLI")
    page.locator("#close").press("Escape")
    expect(terminal).to_be_focused()
    expect(terminal).to_have_value("Unsent terminal line")
    expect(page.locator("#owner")).to_have_text("Input to Copilot CLI")
    expect(page.locator("#scrollback")).not_to_contain_text("Unsent terminal line")
    use_tool(page, "compare")
    page.locator(".review > summary").click()
    page.locator("#capability").select_option("limited")
    expect(page.locator("#run-help")).to_contain_text("Copilot CLI is unavailable")
    page.locator("#run").press("Enter")
    expect(page.locator("#run-status")).to_contain_text("Comparison 1. Two replies")
    page.locator("#state").select_option("unknown")
    page.locator("#run").press("Enter")
    expect(page.locator("#run-status")).to_contain_text("outcome is unknown")
    expect(page.locator("#ack")).to_be_visible()
    page.locator(".review > summary").click()
    page.locator("#close").press("Escape")


def prove_reflow(page):
    page.set_viewport_size({"width": 320, "height": 780})
    page.locator("#tools-trigger").press("Enter")
    for mode in ("preview", "compare"):
        action = page.locator(f'[data-open="{mode}"]')
        action.focus()
        box = action.bounding_box()
        assert box and 4 <= box["x"] and box["x"] + box["width"] <= 316, (mode, box)
    page.locator('[data-open="compare"]').press("Enter")
    page.locator(".review > summary").click()
    page.locator("#state").select_option("overflow")
    result = page.locator("#results .transcript").first
    result.press("PageDown")
    page.wait_for_function("(el) => el.scrollTop > 0", arg=result.element_handle(), timeout=2000)
    for theme in ("dark", "light"):
        page.locator("#theme").select_option(theme)
        page.locator("#measure").click()
        expect(page.locator("#checks")).to_contain_text(
            "0 targets below 24 px · 0 horizontally clipped targets · page overflow no"
        )
        expect(page.locator("#contrast-pairs")).not_to_contain_text("below floor")
        expect(page.locator("#contrast-pairs")).to_contain_text("rendered draft placeholder")


def self_test(target):
    focus_call = "input.focus({ preventScroll: true });"
    fixture = target.read_text(encoding="utf-8")
    if fixture.count(focus_call) != 1:
        print("self-test FAILED: fixture focus call was not found exactly once", file=sys.stderr)
        return 1

    with tempfile.TemporaryDirectory(prefix="verify-prompt-shell-") as directory:
        mutated = Path(directory) / "index.html"
        mutated.write_text(fixture.replace(focus_call, "input.blur();"), encoding="utf-8", newline="\n")
        error_mutated = Path(directory) / "error.html"
        error_mutated.write_text(
            fixture.replace(focus_call, "throw new Error('self-test injected page error'); input.blur();"),
            encoding="utf-8", newline="\n")
        with sync_playwright() as playwright:
            browser = playwright.chromium.launch(channel="msedge")
            try:
                expected = "first keystroke is not native input"

                def is_expected_focus_failure(focus, errors, failure):
                    return focus != "terminal-input" and not errors and failure == expected

                def observe_initial_focus(path):
                    page = browser.new_page(offline=True)
                    errors = []
                    page.on("pageerror", lambda error: errors.append(str(error)))
                    page.goto(path.resolve().as_uri())
                    focused_id = page.evaluate("document.activeElement.id")
                    try:
                        prove_entry(page)
                    except AssertionError as error:
                        failure = str(error)
                    else:
                        failure = None
                    finally:
                        page.close()
                    return focused_id, errors, failure

                intact_focus, intact_errors, intact_failure = observe_initial_focus(target)
                if intact_errors or intact_focus != "terminal-input" or intact_failure:
                    print(
                        "self-test FAILED: intact fixture did not load cleanly with terminal input focused "
                        f"(focus={intact_focus!r}, page errors={intact_errors}, assertion={intact_failure!r})",
                        file=sys.stderr)
                    return 1

                focus, errors, failure = observe_initial_focus(mutated)
                if not is_expected_focus_failure(focus, errors, failure):
                    print(
                        "self-test FAILED: clean focus mutation did not reach only the expected assertion "
                        f"(focus={focus!r}, page errors={errors}, assertion={failure!r})",
                        file=sys.stderr)
                    return 1

                error_focus, page_errors, error_failure = observe_initial_focus(error_mutated)
                if not page_errors or error_failure != expected or error_focus == "terminal-input":
                    print(
                        "self-test FAILED: injected page error did not accompany the focus failure "
                        f"(focus={error_focus!r}, page errors={page_errors}, assertion={error_failure!r})",
                        file=sys.stderr)
                    return 1
                if not page_errors[0].endswith("self-test injected page error"):
                    print(f"self-test FAILED: unexpected injected page error: {page_errors[0]}", file=sys.stderr)
                    return 1
                if is_expected_focus_failure(error_focus, page_errors, error_failure):
                    print("self-test FAILED: injected page error was accepted as a focus mutation", file=sys.stderr)
                    return 1

                print("verify-prompt-shell: self-test OK — intact focus passes; clean focus mutation fails; page errors are rejected")
                return 0
            finally:
                browser.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", type=Path, default=TARGET)
    parser.add_argument("--self-test", action="store_true", help="prove the first-focus assertion detects a private mutation")
    args = parser.parse_args()
    if args.self_test:
        return self_test(args.target)

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="msedge")
        page = browser.new_page(viewport={"width": 1440, "height": 1000}, offline=True)
        requests, errors = [], []
        page.on("request", lambda r: requests.append(r.url) if r.url.startswith(("http:", "https:")) else None)
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.clock.install()
        page.goto(args.target.resolve().as_uri())
        prove_entry(page)
        prove_comparison(page)
        prove_reflow(page)
        assert not requests and not errors, (requests, errors)
        browser.close()
    print("Shell entry, comparison safety and 320 px reflow verified offline.")
    return 0


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            try:
                stream.reconfigure(encoding="utf-8", errors="replace")
            except (OSError, ValueError):
                pass
    raise SystemExit(main())
