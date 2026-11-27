---
name: improve-by-metric
description: Improve one measurable number in a loop until it reaches a target. Fix the metric, the target and the stop rules before starting, build and freeze a harness vetted with the benchmark checklist, then try one change at a time, ordered by impact per effort, keeping only what the measurement proves. Known as hillclimbing. Use for /improve-by-metric and for sustained improvement against a number or a condition a command can check (speed, size, pass rate, error count, score). Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Improve by metric

Every change faces the same frozen measurement and the same checks that must stay green. It passes or it is reverted.

This is the loop for an **objective target**. When there is a real reference to beat, use `improve-by-reference`. When quality needs judgment and no reference exists, use `improve-by-critics`. [references/stop-rules.md](references/stop-rules.md) compares the three and holds the stop rules they share.

Core discipline: **one change, one measurement, keep or revert.** Never stack unmeasured changes, and never claim a win from reading code.

## 1. Define the run

Write these down before the first attempt. They do not change during the run, and nobody is asked about them once it has started.

- **The metric**, its unit, and the direction that counts as better. One metric. Other dimensions become invariants.
- **The target**, together with a floor on attempts, so that a lucky early run cannot end the loop. For example, "p50 under 200 ms, and at least 8 attempts". Use the user's numbers when they gave them, otherwise agree them.
- **The stop rules**, from [references/stop-rules.md](references/stop-rules.md): whether the user wants a limit on rounds, time or cost, and whether the plateau rule applies. With none set, the loop runs until the target is met or the ideas run out.
- **The invariants**: the checks that must keep passing (tests, a build, a correctness check on the output). A win that breaks one is not a win.
- **What may change, and what may not.** The harness, the invariants, the fixtures and the thresholds are off limits. Changing them to pass is cheating, not improving.

Ground the workload first: trace the target, name what can move the result (data size, history, state, concurrency) and pick a case that reproduces the user's complaint. If no case reproduces it, fix the reproduction before looping.

## 2. Build, vet and freeze the harness

One command that prints the metric (Build the Lever). Then:

- Prove it is sensitive: run contrasting workloads and confirm that the hard case shows the symptom and the easy cases separate as expected. A harness that cannot tell them apart measures nothing.
- Vet it with `benchmark-checklist` before freezing it. Make it print its error count and a count of the work done, so that every later run answers "did it error?" and "did it even happen?" for free.
- Sample enough to clear the noise: the median of several runs, with the range.
- Record the baseline and a green run of the invariants.

The harness is a tool: it goes to the project's tools folder (in a jproject container, `_work/50-tools/`).

## 3. Open the journal

A `decisions.tsv` with one row per attempt: `id`, `hypothesis`, `kind`, `change`, `before`, `after`, `delta`, `invariants`, `verdict` (kept or reverted), `note`. `kind` is the category of idea, which the plateau rule needs. Read the journal before each attempt. Keep it outside the repository (in a jproject container, `_work/00-tmp/improve-by-metric-<name>/`, with the harness outputs).

## 4. Rank the hypotheses (Pareto)

Measure where the cost goes before choosing what to change: a profile, a breakdown of failures by kind, the largest contributors to the number. A few of them usually account for most of it.

Each hypothesis names a mechanism ("defer X off the startup path, because it blocks first paint"), not a hope ("try caching"). Rank them by expected gain against the effort and risk each takes, and take the cheapest change that removes the largest share first. Re-rank after every kept change: the profile moves. For a speed metric, try the cheapest kind of change first: don't do it, do it once, do it less, do it later, do it concurrently, do it cheaper.

## 5. Loop

One hypothesis per round:

1. Make the change, in the smallest form that tests the hypothesis. A subagent can make it, with a tight scope, while you review the diff. Run the hypotheses one after the other: the measurement needs a quiet machine, and a shared working tree cannot hold two changes at once.
2. Measure with the frozen harness and run the invariants.
3. **Keep** only when the metric moves past the noise and the invariants stay green. Otherwise **revert the change in full**. A tweak that "might help" is not kept.
4. One commit per kept change, staging only the files it touched. Write the journal row either way.
5. Check the stop rules.

Correctness and simplicity outrank the number: revert a win that breaks behavior, and keep a simplification that holds the number.

## 6. Past the first plateau

After several rejections in a row: change the kind of idea, combine near-misses, reread the profile and the source, or question the assumption the failed attempts shared (Attack the Premise). A plateau is a reason to change approach before it is a reason to stop.

## 7. Stop

- **Won**: the target is met, with the floor on attempts and the invariants green.
- **Stopped by a rule** the user set (rounds, time, cost, or the plateau rule): report it as a stop, with the gap that remains, as [references/stop-rules.md](references/stop-rules.md) says.
- **Out of ideas worth their effort**: say which ones remain and why they do not pay, with the journal as evidence.
- **A real dead end**: report it instead of spinning.

Never relax the target to meet it, and do not quit while cheap untried hypotheses remain.

An unattended loop uses whatever your harness offers to keep a session working until a condition holds. The target, the invariants and the stop rules must then be checks a command can run, printed in the conversation.

**Reply:** the metric and the target, baseline to final with the percentage, how the loop ended (won or stopped, and by which rule), the attempts (kept and reverted), each kept change in one line, the limiter that remains, the journal's path, and the best idea you would try next.
