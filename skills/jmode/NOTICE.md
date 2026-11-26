# Sources and credits

The jmode pack adapts work by other authors, used under the MIT License. Each copyright notice below applies to the parts derived from that source. The full license text is in [the shared license](../LICENSE).

## pstack, by Lauren Tan

Copyright (c) 2026 Lauren Tan. Source: the `pstack` plugin in [cursor/plugins](https://github.com/cursor/plugins/tree/main/pstack), and [poteto/how](https://github.com/poteto/how).

| Here | Derived from | What changed |
| --- | --- | --- |
| `jmode` | `poteto-mode` and its playbooks | Routing rewritten around jskills, jproject and jtasks. The decision-record flow (ADRs before the run, review before merge, resume note) is new. Model names became aliases, worktrees are limited to `arena` and `break-it`, and Cursor-specific tools were removed. |
| `jmode/principles/` | the `principle-*` skills | Kept as written, except: Laziness Protocol gains "Establish the behavior before choosing a source of truth"; Build the Lever says where the tool goes; Prove It Works applies when verification is in scope; Never Block on the Human separates an automatic run (decide in the user's name) from assisted work (ask what depends on the user) and adds asking ahead while planning; Exhaust the Design Space became the `prototype` skill; Pareto First is new. |
| `architect-it` | `architect` | Plan mode added: the shape per slice in `PLAN-architecture.md`, for `to-jtasks`. |
| `arena` | `arena` | Roles use model aliases; worktrees only through a helper that registers them; blind labels for the judge. |
| `break-it` | `interrogate` | Three named angles, including a user trying to break the real surface. |
| `blast-radius` | `blast-radius` | Light adaptation. |
| `benchmark-checklist` | `benchmark-checklist` | Pareto section and Windows commands added. |
| `bugfix` | the `bug-fix` playbook | Merged with Matt Pocock's `diagnosing-bugs`. |
| `improve-by-metric` | the `hillclimb` and `autonomous-run` playbooks | Rewritten around a frozen harness, invariants, Pareto ordering and stop rules agreed before the run. |
| `why`, `how`, `teach`, `bro` | `why`, `how`, `teach`, `bro` | `why` reads ADRs, plans and commits; `how` produces a step-by-step visual page; `teach` and `bro` are more didactic. |
| `correct`, `sharpen` | `correct`, `sharpen` | `sharpen` proposes and never rewrites; `correct` can end in a project skill. |
| `learn-from-session` | `reflect` | Merged with Matt Pocock's `retro`. |
| `formal-verification` | `create-formal-verification-skill`, `maintain-formal-verification-skill` | One skill with two modes; ADRs count as evidence of an intended change. |

## thermos, by Cursor

Copyright (c) 2026 Cursor. Source: the `thermos` plugin in [cursor/plugins](https://github.com/cursor/plugins/tree/main/thermos).

| Here | Derived from | What changed |
| --- | --- | --- |
| `strict-code-audit` | `thermos`, `thermo-nuclear-review`, `thermo-nuclear-code-quality-review` | One skill; the two rubrics are its references, kept as written apart from tool names. |

## Matt Pocock's skills

Copyright (c) 2026 Matt Pocock. Source: [mattpocock/skills](https://github.com/mattpocock/skills).

| Here | Derived from | What changed |
| --- | --- | --- |
| `codebase-design` | `codebase-design` | Kept as written. |
| `improve-codebase-architecture` | `improve-codebase-architecture` | Paths and companion skills adapted to jproject, `grill-with-docs` and `adr-update`. |
| `pre-merge-review`, `code-standards` | `code-review` | The standards and spec axes and the smell baseline; the intent axis (ADRs), the blast-radius axis and the naming, reuse and styles baseline are new. |
| `prototype` | `prototype` (UI branch) | Limited to UI and UX decisions; variants compared at realistic volume; jproject locations. |
| `bugfix` | `diagnosing-bugs` | Merged with the pstack bug-fix playbook. |
| `learn-from-session` | `retro` | Merged with pstack's `reflect`. |
| `research` | `research` | A mode for tool versions newer than the model's knowledge, which can end in a project skill. |

## Gauntlet Loop, by Jay E (RoboNuggets)

Source: [robonuggets/gauntlet-loop](https://github.com/robonuggets/gauntlet-loop), under CC BY 4.0. The technique is Matt Shumer's. The `improve-by-reference` skill keeps that license and lists its changes in its own `NOTICE.md`.

## Rodrigo Jäger

`improve-by-critics` (the superbuild method), `council`, `adr-update`, `register-changelog`, `resume-note`, the shared stop rules of the loops, the worktree register of `arena` and the visual explainer of `how` are original to this collection.
