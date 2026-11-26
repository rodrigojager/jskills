# Build the Lever

When the work isn't trivial, build the tool that does it (a codemod, script, generator, or rerunnable check) instead of doing it by hand. The bar is triviality, not repetition. Skip the tool only for a couple of obvious edits.

- Do the first unit by hand, then build the tool and prove it by rerunning it on that unit. Make it safe to rerun.
- A deterministic tool beats fan-out. When you do fan out, write the recipe, the verification contract, and the fences as one skill the delegates read and cannot edit.
- Applying this produces a file. No script, codemod, generator, or delegate skill means you didn't apply it. Keep it when the work outlives the session.
- Build the smallest script that does or proves the job, never a framework.
- Put the tool where it will be found again. A tool only this project needs goes to the project's tools folder (in a jproject container, `_work/50-tools/`, with a header comment saying what it does and how to run it), and a procedure only this project's agents follow goes to the project's skills (`.agents/skills/`). A tool that is general goes to the user's global tools folder, the one their agent rules name. When no such folder is named, ask once where it is (in an automatic run, keep it in the project's tools folder and say so). Never leave it in a temporary folder or in the product repository.
