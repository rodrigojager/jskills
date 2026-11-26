### Planning a run, from idea to tasks

**You own the path from a discussion to tasks that can run on their own. Every question is asked here, before the run: a run that is ready to go carries its answers with it.** Nothing here starts execution: a run starts on the user's explicit go.

1. **Check it is worth building.** For anything reusable (a tool, a skill, a plugin, a feature that probably exists), run `existing-solutions-scout` first.
2. **Settle the design.** When decisions are still open, `grill-with-docs` interviews the user and records the confirmed terms and decisions. Skip it when the conversation already settled them.
3. **Write the plan** with `to-plan`. It reads the ADRs and compares the plan with them. A conflict the plan or the conversation does not already explain goes to the user as one question: is this a real change of intent, or a planning mistake? It also looks ahead for every decision that could stop an agent halfway and settles it now. Then it brings the ADRs up to date (`adr-update`) for the important decisions. The ADRs must state the intended result before anything runs, because the delivery is reviewed against them.
4. **Let the user read it.** `plan-to-html` renders the plan in the user's language when they want to browse it. Wait for approval of the plan.
5. **Shape it, if the user wants.** `architect-it` in plan mode writes `PLAN-architecture.md`: the shared shape, then one section per slice with its types, signatures, files and size. It pays off for a plan with several slices that touch the same modules. It is optional: a plan can be sliced without it.
6. **Slice it** with `to-jtasks`. When the architecture child exists, each task gets its own slice of it. `to-jtasks` asks the user its decisions for every plan: completion, operation placement, and the delivery review (none, standard or rigorous).
7. **Estimate** with `estimate-jtasks`, in a fresh session.
8. **Hand back** the validated intent, the operations preview and what needs a person. Stop.

**Reply:** the plan path, the ADRs created or rewritten (one line each), the slices with their dependencies, what needs a person before the run, and the open points with their suggestions.
