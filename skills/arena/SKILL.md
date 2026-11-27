---
name: arena
description: Give the same task to several candidates in parallel, have a judge score them blind, pick a base and graft the strongest parts of the others into it. Use for /arena, "throw it in the arena", to validate alternatives or ideas across several models, or when a single attempt at a non-trivial design or artifact would lock in the wrong shape. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Arena

One attempt gives you one shape and no way to know what you missed. Several independent attempts at the same prompt show the design space, and the synthesis is usually better than any of them.

The arena runs on its own, start to finish. For a group of agents working a question out in rounds, each trying to refute the others with scenarios and facts while the user reads every round, comments and decides when it is settled, use `council`.

Work through six phases in order: Frame, Fan out, Cross-judge, Pick, Graft, Verify.

## A. Frame

Every candidate gets the same prompt, so the prompt is the contract.

1. State the artifact each candidate produces: a design, a plan, an answer to a question, a patch.
2. Write the rubric: three to six concrete criteria you can grade on this task. It is the picker's tool. Candidates see only the task.
3. Choose the runners. Three by default. Diversity is the point, so prefer different models or vendors when the environment offers them: subagents on different models, or other agents reached through whatever the environment has (worker sessions of another agent, a headless run of another agent's CLI). Use one model several times only when no other is available, and say so. Name the runners by alias, never by a product name: candidates run on `standard` (or `deep` for a hard design) and the judge on `judge`. The aliases resolve as the `jmode` skill describes.
4. Give each candidate its own place to work. A candidate that only writes a document gets its own output folder (in a jproject container, `_work/00-tmp/arena-<name>/candidate-<n>/`). A candidate that changes code gets its own git worktree, created with the helper below so that it is registered, and it never edits the shared working tree.

## Worktrees are registered

Worktrees are allowed here because candidates must not share a working tree. Every one of them is created through the helper, which writes it to a register inside the repository's git folder, so that none is left behind:

```text
python <skill>/scripts/worktrees.py add --repo <repo> --run arena-<name> --count 3 --purpose "arena candidates"
python <skill>/scripts/worktrees.py list --repo <repo>
python <skill>/scripts/worktrees.py audit --repo <repo>
python <skill>/scripts/worktrees.py remove --repo <repo> --run arena-<name>
```

`<repo>` is the git repository the candidates work on. In a jproject container it is `product/`, not the container, and the worktrees are then created under `_work/00-tmp/worktrees/`.

- `add` prints the path of each worktree. To give the candidates uncommitted changes, apply the diff in each one (`git diff HEAD` in the main tree, `git apply` in the worktree).
- Take what you need out of a worktree (a patch, a file) before removing it. `remove` refuses a worktree with uncommitted changes unless `--force` is passed.
- Remove the run's worktrees when the arena ends, after showing the user the `list` output. In an automatic run, leave them, and put the `list` output and the `remove` command in the resume note.
- `audit` reports a registered worktree whose folder is gone and a worktree git knows that the register does not. Run it before finishing.

Never create a worktree with plain `git worktree add` in this skill.

## B. Fan out

Start all candidates at once, each with a fresh context: the task, the path of the shared material, its own output path, and the instruction to produce the artifact plus a short rationale naming the alternatives it considered and what it rejected. Do not tell a candidate that others exist, and do not show it the rubric.

If a candidate produces nothing, go on with the others and note the dropout.

## C. Cross-judge

When the candidates are done, give one read-only judge the rubric and the candidates under neutral labels (A, B, C), never a model's name. Prefer a judge from another vendor than the one leading the arena. The judge scores each candidate on each criterion and recommends a base. If no independent judge is available, skip this phase and say so.

## D. Pick a base

Read every candidate end to end before picking. Score each one against the rubric, criterion by criterion, not on overall feel, and compare with the judge. Agreement confirms the pick. Disagreement means one of you is biased or the rubric was ambiguous: read both rationales before deciding.

Pick the base that someone can extend most easily without breaking its invariants. When two feel tied, prefer the cleaner boundary or the smaller interface.

## E. Graft

Go through each losing candidate once more for what is worth bringing into the base. It is usually one or two things each, not most of it. Fold each graft in by hand so that the result stays coherent under one mental model. Do not paste mechanically.

If the candidates converged on one shape, that is strong agreement: note it and use the consensus. If they diverged wildly, the frame was under-specified: reframe and run again instead of averaging.

## F. Verify

Verify the synthesized artifact like any other output, on the real thing when verification is in scope. If it finds a problem the arena missed, either the frame was wrong (reframe and rerun) or a candidate had caught it and you missed the graft (go back to phase E).

## Output

One synthesized artifact, and next to it a short synthesis note: the base and why, the judge's verdict or that there was none, each graft with the candidate it came from, what was rejected and why, any convergence or dropout, and the verification result.

When the artifact settles a decision that later work must respect and that is expensive to undo, record it with `adr-update`: the synthesis as the decision, and the shapes that lost under `Decided against`. Then remove the candidates' worktrees and folders, as the section on worktrees says.

Reply to the user in the language they are writing in.
