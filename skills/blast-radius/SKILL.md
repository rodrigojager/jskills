---
name: blast-radius
description: Find what a change could break somewhere else, beyond its diff, and prove the one fact it is safe because of by running real code instead of writing it up. Use before a delivery is approved for merge, before changing shared code, a dependency, a schema, a configuration or a public interface, and for "blast radius of X", "what could this break", or a small diff you do not trust yet.
---

# Blast radius

Find what a change breaks somewhere else, before it lands, so that new code does not break what worked.

Companion to `how` and `why`. `how` tells you what the code does. `why` tells you why it is shaped that way. Blast radius tells you what it breaks somewhere else.

Listing the callers is not the job. Anyone can search for those in a second. The job is the breakage a search will not show you.

## Don't trust your own writeup

A blast-radius writeup that sounds right is worthless. It reads as convincing whether or not it is true. So do not hand back the writeup alone. Find the one or two facts the whole thing depends on and prove them by running code.

### How sure are you

For each fact the change's safety depends on, get it as far down this list as is cheap, and say where it stopped.

1. You said so. Worthless on its own.
2. You pointed at the line. A real `file:line`, or the library's own source.
3. You showed the bad case can't happen. You walked the failure step by step and it doesn't reach.
4. You ran it. A script or test that calls the real code and fails loud if you're wrong.
5. You reproduced it in the running app.

Step 4 is usually one small script that imports the same library the app ships and calls the exact function you're worried about.

## Steps

1. **Read the change.** The diff, the symbols it adds, changes and deletes, and what it now does differently, including the part the diff doesn't spell out. Read the commits and, when there is one, the pull request.
2. **Find the one fact it's safe because of.** Most changes that look risky are safe because of a single fact, like "this call only drops cache entries that are already dead and does nothing else". Find that fact. If it holds, most risky cases are cleared at once. Spend your time here, not on a long list of maybes.
3. **Look where search stops.** Read the source of the library you call, and check its pinned version and any local patch. Work out when things run: async ordering, teardown, the framework's lifecycle. Follow what a symbol search misses: the JSON an API returns, a database column, a wire format, a file another program reads, another language reading the same bytes, a configuration key, an environment variable, a feature flag, code three hops downstream, a scheduled job, a document or a script that names the thing you renamed.
4. **Be honest about each risk.** Give it a real chance of happening and a real cost if it does. Keep the risks you confirmed. List the ones you checked and cleared separately. Cite a real `file:line`. A search that finds nothing is still an answer. Never make up a caller or an API.
5. **Prove the one fact.** Write a script or test that runs the real code, run it, and paste what happened. Keep the script in a scratch folder (in a jproject container, `_work/00-tmp/`). Move it to the project's tools or tests only when it is worth rerunning.
6. **For a big or wide change**, ask more than one model the same question (`arena`) and merge the answers. Different models catch different real bugs.

## What to hand back

- **What it does.** What changed, including the part that isn't obvious.
- **The one fact it's safe because of.** State it, say which step of the list you got it to, and show the proof. If you couldn't prove it, write `unproven`.
- **Risks.** Each names how it breaks, the `file:line`, how likely and how bad, and how to check. Paste the proof for the ones that matter.
- **Cleared.** What you checked and why it's fine.
- **Before you merge.** The cheapest test or reproduction that catches the real bug, including the script you wrote.

Write it plainly, cite real code, and strip anything private before it goes anywhere public.

**Reply:** the writeup above, with the one safety fact either proven or marked unproven.
