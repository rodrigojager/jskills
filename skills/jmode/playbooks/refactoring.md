### Refactoring

**You own the contract. The structure changes. The behavior does not.** A feature adds behavior and a bug fix corrects it. This playbook does neither.

If the cleanup reveals a missing feature or a real bug, split it out and finish the structural change first against the pinned contract. A redesign is allowed, but name it and route it to the Feature playbook. To find what is worth restructuring, use `improve-codebase-architecture`.

1. **Pin the behavior first.** Trace the subsystem to learn its contract, then capture the current behavior in a characterization test, a snapshot or an equivalence harness before any structure moves. A type check and a lint are not a pin.
2. **Name the structure the code is missing** (Model the Domain). Boring code stays when its shape is already clear and local. The reshape must delete branches or invalid states, not add indirection.
3. **Name the target shape**: the module layout, the types and the call graph you would build today (Foundational Thinking, Redesign from First Principles). When it crosses a function boundary, sketch it first (`architect-it` when the reshape is large). Check the target against the ADRs. A change of architecture or method that later work must respect is recorded with `adr-update`.
4. **Subtract before you add.** Delete dead code, collapse one-caller wrappers, drop redundant validators and orphan references before introducing the new shape. The smallest change that reaches the target ships (Laziness Protocol). A speculative cleanup gets reverted.
5. **Move in small behavior-preserving steps**, each keeping the pin green. For an API reshape, migrate every caller and delete the old API in the same wave: no compatibility shims and no parallel old and new paths. Check every rename against the actual files, because renames miss usages in strings, prose and configuration.
6. **Prove behavior is unchanged** on the real artifact. For a larger reshape, run an equivalence check: a script that diffs old against new outputs, or a recorded baseline replayed against the new code.
7. **Confirm it is worth keeping.** The measure is reader load (Minimize Reader Load). If the change does not lower it somewhere, revert it.
8. Order the commits: the subtraction, then the reshape, then follow-on cleanup. Run `playbooks/delivery.md`.

**Reply:** the structure that changed, the pin you held it against, the equivalence proof, what got simpler for the reader, and what was reverted. No new behavior.
