---
name: to-jtasks
description: Turn an approved plan written by to-plan into version-1 JSON intent for the independent jtasks CLI, with task dependencies, explicit completion and operation placement. Preparation does not authorize execution.
---

# Author a jtasks plan

The input is always a plan written by `to-plan`: its `PLAN.md` with the fixed sections and the child files it lists under Parts. Without one, ask for `to-plan` first; do not slice a conversation or a free-form document.

Slice the requested work into useful deliverables and dependencies first. Preserve original requirements and IDs, concrete acceptance outcomes, named dependency artifacts and scope limits in task context. Use explicit file or named reservations for concurrent work. Do not generate a heavy check for every small edit by habit.

**An architecture child is used when it exists, and never required.** A plan may have a child `PLAN-architecture.md` (written by the optional `architect-it` skill) with the shape of each slice. When it is there, map each of its slices to a task with what the helper already offers, and nothing new in the intent: give the task its own section through a read entry or a text pointer (`{"file": "PLAN-architecture.md", "section": "A1: <title>"}`), give every task the child's Shared shape section as one shared read file, and take each task's reservations from the files its slice names under Files and Wires in. Do not retype the shape in the spec. When the `architect-it` skill is installed with its lint, run it on the child before composing a new intent and correct the child until it reports no error (`python <architect-it skill>/scripts/architecture.py lint <PLAN-architecture.md> --repo <checkout>`); a run that is already imported is not held back by it. When the child is not there, slice from the plan as it is.

**Nothing in a run waits for a person.** Tasks run unattended, and a worker cannot receive an answer during the run. So:

