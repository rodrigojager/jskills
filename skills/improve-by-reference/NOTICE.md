# Source and license

This skill is the Gauntlet Loop skill by Jay E at [RoboNuggets](https://github.com/robonuggets/gauntlet-loop), used under the [Creative Commons Attribution 4.0 International license](https://creativecommons.org/licenses/by/4.0/) (CC BY 4.0). The gauntlet loop technique is Matt Shumer's: he wrote the [original prompt](https://github.com/mshumer/Claude-of-Duty/blob/main/prompt.md) and named the loop.

Unlike the rest of this collection, which is under the MIT License, `SKILL.md` in this folder stays under CC BY 4.0.

## Changes from the original

- The skill is named `improve-by-reference` here, so that its name says which criterion the loop pursues. The method keeps its name, the Gauntlet Loop.

- The rule on budgets now also covers a limit on rounds or time and a plateau rule, each added to the prompt only when the user asks for it, with the instruction to report a stop by limit as a stop and not as a win.
- A line was added for vetting the measurable half of a bar.
- "Named exit after N rounds" under "What breaks a gauntlet loop" became "An exit nobody asked for", so that a limit the user set before the run is allowed.
- The section "When another loop fits better" and the file `references/stop-rules.md` were added.
