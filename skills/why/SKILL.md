---
name: why
description: Explain why something is the way it is, from the record. Reads the project's ADRs, its plan and divergences, the README and docs, and the commits that introduced and changed it, and returns a cited read on the decisions and trade-offs, with inferences marked. Use for "why does X work this way", "why did we pick Y", design rationale, regressions and postmortems. Use how for runtime behavior. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Why

Answer from the record, not from the code. The code shows what the system does. Only the record says why. Cite what the record says, mark your own inferences as inferences, and say what the record does not answer.

## Where to look, in this order

1. **The ADRs.** They state the important decisions as they stand today: what is decided, why, and the options decided against. Find the ones that apply with `python <adr-update skill>/scripts/adr.py index <adr-dir>` (in a jproject container the folder is `_work/10-docs/adr/`), then read them in full. An ADR holds no history by design: it tells you why the thing is wanted, not when it changed.
2. **The changelog.** It tells the story the ADRs leave out: what each delivery changed, why, and what the project moved away from (`CHANGELOG.md` in the repository; see the `register-changelog` skill). The README says what the product does today.
3. **The plan and what deviated from it.** `PLAN.md` and its children (Decisions, Out of scope), `DIVERGENCES.md`, the resume note of the workstream, and the backlog. For a jtasks run, the choices its tasks made: `jtasks decisions list --run <id>`.
4. **The docs**, the `AGENTS.md` files, the glossary, and the comments at the target itself.
5. **The commits.** The fine-grained history: who changed what, and when.
   - Who introduced it and what each later change did: `git log --follow -p -- <file>`, `git log -L :<function>:<file>`, `git blame -w -C <file>`.
   - When a string or a name appeared or disappeared: `git log -S "<text>" --oneline`.
   - What the author said: the commit messages, and the pull request or issue when the repository is hosted (`gh pr list --search <sha> --state merged`, `gh pr view <number> --comments`).

Stop when the question is answered. Go further down the list only when the trail above is thin.

## Write the answer

- Lead with the reason, in one or two plain sentences. Then the evidence.
- Cite each claim: `ADR-0004`, the commit hash with its subject line, `file:line`, the plan section. Quote the line that carries the reason.
- Write `inferred:` before anything the record does not state. An inference from the code's shape is a guess about intent, and it must look like one.
- Say what the record does not answer, and who could (usually the user).
- For a regression, name the commit that changed the behavior, what its message says it meant to do, and whether the change looks intended.
- When the record and the code disagree (an ADR says one thing and the code does another), say so plainly. That is possible drift: point the user to `pre-merge-review` or `adr-update`.

Use plain language and a concrete example when the reason depends on how something works. Give each option that was decided against in one line with its reason, because that is usually what the person is really asking.

**Reply**, in the language the user is writing in: the reason, the citations, the inferences marked, and what stays unanswered.
