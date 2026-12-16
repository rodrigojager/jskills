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
- **Removal versus handoff.** Pause a send after it copies a pending value. Try removal before admission, during
  the write and after delivery. Distinguish refusal, uncertain delivery and success. A failed write must release
  its claim without unlocking another writer's copy. Repeat with a new entry containing identical text.
- **Acceptance versus focus.** An event posted to a view can expire, lose focus or reach a placeholder. Have the
  state owner accept the change before acknowledging it. Replace the editor with a prompt, supersede focus and
  reopen. Verify the draft exists exactly once and no send took place.
- **Recovery without a new event.** Fail the first read and a later poll separately. Change the source while
  disconnected. Check bounded retries, a manual retry after exhaustion, and cancellation on disposal. A stale
  value must not look current or enable an unsafe action. If a pending effect can still happen, hide
  sensitive details on loss of access and keep a warning until a new read confirms the outcome.
- **Recovery clears its own error.** Keep a live document, fail its next revision read and recover via
  a separate status channel. Verify the old error and retry control disappear together on recovery.
  Complete a stale recovery last and verify it cannot dismiss a newer failure.
- **Empty is a snapshot.** Read an empty result, then create data in another pane without changing the first
  pane's inputs. Check discovery, deletion and replacement. Fail a read before the first ready event and recover
  on that event, including when it has no replay flag.
- **Terminal outcomes.** Publish an in-progress result. End its parent without a child completion, evict it,
  reject the final write and return an empty write result in separate runs. Check both the live consumer and a
  reopened record. Each published operation needs one terminal outcome even if the second write cannot succeed.
- **Lost replies.** Disconnect before sending and after a committed write, then reconnect. The latter has an
  unknown outcome. Verify the user and the calling program see that distinction. Check retries at the execution
  boundary. Require a stable invocation ID and deduplication or reconciliation before promising safe replay.
- **Separate storage from publication.** Store a final result successfully, then refuse its follow-up write.
  Simulate a busy queue, a closed sink and a failed sink. Read the first completed record before any retry
  and again after a restart. It must resolve to a result or an explicit terminal fallback. Release a delayed
  retry after deleting or replacing the target. Check the expected revision at application time.
- **Terminal delivery without a notification.** Cancel a running operation with no completion record.
  Refuse both the update and its retry. Leave the consumer mounted and the original revision unchanged.
  Check that it learns of the cancellation exactly once and stops polling. Repeat with a saved result,
  then evict the cache or restart. A missing result must never be reported as a confirmed cancellation.
- **One lost reply at a time.** Keep the client connected and expire the provider deadline after a write.
  Then deliver a valid result to the host but exceed the client limit, expire a part or corrupt the last part.
  Compare with a refusal before dispatch and a tool-reported failure. Check both wire and UI for an unknown
  outcome and count executions through recovery.

## Identity and lifecycle

- **Identity can arrive later.** An id that is null on first render and set afterwards must be picked up when it
  arrives.
- **Identity can change.** When the owner, the scope, the host or the client changes, drop everything keyed by the
  old one; never show the previous owner's answer while the new one is loading (show pending instead).
- **Restart and reconnect.** After a restart, a reconnect or a replay, what was in flight or missed is re-read.
- **Retirement after reuse.** Collapse and reopen before teardown finishes. Complete the old teardown last and
  check the new view's state. Distinguish the identity of a mount from that of a cached document. When state
  preservation is promised, check a user edit and the live document, not just the count of network reads.
- **Queued decisions.** Queue two requests on the same mounted dialog. Toggle a checkbox or enter a value in
  the first, then approve, cancel or abort it. Check both the visible defaults and the actual action for the
  second, including trust and send options.
- **Reused rows.** Reuse the same row for another operation before the prior update is consumed. Track the
  owner through the request, authorization, storage key, read, edit, removal and dispatch. Check both an unchanged
  owner with a new revision and a new owner with identical content. Hold an old lookup open, let the
  successor publish, then release the old write and an empty clear separately. Both must leave the
  successor's accepted data intact at the mutation boundary.
