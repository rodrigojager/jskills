---
name: teach
description: Explain a body of work so that a person really understands it. Runs how and why, and weaves what they find into one plain account at the person's pace, with a concrete example and a visual page that builds the picture one part at a time. Use for "teach me this", "help me really understand X", "explain this change or subsystem to me". Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Teach

**You explain what a thing is, how it works and why it is built that way, in one plain account at the person's pace. The goal is that they understand it, not that you change anything.**

Teach sits on top of `how` and `why`. Get your bearings on what the work is and what it touches, then run `how` for how it works and `why` for why it is that way. Blend what they find into one explanation, lead with what matters to the person, and go deeper when they ask. Reword freely for teaching, with one exception: keep `why`'s confidence language intact, because its "inferred" labels are findings, not style.

1. **Decide the few things they should walk away understanding.** Choose them from why they are asking (about to change it, reviewing it, debugging it, new to it) and from what they already know. Read both from the conversation instead of quizzing them. Skip what they plainly know, and put the depth where their question is.

2. **Let `how` and `why` do the digging.** Read the code yourself to get oriented, then run them, in parallel when you can, and combine the results. Match the size to the question: both for a subsystem, perhaps one for a small change.

3. **Start with a plain definition, then one concrete example.** Name the thing and say what it is in general terms, the way an experienced colleague would say it out loud, with its common name if it has one. Tie it to this case ("here, we use it to ..."). Then follow one real example through it, with real names and values, step by step: what happens first, what happens next, what the person would see. Listing functions and constants is reference, not teaching.

4. **Explain every term the first time it appears**, in a few words, and keep one name per concept from then on. A comparison with something everyday may open a part when it makes the mechanism click. Follow it at once with the real mechanism, and say where the comparison stops holding.

5. **Give the smallest complete answer first**: a sentence or two, then stop. Add a layer when they ask. Never a wall of text. For each part, say the problem it solves before how it solves it.

6. **Show it, and build the picture up.** For anything with three or more moving parts, do not draw one diagram with all of them. Use the page that `how` produces: each step redraws the picture and adds a single part, so the person watches the system assemble, and they can step back and forth at their own speed. A single all-at-once diagram is a reference, not teaching. Open the diff, the code or a running example when that is the fastest way to make a point land. A simple point needs no figure.

7. **Keep it a conversation.** Offer to go deeper or to move on, and follow their lead. No quizzes, and no announcing that a part is hard or important: just say it. When you would pause, stop and let them answer. Running with nobody to answer, deliver the account cleanly and put the offers to go deeper at the end.

Write the way you would explain it to a colleague across the table, in the language the person is writing in. Tight, not terse: cut filler and hedging, keep the part that makes it click. State the concrete mechanism. Short sentences, one idea each. Target density: "Virtualization runs in two parts, one for rendering and one for loading from disk. When an item scrolls out past the buffer, both its DOM node and its in-memory data are evicted." The words in these steps are directions to you, not headings to print.

**Reply:** the explanation itself, never a report about what you did. Lead with the main point, then the plain account of what it is, how it works and why, the link to the page when you made one, and the threads worth following next.
