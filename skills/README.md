# The skills, one by one

This page says, in plain words, what each skill does, where it came from, and what was changed on the way here and why. It is meant to help you decide whether this collection suits you, or whether you would be better served by one of the collections it learned from.

Nothing here was invented in a vacuum. Much of it stands on the work of three authors, and you may well prefer the originals.

## Where the ideas come from

**[Matt Pocock's skills](https://github.com/mattpocock/skills)** (MIT). Small, sharp skills "for real engineers": interview the user until the design is settled, write the spec, cut it into tickets, review, debug, refactor. Each skill fits on a screen and does one thing. They assume a repository with an issue tracker and a few documents (`CODING_STANDARDS.md`, a glossary, ADRs).

**[pstack](https://github.com/cursor/plugins/tree/main/pstack), by Lauren Tan** (MIT). A complete way of working: one mode (`poteto-mode`), two dozen principles, playbooks for every kind of task, and many skills for reviewing, investigating and running agents for hours. It was written for Cursor, with pull requests, git worktrees and panels of several models at its center. Its sibling [thermos](https://github.com/cursor/plugins/tree/main/thermos), by Cursor, holds two very strict review rubrics.

**[Gauntlet Loop](https://github.com/robonuggets/gauntlet-loop), by Jay E at RoboNuggets** (CC BY 4.0), built on Matt Shumer's technique: make an agent keep improving a piece of work until a harsh critic prefers it, blind, to a real reference.

**What is original here.** The tools that make the work trackable (`jtasks` runs and records tasks, `jproject` keeps generated files out of the product), the flow that keeps agents on the project's intent (decisions kept current, a changelog, a review that fixes), the council with the user in every round, and the adaptation of everything to three agents: Claude Code, Codex and OpenCode.

## Which collection should you pick?

| If you want | Look at | Why |
| --- | --- | --- |
| A few skills you can read in an afternoon and bend to your habits | Matt Pocock's skills | They are short, independent, and built around the issue tracker you already use. Nothing to install besides the skills. |
| A full operating mode inside Cursor, with pull requests watched and landed for you and several models reviewing each other | pstack | It is the most complete, and it is tuned to Cursor's own tools. Ports to other agents exist, made by other people. |
| Only a very strict review of a branch | thermos | Two rubrics, nothing else to learn. |
| Long unattended runs that you can inspect and resume, across Claude Code, Codex and OpenCode, without the project drifting from what you decided | this collection | Plans become tasks that a runner executes and records. Decisions are kept current and checked before a run and before a merge. Reviews correct what has one right answer. Each delivery leaves a changelog entry and a note to resume from. |

You can also mix. Every skill here works without the others where its prerequisites exist, and the skills taken from elsewhere keep their original ideas, so moving between collections is not a rewrite.

What this collection asks of you in return: it is more machinery. The flow assumes a plan, decision records and, for unattended work, the `jtasks` and `jproject` command-line tools. If you work on small changes one at a time, the originals are lighter.

## Planning and tracking

These are installed by default.

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [existing-solutions-scout](existing-solutions-scout/SKILL.md) | Before you build a tool, a skill or a feature, it searches GitHub, Hacker News, npm, crates.io and the MCP registry for something that already does it, then compares the best finds and recommends. | Original. | A script collects, cheap agents read, and the main model only compares, so that looking before building costs little. |
| [grill-with-docs](grill-with-docs/SKILL.md) | Interviews you about a design, one round of questions at a time with a recommendation for each, and writes down the terms and decisions you confirm. | Matt Pocock's `grill-with-docs`, which calls his `grilling` and `domain-modeling`. | The three are bundled into one skill with its templates, so it works without installing his whole set. Decisions are recorded in the format this collection uses. |
| [to-plan](to-plan/SKILL.md) | Turns a discussion into a written plan: the problem, the solution, a long list of use cases, the decisions, how to show it works. | Matt Pocock's earlier `to-plan`. | The plan is compared with the decisions already recorded, and a conflict is asked about instead of silently overriding them. It also asks, before any run, every question that would stop an agent halfway. Why: plans are meant to run unattended. |
| [plan-to-html](plan-to-html/README.md) | Renders a Markdown plan as a readable offline page with navigation, search and diagrams, in your language. | Original. | A Python renderer does the conversion, so no tokens are spent on HTML. |
| [to-jtasks](../tools/jtasks/skills/source/to-jtasks/SKILL.md) | Cuts an approved plan into tasks with dependencies, each carrying only the part of the plan it needs. | The approach of Matt Pocock's `to-tickets`. | Instead of tickets in a tracker, it writes a file the `jtasks` runner executes. Why: a runner can enforce order, required checks and retries, which a list of issues cannot. |
| [estimate-jtasks](../tools/jtasks/skills/source/estimate-jtasks/SKILL.md) | Estimates how long each task takes, in a fresh session. | Original. | A separate session, so that the estimate is not colored by the planning conversation. |
| [jtasks](../tools/jtasks/README.md) | Runs the tasks with the agents you choose, records every attempt and check, and lets you watch. | Original. | A command-line tool, not a skill pretending to be a scheduler: what must be deterministic is code. |
| [jproject](../tools/jproject/README.md) | Keeps a project in a folder where the product is one clean repository and everything an agent generates lives beside it. | Inspired by the Interpretable Context Methodology. | A linter checks the layout. The product keeps its README, its changelog and its coding standards, and no agent drafts. |
| [decision-brief](decision-brief/SKILL.md) | Asks you for decisions in a form you can answer fast: numbered questions, options with consequences, a recommendation, and a page to look at when the options are visual. | Original. | Written for someone who manages several projects and does not remember the details of each. |
| [council](council/SKILL.md) | Puts two or more agents, of any provider, to work a question out in rounds you lead. Each answers alone first. Then they read each other and your comment, try to refute each other with facts, and agree only when convinced, explaining the options so that you can decide. | Original, with ideas from other council tools: independent first answers and comparing positions without the author's name ([llm-council](https://github.com/karpathy/llm-council)), evidence for claims and kept dissent ([agent-arena](https://github.com/zhjai/agent-arena)). | Every tool we found lets the agents argue until they agree and shows you the end. Here you speak in every round, because you know which points matter. |
| [fix-tool](fix-tool/SKILL.md) | When a tool you rely on misbehaves, finds the cause and fixes it in your own repository or fork, then reinstalls and verifies. | Original. | Fixes go to a fork, never upstream, and usually in a parallel agent so that the main work continues. |
| [safe-cleanup](safe-cleanup/SKILL.md) | Deletes safely. A script checks every candidate (unsaved or unpushed git work, running processes, links, files that mention it) and gives a verdict. You approve the exact list, and the items go to the system trash, where they can be restored. | Original. | It exists because deleting is the one step an agent cannot take back. `to-plan` and `council` clean up through it, and it recognizes the worktrees that `arena` and `break-it` registered. Works on Windows, macOS and Linux. |
| [ship-release](ship-release/SKILL.md) | Ships finished work end to end: commit, merge, push, tag, release, local install, documentation, with a report of each step. | Original. | It runs the delivery review first when that skill is installed, unless you chose to ship without one. |

## The jmode pack

Installed with `--optional jmode`. One skill, `jmode`, is the mode itself. The others are what it sends you to.

### The mode

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [jmode](jmode/SKILL.md) | A way of working: principles to decide by, a playbook for each kind of task, and a table that says which skill to use when. | pstack's `poteto-mode`, its principles and its playbooks. | The principles are kept almost word for word. What changed: model names became aliases, worktrees are limited to two skills, pull-request playbooks were left out, and the flow of decisions, review and changelog was added. Autonomy has two settings: in an unattended run the agent decides in your name and records it, and when you work with it step by step it asks. Why: pstack assumes Cursor and pull requests, and this collection assumes tracked runs across three agents. |

### Keeping the project on its intent

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [adr-update](adr-update/SKILL.md) | Keeps the project's decision records (ADRs) few, important and true today. When you change your mind, the record is rewritten, and the option you dropped goes to a "decided against" list with the reason. | Original. The usual practice, which Matt Pocock's skills also follow, adds a second record and marks the first as superseded. | Old decisions left in the text confuse an agent that reads them later. A script lists the records and rejects wording that tells history. The history itself goes to the changelog. |
| [register-changelog](register-changelog/SKILL.md) | Writes, for each approved delivery, what changed and why, in friendly words. Commit messages can then stay short. | Original. | It is where the story lives, so that the decision records can stay clean. |
| [pre-merge-review](pre-merge-review/SKILL.md) | Reviews finished work before you approve it, on four separate questions: did it stray from a recorded decision, does it match the plan, does it follow the standards, what could it break elsewhere. It fixes what has one right answer and asks you only about real choices. | Matt Pocock's `code-review` gave the shape: separate reviewers for standards and for the spec, never merged into one score. | Two questions were added (recorded decisions, and breakage outside the change). And it fixes: a badly named function is renamed, not reported. Why: a review that only lists problems leaves the work to you. |
| [pr-preflight](pr-preflight/SKILL.md) | Before a pull request to someone else's repository, runs that repository's own checks, reviews the change the way its review bot and maintainers will, fixes what they would flag, and says in the pull request what was not verified. Then answers each review round with a commit and evidence. | New. | Written from real review rounds on third-party pull requests: most findings fell into a few classes (races, stale answers, identity changes, security bypasses, a missed entry point or surface, stale generated files). Why: each round a reviewer has to raise costs a day and the maintainer's patience. |
| [code-standards](code-standards/SKILL.md) | Holds the baseline a review checks (names that say what a thing is for, where files go, reuse before adding, including CSS classes and components) and helps you write your project's own standards. | The list of code smells from Matt Pocock's `code-review`, plus the most general rules of the thermos quality rubric. | Rules for naming, file organization and style reuse were added, because the original baseline did not cover them. A project's own standards always win. |
| [blast-radius](blast-radius/SKILL.md) | Finds what a change could break somewhere else, and proves the one fact that makes it safe by running real code. | pstack's `blast-radius`, nearly as written. | Only tool names changed. The idea is already right: a convincing write-up proves nothing, a run does. |
| [resume-note](resume-note/SKILL.md) | Writes the note you read weeks later to remember where the work stands and what to do next, in your language. | Original. pstack's `pause-safely` and `session-pickup` playbooks inspired the content. | One note per workstream, overwritten, written for a person and not only for the next agent. |

### Deciding and designing

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [architect-it](architect-it/SKILL.md) | Decides the shape of a change on paper (data, signatures, boundaries) by comparing two shapes, before any code. For a plan, it writes that shape slice by slice. | pstack's `architect`, which is one paragraph. | A mode for plans was added, so that each task of a run starts from its own design. It is optional. |
| [arena](arena/SKILL.md) | Gives the same task to several agents at once, has a judge compare the results without knowing the authors, and merges the best parts. | pstack's `arena`. | No fixed model names. Git worktrees are created through a helper that registers them, so that none is forgotten on disk. |
| [prototype](prototype/SKILL.md) | Builds two or three throwaway versions of a screen with the same real content, so that you choose by looking. | Matt Pocock's `prototype` (the interface half), pstack's prototype playbook and its "exhaust the design space" principle. | Limited to what the user sees. The variants are tested with a lot of data too, because a layout that works with five items may fail with two hundred. |
| [codebase-design](codebase-design/SKILL.md) | A small vocabulary for judging a module: is it deep (much behavior behind a small interface), where is its seam, would deleting it remove complexity or only move it. | Matt Pocock's `codebase-design`, unchanged. | Nothing. Other skills read it when a module's shape is being decided. |
| [improve-codebase-architecture](improve-codebase-architecture/SKILL.md) | Walks a codebase looking for shallow modules worth deepening, and shows the candidates in a visual report with before and after. | Matt Pocock's `improve-codebase-architecture`. | Paths and companion skills were adapted, and the report follows your language. |

### Understanding

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [how](how/SKILL.md) | Explains how something works as a page you step through: a diagram that builds one part at a time, following one real example. | pstack's `how`, which answers in text. | The answer became a visual page made from a tested template, because a picture that assembles itself teaches more than a paragraph. |
| [why](why/SKILL.md) | Explains why something is the way it is, quoting the record: decisions, changelog, plan, commits. It marks what it only inferred. | pstack's `why`, which reads commits and pull requests. | The sources became this collection's records, read in order. |
| [teach](teach/SKILL.md) | Explains a subsystem or a change until you really understand it, using `how` and `why`, at your pace. | pstack's `teach`. | A concrete example and plain definitions come first, and an everyday comparison is allowed when it helps. |
| [bro](bro/SKILL.md) | Says the last message again in simple words, with an example and what it means for you. | pstack's `bro`, one line. | It was made more didactic: an example, the consequence of each choice, your language. |
| [research](research/SKILL.md) | Researches a question in primary sources. Its main use: a tool newer than the model's knowledge, where it lists what changed and can leave a small skill with the correct facts. | Matt Pocock's `research`. | The version mode was added, because an agent that "remembers" an old API writes wrong code confidently. |

### Challenging

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [break-it](break-it/SKILL.md) | Sends adversaries to break a change: a careless user, the edge cases of the code, the assumptions of the design. Only what they prove by running it counts. | pstack's `interrogate`. | The three angles were named, and the name says what it does. |
| [strict-code-audit](strict-code-audit/SKILL.md) | A deep, strict audit by two reviewers: one for bugs, security and broken behavior, one for code quality. | Cursor's thermos (three skills). | One skill. The two rubrics are kept as written. It runs alone, as harsh as the original, or inside the delivery review, where its findings join the same verdict. |

### Fixing and measuring

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [bugfix](bugfix/SKILL.md) | Fixes a bug the scientific way: first a quick check that fails on this exact bug, then hypotheses tested one at a time, then the root cause. | pstack's bug-fix playbook and Matt Pocock's `diagnosing-bugs`. | They say the same thing from two sides, so they were merged: the discipline of the first, the feedback loop of the second. |
| [benchmark-checklist](benchmark-checklist/SKILL.md) | Seven questions to ask of a number before you believe it (what limits it, did it error, does it repeat, did the work even happen). | pstack's `benchmark-checklist`. | A section on choosing what to improve first (the few causes that account for most of the cost) and Windows commands were added. |

### Improving in a loop

Three loops, named after what decides when the work is good enough. They share stop rules you set before starting: a limit on rounds, time or cost, and a rule to stop when several rounds in a row barely improve anything.

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [improve-by-metric](improve-by-metric/SKILL.md) | You have a number and a target. It tries one change at a time, measures, and keeps only what the measurement proves. | pstack's hillclimb playbook. | A measuring tool that is checked and then frozen, the stop rules, and the order of attempts by gain against effort. |
| [improve-by-reference](improve-by-reference/SKILL.md) | You have a real thing to beat (a site, a text, a tool). It writes the prompt that makes an agent keep going until a harsh critic prefers yours, without knowing which is which. | The Gauntlet Loop skill, nearly unchanged. | Limits became possible when you ask for them, and a stop by limit is reported as a stop, never as a win. |
| [improve-by-critics](improve-by-critics/SKILL.md) | You have neither. It writes the prompt for a run of experiments judged by independent, adversarial reviewers until they find nothing more. | Original (the superbuild method). | It points to the other two loops when a number or a reference exists. |

### Learning from the work

| Skill | What it does for you | Where it comes from | What changed, and why |
| --- | --- | --- | --- |
| [learn-from-session](learn-from-session/SKILL.md) | Looks back at a session and proposes improvements to the agent's surroundings: a check that would have caught the mistake, a pointer that would have saved the search, a correction to a skill. | Matt Pocock's `retro` and pstack's `reflect`. | Merged, since both mine a session for lessons. Nothing is changed until you accept it. |
| [correct](correct/SKILL.md) | Takes the mistakes agents keep repeating in a project and makes each one impossible: by design first, then types, then a check, and a written rule only last. | pstack's `correct`. | A lesson that needs a procedure can become a skill of that project. |
| [sharpen](sharpen/SKILL.md) | Makes a task or a skill deeper without rewriting it: compares it with the best that exists, explains each difference, and proposes changes for you to accept one by one. | pstack's `sharpen`, which rewrites the prompt. | It proposes and never rewrites, because rewriting a skill you like is how you lose what made it good. |
| [formal-verification](formal-verification/SKILL.md) | For the code where a bug costs most, proves one property for every case and leaves a check that later changes can be run against. It also brings that check back in line when the code changes. | pstack's two formal-verification skills. | One skill with two modes. A decision record counts as evidence that a promise was changed on purpose. |

## Optional interface tools

| Skill | What it does for you | Where it comes from |
| --- | --- | --- |
| [jdeslop](jdeslop/SKILL.md) | Audits an interface for the recurring signs of AI-made design and copy, and lets you compare and approve fixes one at a time. | Checks gathered from several sources, listed in [its sources](jdeslop/references/sources.md). |
| [jjuicer](juice-it-up/README.md) | Polishes an interface with feedback and small animations, with variants to compare before you approve. | See [its credits](juice-it-up/NOTICE.md). |

## Who starts each skill

No skill is locked: the agent can open every one of them. What differs is who starts it. Some are picked up by the agent when the situation calls for them. The others are expensive, or starting them is a deliberate act, so the agent never starts one on its own: it uses one when you ask in plain words ("write the plan and use architect-it") or type its name, and it may offer one in a line and wait for your answer. A plan or a task ticket can name one too, which is how a jtasks run gets its rigorous review.

- **The agent starts them:** the planning and tracking skills, `adr-update`, `register-changelog`, `pre-merge-review`, `pr-preflight`, `blast-radius`, `code-standards`, `resume-note`, `bugfix`, `benchmark-checklist`, `prototype`, `research`.
- **You ask, or you say yes:** `jmode`, `architect-it`, `arena`, `break-it`, `strict-code-audit`, the three `improve-by-*` loops, `how`, `why`, `teach`, `bro`, `codebase-design`, `improve-codebase-architecture`, `learn-from-session`, `sharpen`, `correct`, `formal-verification`.

The full credits, source by source, are in [the jmode notice](jmode/NOTICE.md), and the licenses in [LICENSE](LICENSE).
