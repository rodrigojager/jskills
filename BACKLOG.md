# Backlog

- [ ] **existing-solutions-scout — Include complete GitHub READMEs in the agent handoff.**
  The GitHub details step currently keeps only the first 700 characters of each README
  it fetches. Retrieve the full README for each GitHub result passed to the agent,
  preserve its Markdown, and attach it to the corresponding repository result.
  Use this context to assess what the project actually does, where it overlaps with
  the request, and what it could contribute. Keep the result and report when its
  README is missing or unavailable.

- [ ] **jtasks — Let a result say what was not delivered.**
  A task that drops or replaces something its requirements asked for completes today
  with a note in `decisions` that nobody is shown. Give the designated result a list of
  deliverables not delivered, each with a reason, and have `status` show how many
  completed tasks carry one. Three runs showed it: a Web driver that stored HTML where
  the plan asked for an image capture, and 69 divergence sections in another run of
  which none reached the operator. Needs its own plan: it changes the result schema.

- [ ] **estimate-jtasks — Estimate from measured runs.**
  The estimator has no measured evidence: it gave about 30 hours of active work for a
  run whose first 27 tasks finished in about an hour and a half. Read the measured
  duration of each task of a finished run, by slice size and executor, and write it
  as the evidence of the next estimate.

- [ ] **to-jtasks — Templates in the `section` of a read source.**
  `compose.py` renders `read` and `title` as templates and takes `section` as written,
  so a spec repeats one literal heading per slice. Render `section` too, so that
  `{id}: {slice.Slice}` in a group serves every task.

- [ ] **jtasks — Defects seen while supervising three runs.**
  Managed commands that stay queued with no process started (about 20 tasks of one run
  cancelled their own type check); `status` and `decisions list` that stop at 100
  records with no way to ask for the next page; no command that prints the native
  command line a profile resolves to (it had to be read from a fake executable).

- [ ] **architect-it — A slice field for existing tests that change on purpose.**
  In a remediation run about 9 existing tests asserted the behavior a slice changed,
  and the plan listed none of them. The rule is written; a field of its own, checked by
  the lint against the checkout, would make it hard to skip. Seen in one run so far.
