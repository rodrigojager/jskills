# 40-handoff

## Purpose
The resume note of each workstream: what a person, or the next agent, reads to remember where the work stands and continue from there.

## What goes here
- One `<workstream>.md` per workstream (create with `jproject new handoff <workstream>`).

## What does NOT go here
- A history of handoffs (each file is overwritten).
- Copies of content: reference files by path.

## Conventions
- Sections, in this order: goal, current state, last delivery, see it working, review, open decisions, next steps, relevant files (paths only), suggested skills. `jproject new handoff` creates them. Write "none" where a section has nothing. The `resume-note` skill, when installed, says how to fill each one.
- The note is for the person who resumes the work: write it in the language they converse in, with the section titles translated. Keep the `- Updated:` line as it is, because the workspace map reads it.
- Overwrite the file at every handoff. Never write handoffs to system temp folders.

## When to delete
- When the workstream ends.
