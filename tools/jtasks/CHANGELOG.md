# Changelog

One entry per approved delivery: what changed and why.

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
