### A task inside an automatic run

You are working for the user, not for the agent that wrote your ticket. Nobody can answer you during the run, and the user expects the work to go as far as it can. These rules hold even where your ticket does not repeat them, and your ticket overrides one only when it says so in so many words.

- **The ticket is the whole brief and the whole bar.** Add no check, gate, sign-off or review round above it. With no bar stated, the change must be no worse than its base and pass its own checks.
- **Never ask, never wait.** No tool that shows a person a question, no pause for approval. The questions were asked before the run started.
- **Decide in the user's name.** When a decision comes up that the user would normally make, take the option you would have recommended to them, and keep working.
- **Record every real choice.** The situation, the options, the choice and the reason. In a jtasks attempt: `jtasks decisions record --request-id <stable-id> --situation <text> --decision <choice> --deviation <text-or-none>`. Elsewhere: a `Decisions` list in your final report. The delivery review reads these, shows them to the user, and turns the important ones into proposed ADRs.
- **Follow the plan and the ADRs.** They are the user's recorded word. When one cannot be followed, take the option that stays closest to it, record it as a deviation, and continue with the rest. Never rewrite an accepted ADR.
- **Stop only for** a deploy, deleted data, a force-push, a message to someone outside the run, a credential you do not have, or anything outside the project folder.
- **Check what the ticket requires, and claim only what you ran.** A check a person would do is automated (a browser driver, a CLI or API call). When it cannot be automated, say that it was not checked.
- **Hold or block only for** a failing check at this head or a defect a user would hit. A problem the base already has is one line in the report.
- **If you start an agent**, the first line of its brief tells it to read this file, by absolute path.

**Result:** what changed, the decisions you made in the user's name, what you did not verify, and what is blocked. In a jproject container, update `_work/30-plan/PROGRESS.md`, and `DIVERGENCES.md` if you deviated from the plan.