- **Pending replacement.** Pause delivery of both reserved and new work while a replacement is queued.
  Fail the replacement and confirm the previous work is still available. Queue two replacements and
  finish one while the other remains pending. Only a committed replacement may discard the old data.
- **Virtualized parents.** Open a dialog from a windowed row. Append more than one window of rows, prepend
  history, then close the dialog. Check the actual embedded document and unsaved input survive, rendering stays
  bounded and normal scrolling resumes. A top-layer element still unmounts with its parent.
- **Recheck at consumption.** Queue data from one view, replace the view, then send without a successor
  update. Repeat with a successor update and with an empty clear. Hold a second lookup open while changing
  the first entry. Replace the owner again after reservation and while waiting for admission. Inspect
  the payload at each provider's actual send for stale data, duplicates and lost concurrent edits.
- **Parent and child lifetimes.** End a root operation while an independent child runs. Check the child
  still receives its own result. Interrupt each scope separately, then shut down the owner. Confirm only
  the affected operations settle each time.
- **Uncertainty outlives a view.** Unmount a row before and after a lost reply. Open it twice, including a
  collapsed or failed load. Verify both instances show the warning and stop calls until acknowledgement.
  Finish a concurrent success and acknowledge an older warning after a newer loss. Neither may erase the
  newer block. Check isolation by host, session, item and view. Verify acknowledgement clears stale errors.
- **Crash before reply.** Where duplicate effects matter, require a durable receipt or reservation before
  dispatch. Refuse the write, delay it and abort during the wait. Count actual sends in each case. Kill
  the caller immediately after dispatch, open a fresh page with a new client and check recovery before retry.
- **Concurrent writers.** Open two independent pages on one store. Race reservations, then let a stale
  page clear a newer warning. Check conditional writes at the storage boundary, including an older peer
  that lacks the operation. Serialization inside one page cannot protect the other.
- **Cleanup after a lost reply.** Let another page acknowledge before the original call returns. Separately
  commit a deletion and lose its reply. Distinguish a confirmed absent marker, an unreadable store and a
  newer marker. Retry in the original page without a reload. Preserve newer warnings and block uncertain retries.

- **Retry ownership.** Hold the first provider call open. Acknowledge from a second page and retry.
  Repeat on the same page after the provider finishes but before the caller learns the result.
  Distinguish a known busy refusal from an unknown outcome. Count dispatches at the execution owner,
  including across invalidation. Delete the shared marker,
  then lose the first reply. Read from the original page twice and require fresh acknowledgement
  before retry. Check that recovery cannot erase a later reservation.

## Security boundaries

- **Prove intent with something the attacker cannot forge.** A message channel, a flag or a field the untrusted side
  can read or write is not proof of a user's press, consent or origin. From inside a real embedded document,
  read its frame name and replay public messages with those values. Try synthetic and genuine gestures.
  Verify any trusted channel stays private to the bootstrap code and retires with the document.
  Replace guest-visible scheduling functions after bootstrap. Check that a genuine input cannot expose
  a reusable callback, even when handling waits for cancellation or propagation to finish.
- **Validate after normalization.** Check a host name, path or URL after the parser normalizes it: trailing dots,
  case, percent-decoding, Unicode forms and `..` turn a refused value into an accepted one.
- **Encode for the place the value is written.** A value written into an HTML attribute, a URL, a shell command or a
  SQL string is encoded for that context, even when it was validated before.
- **A second path keeps the first path's checks.** When a new path performs an action an existing path guards
  (an approval, a permission, a rate limit), the new path applies the same guard.
- **Limits count the unit the system enforces.** Size limits in bytes when storage or transport counts bytes; leave
  room for escaping that the stored form adds.
- **Read only after the grant.** Nothing is fetched or parsed before the permission check that guards it passes.
- **New caller authority.** For each newly admitted client, invoke the handler directly with a claimed approval.
  Check where the host verifies the grant, its subject, arguments, expiry and single use. Repeat after switching
  devices or views. A prompt in a client cannot enforce a host policy against that client.
