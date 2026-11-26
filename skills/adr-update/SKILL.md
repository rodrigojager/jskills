---
name: adr-update
description: Keep a project's ADRs as its important decisions as they stand today. Record a decision that later work must respect, or rewrite the existing ADR in place when the intent changes on a subject it already covers, so that no ADR reads as history and options that are not wanted sit in a "Decided against" list with the reason. Use whenever an ADR is created or changed, and when a plan or an approved delivery changes an architecture, a technology or dependency the code is built around, or a method. A feature alone goes in the README, not in an ADR.
---

# ADR update

The ADRs are the project's important decisions as they stand today. A plan is compared with them before it runs, and a delivery before it merges. Three things follow:

- **Few and important.** An ADR is for a decision that later work has to respect: it was a real choice, it binds later work, and undoing it is expensive. A feature goes in the README. A convention goes in the standards file. A small choice made during a task stays in that task's record. The full test is in [references/ADR-FORMAT.md](references/ADR-FORMAT.md).
- **Up to date before the work runs.** Otherwise the review has nothing to compare against.
- **Current truth only.** An old decision that stays in the text as "what we wanted at the time" pollutes the context of every agent that reads it. A decision that is not wanted is written as not wanted, with the reason. The story of how the project got here is kept in the changelog.

The format and the writing rules are in [references/ADR-FORMAT.md](references/ADR-FORMAT.md). Read it before writing. ADRs are written in English.

## Where the ADRs are

In a jproject container, `_work/10-docs/adr/` (resolve it with `jproject root --json` or `_work/WORKSPACE.md`). Elsewhere, the folder the project documents. If it documents none, ask the user where before writing, and do not assume the repository. In an automatic run with no ADR folder, create none: list the decision in the resume note for the user.

## The helper

`scripts/adr.py` needs Python 3.10+ and nothing else.

```text
python <skill>/scripts/adr.py index <adr-dir>            one line per ADR: number, status, title, what it covers
python <skill>/scripts/adr.py lint <adr-dir>             format, history wording, statuses, numbering, broken ADR references
python <skill>/scripts/adr.py lint <adr-dir> --refs PLAN.md   also checks the ADR numbers that file mentions
python <skill>/scripts/adr.py next <adr-dir>             the next free number
```

Use `index` to find the ADRs that apply instead of opening every file. `lint` exits 1 on errors. A warning marks wording that usually tells history: read the line and rewrite it unless it is plainly about the present.

## Steps

1. **State the decision** in one sentence, with its reason and the options that were not chosen. If you cannot name the reason, the decision is not ready to record: ask, or list it as an open point.
2. **Apply the test.** Was it a real choice, does it bind later work, is undoing it expensive? If any answer is no, it is not an ADR. Put it where it belongs (the README for a feature, the standards file for a convention, the task's decision record for a small choice) and stop here.
3. **Find its subject.** Run `index` and read in full the ADRs whose title or `Covers` touches the same subject.
4. **Pick the case.**
   - **No ADR covers the subject.** Create a new file with the next number.
   - **An ADR covers it and the intent is the same.** Extend that ADR in place: a new detail in `Decision`, a new reason in `Why`, another entry in `Decided against`.
   - **An ADR covers it and the intent changed.** First make sure the change is real (next section). Then rewrite that ADR in place, keeping its number.
5. **Rewrite, when the intent changed.**
   - `Decision` and `Why` state the current intent, as if it had always been the decision.
   - The option that stops being wanted moves to `Decided against`. Its reason is written as a property of the option: what it costs, what it breaks, what it cannot do. Put there what was learned. Nothing says it was once the decision.
   - Delete every sentence that only made sense under the old intent.
   - Fix what pointed at the old intent: other ADRs, the glossary, the plan's Decisions.
   - Give the story to the changelog (the `register-changelog` skill): what the project moved from, to what, and why. That is the one place where it is told.
6. **Lint** and fix until there are no errors.
7. **Report** one line per ADR: `ADR-0007 created`, `ADR-0003 rewritten`, `ADR-0005 extended`, with the title, and the `proposed` ones that wait for the user's acceptance.

## Is the change of intent real?

An ADR is rewritten only for a change of intent the user confirmed. A plan or a piece of code that merely disagrees with an ADR may be a mistake.

- The user, the plan or the conversation states the change in so many words ("we no longer want X, because Y"): it is confirmed.
- Otherwise, when the user is present, ask, one question per conflict: what the ADR decides and why, what the new work does instead, what follows from each answer, and your recommendation. The two answers are "the intent changed" (rewrite the ADR) and "it was a mistake" (the work follows the ADR). Use `decision-brief` when it is installed.
- In an automatic run (a jtasks run, a goal run) nobody is asked. An accepted ADR is the user's recorded word, so the work follows it and the ADR is not rewritten. Record the conflict and what you did about it for the delivery review and the resume note.

## Status

A decision the user confirmed is `accepted`. A decision an agent made in the user's name during an automatic run is `proposed`: it is recorded so that it can be found, and the resume note lists it for the user to accept or reject. A rejected proposal is deleted, and the option goes to `Decided against` when the reason is worth keeping.

## Example

The project decided on Postgres full-text search. Shoppers mistype product names and find nothing, and the user decides to move search to Meilisearch. Replacing the search engine is expensive to undo and later plans must know about it, so it is an ADR, and the existing one is rewritten, not followed by a second one:

```md
# ADR-0004: Product search runs on Meilisearch

Status: accepted
Covers: product search (the search API, the search box, the indexing job)

## Decision

Product search queries a Meilisearch index. The indexing job rebuilds it from the catalog tables.

## Why

Shoppers mistype product names, and a search must still find the product. Meilisearch ranks typo-tolerant matches without per-query tuning.

## Decided against

- **Postgres full-text search**: it does not match misspelled words, so a shopper who types "iphnoe" finds nothing. Trigram indexes recover those matches only with per-query tuning that this catalog size makes slow.
- **Elasticsearch**: operating a cluster costs more than this catalog size justifies.
```

A reader of this ADR learns what search runs on, why, and what not to propose again. Nothing in it says what the project did before. The changelog entry of that delivery says: "Search moved from Postgres full-text search to Meilisearch, because misspelled product names returned nothing."

By contrast, "the search box now suggests products as you type" is a feature. It goes in the README and in the changelog, and gets no ADR.

## Older ADRs

A project may hold ADRs in an older shape: a title and a paragraph, or statuses such as `superseded by ADR-0009`. `lint` reports them. Bring one into the current format when you touch it. A superseded ADR is folded into the ADR that covers its subject, as a `Decided against` entry, and its file is then removed. An ADR that only describes a feature can be moved into the README. Removing files needs the user's approval of the exact list first.
