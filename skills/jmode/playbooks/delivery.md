### Delivery: review, fix, record, resume

**You own what is offered for merge. Approval belongs to the user.** A delivery is the finished result of a piece of work (a branch, a jtasks run, a set of changes), not each `git commit`.

1. **Review** with `pre-merge-review`, at the level chosen for the work: none, standard or rigorous. A jtasks plan fixes it when its tasks are written. Otherwise the review asks the user before it starts, and adds `strict-code-audit` only if they agree. The standard review judges the delivery on separate axes: intent (did it diverge from the ADRs), spec (does it match the plan), standards (`code-standards`) and blast radius (`blast-radius`). The rigorous one adds `strict-code-audit` as two more reviewers. For a contested design, add `break-it`. With none, go to step 4.
2. **Fix what has one right answer.** The review corrects what it can without changing behavior (a bad name, a misplaced file, a duplicate, a missing README line) instead of blocking on it. A defect with a clear right answer in the plan or the ADRs is fixed as scoped work. Only a real choice goes to the user.
3. **Decide what is the user's.** Intent drift (the delivery contradicts an ADR and nobody decided that) and scope that was not asked for. With the user present, ask. In an automatic run, the recorded plan and ADRs win, and the choice is recorded for the user.
4. **Record** once the delivery is approved: `register-changelog` writes what changed and why, and `adr-update` records the important decisions and rewrites the ADRs whose intent the user changed. A feature is recorded in the README, not in an ADR.
5. **Write the resume note** with `resume-note`. In a jproject container, also update `_work/30-plan/PROGRESS.md`, and `DIVERGENCES.md` when the delivery deviated from the plan.
6. **Ship** with `ship-release` only when the user says to merge, push or release.

In an automatic run nobody is there to approve. The review fixes what it can, decides the rest in the user's name, writes the changelog entry, records new important decisions as `proposed` ADRs, writes the resume note, and merges nothing.

**Reply:** the verdict per axis, what was fixed, what was recorded (the changelog entry, ADR numbers and titles), the path of the resume note, and what waits for the user.
