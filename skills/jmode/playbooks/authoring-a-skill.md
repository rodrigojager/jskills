### Writing or changing a skill

**You own the skill's voice, and you protect what already works.**

**A new skill**

1. Check that it does not exist yet: `existing-solutions-scout`.
2. Write it. The frontmatter has `name` (the folder's name) and a `description` that says what the skill does and when to use it, because the description is all an agent sees before it loads the skill. Never lock a skill (`disable-model-invocation`, or `allow_implicit_invocation: false` for Codex): a locked skill cannot be opened even when the user asks for it. To keep agents from starting it on their own, say so in the description, as the skills of this pack do. Keep only prose that changes a decision. Tell the reader to do the thing, and explain only when the rule is confusing without a reason. Point at structural sources (types, READMEs, configuration) instead of restating them, and delegate to other skills by name.
3. Encode what can be encoded (Encode Lessons in Structure): a step that must come out the same every time is a script inside the skill, not a paragraph.
4. Validate: every referenced file exists, the links to other skills resolve, and the scripts run. Try the skill once on a real case, as a reader who has never seen your work.
5. Put it where it belongs. A skill only one project needs lives in that project's `.agents/skills/`. A general one goes to the user's skills repository, and installing it for several agents is a separate, explicit step.

**An existing skill**

Never rewrite a skill the user relies on. Run `sharpen` on it: it explains each difference from what the best professionals and the best existing skills do, and proposes improvements one by one. Apply only the items the user accepts, as minimal edits that leave untouched passages exactly as they are, and show the diff. A lesson from a session reaches a skill the same way, through `learn-from-session`.

When in doubt, delete. A workflow you keep hitting that no skill captures is a proposal for a new skill, not a paragraph added to an unrelated one.

**Reply:** what the skill does, the key design decisions, and how you validated it.
