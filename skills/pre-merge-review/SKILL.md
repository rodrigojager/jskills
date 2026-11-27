---
name: pre-merge-review
description: Review a finished delivery before it is approved for merge, on four separate axes, and fix what has one right answer. Intent (does it follow the project's ADRs, or drift from them), spec (does it match the plan, no less and no more), standards (naming, organization, reuse) and blast radius (what it could break outside the diff, proven by running code). Then write the changelog entry, bring the ADRs up to date and write the resume note. Use before approving or merging a branch, a jtasks run or a set of changes, for a "merge review" or a "review before merge", and when asked to review the changes since a commit, branch or tag. It asks the user whether to add the stricter strict-code-audit before it starts.
---

# Pre-merge review

A delivery is the finished result of a piece of work: a branch, a jtasks run, a set of changes. It is reviewed once, before it is approved for merge. The review finds problems, fixes the ones that have one right answer, and leaves the user only what is truly theirs to decide. It never merges, pushes or tags.

## 1. Pin the scope

- The fixed point is what the user named (a commit, a branch, a tag). Without one, use the merge base with the main branch.
- Capture the diff command once: `git diff <fixed-point>...HEAD`, and the commits with `git log <fixed-point>..HEAD --oneline`. When the delivery includes uncommitted changes, say so and include the working tree.
- Confirm that the fixed point resolves (`git rev-parse`) and that the diff is not empty. A bad ref fails here, not inside four reviewers.

## 2. Gather what the delivery is judged against

- **Intent.** The ADR index (`python <adr-update skill>/scripts/adr.py index <adr-dir>`), and in full every ADR whose `Covers` touches a changed feature, module or path, plus the ones the plan names. In a jproject container the ADRs are in `_work/10-docs/adr/`.
- **Spec.** The plan and its children (`_work/30-plan/PLAN.md`: use cases, decisions, out of scope), the tickets of the tasks, and `DIVERGENCES.md`. Without a container: the issue the commits reference, a path the user gave, or ask. With no spec at all, the spec axis reports "no spec available".
- **Choices made along the way.** `jtasks decisions list --run <id> --json` for a jtasks run, the `Decisions` lists in the workers' reports, and `DIVERGENCES.md`.
- **Standards.** The project's standards file and the baseline of the `code-standards` skill.

## 3. Review each axis separately

Give each axis to its own reviewer with a fresh context: a subagent when the environment has them, run in parallel. Otherwise make four separate passes, each starting from the diff and not from the previous pass's conclusions. The agent that wrote the code never reviews it. Each reviewer receives the diff command, the commit list and only the material of its axis, and returns findings with `file:line`, the quoted evidence and a severity: `blocker`, `should-fix` or `note`. Reviewers report. They do not edit.

**Intent, against the ADRs.** Did the delivery diverge from a decision already recorded?

- **Drift**: the delivery does something an ADR lists under `Decided against`, or differs from an ADR's `Decision`. Quote the ADR line and the hunk.
- **An important decision nobody recorded**: the delivery changes an architecture, a technology or dependency the code is built around, or a method, in a way that passes the ADR test (a real choice, it binds later work, undoing it is expensive). A feature alone is not one.

**Spec, against the plan.** Does the delivery match what was planned? Report requirements that are missing or partial, behavior that was not asked for (scope creep), and requirements that look implemented but wrong. Quote the line of the plan for each finding. Also check that each capability the delivery adds is described in the product's README: that is where features are recorded.

**Standards.** Follow the review procedure of `code-standards`: a breach of a documented standard is a hard violation, a baseline smell is a judgment call, and whatever tooling already enforces is skipped. Names get particular attention: a method, class or variable name must say what the thing is for.

**Blast radius.** Follow `blast-radius`: what the change could break outside the diff, and the one fact it is safe because of, proven by a run or marked unproven.

### A more rigorous review

The level of the review is settled before the reviewers start: standard (the four axes above) or rigorous, which adds `strict-code-audit`.

- **The level was already stated**, by the user or by the ticket of a jtasks review task: use it and do not ask.
- **The user is there and did not say**: ask once, before starting, whether they want the standard review or the rigorous one with `strict-code-audit`. Say what the rigorous one adds (two more reviewers, one for correctness and security and one for code quality), what it costs (more time and more tokens) and which you recommend for this delivery. Recommend it for a large or risky delivery: many files, shared code, data, security, money. Use `strict-code-audit` only if they agree.
- **An automatic run with no level stated**: standard. Nobody is asked.

In a rigorous review, open `strict-code-audit`: its correctness pass and its code-quality pass run as two more reviewers. Their findings are not a second verdict. File each one under the axis it belongs to (correctness and security under spec or blast radius, code quality under standards), drop duplicates, and judge them on the scale of section 4.

`break-it` (adversaries whose findings must be proven by a run) follows the same rule for a contested design: offer it, and use it only if the user agrees or the ticket names it.

Reviewer roles use model aliases, not model names: `standard` for the four axes, `deep` for the `strict-code-audit` passes, a different vendor for a second opinion when one is available. The aliases resolve as the `jmode` skill describes.

## 4. Fix, then give the verdict

Sort every finding into one of three kinds.

1. **Fix now.** There is one right answer and behavior does not change: a name that says nothing or misleads (rename it everywhere, including strings, configuration and documents), a file in the wrong folder, a copy of a helper, class or style that already exists, dead or commented-out code, leftover debug output, a missing line in the README or the documentation. Fix these. A bad name is corrected, it does not block the delivery.
2. **Fix as work.** A defect with a clear right answer in the plan or the ADRs: a requirement that is missing or wrong, code that contradicts an ADR nobody changed, something outside the diff that now breaks. In an automatic run (a jtasks run, a goal run), fix it. With the user present, fix it when they asked for review and fix, and otherwise list it with the proposed fix.
3. **Decide.** A real choice: the intent may have changed, scope that was not asked for could be kept or removed, a standard could be relaxed. With the user present, ask, with what follows from each answer and a recommendation (`decision-brief` when it is installed). In an automatic run, take the option you would recommend, which keeps the recorded plan and ADRs unless they cannot be followed, and record it as a decision made in the user's name.

How to fix:

- A fixer that is not one of the reviewers makes the changes, each as its own small commit when the workflow commits (otherwise the changes stay in the working tree and are listed).
- Run the project's own checks after the fixes. Then give the changed hunks back to the reviewer of that axis, once. Two rounds of fixing at most: what still fails after that is reported, not looped on.
- Never weaken a test, a check or a standard to make a finding go away.

Give each axis its own verdict after the fixes: `pass`, `pass with notes` or `block`. Keep the four reports apart: a change can follow every standard and implement the wrong thing, or do exactly what was asked and drift from the project's intent. Merging the reports would let one axis hide another.

One scale decides what blocks, in this order: a documented standard of the project, the baseline of `code-standards`, the rubrics of `strict-code-audit`. A finding blocks only when it could not be fixed here and it breaks the plan, an ADR, a documented standard or existing behavior. Everything else that remains is a note.

The delivery is `ready to approve` when no axis blocks.

## 5. After approval

When the user approves the delivery:

1. **Changelog.** Run `register-changelog`: one entry saying what changed and why.
2. **ADRs.** Run `adr-update` for each important decision the user accepted and each ADR whose intent the user changed. Lint the folder. The ADRs must be true again before the next plan reads them.
3. **Resume note.** Run `resume-note`.
4. In a jproject container, `PROGRESS.md` and `DIVERGENCES.md` are updated as the container's rules say.

Merging and pushing happen only when the user says so (`ship-release`).

## In an automatic run

Nobody approves and nobody is asked. Do sections 1 to 4, fixing everything of the first two kinds and deciding the third kind as described. Then:

- write the changelog entry;
- record each important decision the run made as a `proposed` ADR through `adr-update`, and rewrite no accepted ADR;
- write the resume note with the verdicts, what was fixed, the decisions made in the user's name, and what still blocks;
- report the delivery as waiting for the user's approval.

## Output

Reply in the language the user is writing in. Files that agents read (the changelog, the ADRs) stay in English.

```md
**Verdict:** ready to approve | blocked (<axes>)

## Intent
<verdict>. <findings: ADR-NNNN "quoted line" vs file:line>

## Spec
<verdict>. <missing, not asked for, wrong, each with the plan line; README coverage>

## Standards
<verdict>. <hard violations with the rule, then judgment calls>

## Blast radius
<verdict>. <the one safety fact and its proof, risks confirmed, risks cleared>

## Fixed in this review
<each fix in one line, with its commit or file>

## For the user
<each decision that is theirs, with a recommendation; or the decisions made in their name>
```

Prefer a few findings you are sure of to a long list. Never report a finding whose research you could have finished yourself.
