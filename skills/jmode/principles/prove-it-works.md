# Prove It Works

Applies when verification is in scope: the user asked for tests or a check, the plan or the ticket requires one, or you are about to say that something works or is fixed. When the user wants the code first and will test it themselves, deliver it and say plainly what you did not run. Never report as verified what you did not verify.

Verify every output by checking the real thing directly: run the feature, read the actual value, inspect the diff. Proxies (file mtimes, self-reports, cached output, "it compiles") do not count. The evidence must match the promise of the change: if the defect was "the last row disappears", look for the last row. When a check fails, suspect the observation method before the system.

Script the check when you can. A deterministic script that reruns the comparison beats a one-time look. Keep its output where the human can see it, and keep the script only when the trail must be auditable later.
