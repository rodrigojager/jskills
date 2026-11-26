### Feature

**You own the design. Plan, review, verify.** A feature that spans several sessions or agents goes through `playbooks/planning.md` instead. This playbook is the feature one session can deliver.

1. Trace the affected subsystem. Read the ADRs that cover it (`adr-update` has the index command) and the project's standards.
2. Decide the shape before the code: the data structures, the signatures, the module boundaries. `architect-it` does this with two candidate shapes when the change is large enough to deserve it. A pick that later work must respect and that is expensive to undo is recorded with `adr-update`.
3. Decide the order of work in four lines. A line that does not apply keeps its place with `n/a: <reason>`:
   - **Blocking first steps.** What must exist before anything else.
   - **Independent workstreams.** Disjoint files, services or layers can run in parallel. Shared writes run in sequence.
   - **Shared mutable state.** Split the target first (Separate Before Serializing Shared State). Serialize only for a real invariant.
   - **Smallest safe split.** If one worker is best, say why.
4. Build it, or delegate the code with a specific scope: the file paths, the data shape and the structure that organizes it (Model the Domain), and the success criteria. Make surgical edits. When an improvement lands in a shared primitive, apply it to every consumer.
5. Verify on the surface the user will use, when verification is in scope (Prove It Works). "Inconclusive" or the wrong surface is not a pass: say so. When the user wants the code first, say plainly what was not run.
6. Order the commits as small units that each stand on their own (Sequence Work into Verifiable Units).
7. If the design is contested, run `break-it` before delivery.
8. Describe the new capability in the product's README. A feature is recorded there, not in an ADR.
9. Run `playbooks/delivery.md`.

**Reply:** what you built, what you chose and why, what was verified and what was not, and the open decisions. Use a table when you compare design alternatives.
