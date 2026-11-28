---
name: architect-it
description: Design the shape of a change before any code is written (the data structures, signatures, module boundaries and files it touches), chosen between two candidate shapes. For a plan, write that shape slice by slice as the child PLAN-architecture.md, which to-jtasks then hands to each task. Optional, never a prerequisite of a jtasks run. Use for /architect-it, "use architect-it", "architect this", "design the shape first", or a plan whose tasks should start from a designed shape. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Architect it

Jumping to code locks in whatever shape came first. Decide the shape on paper, where changing it costs nothing.

This step is optional. A plan can be sliced into tasks without it. It pays off when several slices touch the same modules, when the data shape is not obvious, or when many agents will build in parallel and must agree on boundaries.

## The method

1. **Trace every system the change touches**: the modules, the data that flows through them, who owns each piece of state, the callers. Read the ADRs that cover those areas (`python <adr-update skill>/scripts/adr.py index <adr-dir>`), the glossary and the project's standards. A shape that contradicts an ADR is not a candidate, unless the user changes the intent.
2. **Sketch two different shapes**: the types and data structures, the signatures, the module boundaries. Two real alternatives, not one design and a strawman.
3. **Walk the flows.** Take the two or three flows that cross the most slices and follow one piece of data from where it enters to where it is stored or shown. At each hop name the type, variant, signature or message that carries it. A hop with nothing to carry it is a gap in the shared shape: close it there, not in a slice.
4. **Pick** the one where each piece of state has one owner, each task has one way to do it, and callers need to know the least. If workarounds keep appearing, redesign instead of patching.
5. **Record the pick where it belongs.** Most picks are part of the design and live in this document. A pick that later work must respect and that is expensive to undo (an architecture, a technology, a method) is an ADR: `adr-update` records it, with the other shape under `Decided against`.

Name things in the project's own words (the glossary, the existing code). When `codebase-design` is installed, read it and use its vocabulary for the structure: module, interface, seam, depth.

For a large or contested design, run `arena` instead of sketching alone: several candidates, one synthesis.

## Ask ahead

This skill runs before the work starts, so it is a moment to ask. While designing, look for anything that would stop an agent halfway through a slice: a choice only the user can make, an interface another team owns, data whose meaning is unclear, a limit nobody stated. Ask the user now, in one round, each question with its options, what follows from each and your recommendation. Write the answers into the slices. What does not depend on the user is decided here, with one line on why. Once the run starts, nobody is asked.

## For a change in the conversation

Reply with the two shapes side by side (a table, or two short code blocks), the pick and why, what the pick leaves out, and the order of work. Then stay in the loop while the implementation fills it in: when the code pushes back on the shape, come back here instead of bending the code around it.

## For a plan

The input is the `PLAN.md` written by `to-plan` and its children. The output is one more child beside it, `PLAN-architecture.md` (in a jproject container, in `_work/30-plan/`), listed under Parts in `PLAN.md`. It does not slice the work into tasks and it writes no code. Like the plan, it is written in English.

```md
# Architecture: <plan title>

Kind: architecture. The shape of each slice of the work, for the tasks that build it.
Part of [PLAN.md](PLAN.md).

## Shared shape

<What every slice depends on: the core types and data structures, the module map, who owns which state,
the conventions all slices follow, the ADRs that govern them (ADR-0003). It also says what a task does
when a seam turns out to be missing: the smallest edit that adds it, nothing else changed in that file,
and a record of it. A missing seam is never a reason to report a task as blocked.>

## Shared seams

| Seam | What a slice adds | Created by | Added to by | Kept in order by |
| --- | --- | --- | --- | --- |
| `src/routes/mod.rs` | one line that mounts its router | A1 (`orders.rs`, `billing.rs`) | A2, A3 | each depends on A1 |

<One row per file, function, list or type that more than one slice changes. Under Created by, the slice
that creates it and the stubs it leaves for the others. When there is none, one line: "None: no file is
changed by more than one slice.">

## Slices

| ID | Slice | Depends on | Writes | Size |
| --- | --- | --- | --- | --- |
| A1 | <what it delivers> | - | `src/orders/` | S |
| A2 | <what it delivers> | A1 | `src/billing/` | M |

## A1: <slice title>

- Delivers: <the use cases or requirements it covers, by their IDs>
- Shape: <the types, signatures and module boundaries of this slice>
- Files: <created and changed paths>
- Wires in: <each file outside Files that must change for this slice to be compiled, mounted, listed or called, by its row in Shared seams; or "nothing">
- Reuses: <existing modules, helpers and components to use, with paths>
- Needs: <what this slice reads or sends that it does not build: the type and field, the variant, the function, the message or the result, each in backticks with the slice that provides it or "the Shared shape"; or "nothing">
- Must not change: <interfaces and behavior this slice leaves alone>
- Decided here: <the choices already made for this slice, so that the task does not reopen them>
- Check: <a command or a test this slice can run alone, on files it owns, and what it must show. It agrees with Shape; where the two could be read differently, Check is what counts. A figure it requires comes with the worked case that reaches it>
- Size: <S, M or L, with the reason: files touched, new against changed code, unknowns, risk>
```

