---
name: register-changelog
description: Keep the project's changelog as the plain, lasting record of what each delivery changed and why, so that commit messages can stay short and the story of a decision survives when its ADR is rewritten. Use after a delivery is approved for merge, when committing a finished piece of work, and when asked for release notes or "what changed and why".
---

# Register changelog

Three records answer three different questions, and none repeats another:

| Record | Answers | Lives |
| --- | --- | --- |
| The ADRs | What is decided today, and why | rewritten in place, no history |
| The changelog | What changed at each delivery, and why | appended, never rewritten |
| A commit message | What this commit does | one short line |

The changelog is where the story is told. When an ADR is rewritten, the changelog entry of that delivery says what the project moved from, to what, and why. That is what lets the ADRs stay clean.

## Where it is

The changelog is versioned with the code, because it describes the code's history.

- **In a jproject container:** `product/CHANGELOG.md`, always. It is part of the product, like the README, and never goes in `_work/`. `jproject init` creates it and `jproject check` allows it at the product root. In a container made by an older jproject the file may be missing and the lint may reject it: create it, and add `CHANGELOG.md` under "Allowed Markdown files" in `product/WORKSPACE.md`.
- **Elsewhere:** the changelog the repository already has, in the format it already uses. If it has none, `CHANGELOG.md` at the root, after asking the user. In an automatic run, create it and say so in the resume note.

## One entry per delivery

A delivery is the finished result of a piece of work, not each `git commit`. Write its entry when the user approves it, newest first, under `Unreleased` until a version is tagged. In an automatic run nobody approves yet: write the entry when the review ends, and say in the resume note that the delivery waits for approval. If the user later rejects the delivery, the entry is removed with it.

```md
## Unreleased

### Search finds misspelled product names (2026-11-26)

- **What changed:** typing "iphnoe" now finds the iPhone. The search box suggests products as you type.
- **Why:** shoppers who mistyped a name found nothing and left.
- **Decisions:** search moved from Postgres full-text search to Meilisearch, because Postgres does not match misspelled words (ADR-0004).
- **See it:** search for "iphnoe" on the home page.
- **Commits:** `a1b2c3d..e4f5a6b`
```

- **What changed** is written for someone who uses the product: what they can do or see that they could not before. Not a list of files.
- **Why** is the need behind the delivery, from the plan.
- **Decisions** names each important decision the delivery made, with its ADR, and tells the move in plain words when an ADR was rewritten: from what, to what, and why. Leave the line out when there was none.
- **See it** is the shortest way to see the change working.
- **Commits** is the range or the merge commit, so that the entry and the code can be matched.

Rules:

- Write it in English, in plain words. Explain a technical term in a few words when the reader may not know it.
- Append. Never rewrite an older entry, except to fix a typo or a wrong fact, and say so in the fix.
- A fix gets a short entry too: what was broken, for whom, and what caused it.
- No secrets, tokens, internal hosts or personal data.
- When a version is tagged, rename `Unreleased` to the version and its date, and open a new `Unreleased`.

## Commit messages

With the changelog carrying the explanation, a commit message stays short:

```text
feat(search): match misspelled product names

Moves search to Meilisearch (ADR-0004). See CHANGELOG.
```

- First line: `type(scope): subject`, in the imperative, under about 70 characters. Use the project's own style when it has one.
- Body: one or two lines with the reason, and a pointer to the ADR or the changelog entry. Skip it when the first line says everything.
- For a bug fix, the body states the cause in one line, so that the next person learns from it.
- No story, no list of files, no long explanation: those belong in the changelog.

## After writing

Tell the user the entry's title and where it is. The `why` skill reads the changelog first when someone asks how the project got to where it is.
