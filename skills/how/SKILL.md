---
name: how
description: Explain how something works as a visual, step-by-step page. An animated flow diagram builds up one part at a time, with plain-language narration, one concrete example followed through the system, and the files where each step lives. Use for "how does X work", walkthroughs before changing something, and placement or ownership questions ("where should this live", "which module owns this"). Use why for motivation. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# How

Answer "how does X work?" so that someone who has never seen this part of the system can follow it. The answer is a page they can step through, not a wall of text.

If the scope is ambiguous, state your reading of it and go on. The user can redirect.

## 1. Explore

Read the code, read-only. For a large area, give the exploration to one fresh subagent (the `standard` model alias, which resolves as the `jmode` skill describes) with this brief, and keep only its result:

> Explain how <X> works to a capable person who does not know this area. Follow one concrete case from the moment it starts to the moment it ends. Report: the parts involved and what each is responsible for, in the project's own words; the path of the case through them, step by step, with what is sent at each hop; which part owns which state; where each step lives (`file:line`); and the things that surprise people. Facts from the code only. Mark anything you inferred. You have read-only access.

Then check the parts the explanation rests on yourself: open the lines it cites.

## 2. Build the page

Copy [assets/explainer.html](assets/explainer.html) and replace only its `EXPLAINER` data. The comment above the data documents every field. The renderer below it stays as it is.

- **One concrete case, followed end to end.** A real request, click or file with real names and values ("Ana buys two tickets with a saved card"), not "a user performs an action".
- **Each step adds one part.** A step reveals one new node or arrow and says, in one to three short sentences, what happens there and why it matters. The reader watches the system assemble. Five to twelve steps.
- **The reader's language.** The page is for the person, so write every text in the language they are writing in, set `lang`, and translate the page's controls through `labels` (for Brazilian Portuguese: back "← Voltar", next "Próximo →", play "▶ Reproduzir", pause "❚❚ Pausar", all "Visão geral", step "Passo {n} de {total}", keys "Teclas: ← → para mover, Home e End para saltar, Espaço para reproduzir."). Names of files, functions and commands stay as they are in the code.
- **Plain words.** Explain each technical term the first time it appears, in a few words. Use the project's own names for things.
- **Nodes are who or what, arrows are what is sent.** Node labels have four words at most. Use the lanes for where things run (browser, server, outside services) and `kind` for people, stored data and things that are not ours.
- **Say where it lives.** Every step lists its `file:line` under `where`. Add a few lines of real code under `code` only when the code is the explanation.
- **Notes under the diagram**: where things live, the gotchas, the terms.
- **Keep the grid small**: four columns and four lanes at most. A bigger subject is an overview page plus one page per part, linked from the notes. Never one crowded diagram.

For a placement or ownership question ("where should this live?"), the page shows the owners and what each one is responsible for, and the last step says where the new thing belongs and why.

## 3. Check and deliver

- Save the page. In a jproject container: `_work/10-docs/_render/how-<topic>.html`. Elsewhere: the session's scratch folder, or where the user says.
- Check it: `python <skill>/scripts/check_explainer.py <page> --shots <folder>` opens it in a headless browser, walks every step, and reports data problems, steps that highlight nothing, overlapping labels and a diagram shrunk too far. Look at the screenshots it saves. Without Playwright, open the page and step through it by hand.
- Fix what it reports. Move a node to a free cell before reaching for `bend`.

**Reply**, in the language the user is writing in: three to five plain sentences with the main point, then the link to the page. Mention what you could not confirm from the code.
