---
name: sharpen
description: Make a task or a skill deeper, not bigger, without rewriting it. Say what a top professional would do that it does not ask for, compare it with the best existing skills and tools, explain each difference and what adopting it would change, and propose improvements for the user to accept one by one. Use for /sharpen on a prompt, a plan or a skill. Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Sharpen

The user wants a deeper version of something, not a bigger one, and does not want to lose what already works. So this skill explains and proposes. It changes nothing until the user accepts a specific item.

## Sharpen a task or a prompt

Do four things:

1. Say what a top professional in this field would do here that the task does not ask for.
2. Name the rawest material they would start from, instead of what was already digested.
3. Name the specific methods and tools they would use.
4. Say what, other than you or the user, would show that the result is right.

Then show the sharpened version beside the original, and for each change say what it buys. Have it ask the agent to settle by experiment any choice an experiment can settle and to recommend from what it observed, and leave product or preference choices to the user. Use the sharpened version only when the user accepts it.

## Sharpen a skill

1. **Read the skill in full**, with its references and scripts. Say in your own words what it is for, and list what it does well: the behaviors the user relies on. These are protected.
2. **Answer the four questions above** about the job the skill does.
3. **Look for the best existing work** on the same job with `existing-solutions-scout`: other skills, tools and documented methods. Read the best two to four in full.
4. **Compare.** One row per aspect that differs:

   | Aspect | This skill | The best found | What adopting it would change | Risk to what works today |
   | --- | --- | --- | --- | --- |

5. **Propose improvements**, as a numbered list, ordered by what each gives back against the effort it takes. For each:
   - the exact passage it touches, quoted, and the proposed wording;
   - why, and what the user would notice;
   - whether it is a **safe addition** or it **changes behavior**, and which current behavior could change;
   - how to check that nothing regressed.
6. **Give your recommendation.** Say which proposals you would apply, and which one first, with the reason. Say which you would leave out even though the best existing work does them, and why they do not fit this skill.
7. **Stop and wait.** Do not edit the skill.

After the user picks:

- Apply only the accepted items, each as the smallest edit that carries it. Leave every other passage exactly as it is: no restructuring, no rewording, no reformatting.
- Show the diff.
- Check that the skill is still valid: its frontmatter, the files it references, its scripts.
- Edit the source the user maintains, never an installed copy. One canonical file: no `_v2`, no copy kept "for safety". The repository's history is the backup.

**Reply**, in the language the user is writing in: what the skill or task does well, the comparison, the numbered proposals, your recommendation, and nothing changed yet. Proposed wording for a skill stays in the skill's own language.
