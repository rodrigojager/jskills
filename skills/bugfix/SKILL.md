---
name: bugfix
description: Fix a bug scientifically. Build a fast check that goes red on this exact bug, reproduce and shrink it, test ranked hypotheses one variable at a time, fix the first place the system went wrong, and prove the original symptom is gone. Use when something is broken, throwing, failing, flaky or slower than before, and for "debug this", "diagnose", "fix this bug".
---

# Bugfix

Be scientific. Every line you ship traces to evidence from a run. A change that "might help" is a hypothesis, not a fix, and it does not ship. When evidence refutes a hypothesis, revert what it motivated. The smallest change the evidence justifies ships, nothing more.

Read the glossary and the ADRs of the area before exploring it. Skip a phase only with a stated reason.

**Redact.** You will show commands, outputs and captured artifacts. Write `<REDACTED>` in place of every secret, keep credentials in environment variables, and quote only the lines that carry the signal.

## 1. Build a feedback loop

This is the skill. With a tight pass/fail signal that goes red on this bug, you will find the cause. Without one, staring at code will not save you. Spend disproportionate effort here.

Ways to build one, roughly in this order:

1. A failing test at whatever seam reaches the bug: unit, integration, end to end.
2. A request script against a running dev server.
3. A CLI call with a fixture input, compared with a known-good output.
4. A headless browser script that drives the UI and asserts on the DOM, the console or the network.
5. A replayed trace: save a real request, payload or event log and replay it through the code path.
6. A throwaway harness: the smallest subset of the system that exercises the path with one call.
7. A property or fuzz loop, when the bug is "sometimes wrong".
8. A bisection harness, when the bug appeared between two known states (`git bisect run`).
9. A differential loop: the same input through the old and the new version, outputs compared.
10. Last resort, a person in the loop: a script that tells them exactly what to click and captures what happened.

Then tighten it: faster (skip unrelated setup), sharper (assert the exact symptom, not "did not crash"), more deterministic (pin time, seed randomness, isolate the filesystem). For a flaky bug the goal is a higher reproduction rate: loop the trigger, add load, narrow the timing window, until it fails often enough to debug.

The phase is done when you can name **one command you already ran** that drives the real path, asserts **the user's exact symptom**, gives the same verdict every run, takes seconds, and runs without a person. Show the command and its output.

If you catch yourself reading code to build a theory before that command exists, stop. If you truly cannot build a loop, say so, list what you tried, and ask for access to the environment that reproduces it, a captured artifact, or permission to add temporary instrumentation. Do not hypothesize without a loop. In an automatic run nobody answers: report the bug as blocked, with what you tried and the evidence you have, and go on with the rest of the work.

## 2. Reproduce and minimize

Run the loop and watch it go red. Confirm that it shows the failure the user described, not a neighbor, and capture the exact symptom.

Then shrink the scenario: cut inputs, callers, configuration, data and steps one at a time, rerunning after each cut, until every remaining element is needed for the failure. A minimal reproduction shrinks the space of causes and becomes the regression test.

## 3. Hypothesize

Write three to five ranked hypotheses before testing any. Each one states a prediction: "if X is the cause, changing Y makes the bug disappear". A hypothesis with no prediction is a hunch: sharpen it or drop it.

Seed them with a trace of the affected code and with `why` for the history of the area: a regression usually has a commit. Show the ranked list to the user when they are around, because they often know which one was just touched. Do not wait for an answer.

## 4. Test the hypotheses

- Take the split that cuts the most remaining space first.
- Change one variable at a time, and map every probe to a prediction.
- Prefer a debugger or a REPL to logs. When you log, log at the boundary that tells hypotheses apart, and tag every line with a unique prefix such as `[DEBUG-a4f2]` so cleanup is one search.
- A performance regression needs a measurement, not logs: a baseline, then bisect. Vet every number with `benchmark-checklist`.
- When two fixes that share one assumption have failed, write the assumption down and test it directly before a third (Attack the Premise).

Confirm the surviving mechanism with evidence from a run before you design the fix.

## 5. Fix the root cause

- Fix the first place the system did something it should not do, not the place where it surfaced. A guard, a retry, a swallowed error or a clamped value is a fix only when the state it handles is legitimate.
- Fix the pattern, not the instance: look for the same fault elsewhere.
- When the fix crosses a function boundary, decide its shape first (`architect-it` when it is large).
- Write the regression test before the fix, at a seam that exercises the real pattern. Watch it fail, apply the fix, watch it pass. If no seam can reach the bug, that is a finding about the architecture: report it instead of writing a test that gives false confidence.

## 6. Verify and clean up

- [ ] The original, unminimized scenario no longer fails on the same surface. "Inconclusive" or another surface is not a pass.
- [ ] The regression test passes, or the missing seam is reported.
- [ ] Every tagged debug line is gone, and throwaway harnesses are deleted or moved to the project's tools.
- [ ] The commits put the failing reproduction before the fix.
- [ ] The cause is stated in the commit message, so the next person learns from it.
- [ ] If the fix touches shared code, run `blast-radius`.

A fix that only restores the intended behavior needs no ADR: it gets a short changelog entry (`register-changelog`) saying what was broken and what caused it. A fix that changes a method or a dependency the code is built around, in a way later work must respect, is an important decision: record it with `adr-update`.

**Reply:** what was broken, the root cause, the fix, and how you verified it, with the failing and then passing output pasted as it was printed.
