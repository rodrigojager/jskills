"""Open an explainer page in a headless browser, walk every step and report problems.

Usage:
  python check_explainer.py <page.html> [--shots <dir>]

Checks that the page loads without script errors, that its data has no problems, and that every
step highlights something visible. With --shots it saves a screenshot of the first step, the last
step and the whole picture, so the result can be looked at.

Needs Python 3.10+ and Playwright with Chromium (`pip install playwright`, `playwright install chromium`).
Exit code: 0 clean, 1 problems found, 2 Playwright is not available.
"""

import argparse
import sys
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description="Check an explainer page in a headless browser.")
    parser.add_argument("page", type=Path)
    parser.add_argument("--shots", type=Path, help="Folder for screenshots of the first step, the last step and the whole picture.")
    args = parser.parse_args()
    if not args.page.is_file():
        print(f"error: {args.page} not found")
        return 1
    try:
        from playwright.sync_api import sync_playwright
    except ImportError:
        print("error: Playwright is not installed; open the page in a browser and step through it by hand")
        return 2

    problems = []
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(headless=True)
        page = browser.new_page(viewport={"width": 1440, "height": 900})
        page.on("pageerror", lambda error: problems.append(f"script error: {error}"))
        page.on("console", lambda message: problems.append(f"console: {message.text}") if message.type == "error" else None)
        page.goto(args.page.resolve().as_uri())
        state = page.evaluate("window.__explainer ? {steps: window.__explainer.steps, errors: window.__explainer.errors} : null")
        if state is None:
            problems.append("the page did not start (window.__explainer is missing)")
            steps = 0
        else:
            steps = state["steps"]
            # The page also logs its data problems to the console; report each one once.
            problems[:] = [problem for problem in problems if not problem.startswith("console: explainer: ")]
            problems.extend(f"data: {error}" for error in state["errors"])
        if args.shots:
            args.shots.mkdir(parents=True, exist_ok=True)
        for number in range(steps):
            page.evaluate("n => window.__explainer.go(n)", number)
            page.wait_for_timeout(450)
            focused = page.locator("#stage .focus").count()
            hidden_focus = page.locator("#stage .focus.hidden").count()
            title = page.locator("#step-title").inner_text()
            if focused == 0:
                problems.append(f"step {number + 1} ({title}): nothing is highlighted")
            if hidden_focus:
                problems.append(f"step {number + 1} ({title}): a highlighted element is hidden")
            if args.shots and number in (0, steps - 1):
                page.screenshot(path=str(args.shots / f"step-{number + 1:02d}.png"), full_page=True)
        if steps:
            page.keyboard.press("Home")
            page.keyboard.press("ArrowRight")
            if page.evaluate("window.__explainer.current") != min(1, steps - 1):
                problems.append("the arrow keys do not move between steps")
            page.click("#all")
            page.wait_for_timeout(450)
            if page.locator("#stage .hidden").count():
                problems.append("the whole picture leaves elements hidden")
            if args.shots:
                page.screenshot(path=str(args.shots / "whole-picture.png"), full_page=True)
        if page.evaluate("document.documentElement.scrollWidth > window.innerWidth + 1"):
            problems.append("the page scrolls sideways at 1440px")
        scale = page.evaluate("window.__explainer ? window.__explainer.scale : 1")
        if scale < 0.75:
            problems.append(f"the diagram is shrunk to {scale:.0%} to fit and is hard to read; use fewer columns or split the page")
        overlaps = page.evaluate(
            """() => {
              const rect = el => el.getBoundingClientRect();
              const hit = (a, b) => a.left < b.right - 2 && b.left < a.right - 2 && a.top < b.bottom - 2 && b.top < a.bottom - 2;
              const labels = [...document.querySelectorAll('#stage .edge-label')], out = [];
              for (let i = 0; i < labels.length; i++) for (let j = i + 1; j < labels.length; j++)
                if (hit(rect(labels[i]), rect(labels[j]))) out.push(labels[i].textContent + ' / ' + labels[j].textContent);
              return out;
            }"""
        )
        problems.extend(f"edge labels overlap: {pair}; move a node or set a bend" for pair in overlaps)
        browser.close()

    for problem in problems:
        print(f"problem: {problem}")
    print(f"{steps} steps, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