- **Reserve the final record.** Construct the largest accepted input using the actual encoder. Include the
  metadata, escaping, multibyte text, terminal status and error fallback. Try the limit and one byte on each
  side. A running record that just fits may leave no space to cancel it. Compare the final encoded
  fallback with the journal flags, displayed outcome and allowed actions on initial capture and completion.
- **Preview authority.** Mount a preview automatically. Invoke host operations directly before completion,
  after cancellation, after a missing result and after successful recovery. Include read-only tools,
  resource reads, context changes, messages and drafts. Remember a prior grant and repeat with a genuine
  click on a new view. Check the final consumer as well as the reply to the guest.
- **Late dispatch.** Suspend discovery or permission lookup inside each adapter. Rewind, replace the
  view or revoke access, then release the lookup. Require zero provider sends and a definite refusal.
  Repeat without invalidation and count one send.
- **Downgrade.** Reopen new running, cancelled and replacement rows with the previous host in an
  isolated store. Replay a stale request using the reused row ID. If the old host ignores new ownership
  fields, isolate the rows or retain the enforcing host. Document the supported rollback and data boundary.
- **Read access and write access.** Inspect a record while authorized, revoke membership during the lookup,
  retain access to history and try to inspect live data again. Require current read authority before
  returning data. Request removal with a valid version. Exercise combined handlers, including early
  returns for conditional deletes and empty clears. Require current write authority at the mutation.

## Every entry point, every surface

- **Gesture ownership.** Use native scrolling inside a closed shadow root. Check which container actually
  moves, including during a pending jump. Repeat at the edge and with movement from other sources.
  For a link with an explicit open handler and an automatic fallback, leave the default uncancelled,
  use different destinations and count external opens. Exercise delegated handlers, cancellation,
  a handler deferred by one task, closely spaced clicks and a plain link on every bridge.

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
- **Mixed versions.** An existing RPC may reject new fields even if the protocol version matches. Check the
  selected host's capability for reads and mutations. Exercise an older peer, an unavailable peer and an empty
  successful result separately. Preserve supported operations and provide a recovery path.
- **Keyboard boundaries.** Focus a real control in an embedded document. Exercise Escape handled by the child
  and left unhandled. Check event forwarding, cancellation, document identity and which view closes.
- **Window-wide priority.** Float one view and trigger a security prompt from a different one. Check browser
  top-layer elements as well as ordinary portals. Try lifting another view while the prompt is active, then
  dismiss the prompt and verify normal operation returns.
- **Read and interaction parity.** Pair old and new clients and hosts in both directions. Exercise the first
  action after rendering, including a large paginated reply. Require matching identity checks for the document,
  its actions and the last page. Try a row-only request against both an old row and its versioned
  replacement. If identity is missing, verify a static upgrade notice exposes no live content or actions.
- **DOM variants.** Exercise HTML and SVG links, child click targets, relative URLs, fragments and rejected
  schemes. Resolve attributes against the document base before checking the parsed protocol. Verify what the
  receiving host actually opens.
- **Controls independent of content.** Fail a document read after it creates pending state. Keep inspection,
  removal and safety notices reachable when the document is missing, collapsed or retrying. Exercise the
  control and document retries independently. Disable presentation with pending state still active.
  Verify authorized controls remain usable without loading the document. Revoke access and check stale
  content disappears.
- **Retained documents.** Edit the document, collapse it, then deliver completion or cancellation. Fail
  one refresh and retry while collapsed. Check the original document receives exactly one terminal update,
  preserves the edit and does not receive a duplicate when reopened.

## Generated and shared files

- **Verify the checkout that ships.** After merging stacked changes, run the formatter against every
  changed file type, including generated catalogs. Check line endings on platforms that convert them
  during checkout. For scoped cleanup, verify awaited work finishes before resources are released.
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
