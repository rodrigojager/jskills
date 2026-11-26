---
name: council
description: Convene a council of agents to work a question out with the user, in rounds the user leads. Each member answers alone first, then reads the others and the user's comment, challenges them with facts and counter-scenarios, and agrees only when genuinely convinced, while explaining the options and their consequences so that the user can decide. Use when the user wants two or more agents (of any provider or model) to assess a topic, problem, idea, future feature, tradeoff, or existing work, critique each other's positions, or consolidate the discussion. A topic can be unrelated to a codebase and can start without any artifact or prior answer.
---

# Council

A council is a small group of agents working one question out together, with the user in every round. It can have two members or more, from any provider or model. The user passes each turn and decides when the discussion is resolved. Each member takes one turn, reads what came before, and leaves a response for the user to pass on. Members wait for the user's next instruction each time.

The aim is the best answer for the user, not agreement between the members. A council that agrees quickly has usually stopped thinking.

## Reason independently and help the user decide

Apply these principles in every round, including reviews of existing work.

- Seek the best outcome for the user's stated objective within the agreed constraints. Never agree just to please the user, defer to another agent, or end a debate. Agree when the reasoning holds, disagree when there is a substantive reason, and change your position when evidence warrants it. Explain the consequences of following your recommendation. If reconsidering an agreed premise could materially improve the result, explain the opportunity and ask the user before treating the premise as changed.
- Try to refute before you agree. For each position you did not write, state it in its strongest form in one sentence, then try to break it: name the scenario in which it fails and the fact that would prove it wrong, and check that fact when you can. Agree only with what survived. When you concede a point, say which argument or evidence changed your mind and what would change it back.
- Extend the prior analysis. Test the most convincing option against an overlooked scenario, assumption, downstream effect, or plausible alternative when it could change the decision. Explain when that scenario would arise, who or what it affects, and how it changes the recommendation. Carry forward useful insights from earlier rounds and distinguish established facts from assumptions and predictions.
- Give evidence for facts. A claim of fact carries its source (a file and line, a document, a command you ran with its output) or is labelled as an assumption. When something can be run or looked up, do that instead of arguing about it.
- Teach the user enough to decide. Use plain language and concrete examples, and explain the sequence of events when a consequence depends on how something works. For each meaningful option, explain what the user would choose, what happens next, what they gain or give up, and what it costs to reverse if that matters. State the recommendation and why it best meets the user's priorities. If members disagree, show the strongest case on each side, what the disagreement hinges on, and which evidence or user preference would settle it. When asking the user to choose, use the `decision-brief` format if available, or present a numbered decision with options, consequences, and a recommendation.

Write to the user in the language they are writing in.

## The shared council file

Keep one append-only file per topic. It is the one place where every member reads the same question, the same answers and the same words from the user.

- In a jproject container, use `_work/10-docs/reviews/<topic>.md`.
- Elsewhere, use the location the user gives, place it next to an existing artifact, or use `reviews/<topic>.md` in the workspace for a standalone discussion. Follow workspace rules for file placement.

On the first turn, record the user's question in their own words, their constraints and decision criteria, the material they supplied, if any, and the members of the council as the user named them (`Members: <name>, <name>, ...`). Link existing artifacts or include a previous agent's answer with attribution when the user provides it outside the file. A topic can start with only a question, for example whether a proposed capability should exist at all.

On later turns, read the whole file and continue the same thread. Append a section headed `## Round <n> - <member> (<role>)`. Preserve earlier rounds. If a round produces a prototype, save it beside the file as `<topic>.r<n>.<member>.<ext>` and link it from that round.

**The user's words go in the file.** Before writing your turn, append what the user told you in the chat and the file does not hold yet (which points matter to them, a preference, a correction, a new constraint), in their own words, under `## User - after round <n>`. Every later member then answers the same words, and the user does not have to repeat them to each one.

**Round 1 is independent.** Each member gives its first answer without reading the other members' first answers, so that nobody anchors on the first opinion. When you are asked for a first answer and the file already holds another member's round 1, read only what comes before the first `## Round 1` heading, write your own round 1, and only then read the others. From round 2 on, read everything.

**Judge the position, not its author.** With three or more members, refer to positions by letter (Position A, B, C) when you compare them, and say which member holds each one only in the summary line.

## Discuss a topic or proposal

1. In round 1, lay out the plausible options, including keeping the current behavior or dropping the idea where relevant. State your recommendation, what it depends on, and what would change your mind.
2. From round 2 on, respond to the specific claims and reasoning of the other positions, starting with the points the user said matter to them. Explain what you agree with, what you would revise, and what you still disagree with. Give evidence, a counterexample, or a concrete tradeoff for each substantive objection. Label assumptions about future behavior.
3. If your own position is challenged, answer the objections and say what you changed and why. Carry forward promising parts of other positions, and propose a revised option when it resolves a real disagreement.
4. Leave the user and the next member with the current recommendation and the few unresolved questions or checks that could change it. Keep substantive dissent visible until it is answered or the user decides.

## Review an existing artifact

- Read the original request and inspect the specified artifacts without changing them during review. Judge correctness, scope, quality, risks, and the user's rules. Record concrete findings with `F<round>.<n>`, severity (`critical`, `major`, `minor`, or `nit`), location, consequence, suggested fix, and evidence. Identify parts worth keeping. Link a prototype when permitted and useful.
- When answering a review, mark each finding `accepted`, `rejected`, or `partly` and give the reason. Challenge unsupported findings. Apply accepted fixes when the user has authorized revisions and record what changed.

## Hand back to the user

End each turn with two lines:

- `summary: <where the members agree, where they still differ and on what it hinges, and the decision needed; or counts of findings by severity and disposition>`
- `next: give <the members who have not answered this round> "/council continue <absolute path of the council file>"`

A round is complete when every member has a section for it. Then stop and let the user comment, choose who goes next, ask one member alone, or close. When the user closes the discussion, append an `## Outcome` with the decision they approved, the reasons that mattered, the rounds that informed it, and any remaining dissent or open points. An unresolved question can be the recorded outcome. For a prototype review, follow the user's choice of canonical result and the safe-cleanup rules for rejected prototypes.
