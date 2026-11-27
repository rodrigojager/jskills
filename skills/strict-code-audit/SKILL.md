---
name: strict-code-audit
description: Deep, unusually strict audit of a branch's changes by two independent reviewers run in parallel, one for correctness and security (bugs, breakage of existing behavior, developer-experience regressions, feature-gate leaks) and one for code quality (structure, abstractions, file growth, spaghetti), followed by one synthesis. Use for /strict-code-audit, "thermos", "thermo-nuclear review", a deep or harsh review, and before merging a large or risky delivery. "/strict-code-audit bugs" or "/strict-code-audit quality" runs one of the two. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Strict code audit

Two review passes, each with its own rubric, then one synthesis. `pre-merge-review` is the everyday gate. This skill is the deeper, harsher audit for a delivery that deserves it. It can run in two ways:

- **On its own** (`/strict-code-audit`): the rubrics apply as written, including their approval bar, and the result is this skill's own report.
- **Inside a review** (a rigorous `pre-merge-review`, or the review task of a jtasks run set to `rigorous`): the two passes are two more reviewers. Their findings go into that review's axes (correctness and security under spec or blast radius, code quality under standards) and are judged on its single scale, where a documented standard of the project comes first, then the baseline of `code-standards`, then these rubrics. There is one verdict, the review's.

This skill reports. It does not edit code. Fixing happens in `pre-merge-review`, which corrects what has one right answer.

| Pass | Rubric | Looks for |
| --- | --- | --- |
| Correctness | [references/correctness.md](references/correctness.md) | bugs, changes that break existing behavior, security problems, developer-experience regressions, feature-gate leaks |
| Code quality | [references/code-quality.md](references/code-quality.md) | structural regressions, missed simplifications, branching growth, boundary and type problems, file size |

With the argument `bugs`, run only the correctness pass. With `quality`, only the code-quality pass. Otherwise run both.

## Steps

1. **Scope.** Take it from the request, the pull request, the current branch or the files named. Default: the diff from the merge base with the main branch.
2. **Gather** the diff and the full content of the changed files, so that the reviewers evaluate the change without guessing.
3. **Launch both reviewers at once**, each a fresh agent that did not write the code, on the `deep` model alias (aliases resolve as the `jmode` skill describes). Give each one the same diff and file context, the absolute path of its rubric with the instruction to follow it exactly, and the request for prioritized findings with `file:line` and evidence. Reviewers do not start further agents. When the environment has no subagents, make the two passes yourself, one after the other, each from the diff and not from the other's conclusions.
4. **Synthesize.** Findings first, deduplicated across the two reviewers. Weigh a finding both reported more heavily, settle disagreements with your own judgment after reading the code, and keep the summary brief.

Calibrate severity honestly. A finding reported as high priority that is not one teaches the reader to stop listening. Report only issues in code the change adds or modifies, and never an issue whose research you could have finished.

If the individual reports are already visible to the user, do not repeat them. Give the unified verdict, the findings that matter most, and what stays uncertain. Reply in the language the user is writing in.
