# Changelog

One entry per approved delivery: what changed and why.

## 2.4.2

- `jtasks run` in a terminal ends with one line: the run's final state and
  its task counts, followed as before by the reason when nothing more can
  start. Before, it printed the whole status document (260 KB for a 45-task
  run), which buried that reason and made a continued run look broken. When
  the output is redirected, or with `--json`, it still prints the status
  JSON.
- The Orca panel says "Opening the terminal that continues this run…" as soon
  as the continue button is pressed. Checking the run and opening the
  terminal take several seconds, and the panel showed nothing meanwhile.

## 2.4.1

- `jtasks validate`, `jtasks import` and graph changes (`graph propose`,
  `revise`) refuse an intent whose execution
  observer would be rejected when its review is due. Before, a task carried
  an `unknown_capabilities` exception for its own executor, but the observer
  is checked only with `reviews.observer_unknown_capabilities`; with a Claude
  observer (Claude Code has no metadata-only model list) that field was
  missing, the intent was accepted, and each review was refused with
  "observer selection rejected: unknown capabilities require recorded
  unknown_capabilities", stopping the task for intervention. Validation now
  resolves the observer of every task with an observer and an estimate
  through the same selection the controller makes at review time, and names
  the tasks and the field to add. An observer alias that does not exist yet
  is still resolved when the review is due. A graph change validates the
  whole new plan, so in a run imported before 2.4.1 any graph change is
  refused until its reviewed tasks carry the field, as the error says.
- The to-jtasks compose helper gives each task's observer the task's
  exception as `reviews.observer_unknown_capabilities`, unless the spec gives
  the observer one. Its SKILL.md and authoring reference say so.

## 2.4.0

- The controller repairs a required check that failed because of the work by
  itself. Before, a check that failed after its repair task had completed
  (a group or final gate, or a task check) stopped the run with exit 3 until
  an operator fixed the tree; the planned automatic correction (design
  decision Q29) was never built. Now, when the check's command exits nonzero
  or hits its deadline, the controller starts a new attempt of the repair
  task, a fresh session charged as one work retry of the task's shared
  allowance (`recovery.work_retries`, 2 by default). Its ticket lists each
  failed check with its command, directory, exit and output paths. When the
  attempt completes, the check runs again, then the checks it blocked or that
  were invalidated behind it; checks that had passed are not rerun. Checks of
  the same task that fail together share one attempt.
- The controller starts no repair while the task or the check still has a
  live or uncertain attempt, command or repair stage, nor after a launch
  failure, an explicit stop or unknown custody. Each decision is journaled
  and listed by `decisions list` (`"actor":"controller"`), and `operations
  status` shows it under the check's `repair.automatic`.
- With the allowance spent, the check stays failed and `jtasks run` exits 3
  saying so; the 2.3.0 operator path (`operations inputs-changed`, then
  `operations rerun`) still applies. An operator rerun withdraws a requested
  repair attempt that never launched and is refused while one runs.
- `"recovery": {"repair_failed_checks": false}` on the responsible task
  leaves its failed checks to an operator, as before.
- The supervising and execution references of the jtasks skill and the
  authoring reference of to-jtasks describe it.

## 2.3.0

- An operator can have the controller check a fixed tree again. Before, a
  final or group gate that failed because of the work, after its repair task
  had completed, left the run incomplete for good: `retry` refused the
  completed task, `operations rerun` accepted only a `failed` check (and
  charged it as an environment fault), and the checks that `operations
  inputs-changed` invalidated were never run again by anything. Now
  `operations rerun` also accepts an `invalidated` check: it requeues the
  original invocation at the new revision with no worker and no allowance
  spent (`"charged":"none"`), and requeues the invalidated checks that depend
  on it. It refuses a check behind another invalidated, failed or blocked one
  and names the one to rerun.
- `operations inputs-changed` works without a live controller, like `rerun`,
  and its "new revision" error names the check and its current revision.
- When `jtasks run` exits 3 it writes to stderr why nothing more can start:
  each required check that has not passed, its state and the command to use,
  and the unfinished tasks. Before, it exited at once without a word.
- The supervising reference of the jtasks skill describes the procedure.

## 2.2.0

- Added `agy` (Antigravity CLI) as an executor and observer next to Codex,
  Claude Code and OpenCode, so tasks and reviews can run on its Gemini models.
  Aliases use `{"agent": "agy", "model": "<agy model id>"}`; the provider is
  optional and ignored, `effort` maps to `--effort`. Turns use print mode with
  a stream-json prompt on stdin and the outcome schema (`--json-schema`), and
  an attempt resumes by its exact `conversation_id`.
- Autonomy for agy: autonomous runs with `--dangerously-skip-permissions`;
  restricted adds `--sandbox` (agy has no "edit without approvals" mode, and in
  its default mode the first denied action ends the turn without an outcome);
  observers use agy's default mode under `--sandbox` and reject a review that
  needed a denied action. agy's own background tools are not blocked by a hook,
  so tickets steer long commands to `jtasks exec`.
- `catalog agy --refresh` lists models from `agy models` (8 s default limit;
  other executors keep 3 s); `doctor`, `configure`, the web editor, the Orca
  panel and the skills list agy.
- Started this changelog; earlier releases are described in their commit
  messages and release notes.
