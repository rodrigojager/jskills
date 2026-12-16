---
name: pr-preflight
description: Before opening or updating a pull request to someone else's repository, run its own gates, review the diff the way its automated reviewer and maintainers will (races, stale async answers, identity changes, security bypasses, every entry point and surface, generated files), fix what they would flag, and write a pull request text that says what was and was not verified. Then answer each review round with a commit and evidence per thread. Use before any push to a branch meant for a third-party pull request, and for your own repository only when the user asks for it.
---

# PR preflight

A pull request to someone else's repository is read by people who owe you nothing, and usually first by a bot
(CodeRabbit, Copilot review, a CI matrix). Every round a reviewer has to raise costs you a day and costs the
maintainer patience. This skill makes the first round the last: find what they would find, before they do.

**When.** Before the first push of a branch meant for a pull request to a repository the user does not own, and
before every later push to it. For the user's own repository, only when the user asks. It does not authorize a
push, a pull request or a comment: those still need the user's word.

## 1. Learn the house rules

Read, in the target repository, before running anything:

- `CONTRIBUTING*`, `AGENTS.md`, `CLAUDE.md`, the pull request template, `CODEOWNERS`;
- the reviewer bot's configuration (`.coderabbit.yaml` and its `path_instructions`, `.github/copilot-*`): it says
  what the bot is told to look for in each path;
- `.github/workflows/`: the commands CI runs on a pull request are the gates you must pass locally;
- the coding standards the project documents, and the issue the pull request answers (with its comments).

Write down the gate commands: build, every lint configuration (a project may have more than one), type check, the
tests for changed code, the format check, and every code generator whose output is committed.

## 2. Run the gates on the diff

- Run every generator whose output is versioned, then check that the tree did not change. A stale generated file
  is a finding (and a bot often flags the generated file's content too; say in the pull request that it is
  generated and by which command).
- Lint and format only the files you changed. Never reformat upstream files: an unrelated reformat buries the real
  diff and gets the pull request rejected.
- Run the tests for changed code. A failure that also happens on the base branch is not yours: prove it by running
  it there, and say so in the pull request.
- When the reviewer bot ships a local CLI (for example `coderabbit review --plain`) and it is installed, run it on
  the branch and treat its output as one more reviewer, not as the verdict.

## 3. Review the diff the way the reviewer will

Trace each user-visible action from the control to the owner of the final state. Record the point where the
action takes effect, the evidence for success, and what a competing action can still undo. Exercise one overlap
at that point, one failed attempt followed by recovery, and one case with a second instance or older peer when
applicable. Include behavior promised by the pull request text even when it crosses unchanged files.
For multi-step operations, trace what the user and each caller observe on refusal, interruption, a lost reply
and final persistence failure. For every new client, exercise the host directly without the normal UI.
For previews and embedded views, exercise terminal states, virtualization and the exact encoded size boundary.
Separate permission to inspect from permission to mutate. Revoke access while a lookup is pending. Replace
one owner while another lookup is still running and inspect what the final consumer actually receives.
For each operation with side effects, lose a reply at each hop while keeping the other connections healthy.
Check the warning, the block on retries and recovery after the initiating view unmounts. For multi-step
writes, fail persistence and publication independently and read back what a new client sees.
Interrupt the caller after dispatch but before a reply. Reopen with a fresh client and race two instances
against the same saved state. Recheck authority and ownership at the last handoff after any wait.
For a terminal update, refuse both publication attempts and inspect the live consumer before reloading.
Compare preview, completion, cancellation and recovery against the actions the host actually accepts.
Delay a write across owner replacement and fail the replacement itself. Lose the cleanup reply after
the delete commits, then verify the original caller can continue without reloading.
Trace competing handlers for a single gesture. Exercise preview shortcuts with remembered grants and
pause discovery inside the adapter. Retry from another page while execution is still active, then lose
the first reply. For persisted authority changes, check which host can safely reopen upgraded data.

Go through [the checklist](references/checklist.md) for every changed function, file and surface. These are the
classes of findings automated reviewers and maintainers raise most on real pull requests. For each item, either fix
it, or note in one line why it cannot happen here. For a large or risky diff, also give the diff (not your
conclusions) to a fresh subagent and ask it to find what the checklist misses.

Fix with the smallest change that follows the repository's style: new behaviour in new files where the project asks
for it, and only the inserted call in the upstream file.

## 4. Prove each fix

- Each fix gets a run that fails without it: a unit test, a script against the real code, or the app driven by
  automation. Prefer the project's own test style.
- A state that can change gets tested in both directions (on to off and off to on), and the path a user reaches
  gets tested through that path, not through a mock of the function you changed. Reviewers notice when a test mocks
  the very thing under review.
- What cannot be checked here (a real phone, another operating system, a paid service, a paired server) is listed,
  not glossed over.

## 5. Write the pull request text

- What changed and why, in the project's own vocabulary; the issue it fixes (`Fixes #N` when it does).
- How it was checked: the gates, the tests added, the journeys run.
- **Not verified**: the explicit list from step 4. A reviewer trusts a pull request that names its gaps.
- Generated files and pre-existing test failures, explained in one line each.
- No claim you did not prove. No links to private material.

## 6. Answer each review round

Check the current head of each affected pull request. Read review summaries, architecture findings, collapsed
sections, outside-diff comments, suggestions and inline threads, including follow-ups. Group duplicates by cause
and keep their links. Revisit open threads from all prior rounds, including outdated lines. Map each finding
to a current code path, the commit carrying its fix and a reproduction result. Track code verification and
thread resolution separately. Distinguish an unreviewed head from a clean review. For a stack, trace inherited changes
through each child, especially code moved to a shared module. Verify the fixes on the resulting heads.
Recheck comparison links and behavioral claims after propagating fixes. Record which paths were simulated,
which ran end to end and which still need a live environment.

For each new finding:

1. Read the whole finding, including its suggested fix and the analysis chain; check whether it is real by running
   the code, not by arguing.
2. Fix it and prove the fix (step 4), or answer why it does not apply, with evidence.
3. Run step 2 again, commit, push (with the user's word), then, when authorized to post, reply in the finding's own thread: the commit, what
   changed, how it was checked. One reply per thread. Findings that sit in the review body (outside the diff,
   nitpicks) get one comment listing each with its answer, in the review's order.
4. When a check needs something you do not have (a device, an account), say so plainly in the thread and leave the
   thread open: a bot does not close a finding without the evidence it asked for.

Then add what the round taught you to the checklist, as a class of problem, not as the project's detail.
