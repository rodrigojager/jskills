# Product map: {{project}}

One row per folder (and relevant subfolder) of this repository. Keep it portable: no absolute paths, disks or local-only folders.

| Path | What lives there |
|---|---|
| `src/` | source code |
| `assets/` | final assets used by the product |
| `tests/` | automated tests |
| `scripts/` | scripts the product needs (build, production deploy) |

## Allowed Markdown files
- `README.md`
- `CHANGELOG.md` (root only): what each approved delivery changed and why
- `CODING-STANDARDS.md` (root only): the rules a review checks in this code
- `AGENTS.md` (root, and folders with their own rules, up to the second level)
- `WORKSPACE.md` (root only)

AI working artifacts live outside this repository, in the container's `{{work_dir}}/` folder.
