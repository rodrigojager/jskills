---
name: resume-note
description: Write the note a person reads to remember where the work stands and continue from there. It says what the last approved delivery changed and why, how to see it working, what the review found, which decisions wait for the user, and the next step. Use after each delivery approved for merge, at the end of a jtasks run, before pausing a workstream, and when asked for a handoff, a status update or "where did we stop".
---

# Resume note

The reader is the user, weeks later, with several other projects in their head. They need to recover the thread in two minutes and know what to do next. An agent that picks up the work reads the same note.

## Where it goes

- **In a jproject container:** `_work/40-handoff/<workstream>.md`, one file per workstream, overwritten every time. The workstream is the name of the plan or of the feature, in kebab case. Create a missing file with `jproject new handoff <workstream>`, which lists it under Active items and writes it with the sections of the template below. A file made by an older jproject has a short bullet list instead: replace it with the template's sections.
- **Elsewhere:** where the project documents its handoffs. If it documents none, ask the user once where to keep the note (in an automatic run, write it beside the plan and say where in your result). Never in a system temp folder.

One note per workstream, edited in place. It holds the present state, not a history: the commits and `PROGRESS.md` keep the history.

## Write it

Copy the sections of [RESUME.template.md](RESUME.template.md) and fill every one, translating the section titles and labels into the language of the note. Keep the `- Updated:` line as it is: jproject reads it to date the workstream under Active items. Write "none" in a section that has nothing.

- **Lead with the state.** One line a person can read aloud: what works today.
- **Last delivery** describes behavior, not files: what a user of the product can do or see that they could not before, and why it was done (the plan, the ADR numbers, the changelog entry). Then the commit range or the branch, and whether it is merged or waiting for approval.
- **See it working** gives the exact steps or command and what the person should see. If you did not run it, say so.
- **Review** carries the verdict of each axis of `pre-merge-review`, what the review fixed, the findings still open, and what was not verified. When the run had no review, say so.
- **Open decisions** lists what waits for the user: the decisions an automatic run made in their name (each with the option taken and why, so that they can reverse it), `proposed` ADRs to accept or reject, and questions with their options and a recommendation. Anything the user must do before the next step goes here, first.
- Leftovers to clean up (registered worktrees, scratch folders) go under **Next steps**, with the command that removes them.
- **Next steps** are ordered. The first is the action to take on resume, with the command or the skill that starts it.
- **Relevant files** are paths only. Do not copy content into the note.

Rules:

- Plain words. Explain a technical term the first time it appears. Label what you did not measure or verify as inferred or unverified.
- Write it in the language the user converses in. This note is for the person, unlike the plan, the ADRs and the changelog, which agents read many times and which stay in English. Keep names of files, commands and skills as they are.
- No secrets, tokens or personal data.
- Keep it under about sixty lines. A longer story belongs in the documents it points to.

## After writing

- In a jproject container, add the delivery to `_work/30-plan/PROGRESS.md` in one line, and to `DIVERGENCES.md` if it deviated from the plan.
- Tell the user the path of the note and its first next step.

## Reading one

To resume from a note: read it, check that the repository matches what it says (branch, head commit, clean or dirty tree), and continue from the first next step. Where the note and the repository disagree, say what differs and trust the repository. Do not redo work the note reports as verified unless you are about to build on it.
