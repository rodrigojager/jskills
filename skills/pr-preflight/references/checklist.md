# What reviewers flag

Classes of findings that automated reviewers and maintainers raised on real pull requests, each with the question to
ask of your diff and an example of the defect. Go through every class for every changed function, file and surface.

## Asynchronous state

- **Subscribe before you read.** A value read first and then subscribed to misses a change that lands in between.
  Register the listener, then read. Example: a setting read on mount, with the change listener added after the read
  started, keeps the old value until the next reconnect.
- **Drop stale answers.** An async answer can arrive after a newer request, after the input changed, or after the
  thing it was for was replaced. Tag each request (a counter, a generation, the document it belongs to) and ignore
  answers that are not the latest. Example: a reloaded embedded view receives the reply its previous document asked
  for.
- **Do not serve a read taken before the event.** A cached read from before a completion or a write must not answer
  a refresh that the completion triggered.
- **Forget what nobody watches.** A cache that keeps its last value after its last subscriber leaves serves an
  outdated answer on the next mount. Reset it, or mark it pending, when the last subscriber goes.
- **Serialize writes to the same record.** Create, trim, update and delete of one record go through one queue, or a
  concurrent pair loses data or resurrects a deleted record.
- **Concurrent opens.** Two quick clicks, two windows or two twin workspaces opening the same thing must not create
  two of it.
- **Report success after the result.** Do not answer "done" before the operation it reports on has finished (a
  layout applied, a file written, a request accepted).

## Identity and lifecycle

- **Identity can arrive later.** An id that is null on first render and set afterwards must be picked up when it
  arrives.
- **Identity can change.** When the owner, the scope, the host or the client changes, drop everything keyed by the
  old one; never show the previous owner's answer while the new one is loading (show pending instead).
- **Restart and reconnect.** After a restart, a reconnect or a replay, what was in flight or missed is re-read.

## Security boundaries

- **Prove intent with something the attacker cannot forge.** A message channel, a flag or a field the untrusted side
  can read or write is not proof of a user's press, consent or origin.
- **Validate after normalization.** Check a host name, path or URL after the parser normalizes it: trailing dots,
  case, percent-decoding, Unicode forms and `..` turn a refused value into an accepted one.
- **Encode for the place the value is written.** A value written into an HTML attribute, a URL, a shell command or a
  SQL string is encoded for that context, even when it was validated before.
- **A second path keeps the first path's checks.** When a new path performs an action an existing path guards
  (an approval, a permission, a rate limit), the new path applies the same guard.
- **Limits count the unit the system enforces.** Size limits in bytes when storage or transport counts bytes; leave
  room for escaping that the stored form adds.
- **Read only after the grant.** Nothing is fetched or parsed before the permission check that guards it passes.

## Every entry point, every surface

- **Every way in.** Menu, search, keyboard shortcut, status bar, command line, deep link: each entry point gets the
  same behaviour. Keyboard focus counts as entering, not only a click.
- **Every surface.** Desktop and mobile, local and remote host, sidebar and tab, each operating system the project
  ships: a fix on one surface is checked on the others.
- **Every variant of the same thing.** If two placements, two link paths or two providers do the same job, change and
  test all of them.
- **Layering.** A `position: fixed` element inside a transformed ancestor is trapped in it; an action can open
  something behind a visible modal or settings page; focus and Escape must still work.
- **The project's own tooling can express the case.** If the change adds an option, its test harness, checker,
  schema and docs accept that option too, and refuse it where it does not apply, with a message saying why.

## Generated and shared files

- **Regenerate.** A committed bundle, schema, type declaration or catalog that a generator produces is regenerated
  after the change, and running the generator again leaves the tree unchanged.
- **Docs follow the code.** A renamed option or a changed behaviour is renamed or described in the docs, the typings
  and the examples that ship with the project.
- **Settings are discoverable.** A new setting is found by the project's settings search under the words users
  type.

## Tests and claims

- **Both directions.** A state that changes is tested from each side.
- **Through the real path.** The test reaches the code the way a user does, not through a mock of the function the
  pull request changes.
- **Say what was not checked.** A real device, another operating system, a paired server or a paid service that was
  not available is named in the pull request and in the thread.
