### Picking up earlier work

**You own the resume point. Read the trail, don't redo it.**

1. **Find the trail.** The resume note first (in a jproject container, `_work/40-handoff/<workstream>.md`), then `_work/30-plan/PROGRESS.md` and `DIVERGENCES.md`, the plan, and the run state (`jtasks watch` or the dashboard for a jtasks run). A long transcript is read by a subagent that returns a short timeline.
2. **Reconstruct the state.** The branch, what already landed (`git log`, `git diff` against the base), the open tasks and the decisions made (the ADRs and `jtasks decisions list`). The trail is authoritative input: resist the urge to re-derive it.
3. **Compare done against pending** and name the resume point. Do not rerun finished work "to be sure".
4. **Check that the note still matches the repository**: the head commit, a clean or dirty tree, the branch it names. When they disagree, say what differs and trust the repository.
5. **Route the rest** to the matching playbook: continue the work, finish a delivery, or review a result.
6. Before building on an inherited claim that something works, verify it on the real artifact. A passing self-report is not the proof.

**Reply:** where the earlier work stopped, what you inherited and what (if anything) you redid, the resume point, and the next action.
