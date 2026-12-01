# Changelog

One entry per approved delivery: what changed and why.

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