- Never write a task, limit or acceptance line that asks the user, waits for a confirmation or an approval, or needs someone at the screen. A decision a task would need is decided in its context with the best answer for the user (the plan's recommendation, written as decided); an installation, a replacement or another action the plan needs is authorized there.
- A check that a person would do is done by the task itself through automation (Playwright or another browser driver, mouse and keyboard control of the app, a CLI or API call). When it cannot be automated, the task takes it as approved, records what it could not check as a progress record, and completes.
- What truly needs the person (a credential they hold, a purchase, a physical device) is ready before the run starts; it is not a task.
- The user reviews the finished work afterwards, in a pair-programming session or by asking for another run with what did and did not work.

**Progress is recorded, not edited.** Tasks never read or edit a shared progress file such as PROGRESS.md: every task would load it whole and parallel tasks would overwrite each other. Declare the plan's progress in the spec's `progress` (the file jtasks renders and its sections; a table section for anything kept as one row per item, such as findings), and tell each task in its context which section and key it records with `jtasks progress record` (for example its slice under `slices` with its task ID as key). A task that needs earlier progress reads only that slice with `jtasks progress show`. The schema is in the reference.

**What a task may decide alone.** Put this line in the common `context.limits` of every plan, as it is: "How you build is yours to decide and record. What your requirements ask for is not: when one of them cannot be delivered, finish the rest and report the task as blocked, naming it. A missing registration (a stub, a mount, a list entry) is not a blocker: make the smallest edit that adds it." Without it, a task that drops a deliverable completes with a note nobody reads, and a task that lacks a stub stops the run.

For **each future plan**, explicitly ask the user these decisions, even when a previous queue used a particular policy:

1. **Completion:** judgment with a designated summary alone, or judgment plus required checks? Explain which outcomes need a check. The current schema encodes `completion: "judgment"` in both cases; required operation results enforce the additional checks. Do not invent `completion: "checks"`.
2. **Operation placement:** `task`, `group`, `final`, `none`, or `mixed`? Explain the selected builds/tests/containers/packaging and cost, and recommend a proportional schedule. `none` is appropriate only when no operations, including prerequisites, are needed. Preserve necessary compile/environment/setup prerequisites before their consumers; use a non-`none` policy with explicit prerequisite operations when needed.
3. **Delivery review** (asked only when the `pre-merge-review` skill is installed): `none`, `standard` or `rigorous`? With `none`, the run has no review task. With `standard`, the last task of the run depends on every other task and runs `pre-merge-review` over the run's whole change: it checks it against the ADRs, the plan and the project's standards, fixes what has one right answer, writes the changelog entry, records the important decisions the run made (`jtasks decisions list`) as proposed ADRs, and writes the resume note. With `rigorous`, the same task also runs the `strict-code-audit` audit as part of that review. The review task never merges or pushes: approval stays with the user. Explain the cost of each (a review task uses several reviewers) and recommend `standard`.

Do independent slicing while decisions are pending, but do not finalize their policy or execute without the answer. Record the user's choices in the common `context`. A default from this implementation queue or a prior run is never the answer for a new plan. These are the last questions: once the intent is validated and the run is authorized, nothing more is asked.

Read [references/authoring.md](references/authoring.md) for the actual schema, profiles, operation semantics and CLI sequence. [assets/judgment.json](assets/judgment.json) (no operations) and [assets/mixed.json](assets/mixed.json) (prerequisites and scheduled checks) show the composed result. Their fixture executors are deterministic local demonstrations; replace them with deliberately selected real profiles for actual work.

## Compose the intent, do not write it by hand

Write only a short spec and let `scripts/compose.py` produce the JSON intent: it copies the text the plan already holds (use cases, the paragraph for executors, the parts, table rows and list items you point to), repeats what a group of tasks shares, expands dependency and stage lists, checks coverage, and can validate and preview through the CLI in the same call. The spec holds only your decisions: the slicing, dependencies, requirement coverage, executors, reservations, operations and the text no plan file has. Save it beside the intent it composes (in a jproject container, `_work/30-plan/jtasks/<name>.spec.json`) and keep it: it is the source, the JSON is derived, and a later change is an edit of the spec followed by a new compose.

```text
python <skill>/scripts/compose.py <name>.spec.json --jtasks <independent-jtasks-executable> --root <container-or-checkout>
```

### What a task reads

A task starts with a fresh context and pays, in tokens and context window, for everything it opens. Never tell it to read a section, row or line range of a larger file: it may open the whole file to find the part. Give it exactly what it needs, in one of two ways:

- **In the ticket**, when the text is short: a text pointer or a lookup copies it into the task's context.
- **In a read file**, when the text is long, holds quotes or other characters that are awkward inside JSON, would make the intent larger than it should be, or is shared by many tasks: a `{"read": ...}` entry makes the helper write a file beside the intent that holds only that text, copied from the plan, and points the task to it. Tasks that read the same text share one file; a text specific to a task gets a name with `{id}`.

Pointing to a whole file is fine when the task needs all of it (an ADR, a schema, a fixture). Read files are derived like the intent: never edit them, change the plan or the spec and compose again.

Executors are aliases by default: the helper writes `<name>.profiles.json` beside the intent and, with `--jtasks`, imports it into the project scope before validating (otherwise it prints the `jtasks profiles import` command). Name each alias after what its tasks do, and when tasks have estimates always give the plan an `observer` alias for the execution observer (`reviews.observer`). The observer is checked with its own capability exception, `reviews.observer_unknown_capabilities`, never the task's; the helper copies the task's exception into it unless the spec gives the observer one. Set `"aliases": false` in the spec only when the user wants direct executors.

The helper needs Python 3.10+ and nothing else; the Rust CLI does not need it. It never imports or runs. The spec format is in the last section of the reference, and [assets/compose.spec.json](assets/compose.spec.json) is a small complete example. Do not write a one-off generator script, and do not hand-write the JSON unless Python is unavailable.

After slicing and before starting a run, invoke the separate `estimate-jtasks` skill in a fresh configured session to fill only missing `estimate_seconds`. Preserve explicit estimates, IDs, requirements, criteria, dependencies and reservations. Report estimates left open for insufficient evidence.

**An estimate is also a limit.** With an observer, the controller reviews an attempt at 1.5 times its `estimate_seconds`, and that review stops the attempt together with the commands it started; a recovery attempt then begins from the checkout. A task whose work includes a whole-project verification therefore gets an estimate that covers that verification, as many times as the task must run it, at the speed of the machine while the run and whatever else shares it are active, plus the task's own work. Tell such a task, in its `context.operations`, to start the full verification once, as the first thing of an attempt, and to recheck a fix with the tests that fix touches. An estimate that is too short for one verification makes the task repeat forever: each attempt starts the verification again and is stopped before it ends.

Validate the resulting intent through `jtasks validate <plan.json>`, then show `jtasks operations preview <plan.json>` and the task/dependency summary before execution. Include exact initial invocations, cwd, environment reference names, inputs/revision, required status, stages/consumers, repair responsibility, deadlines and capacities. Fix invalid JSON or unsupported capability choices; do not silently substitute a model or change the selected schedule. Import and run only when execution is already authorized; otherwise hand back the validated intent and preview.

## A run that is already imported

Once the intent is imported, the run holds its own stored plan, and a new compose is not the revision: a recomposed intent carries plan text (shared context, requirement text, finished tasks) the run may have changed since, and a graph proposal refuses such rewrites. Edit the spec and compose again as usual, then let the CLI build the revision from the stored plan with only the changes:

```text
jtasks --root <container-or-checkout> graph revise --run <id> --add-tasks <intent.json> --depends <task>=<id>,<id> --reason "<why>" --dry-run --output <revision.json>
jtasks --root <container-or-checkout> graph revise --run <id> --add-tasks <intent.json> --depends <task>=<id>,<id> --reason "<why>"
```

`--add-tasks` takes the composed intent: tasks the run already has keep their stored version, and only new task IDs are added, with the new requirements they map to declared as scope additions. `--depends` replaces the dependencies of a pending or new task. Show the dry run before applying when the change is not already approved. It reaches a live controller; never hand-edit a whole-plan proposal from a recomposed intent. Details are in the reference.

## Harness packaging

Prepare JSON intent for the independent CLI. OpenCode's own tools can author files; no plugin server or copied execution core is required. A jtasks profile alias is distinct from a native OpenCode agent or variant.

This package contains instructions, examples and the optional compose helper; no scheduler or execution code. Canonical source is `skills/source`; `scripts/skills.rs` derives local agent packages. Building/parity checking them grants no global installation permission.
