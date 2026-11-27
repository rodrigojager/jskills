---
name: break-it
description: Adversaries try to break a change or a design, each from a different angle (a careless or hostile user of the real surface, the code's edge cases, the design's assumptions), and only findings proven by a run survive. Use for "try to break this", "adversarial review", "stress test this", "find blind spots", "tear this apart", and before delivering a contested design. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Break it

Adversaries try to break a change or a design. A finding survives only when a run proves it. Report the findings. Do not apply fixes.

## Frame

The scope is what the user names. Otherwise it is the diff of the current branch from its merge base with the main branch, through the working tree.

State the intent in your own words: what the change is for and what must hold for it to count as working. Take it from the user's message, the plan, the ADRs and the commits. Ask the user when the intent is unclear. With nobody to ask, state the assumption you used.

## Fan out

Start the adversaries at once, each a fresh agent that did not write the code. Prefer different models or vendors when the environment offers them, because different models find different failures. Name them by alias (`standard`, or `deep` for a subtle design), which resolve as the `jmode` skill describes. Give each one the scope, the intent, one angle, the brief below, and its own place to work:

- An adversary that only runs things gets a scratch folder for its reproductions (in a jproject container, `_work/00-tmp/break-it/<n>/`).
- An adversary that needs to change code to prove a failure gets its own git worktree, created with the worktree helper of the `arena` skill so that it is registered: `python <arena skill>/scripts/worktrees.py add --repo <repo> --run break-it-<name> --count <n> --purpose "break-it adversaries"`, where `<repo>` is the git repository under review (in a jproject container, `product/`). Copy the scope's uncommitted changes into each one. Never use plain `git worktree add`.

An adversary never edits the shared working tree.

The angles:

1. **The user trying to break it.** Drive the real surface (the UI, the CLI, the API) the way a careless or hostile person would: empty, huge and malformed input, the wrong order of steps, double submits, the back button, two tabs, an expired session, no network, no permission, another language and time zone.
2. **The code's edge cases.** Boundaries, error paths, partial failure, retries, concurrency, state left behind by a crash, values at the limits of their types.
3. **The design's assumptions.** What the change takes for granted about data volume, ordering, callers, other features and existing data. Find the input or the state for which the assumption is false.

> Break this change. Prove each finding with a run against the real code: a failing test, a reproduction script, or command output that shows the wrong behavior. For a design or a plan, run a small probe of the current code. Keep your reproductions in your own folder. Report each finding with a title, the exact command, the output it printed, and the output the intent requires. Leave out anything you did not run. That covers style, naming, structure, and risks that only matter after some future change. No findings is a valid result: say what you tried.

## Verify

Rerun each finding's command yourself. Keep a finding when the output shows the failure and the failure breaks the intent. Drop the rest. Merge findings that share a root cause.

Adversaries find different failures, so the result keeps every verified finding. It is not one adversary's list.

## Output

- **Intent**: the restatement.
- **Findings**: for each verified finding, the command, its output, how it breaks the intent, and which adversaries found it. Say "no verified findings" when none survive.
- **Dropped**: for each adversary, how many findings were dropped and why.
- **Tried without breaking**: one line per angle, so the user knows what was covered.

When the user has the report, clean up, unless a reproduction is worth keeping as a test: show `python <arena skill>/scripts/worktrees.py list --repo <repo>`, then run it with `remove --repo <repo> --run break-it-<name>`, and delete the scratch folders. Finish with `audit`, which must report no problem. In an automatic run, leave the worktrees and put the `list` output and the `remove` command in the resume note.

This skill reports and does not fix. To have the findings fixed, hand them to `pre-merge-review`, or ask for the fix as work of its own. Reply to the user in the language they are writing in.
