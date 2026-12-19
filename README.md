# jskills

Skills and command-line tools for creating software and content with AI. Use them to research existing solutions, settle design decisions, write a plan, track execution, and prepare a release. Each skill can be used on its own where its prerequisites are available.

## Why jskills exists

jskills adapts ideas from [Matt Pocock's agent skills](https://github.com/mattpocock/skills) so that decisions, plans, and execution can be tracked across agent sessions. It combines those practices with a workspace inspired by [Interpretable Context Methodology (ICM)](https://arxiv.org/abs/2603.16021) by Jake Van Clief and David McDermott, and with `jtasks`, the project's task runner and monitor.

### From interview to execution

Matt Pocock's earlier [`to-plan`](https://github.com/mattpocock/skills/blob/c5a4a8c2e966e28628f56d1bfef07f401d399df0/skills/engineering/to-plan/SKILL.md) turned a design into ordered, independently verifiable slices. He later merged that skill with `to-issues` into [`to-tickets`](https://github.com/mattpocock/skills/commit/386d4ff719a7c420ad1454232d0436b01f1b8c17). jskills keeps the path from a settled design to verifiable slices and gives the written plan and the executable task definitions their own steps.

| Step | How jskills adapts it |
| --- | --- |
| **Resolve design questions** | The upstream [`grill-with-docs`](https://github.com/mattpocock/skills/blob/main/skills/engineering/grill-with-docs/SKILL.md) delegates to `grilling` and `domain-modeling`. The bundled [grill-with-docs](skills/grill-with-docs/SKILL.md) includes the interview instructions and glossary and decision-record templates. It works with ordinary file and chat tools, without installing Pocock's skill suite or running its setup. It records confirmed terms and decisions and carries open questions into the handoff. |
| **Give the work a home** | From ICM, `jproject` takes the idea of using folders and Markdown to put the right context where agents can find it. It adds a workspace map and a split between the `product/` Git repository and `_work/`. By default, glossary entries and architecture decision records (ADRs) go in `_work/10-docs/`, and the current plan and task-run data go in `_work/30-plan/`. The agent reads the map and the relevant files for its current task. |
| **Write the plan** | [to-plan](skills/to-plan/SKILL.md) turns the settled discussion into a local `PLAN.md` with use cases, decisions, and ways to verify the outcome. Longer plans use linked Markdown files by topic. In a jproject workspace, the plan lives in `_work/30-plan/`, where it can be reviewed before work is split into tasks. |
| **Prepare tasks for execution** | Pocock's [`to-tickets`](https://github.com/mattpocock/skills/blob/main/skills/engineering/to-tickets/SKILL.md) turns a plan into verifiable tickets with explicit blockers and publishes them as local files or tracker issues. [to-jtasks](tools/jtasks/skills/source/to-jtasks/SKILL.md) uses the same dependency-based approach and composes versioned JSON for the `jtasks` runner. It gives each task the plan excerpts it needs for a fresh agent session, records any required checks and when they run, and can validate the result and preview the checks before execution. |

### Deterministic tracking and checks

`jproject check` checks workspace conventions. `jtasks validate` checks task and operation ordering before execution. When a run starts, `jtasks` follows the declared dependencies and records attempts and command results. If a check is required, the run cannot report success until that check passes. `jtasks watch` and the dashboard let you inspect progress from the stored run state. Agents still make judgments during interviews, planning, and implementation. The CLI rules make execution and completion inspectable even when the agent session changes.

For example, if an interview settles what counts as a *scheduled post*, the glossary can preserve that term. The plan can require a scheduled post to stay hidden until its publication time, and the task definition can make an automated check of that behavior mandatory. The glossary gives an agent the meaning, and `jtasks` records whether the declared check passed.

## Included tools and skills

For what each skill does in plain words, where it comes from, what was changed and why, and how this collection compares with Matt Pocock's skills and pstack, read [the skills, one by one](skills/README.md).

| Name | What it does |
| --- | --- |
| [jproject](tools/jproject/README.md) | Creates and checks a workspace with separate locations for product source, plans, and execution data. |
| [jtasks](tools/jtasks/README.md) | Runs and monitors dependent tasks, agent attempts, and verification steps. Includes an Orca integration. |
| [existing-solutions-scout](skills/existing-solutions-scout/SKILL.md) | Searches registries and communities for existing solutions before you build. |
| [grill-with-docs](skills/grill-with-docs/SKILL.md) | Challenges design assumptions and records the terms and decisions you confirm. |
| [council](skills/council/SKILL.md) | Convenes two or more agents, of any provider or model, to work a question out in rounds you lead. Each answers alone first, then they challenge each other with facts and read your comment before every round, and they explain the tradeoffs so you can decide. |
| [decision-brief](skills/decision-brief/SKILL.md) | Presents decisions as concrete questions with options, consequences, a recommendation, and previews where useful. |
| [to-plan](skills/to-plan/SKILL.md) | Turns a discussion into a written, verifiable plan. |
| [plan-to-html](skills/plan-to-html/README.md) | Converts Markdown plans to interactive, offline HTML. |
| [to-jtasks](tools/jtasks/skills/source/to-jtasks/SKILL.md) | Turns an approved plan into task definitions for jtasks. |
| [estimate-jtasks](tools/jtasks/skills/source/estimate-jtasks/SKILL.md) | Fills in missing task durations while retaining estimates already in the plan. |
| [fix-tool](skills/fix-tool/SKILL.md) | Diagnoses and fixes a tool in your repository or fork, then verifies the installed fix. |
| [safe-cleanup](skills/safe-cleanup/SKILL.md) | Deletes only what was checked item by item and approved as an exact list, and sends it to the system trash on Windows, macOS and Linux. |
| [ship-release](skills/ship-release/SKILL.md) | Guides release checks, packaging, publishing, and installation within the scope you approve. |

## Install the skills

Download the JSkills ZIP for Windows x64 or Linux x64 from the [Package JSkills workflow](.github/workflows/jskills-package.yml), then extract it. Put the extracted directory on PATH or invoke the installer by its full path. Choose the command for your agent.

```sh
jskills install codex
jskills install claude
jskills install opencode
```

The installer selects the jtasks instructions for that agent. Use `--dry-run` to inspect the paths and `--destination PATH` for a project-specific or isolated skills directory. It checks for conflicting entries before copying. Use `--bin-dir PATH` to copy the corresponding executables from the extracted bundle, or run them from the bundle. Add the chosen binary directory to PATH for agents to find the commands. The installer, jproject, jtasks, jjuicer, and jdeslop run without Python, Node.js, or Cargo. Start a new agent session to load the skills. To build the installer from a source checkout, run `cargo install --locked --path installer`.

For the HTML renderer, run `python scripts/setup.py --skip-mermaid` from the installed `plan-to-html` directory. It installs pinned Python dependencies inside that skill. See the [renderer documentation](skills/plan-to-html/README.md) for examples and optional packages. The scout script uses Python and needs network access to search its public sources.

### Optional interactive diagrams

The [ExcaliFlow skill](skills/excaliflow/SKILL.md) guides agents through drawing, editing and animating diagrams. It requires an ExcaliFlow MCP server available in the agent session. The installer adds only the skill.

```sh
jskills install codex --optional excaliflow
```

### Optional UI tools

Both tools bring together curated checks from several sources and put them into a repeatable workflow. Their CLIs track each run, and their browser interfaces let you evaluate before/after previews, request revisions, and approve specific changes.

| Optional tool | When to use it |
| --- | --- |
| [jdeslop](skills/jdeslop/SKILL.md) | After the visual direction is set, audit an existing interface for recurring AI tells in layout, styling, behavior, and copy. The deduplicated checks record evidence by surface. Use the review panel to compare fixes individually or cumulatively and queue approved source edits one at a time. See the [checks and their sources](skills/jdeslop/references/sources.md). |
| [jjuicer](skills/juice-it-up/README.md) | Polish an interface through feedback, animated microinteractions, or optional seasonal touches. Use a full pass or focus on motion or seasonal opportunities. In the Lab, compare variants against the original and audition customizable effects on elements before approving individual revisions or a batch. The agent skill is invoked as `juice-it-up`. See the [source credits](skills/juice-it-up/NOTICE.md). |

The standard installation leaves both tools and the jmode pack out. Use `--optional` to install only what you select, even if the standard skills are already installed. Replace `codex` with `claude` or `opencode` as needed.

```sh
jskills install codex --optional jdeslop
jskills install codex --optional jjuicer
# Or install both in one command
jskills install codex --optional jdeslop jjuicer
```

The optional installer copies the curated skill files. The bundle also supplies the matching native CLIs and embeds their browser interfaces. To build from source, run `cargo install --locked --path skills/jdeslop/cli` or `cargo install --locked --path skills/juice-it-up/cli` from the checkout. Building jdeslop or jtasks from source requires the platform compiler for bundled SQLite.

### The jmode pack

When several agents work on a project unattended, the work can drift from what the project is meant to be. `jmode` is an optional pack that keeps it on course. It adds an operating mode (principles and playbooks adapted from [Lauren Tan's pstack](https://github.com/cursor/plugins/tree/main/pstack)), and a flow built on the project's ADRs:

1. The ADRs hold the project's important decisions as they stand today: few, each one a real choice that later work must respect and that would be expensive to undo. When the intent changes, the ADR is rewritten in place, and the option that is not wanted goes to its `Decided against` list with the reason. No ADR tells its own history. A feature is recorded in the README, and the changelog tells what changed at each delivery and why.
2. A plan is compared with the ADRs before it runs. A conflict the plan does not explain goes to the user as a question: a real change of intent, or a planning mistake? The plan also settles, before the run, every decision that would stop an agent halfway. The ADRs are brought up to date before any work starts.
3. A delivery is reviewed before it is approved for merge, on separate axes: intent (the ADRs), spec (the plan), standards (naming, organization, reuse) and blast radius (what it could break outside the diff, proven by running code). The review fixes what has one right answer, such as a misleading name, instead of blocking on it.
4. After approval, a changelog entry says what changed and why, the important decisions are recorded, and a resume note says where the work stands and what comes next.

In an automatic run (a jtasks run, a goal run) agents go as far as the work allows and decide in the user's name, recording each decision. In assisted work they ask what truly depends on the user. Questions are asked while planning, never inside a run.

| Need | Skills |
| --- | --- |
| The mode itself | [jmode](skills/jmode/SKILL.md): the principles, the playbooks and the routing to every skill below |
| Keep the intent | [adr-update](skills/adr-update/SKILL.md), [pre-merge-review](skills/pre-merge-review/SKILL.md), [pr-preflight](skills/pr-preflight/SKILL.md), [blast-radius](skills/blast-radius/SKILL.md), [code-standards](skills/code-standards/SKILL.md), [register-changelog](skills/register-changelog/SKILL.md), [resume-note](skills/resume-note/SKILL.md) |
| Decide and design | [architect-it](skills/architect-it/SKILL.md) (optional: the shape of each slice, for `to-jtasks`), [arena](skills/arena/SKILL.md), [prototype](skills/prototype/SKILL.md), [codebase-design](skills/codebase-design/SKILL.md), [improve-codebase-architecture](skills/improve-codebase-architecture/SKILL.md) |
| Understand | [how](skills/how/SKILL.md) (a step-by-step visual page), [why](skills/why/SKILL.md), [teach](skills/teach/SKILL.md), [bro](skills/bro/SKILL.md), [research](skills/research/SKILL.md) |
| Challenge | [break-it](skills/break-it/SKILL.md), [strict-code-audit](skills/strict-code-audit/SKILL.md) |
| Fix and measure | [bugfix](skills/bugfix/SKILL.md), [benchmark-checklist](skills/benchmark-checklist/SKILL.md) |
| Improve in a loop | [improve-by-metric](skills/improve-by-metric/SKILL.md) (until a number reaches its target; hillclimbing), [improve-by-reference](skills/improve-by-reference/SKILL.md) (until the work beats a real reference in a blind comparison; the Gauntlet Loop), [improve-by-critics](skills/improve-by-critics/SKILL.md) (until critical reviewers find nothing more; superbuild). They share [stop rules](skills/improve-by-metric/references/stop-rules.md) agreed before the loop starts: optional limits on rounds, time and cost, and an optional plateau rule. |
| Learn from the work | [learn-from-session](skills/learn-from-session/SKILL.md), [correct](skills/correct/SKILL.md), [sharpen](skills/sharpen/SKILL.md), [formal-verification](skills/formal-verification/SKILL.md) |

```sh
jskills install codex --optional jmode
```

The standard skills use the pack when it is installed: `to-plan` lists and lints the ADRs through `adr-update`, `to-jtasks` hands each task its slice of the architecture when `architect-it` wrote one and asks which delivery review the run ends with (none, standard, or rigorous with `strict-code-audit`), and `ship-release` runs `pre-merge-review` before merging. Skills, tools, plans and ADRs are written in English, because agents read them many times. What only the person reads (replies, explanations, the resume note, a plan rendered to HTML) follows the language of the conversation. `arena` and `break-it` may create git worktrees, each one registered by a helper so that none is left behind. The helpers of `adr-update` and `how` need Python 3.10 or later, and the page check of `how` also needs Playwright. See the [sources and credits](skills/jmode/NOTICE.md).

## Install the CLIs

Install from the checkout using Rust and Cargo. See the individual tool documentation for platform and packaging details.

```sh
cargo install --locked --path tools/jproject/cli
cargo install --locked --path tools/jtasks
jproject --version
jtasks --version
```

Run `jproject init ./my-project --no-index` to create a workspace without setting up an optional search index. The command creates two instruction files at the workspace root.

- [`AGENTS.md`](tools/jproject/templates/container/AGENTS.md) tells the agent to read `_work/WORKSPACE.md` first for the workspace layout, then the `AGENTS.md` in each folder it works in, when present.
- [`CLAUDE.md`](tools/jproject/templates/container/CLAUDE.md) imports `AGENTS.md` so Claude Code follows the same rules.

Start your agent in `./my-project`, one level above `product/`, so the workspace's entry instructions are in its starting directory. The root instructions direct it to read `product/AGENTS.md` before working on the product and to consult the rules in the work folders it uses.

To also teach your agent to recognize the jproject layout through its global instructions, preview the changes with `jproject rules install --dry-run`. Run `jproject rules install` to review and confirm the changes for Claude Code, Codex, and OpenCode. This step is optional when you start the agent in the workspace root. See the [jproject rules command](tools/jproject/README.md#commands).

Use `to-plan` when you are ready to write the plan, and `to-jtasks` when it is approved. Starting a task run and publishing a release each require the user's authorization.

Download prebuilt CLI and Orca packages from the [jskills releases](https://github.com/rodrigojager/jskills/releases). New packages use this repository for updates. Existing independent jtasks installations can switch by running:

```sh
jtasks update --check --repository rodrigojager/jskills
jtasks update --repository rodrigojager/jskills
```

For an existing local Orca plugin, set **Trusted update repository** to `rodrigojager/jskills`, then use **Check updates** and **Update** in the Tasks panel. See the [jtasks documentation](tools/jtasks/README.md#updates) for package details.

## Source versions

This collection includes jproject 0.1.4 and the native Rust jtasks v2. jproject 0.1.4 creates `product/CHANGELOG.md` and `product/CODING-STANDARDS.md` and allows them at the product root. jtasks 2.4.2 ends `jtasks run` in a terminal with one line (the final state and the task counts, then the reason when nothing more can start) instead of the whole status document, which still prints when the output is redirected or with `--json`; the Orca panel says at once that it is opening the terminal that continues a run. jtasks 2.4.1 refuses, in `jtasks validate`, `jtasks import` and every graph change, a reviewed task whose execution observer has unknown capabilities (a Claude observer, for example) and no `reviews.observer_unknown_capabilities` of its own, naming the tasks and the field; before, the plan was accepted and the review was refused only when it fell due, which stopped the task. to-jtasks now writes that exception for the observer. jtasks 2.4.0 repairs a required check that failed because of the work by itself: the controller starts a new attempt of the check's repair task, charged as one work retry of its shared allowance, with the failed check, its command and its output in the ticket, then runs the check and the checks it blocked again; with the allowance spent, `jtasks run` exits 3 saying so, and `"recovery": {"repair_failed_checks": false}` leaves a task's failed checks to an operator. jtasks 2.3.0 lets the operator have the controller check a fixed tree again: after `jtasks operations inputs-changed` records the fix under a new revision, `jtasks operations rerun` requeues an invalidated check and the invalidated checks that depend on it, with no worker and no allowance spent, and `jtasks run` now says on stderr, when it exits 3, which required check or task is stuck and which command to use. jtasks 2.2.0 adds `agy` (Antigravity CLI) as an executor and observer next to Codex, Claude Code and OpenCode, so tasks and reviews can run on its Gemini models; the Orca panel adds an all-projects board and cleaning a completed run. jtasks 2.1.0 lets workers record run progress through `jtasks progress record/show/render` (stored in the run's database and rendered into a declared progress file) instead of editing one shared `PROGRESS.md`, adds `jtasks operations rerun` to requeue a check that failed because of the environment without a worker or a work retry, starts a fresh worker session instead of failing every retry when an infrastructure retry follows a change of the task's executor (for example from Codex to Claude), and keeps a finished Claude result when a tool result echoed into its stream is larger than one record. jtasks 2.0.4 lets a task reserve a path in the jproject work folder and no longer stops the controller when one task has an invalid reservation (that task alone asks for intervention), keeps a finished Codex result when only the output of a command is larger than one record, and draws the task disclosure of the dashboard and the Orca panel as an icon. jtasks 2.0.3 made `jtasks clean` delete a run's rows in dependency order and remove its files only after the database check, and added `--accept-absent-output` to finish cleaning a run whose output is already gone. Official releases are distributed from jskills.

## Licenses

See the [shared skills license](skills/LICENSE) and the license files and notices in each component. The HTML renderer retains credits and licenses for its bundled assets.
