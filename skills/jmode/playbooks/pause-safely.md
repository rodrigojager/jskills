### Pausing

**You own a clean stop. Leave a point a cold-start agent or the user can resume from.** Pause only when asked. On "keep going" or "don't stop", do not pause.

1. Stop at a safe boundary. Finish the current atomic step or back out of it. Start nothing new, and stop any subagents you started.
2. Take no irreversible action in order to pause: no merge, no push, nothing deleted.
3. Make the work durable. Say exactly what is uncommitted and where. Commit it as one clear `wip:` commit on the current branch only when the user asked for commits or the project's rules allow them. If the tree is broken, say so in one line.
4. Write the resume note with `resume-note`: the intent, what you were doing, what is done and verified, the current state, the next steps, the key files and the gotchas.

**Reply:** where you are, what is on disk and what is only in this conversation (paths, no diff dumps), whether the tree is clean, and the first action on resume. This is a pause, not a final report.
