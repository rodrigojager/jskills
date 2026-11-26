---
name: prototype
description: Compare two or three throwaway UI or UX variants before committing to one. The variants are structurally different, show the same real content at realistic volume, sit behind one switcher, and are judged by the same task. Use for a UI or UX decision with no precedent in the project, and for "show me options", "prototype this screen", "what should this look like".
---

# Prototype

A prototype is throwaway work that answers one design question. Its value is in finding out, while each option is still cheap, which one survives real content.

Use it for decisions about what the user sees and does: a layout, an interaction, how dense a list is, how findings are grouped. A technical choice with no visible side is settled by `architect-it` and recorded as a decision, not prototyped, unless the user asks.

## 1. State the question

One line: what is being decided, and the task every variant will be judged by. For a screen that shows why a check failed, the task could be "what do I fix first?".

No question means no prototype. When the direction is open, gather references first (prior art, a few themes and layouts) and let the user pick directions.

## 2. Draft the variants

- **Two or three**, five at most. More is noise.
- **Structurally different**: another layout, another hierarchy of information, another primary action. Three card grids in other colors are wallpaper. For the failed-check screen: a table per file, a list per broken rule, a view grouped by tool.
- **The same real content in each.** Use the project's data or a realistic copy of it, never lorem ipsum.
- **At realistic volume.** Render each variant with a small data set and with a large one. An option that looks good with five findings can be impossible to navigate with two hundred.
- Share little between variants. A shared header is fine. A shared layout defeats the point.

## 3. Build them behind one switcher

- **On the real page** (preferred when the app exists): the variants render on the existing route, chosen by a `?variant=` parameter, with the real header, navigation and data around them. A variant judged in a vacuum always looks fine. This code lives on a throwaway branch of the product and is never merged.
- **As standalone mocks** (when there is no page to host them): one self-contained HTML file per variant plus a switcher page. In a jproject container they go to `_work/20-design/mock-html/_variants/<artifact>/`. Elsewhere, ask where, or use a scratch folder.

The switcher is a small bar fixed at the bottom of the screen: previous, the current variant's label, next. The arrow keys also cycle, except while a text field has focus. It updates the URL so a variant can be reloaded and shared, it looks unlike the design being judged, and it never ships in a production build.

Throwaway rules: no tests, no persistence, no abstractions, no error handling beyond what makes it run. Variants are read-only: point an action at a stub.

## 4. Look at them

Open every variant and drive the main interaction. Take a screenshot of each at a desktop and a mobile width, with the small and the large data set (in a jproject container, `_work/20-design/previews/`). Then answer the task in each variant and write down what happened: how many steps, what was hard to find, what broke at volume.

## 5. Present

Show the variants with `decision-brief` (a screenshot or an embedded page per option): what each one is, what it is good and bad at with the evidence from step 4, and your recommendation. Say plainly that the code is throwaway. The usual answer is a mix ("the header of B with the list of C"): that mix is the design.

## 6. After the user picks

- Build the winner properly, as a feature. Prototype code was written without tests or error handling, so it is rewritten, not promoted.
- Delete the losing variants and the switcher at once. In a jproject container, the `_variants/<artifact>/` folder goes as soon as the user consolidates.
- Record the decision where the project keeps its design choices (the plan's Decisions, the design notes): the interaction that was chosen and why, and why each other variant lost. It becomes an ADR (`adr-update`) only when it sets a pattern the rest of the product must follow and that would be expensive to change.

**Reply**, in the language the user is writing in: the question, the variants and where they are, the evidence, the trade-offs and your recommendation.
