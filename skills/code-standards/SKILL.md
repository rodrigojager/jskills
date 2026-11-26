---
name: code-standards
description: The reference for a project's code standards (names that say what a thing is for, where files go, reuse of what already exists including CSS classes and components, structure smells) and the procedure to write the project's own standards file and to review a change against it. Use when establishing or updating coding standards, when reviewing a diff for standards before merge, and when naming or placing new code.
---

# Code standards

Standards exist so that the code stays easy to read, navigate and understand after many agents have changed it. They are checked when a delivery is reviewed (`pre-merge-review`), not left to each implementer's memory.

Two sources, in this order:

1. **The project's standards file**, which holds what is specific to this codebase. It always wins.
2. **The baseline**, [references/baseline.md](references/baseline.md), which applies to any project, including one that documents nothing.

Whatever a formatter, a linter or a type checker already enforces is not a standard to review: the tool owns it.

## The project's standards file

- **In a jproject container:** `product/CODING-STANDARDS.md`, always. It is versioned with the code it governs, and never goes in `_work/`. `jproject init` creates it with its headings, `jproject check` allows it at the product root, and `product/AGENTS.md` points agents to it. In a container made by an older jproject the file may be missing and the lint may reject it: create it, and add `CODING-STANDARDS.md` under "Allowed Markdown files" in `product/WORKSPACE.md`.
- **Elsewhere:** the file the repository already has (`CODING_STANDARDS.md`, `CONTRIBUTING.md`, a section of `AGENTS.md`). If it has none, ask the user where to keep it. In an automatic run, do not create one: review against the baseline alone and say so.

## Establish or update the standards

1. **Read what the repository documents**: README, `AGENTS.md`, contributing guides, the formatter, linter and type-checker configuration, the CI checks. Note what tooling already enforces.
2. **Read what the code actually does.** Sample the areas that change most (`git log --stat` shows them). For each topic of the baseline, write the convention in use with two or three real examples (`file:line`): naming and casing, file and folder layout, where tests live and how they are named, how errors cross a boundary, how styles are written (class naming pattern, tokens, component library).
3. **Where the code disagrees with itself**, list the variants with how often each appears, and ask the user to choose (one question per topic, with a recommendation). The chosen convention is recorded in the standards file itself. Conventions do not get an ADR. In an automatic run, keep the variant the code uses most, and list the question in the resume note.
4. **Write the file**, in English, since agents read it at every review. Only rules a reviewer needs and tooling does not enforce. Each rule has the statement, one good example taken from this codebase, and how a reviewer checks it. Group them under the baseline's headings. Keep it under about 150 lines, and point to other documents instead of copying them.
5. **Move mechanical rules into tooling.** A rule with a fixed pattern (a banned import, a file-location rule, a naming regex) becomes a lint rule, a hook or a CI check whose error names the fix, and the file lists it under "Enforced by tooling". A written rule is for judgment calls.

## Review a change

Input: the diff command and the commit list, the project's standards file, and the baseline.

1. Read the standards file and the baseline. Where the project endorses something the baseline would flag, the project wins.
2. Read the diff, and the surrounding code wherever a rule is about consistency with it.
3. For every new name, apply the name test of the baseline.
4. For every new function, class, component, style or helper, search for one that already does the job, and say which search you ran.
5. Report, by file and hunk:
   - **Hard violations**: a breach of a documented standard. Cite the file and the rule, and quote the hunk.
   - **Judgment calls**: a baseline smell. Name it ("possible Feature Envy"), quote the hunk, and give the fix in one line.
   - Nothing that tooling enforces, and no style preference that neither source backs.

This procedure reports and does not edit. Mark as `fixable` each finding that has one right answer and does not change behavior, and give the fix in one line: the new name for a name that misleads or says nothing, the right folder for a misplaced file, the existing thing to reuse in place of a copy. The fixer stage of `pre-merge-review` applies those, so they do not block the delivery.

Verdict: `block` only for a hard violation that is not `fixable`. `pass with notes` for judgment calls. `pass` otherwise. Keep the report short: a few findings you are sure of beat a long list.

## While writing code

Before naming or placing something new, read the standards file. Follow the convention already in use around the code you touch, even where you would have chosen another.
