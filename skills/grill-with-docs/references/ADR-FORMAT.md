# ADR Format

The ADRs are the project's important decisions as they stand today: what is decided and why. Plans are checked against them before they run, and deliveries before they merge. So every ADR must read as true today.

Agents read ADRs many times. Write them in English, in short plain sentences.

ADRs live in `_work/10-docs/adr/` inside a jproject container (outside one, where the user said, never in the product repository unless the user keeps them there). Files are numbered in sequence: `0001-slug.md`, `0002-slug.md`. Create the `adr/` directory only when the first ADR is needed.

## Template

```md
# ADR-0007: {Subject, and the decision in a few words}

Status: accepted
Covers: {the features, modules or paths this decision governs}

## Decision

{What is done, in the present tense.}

## Why

{What it achieves and protects: the need, the constraint or the trade-off behind it.}

## Decided against

- **{Option}**: {why it does not serve this project.}
```

- `Status` is `accepted` for a decision the user confirmed. It is `proposed` for a decision an agent made in the user's name, until the user accepts it. There is no other status.
- `Covers` is what lets a plan or a review find the ADRs that apply to a change. Name things a reader can match against a diff: a feature, a module, a folder.
- `Decided against` lists every option that is not wanted, each with the reason. Omit the section only when there was no alternative worth naming.
- Add `## Consequences` only for downstream effects that are not obvious, and `## How to check` when a reviewer needs a concrete way to see that a change respects the decision.

One ADR per subject. A second decision on the same subject goes into the ADR that already covers it.

## Current truth only

An ADR never tells its own history.

- Write in the present tense. State what is decided, not what changed.
- When the intent changes on a subject an ADR already covers, rewrite that ADR in place and keep its number. `Decision` and `Why` state the current intent as if it had always been the decision.
- The option that stops being wanted moves to `Decided against`, with the reason it does not serve. Write the reason as a property of the option: what it costs, what it breaks, what it cannot do. The lesson that caused the change belongs there. Nothing says the option was ever chosen.
- No `superseded` or `deprecated` status, no ADR that exists only to cancel another, no "supersedes ADR-0003".
- Do not write: previously, formerly, originally, initially, no longer, anymore, used to, replaced by, migrated from, switched to, changed to, we tried, it turned out, we learned. Do not write dates of decisions.

Rewrite, not append:

```md
## Decided against

- **Postgres full-text search**: it does not match misspelled words, so a shopper who types "iphnoe" finds nothing.
```

Not:

```md
We used Postgres full-text search until March, when we learned it could not handle typos, so we migrated to Meilisearch.
```

The history stays where it belongs: in the project's changelog, which says what changed and why at each delivery, and in the repository's commits.

## Numbering

Scan the `adr/` folder for the highest number and add one. A rewritten ADR keeps its number, so every reference to it stays valid.

## When to record an ADR

An ADR is for a decision that later work has to respect. Record one only when all three are true:

1. **It was a real decision.** There were two or more viable ways, technical or strategic, and one was chosen. The ones not chosen go to `Decided against`.
2. **It binds later work.** A later plan or agent that did not know it could reasonably do the opposite, or propose again the option that was turned down.
3. **Undoing it is expensive.** Changing course would mean rework across several parts of the project, a data migration, or replacing something the code is built around.

### What qualifies

- **Architectural shape.** "The write model is event-sourced, the read model is projected into Postgres."
- **How parts talk to each other.** "Ordering and Billing communicate through domain events, not synchronous HTTP."
- **A technology or dependency the code is built around.** Database, message bus, auth provider, deployment target. Not every library: the ones that would take real work to swap.
- **A method.** How a class of problem is solved here: how state is managed, how errors cross a boundary, how data is validated.
- **Boundaries and scope.** "Customer data is owned by the Customer context. Other contexts reference it by ID only." The explicit "no"s are as valuable as the "yes"es: "the product does not do X, because Y".
- **Deliberate deviations from the obvious path.** "Manual SQL instead of an ORM, because X." These stop the next engineer from "fixing" something deliberate.
- **Constraints not visible in the code.** "Response times stay under 200ms because of the partner API contract."

### What does not get an ADR

- **A capability or a feature.** What the product does is described in its README, and the changelog says when it arrived and why. An ADR appears only when building the feature required a decision that passes the three tests above.
- **A detail a reader can see in the code** and change in one place.
- **A naming, formatting or layout convention.** It goes in the project's standards file.
- **A bug fix** that restores the intended behavior.
- **A small choice made while carrying out a task.** It stays in the task's decision record and in the resume note.
- **An assumption or an open point.** It is not decided yet.

When in doubt, do not write the ADR. A folder with few ADRs, all of them important, is read. A folder with many is skimmed.