Rules for the slices:

- **Vertical and checkable.** A slice delivers something that can be shown to work on its own, not a layer.
- **Self-contained sections.** A task reads the Shared shape and its own section, nothing else. Do not write "as in A1": repeat the two lines.
- **Disjoint writes where possible.** Slices that write different files can run at the same time. When two must write the same file, make one depend on the other, or split the file first (Separate Before Serializing Shared State).
- **Every shared file has a row.** A file, function, list or type that more than one slice changes is a row of Shared seams, with the slice that creates it and what keeps the others in order. No slice needs a file that is in no slice's Files and in no row.
- **Every need has a provider.** Each entry under Needs exists in the Shared shape or in the section of a slice this one depends on. A doubt about what another slice will produce is settled before the document is finished: the provider gains the deliverable, or this slice's Check changes. It is not left for the task.
- **Checks a task can run.** A whole-project command belongs only to a slice that runs alone, and its section says so. When the repository exists, run each form of check command once before writing it down. A test file the Check names is among the slice's Files, and so is an existing test whose assertion the slice changes on purpose.
- **A prohibition names its mechanism.** "Never", "must not" and "may not" say what enforces them or which test shows them. One that nothing enforces is written as a convention, or left out.
- **Names are checked.** A path under Files or Reuses that is said to exist does exist. A new name passes the project's own lint (in a jproject container, `jproject check`). A constant is referred to by its name, never by a value written from memory.
- **Exact headings.** `to-jtasks` copies a section by its heading, so keep `## A1: <title>` exactly as the Slices table names it.
- **Honest sizes.** The size and its reason are the estimator's evidence. Name the unknowns instead of rounding them away.
- Paths and code are welcome here. This child is where they belong, not `PLAN.md`.

## How it reaches the tasks

Nothing is added to the jtasks intent format. The child is ordinary plan text, and `to-jtasks` already knows how to copy plan text into a task:

- a **read entry** makes its helper write a small file holding only one section (`{"read": "{id}-shape", "from": [{"file": "PLAN-architecture.md", "section": "A1: <title>"}]}`), and the task's context gets one line pointing to that file;
- the Shared shape becomes one read file that every task shares;
- the paths under `Files` and `Wires in` become the task's reservations;
- the Slices table can be looked up by ID for the size, which the estimate reads.

So each task opens its own slice and the shared shape, and never the whole plan.

## Lint the document

`scripts/architecture.py` needs Python 3.10+ and nothing else. Run it before replying, and again after any change to the Shared shape, the seams or a slice. Fix what it reports until there are no errors.

```text
python <skill>/scripts/architecture.py lint <PLAN-architecture.md> [--repo <checkout>]
```

It checks that the table, the sections and the fields agree, that dependencies exist and form no cycle, that every file under Wires in is a row of Shared seams created by a slice this one depends on, that a path two slices write is a seam or has an order, that every need names a provider whose text holds what is asked for, that a test file the Check names is among the Files, and that no file name looks like a versioned copy. With `--repo` it also checks that every path under Reuses exists. A warning marks a Check that runs a whole-project command.

The lint keeps what was written consistent. It cannot find a shared file nobody thought of: `Wires in`, `Needs` and the walk through the flows are what make you look for it.

**Reply:** the path, the slices with their dependencies, the decisions made and the ADRs recorded, and what stays unknown until someone runs it.
