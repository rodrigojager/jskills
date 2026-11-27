---
name: correct
description: Find the mistakes agents keep repeating in this project and make each one impossible. Try architecture first, then types, then a lint whose error names the fix, then a test, and write a project skill or a rule last. Prove that each check fails on a real past mistake. Use for /correct, and when the same correction has been given more than once. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Correct

The user keeps correcting agents in this project for the same mistakes. Change the project so that the next agent cannot make them.

Assume every contributor is an agent that sees only the files it opened, copies the nearest example, and takes the shortest path that compiles. Design the project so that a change that looks right from one file is right for the whole.

## Find the mistake classes

Read the evidence: recent commits and reverts, the findings of delivery reviews (`pre-merge-review`, the resume notes), `DIVERGENCES.md`, the corrections the user gave in this session, the agent instruction files, and the comments that explain workarounds. Group the mistakes into classes. A class counts once it has happened twice.

Order the classes by how often they happen and what each one costs (Pareto First). Fix the frequent, cheap-to-fix ones first.

## Fix each class at the highest level that works

1. **Remove it with architecture.** Give each piece of state one owner and each task one supported way. Hide internals so that the wrong import fails. Replace hand-synced lists with one source of truth. Delete old ways and dead code an agent would copy.
2. **Enforce it with types**, so that the bad state cannot be written. If bad code still compiles, add a lint or a CI check whose error names the file, type or function to use instead. If the pattern is already common, fail only when a change adds more.
3. **Test the behavior.** Fix or delete any test that still passes when the behavior it checks breaks, or that fails when only the internals change.
4. **Write it down last, only for judgment calls.** Nothing fails when an agent skips prose. When a class needs a procedure and not a single rule, write a skill for this project (in a jproject container, `.agents/skills/<name>/`), with a description that makes it load when the situation arises. Otherwise add the rule to the project's standards (`code-standards`) or to its agent instructions.

A fix at level 1 changes the architecture, and that is a decision. Show it to the user before applying it, and record it with `adr-update` when it passes the ADR test (a real choice, it binds later work, undoing it is expensive). Fixes at levels 2 to 4 proceed.

## Fix and prove

Fix the chosen classes, one commit each. Prove that each new check fails on a real past mistake: reintroduce the mistake, watch the check fail, remove it. Run the same command locally and in CI. An exception goes on the offending line, with a reason, an expiry date and the user's approval.

## Keep the rule table

Keep a table in the project's agent instruction file that pairs each rule with what enforces it. When the user corrects you, fix the mistake and add the rule. If the rule was already there and nothing enforces it, that is a repeat: fix it at the highest level that works, in the same change. Drop a rule once its mistake cannot happen.

| Rule | Enforced by |
| --- | --- |
| Dates cross the API as UTC ISO strings | type `UtcIso` (`src/time.ts`), lint `no-raw-date` |

**Reply:** each class with its evidence, the level you picked, and why a higher level did not work.
