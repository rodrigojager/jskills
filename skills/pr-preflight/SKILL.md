---
name: pr-preflight
description: Review changes before the first and each later push for a third-party pull request, and in the user's own repository only on request. Apply the project's checks, find failure modes across languages and architectures, verify fixes, prepare accurate PR text and follow up on automated and human review findings.
---

# PR preflight

Use the repository's contract to decide what must hold. A reviewer finding is evidence to investigate.
A past incident suggests a question to ask. Neither dictates the implementation.

Run before the first and each subsequent push for a third-party PR. For the user's own repository,
run only on request. Respect the requested scope, including read-only reviews. The skill grants no
permission to push, open a PR, post comments, resolve threads or change shared tooling.

## 1. Establish the review scope

- Identify the target branch, merge base and proposed head. For stacked work, inspect each incremental
  diff and the combined result. Include unchanged callers, consumers and shared code affected by the change.
- Read applicable contribution and agent instructions, coding standards, ownership rules, PR template,
  issue discussion, reviewer configuration and path-specific rules. Check the actual CI jobs and build matrix.
- Identify the supported versions, environments and compatibility promises. List the build, lint, format,
  type, test and generation commands that apply. Respect local limits and distinguish CI-only checks.

## 2. Plan and run the repository checks

Use focused checks while iterating. Run required final checks on the resulting diff at the stage and
frequency the project specifies. Cover each affected language, package and configuration.

- Regenerate affected tracked outputs with the project's tools. Inspect the changes and verify a second
  run is stable. Keep formatting scoped and preserve unrelated work.
- Reproduce suspected baseline failures on the same base and configuration in isolation when feasible.
  If comparison is unavailable, record the cause as unconfirmed.
- When a configured local review tool is available and permitted, include its findings in the review.
  Verify them against the current code and contract.

## 3. Review by behavior

Read [the checklist](references/checklist.md). Scan every category for applicability, then use the
relevant probes for each affected behavior. Translate roles into this project's terms. A caller might be
a function, a scheduled task or a person. A result might be a return value, a durable change or a published
artifact. Skip scenarios whose preconditions do not exist. Never require a particular framework or topology
just because it appears in an example.

1. State the guarantee and its scope. Identify the inputs, who owns the decision, where the result takes
   effect and what the next consumer can observe. For pure computations, use the input and output contract.
2. Trace all routes that can produce the same effect. Check the promises made in the PR, including behavior
   outside the edited lines. Locate any gap between checking a condition and relying on it.
3. Pick a realistic way to break each relevant guarantee. Change one condition at a time and compare
   with a valid control. Where order matters, pause at the boundary, let a competing action finish,
   then resume. Prefer controlled ordering over delays.
4. Record the path, trigger, expected and observed outcomes, and impact. Group duplicates by cause.
   Distinguish a reproduced defect, a conclusion supported by code and an untested risk. For a large or
   risky diff, give a fresh independent reviewer the diff and contract without your conclusions when
   delegation is available and permitted.

## 4. Prove each fix

When fixes are in scope, use the smallest change consistent with the contract and project conventions.
Exercise the real path with a check that fails without the fix and passes with it. Keep the decision
under review real even if surrounding dependencies are simulated. Include the valid case, relevant
reverse transitions and recovery.

Before publishing a fix, revisit the guarantee it changes. Find other paths that rely on the same
assumption. Vary the order, owner or boundary that exposed the defect, then check an adjacent case
the fix must leave alone. Include each independently usable stage of a series. Record which cases
were exercised together and which still depend on another environment.
Run the applicable final checks from step 2. Record any unavailable comparison or environment.

## 5. Prepare the pull request

Use the project's template and vocabulary. Explain the change, rationale, issue relationship and material
risks. Use a closing reference only when the change resolves the issue. Document compatibility and
rollback when relevant. Name changed generated outputs and their commands, verified baseline failures,
checks run and verification gaps. Distinguish end-to-end runs, simulations and static review. Keep private
material out of public text.

## 6. Follow up on each review round

- Check each current head and the revision actually reviewed. Inspect summaries, architecture findings,
  collapsed sections, suggestions, comments outside the diff and unresolved threads from every round,
  including outdated locations. A skipped or pending review gives no verdict.
- Trace each finding to the current implementation. Keep links to duplicates. Verify the reported failure
  and suggested remedy independently. For each item, give evidence of the fix, why it does not apply,
  or what remains unverified. Include the relevant commit when available.
- Repeat steps 2 through 5 for changes. Propagate fixes through dependent branches, including moved code.
  Verify the resulting heads, comparison links and PR claims. Track code status and thread status separately.
- When authorized, publish changes and answer each thread once with its evidence. Group findings that
  have no thread in one response in review order. Leave unresolved verification gaps open.

## 7. Generalize lessons when updating the skill

When a checklist update is in scope, extract the condition that made the defect possible, the guarantee
that failed and an observation that would distinguish a fix from a false positive. Strengthen an existing
check first. Add a class only when it catches a distinct failure.

Test the wording against a different language or architecture and a case where the guarantee does not
apply. If the rule needs the original product, library, event name or storage layout, rewrite it.
Keep useful implementation details in labeled examples. Avoid prescribing one fix for every project.
