# {{project}}

## Purpose
This is the product repository of `{{project}}`: only what the project needs to build, run, test and ship.

## Architecture
<one sentence describing the architecture>

## Conventions
- <the language, the formatter and the linter, in one line>
- The coding standards are in `CODING-STANDARDS.md` (names, organization, reuse). Read it before naming or placing new code. Reviews check changes against it.
- Configuration comes from environment variables; `.env.example` lists the names, real values live outside this repository.
- `README.md` says what the product does. `CHANGELOG.md` gets one entry per approved delivery, saying what changed and why, so commit messages stay short.

## Forbidden
- Creating new top-level folders without being asked.
- Creating `.md` files other than `README.md`, `CHANGELOG.md` and `CODING-STANDARDS.md` (root only), `AGENTS.md` (root and folders with their own rules) and `WORKSPACE.md` (root only).
- Saving AI working artifacts here (plans, ADR drafts, mocks, logs, handoffs, helper scripts, `.scratch/`). They live in the container's work folder.
- Versioned copies of files (`_v2`, `_final`, `_old`, `_copy`, `.bak`).

See `WORKSPACE.md` for where everything lives.
