---
name: improve-codebase-architecture
description: Scan a codebase for deepening opportunities (shallow modules that could become deep ones), present them as a visual HTML report with before and after diagrams, then work through the one the user picks. Use for /improve-codebase-architecture, "find architectural friction", "what should we refactor", and to make a codebase easier to test and to navigate. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Improve codebase architecture

Surface architectural friction and propose **deepening opportunities**: refactors that turn shallow modules into deep ones. The aim is testability and code that agents and people can navigate.

This skill is informed by the project's domain model and built on a shared design vocabulary:

- Read the `codebase-design` skill for the architecture vocabulary (**module**, **interface**, **depth**, **seam**, **adapter**, **leverage**, **locality**) and its principles (the deletion test, "the interface is the test surface", "one adapter means a hypothetical seam, two a real one"). Use these terms exactly in every suggestion, and do not drift into "component", "service", "API" or "boundary".
- The project's glossary gives names to good seams. Its ADRs record decisions this skill does not reopen. In a jproject container they are `_work/10-docs/GLOSSARY.md` and `_work/10-docs/adr/`.
- The project's standards (`code-standards`) say how code here is named and organized.

## 1. Explore

**Scope before you scan.** Deepening a module pays off by making future changes to it easier, so weigh the parts of the codebase that changed recently. Decide where to look before you look:

- If the user named a direction (a module, a subsystem, a pain point), take it.
- Otherwise, walk back a good stretch of the commit history (`git log --oneline --stat`) to find the hot spots, the files and areas that keep coming up, and let those pull your attention first. If the changes are scattered with no clear hot spot, widen the net.

Read the glossary and the ADRs of the area first (`python <adr-update skill>/scripts/adr.py index <adr-dir>` lists the ADRs).

Then give the walk through the codebase to a subagent with a fresh context. Do not follow rigid heuristics. Explore and note where there is friction:

- Where does understanding one concept require bouncing between many small modules?
- Where are modules **shallow**, with an interface nearly as complex as the implementation?
- Where were pure functions extracted only for testability, while the real bugs hide in how they are called (no **locality**)?
- Where do tightly coupled modules leak across their seams?
- Which parts are untested, or hard to test through their current interface?

Apply the **deletion test** to anything you suspect is shallow: would deleting it concentrate complexity, or only move it? "It concentrates" is the signal you want.

## 2. Present the candidates as an HTML report

Write one self-contained HTML file and give the user its absolute path. In a jproject container: `_work/10-docs/_render/architecture-review.html`, replaced on each run. Elsewhere: the operating system's temp folder, so nothing lands in the repository.

The report is for the person: write its text in the language the user is writing in, and keep the names of modules, files and architecture terms as they are. It uses Tailwind and Mermaid from their CDNs. Use Mermaid when the relationships are graph-shaped (call graphs, dependencies, sequences), and hand-built divs or inline SVG for the more editorial visuals. Each candidate gets a **before and after picture**. Be visual.

Each candidate is a card with:

- **Files**: the files and modules involved.
- **Problem**: why the current architecture causes friction.
- **Solution**: what would change, in plain English.
- **Benefits**: in terms of locality and leverage, and how the tests would improve.
- **Before / After diagram**: side by side, showing the shallowness and the deepening.
- **Recommendation strength**: `Strong`, `Worth exploring` or `Speculative`, as a badge.

End the report with a **Top recommendation**: the candidate to take first and why. Order the candidates by what they give back against what they cost (the least effort for the most improvement first).

**Use the glossary's vocabulary for the domain and `codebase-design`'s for the architecture.** If the glossary defines "Order", write "the Order intake module", not "the FooBarHandler" and not "the Order service".

**ADR conflicts.** If a candidate contradicts an ADR, show it only when the friction is real enough to justify reopening the decision, and mark it clearly in the card ("contradicts ADR-0007, worth reopening because ..."). Do not list every refactor an ADR rules out.

See [HTML-REPORT.md](HTML-REPORT.md) for the HTML scaffold, the diagram patterns and the styling.

Do not propose interfaces yet. After the file is written, ask the user which candidate to explore.

## 3. Work through the pick

Once the user picks a candidate, interview them about it with `grill-with-docs`: the constraints, the dependencies, the shape of the deepened module, what sits behind the seam, which tests survive.

Record things as they settle:

- **A deepened module named after a concept the glossary lacks**: add the term.
- **A fuzzy term made sharp during the conversation**: update the glossary.
- **The shape the user settles on**: when it changes the architecture in a way later work must respect, it is an ADR. Record it with `adr-update`, with the shapes not chosen under `Decided against`. A local reshaping of one module needs none.
- **A candidate the user rejects for a reason that will matter again**: record it with `adr-update` as a `Decided against` entry in the ADR of that subject, so that the next review does not suggest it again. Skip reasons that expire ("not worth it right now").
- **Alternative interfaces for the deepened module**: use the design-it-twice pattern of `codebase-design`.

The refactor itself follows `jmode`'s refactoring playbook, or goes through `to-plan` when it is large.
