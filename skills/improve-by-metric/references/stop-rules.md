# Stop rules for an improvement loop

Agree these before the first round and write them into the run. They do not change while the loop runs, and nobody is asked about them once it has started.

## Choosing the loop

| What you have | Loop | It ends when |
| --- | --- | --- |
| A number you can measure and a target for it | `improve-by-metric` | the number reaches the target |
| A real, named reference to compare against | `improve-by-reference` | a harsh critic picks ours over the reference, blind |
| Neither: quality that needs judgment | `improve-by-critics` | critical reviewers find nothing more to improve |

One run is one kind of loop. A goal with both a reference and a number runs as a `improve-by-reference` whose bar names the number too.

## The win condition

Each loop has its own, and only it means the work is done:

- `improve-by-metric`: the metric reaches the target, with the floor on attempts met and the invariants green.
- `improve-by-reference`: the critic picks ours in the blind comparison against the bar.
- `improve-by-critics`: every gate passes, no valid finding remains, and a clean independent audit finds nothing more.

## Optional limits

Off unless the user sets them. A limit can stop the loop. It can never declare the work won.

- **Rounds**: at most N rounds.
- **Time**: stop after a wall-clock duration.
- **Cost**: stop at a token or money ceiling.

Check the limits at the end of a round, so that a round is never cut in the middle and the best state is always whole.

## Optional plateau rule

Also off unless the user sets it. It stops a loop that no longer buys real improvement:

> Stop when N rounds in a row (3 unless the user says otherwise) each improve the result by less than X% (1% unless the user says otherwise) on every criterion that matters, and those rounds tried different kinds of change, not variations of one idea.

- Improvement is measured by whatever runs the loop: the frozen metric, or the same judge and the same comparison every round. For a judge that only picks a side, a round counts as no improvement when the judge still prefers the earlier best, or names no criterion on which the new one is better.
- A round that tries one more variation of an idea that already failed does not count. Change the kind of idea first: the rule is for a loop that tried to leave the plateau and could not.
- A gain smaller than the noise of the measurement is no gain.

## When a limit or the plateau rule stops the loop

Say so plainly: stopped by rule, not won. Report the best state reached and how to reproduce it, the gap that remains to the win condition, what the last rounds tried, and the best idea not yet tried. Keep the best state, never the last attempt.

## Never

- Relax the win condition, the bar, the target or the judge in order to finish.
- Invent a limit the user did not set.
- Count a stop by limit as a success.
