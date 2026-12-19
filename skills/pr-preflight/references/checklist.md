# Review checklist by failure mode

Use the section headings to identify risks in the change. Within a relevant section, apply a check
only where its premise holds. Choose the project's equivalent boundary and inspect the actual result.
The final section shows possible translations. Its examples are optional.

## 1. Inputs, outputs and representation

- **Meaning at boundaries.** Compare normal, absent, empty, zero, invalid and extreme values where
  they differ in the contract. Check both sides of inclusive and exclusive bounds. Verify the caller
  can distinguish a valid empty result from unavailability or failure.
- **Conversions.** Follow values through parsing, normalization, conversion, storage and output.
  Try equivalent representations, precision or unit changes and a round trip. Check for unintended
  collisions, truncation, overflow or a changed interpretation at the last consumer.
  When a shortcut predicts how a parser will interpret input, compare both decisions on literal,
  escaped and mixed forms. Include a similar value that must remain distinguishable.
  For instrumentation or emulated interfaces, compare with the native implementation. Include
  nested, inert and dynamically added content, lookalikes inside literal data and encoded forms.
  Check lookup, membership, enumeration, indexing and coercion where callers depend on them.
- **Shared representations.** When distinct kinds share a label, handler or intermediate type,
  inspect every consumer that infers identity or capabilities from it. Exercise mixed and unsupported-only
  inputs. Check membership, ordering, selection, references, history and restoration after filtering.
  Keep supported neighbors intact. A shared presentation category need not imply a shared wire format.
  Put the new kind between two distinct supported neighbors and select it. Navigate both ways with
  a stale selection in the other identity space. Then select a valid item outside the shared view
  and verify that the stale selection in the shared view cannot override it.
  Reverse the probe. Start from each neighbor and approach the new kind. For each operation,
  distinguish a valid starting point from an eligible destination. Compare general and restricted
  operations, including wraparound, one eligible item and none. Keep a supported member of the
  shared category as a control. Repeat through alternate entry points that share the selector.
- **Placement.** Supply only an anchor in a nondefault container. Check both the chosen container
  and the position after filtering. Repeat with a conflicting explicit target, a hidden neighbor
  and a missing anchor. Use the documented precedence and check whether defaults run too early.
  Distinguish an omitted destination from an explicit one that disappears before use. Keep a valid
  anchor elsewhere. Compare a populated container, empty placeholders and no container against
  an established sibling operation. Verify both the reply and where the item actually ended up.
  If a direct helper call disagrees with the public path, trace which callers actually bypass
  normalization. Separate a reachable inconsistency from a helper used outside its contract.
  For operations that can reuse a result, distinguish requirements for access from requirements
  for creation. Delay publication to the caller, remove the requested destination and repeat the
  logical request with a fresh attempt ID. Compare an accessible match, an out-of-scope match
  and no match. Check the returned identity, any incidental allocations and the final location.
  Keep validation that applies to every request, including conflicts with an occupied ID.
- **Capacity.** Identify the unit and limit at each stage. Measure the actual encoded form just below,
  at and above each limit. Include metadata, escaping, expansion and completion or error information.
  An accepted input must still permit a valid outcome. Check what remains readable after a partial write.
  Fill one owner's allocation with unfinished work, then try a legitimate request from another
  owner. Distinguish global safety limits from accidental coupling. Fill the ordinary work queue
  before a required cancellation, acknowledgement or recovery. Verify progress under pressure.
- **Composition.** Where data arrives in parts, vary boundaries, order, repetition and missing or expired
  parts. Change the source between parts. Verify the final result belongs to one intended version and
  incomplete data cannot be mistaken for success.
  Repeat with warm, cold and partially evicted state. Ask for the same continuation at a boundary.
  Compare the bytes, next position, total work and source identity. Keep metadata valid while
  removing only the payload, then reverse that fault. Check what each read actually proves.
  Request a continuation without an initial read, after reading metadata alone and after a
  verified read. Check authorization and version binding on a cache miss. Measure work across
  the transfer to detect a full reread per part.

## 2. Identity, lifetime and isolation

- **Scope.** Trace identity through lookup, caching, authorization, mutation, removal and delivery.
  Start without an identity, supply it later and switch owners during a read. No previous owner's
  result should be exposed while the new one is unresolved.
  For one-shot readiness, record what the first instance receives and what happens when identity
  becomes known. Distinguish an update in place from replacement. Verify nullability, lifecycle
  and examples against both observations and a permanently unscoped instance.
  Where uniqueness depends on scope, create the same key under separate owners, then combine
  their state by explicit transfer, automatic return and recovery. Check which instance survives,
  whether dependent state follows it, and that a third owner and distinct keys remain independent.
  Respect contracts that permit multiple instances.
- **Reuse.** Compare a new revision of the same object with a different object using the same key or
  identical content. Complete an old read, write, clear and cleanup after reuse. Check the successor's
  actual state, including writes that appear to do nothing.
  Also start a fresh lookup after reuse, with no old operation in flight. Check whether state
  captured under a weaker identifier is still visible or actionable under the new owner.
  Replace the owner while keeping its external identifier, version and data identical. Compare
  with a proven continuation that changes only a version. Check both false acceptance and false
  rejection, including delivery after reconnect and access through an earlier approval.
- **Independent lifetimes.** Identify what should survive suspension, restart, replacement and parent
  termination. End parent and child separately. Confirm dependent work settles and independent work
  remains usable. Check both premature release and resources retained after their last user.
- **Cancellation boundaries.** Trace the native cancellation mechanism from owner to final operation.
  Justify new controllers, token conversions and adapters against existing conventions. Check already
  cancelled inputs, propagation in flight, preservation of reasons, late completion and disposal on
  every exit. End one subscriber while a sibling still needs the result. An adapter must live through
  the last dependent operation and release its listeners afterward.
- **Deferred cleanup.** Start reuse before old cleanup completes. Hold dependent work open while its
  owner exits normally, fails or is cancelled. Verify required work finishes before release, cleanup
  affects only its own resources and later operations still work.
  When a function returns unfinished work from a managed scope, delay the last use until after
  the function returns. Check both a still-valid dependency and one revoked during the delay.
  Try explicit deletion, scheduled cleanup and expiry during execution, after the executor
  finishes but before delivery, and after restart. Reverse the order by starting work during
  cleanup. Verify protected evidence survives or transfers to a reachable owner. After settlement,
  confirm legitimate removal works, including parents, descendants and unrelated siblings.
- **Queued decisions.** Change input, permission or defaults for one request, then approve, reject or
  interrupt it. Inspect the following request's initial state and actual effect. Only intentionally
  shared choices may carry over.

## 3. Ordering, freshness and concurrent changes

- **Observation gaps.** Change a source between the initial read and the start of observation, during
  disconnection and just before resumption. Include an initially empty result and a failed first read.
  Verify changes become visible even if the missed notification is never repeated.
- **Stale answers.** Finish older work last after input changes or a write completes. Trigger a fresh
  read while a prior one is outstanding. Check that a pre-change result cannot satisfy a request that
  requires newer state. Repeat after the last consumer leaves and another starts.
- **Conflicting writers.** Interleave creation, update, trimming and deletion of the same state from
  independent actors. Check the committed result for lost edits, duplicate creation or resurrection.
  Verify protection covers every writer that can reach the resource.
- **Handoff and removal.** Pause after selection, admission and delivery in turn. Replace a selected
  item, then withdraw its replacement. Also clear the original directly. Compare what the caller
  can inspect or revoke with every copy still eligible for delivery. Check the final payload and
  unrelated pending work. A failed handoff must release only its own claim.
  Also edit or withdraw one item while another is being checked.
  Pause after the last eligibility check but before the consumer reads or serializes the data.
  Change one input. Compare the bytes actually delivered with any replay key, receipt or audit
  record. Read twice to catch a retry that silently rebuilds a different payload.
  Compare an untouched reservation, a read followed by refusal and an actual handoff. Withdraw
  the last item and then one of several. Distinguish deliberate removal from an unverifiable
  required input. Verify whether to reject the whole operation or allow a reduced payload.
  Test eager and lazy consumers. A late failure must reach the right caller without disrupting
  later work on a shared queue.
  When merging duplicates, include two matching pairs and one unrelated transfer. Fail the second
  removal and the unrelated transfer separately. Between selection and commit, remove, replace or
  reassign the intended survivor. Check owner, identity, key and source-only state on both sides.
  Repeat on automatic return. Verify atomicity or the promised partial outcome and recovery.
  Force the last step to refuse after an unrelated item would already have moved. Include an
  adapter that cannot express the last step. Snapshot every item's owner, order and pending input
  before the operation. Compare the failure reply with durable state and emitted events, then
  retry the original selection. Preserving just the duplicate can hide an earlier committed move.
- **Replacement in progress.** Delay two competing replacements. Complete one while the other is
  pending, then fail the remaining one. Check which work may proceed at each point and whether the
  last valid state survives a failed transition.
  Start replacement before selection, between admission and consumption, and after consumption.
  Compare rollback, a successful no-op and a real replacement. Check which generation receives
  a delayed commit after an owner switch.
- **Competing paths.** Trigger explicit, automatic and fallback routes for one operation. Start a
  second operation before the first deferred decision arrives. Give only one an explicit result,
  swap their roles and reverse completion order. Include cancellation and equal inputs. Trace each
  effect to its initiating operation at the destination. A correct total can hide a duplicate and a loss.
  Reject the preferred route before admission and after it starts. Identify what evidence retires
  the fallback. Preserve eligibility checks and avoid replaying an effect with an unknown outcome.
  Compare immediate fallback with fallback invoked by a delayed refusal. Start with a valid
  request, then restrict or replace its destination before the refusal arrives. Follow both
  paths to the actual write. Check the current destination, including any default, the caller's
  result and a retry after restrictions lift. Allow reuse that makes no restricted change.
  Compare one operation reached twice with two distinct operations that must both succeed.
  Let a later action renew a temporary permission while an earlier fallback is waiting. Change
  focus or owner during target resolution. Check whose permission the final action consumes.
  Compare a blocked launch, an accepted launch with an intentionally opaque result and an unknown
  outcome. Verify isolation and privacy survive any attempt to make success observable.

## 4. Completion, failure and recovery

- **Acknowledgement.** Establish what success promises at each stage. Delay or refuse acceptance,
  execution, persistence and publication separately. Verify callers can tell which stage succeeded.
  A handoff can meet a queueing contract while the final result remains pending.
  Accept the command but stall the independent stream that makes the result visible. Inspect the
  caller's actual status and retry behavior before and after late delivery. Compare with outright
  refusal and immediate visibility. A timeout alone cannot prove absence or justify replay.
  Compare the deadlines of every enclosing caller with the work inside them. Include setup,
  retries, resynchronization and reply delivery. Distinguish time since last progress from total
  elapsed time. Start the outer clock first. Stall once, resume near the limit, then stall again.
  Inspect which answer the outermost caller receives and what a late answer can still change.
  If completion is intentionally unbounded, check how the caller learns the outcome is unknown.
- **Proof of dispatch.** When retry depends on whether work started, force the same error before
  any write and after the receiver may have accepted it. Include an already closed destination,
  a failure inside the write and a lost reply. Observe the actual transport and receiver.
  A queued flag, assigned ID, payload read or error type alone may prove too little. Verify a
  proven refusal preserves owed input for retry. For ambiguous delivery, exercise the promised
  reconciliation or deduplication path. Check replay, pending state and the next successful
  request as well as the error returned. Repeat on alternate dispatch paths.
- **Partial completion.** Fail a later step after earlier effects commit. Exhaust retries, delay a retry
  across target replacement and fail the recovery path itself. Inspect intermediate visibility, final
  state and any compensation from both an existing consumer and a fresh one.
  Separate the effect, receipt, delivery, acknowledgement and cleanup when these can fail
  independently. Keep a known outcome visible after bookkeeping failure. Distinguish deletion
  failure from a lost reply after deletion and from failure to persist the directory change.
  Verify what remains after reopening, including whether a retry would duplicate the effect.
  Fail publication after a record becomes visible, then fail rollback too. Compare evidence in
  the live process with what survives eviction or restart. Check an unsent action, an uncertain
  action and a confirmed result separately. Fail only the refresh after a successful recovery
  and verify the user can still tell what was settled.
- **Terminal state.** For work exposed as pending, interrupt the owner or lose the final notification.
  Check the live consumer with no further events, then reopen after cache eviction or restart. Verify
  progress stops when appropriate, terminal effects occur once and missing evidence cannot turn into
  a false claim of success, failure or cancellation.
  Stall optional preparation, then complete or cancel the underlying work. Check finalization
  and ordinary reads can progress, capacity is released and late preparation cannot overwrite
  the outcome. Include a dependent task that legitimately outlives its parent.
  Evict intermediate state while work is pending. Let a consumer observe a provisional answer,
  then publish the authoritative result. Verify the same consumer notices and adopts the change
  without requiring a restart or delivering the same terminal effect twice.
- **Recovery.** Fail the initial attempt and a later refresh independently. Check retry limits, explicit
  recovery where offered and cancellation when work ends. Recover through a different route. A current
  success should retire its error, while stale recovery must preserve a newer failure.
- **Failure visibility.** Check what each caller can observe and still do when the primary result is
  stale, hidden or unavailable. Keep necessary recovery and safety controls reachable independently.
  Do not expose protected data or enable unsafe actions to explain a pending effect.
  Start with presentation disabled, collapsed, unloaded or missing its source. Recover from
  a different entry point without first reactivating the effect. Check older records that a
  broader recovery listing may omit. Keep warnings accurate when polling fails or later succeeds.
  If cleanup depends on a missing owner, compare true absence with an unreadable, hidden or
  partially listed owner. Restore it between listing and cleanup. Check the enforcing side
  revalidates ownership and recovery remains reachable after genuine deletion.
- **Discarded results.** Trace ignored return values, empty handlers and detached asynchronous work
  to the final effect. Exercise zero affected records, an asynchronous rejection and an early exit.
  Establish who owns reporting, cleanup and retry when the initiating caller has already returned.

## 5. Retries and duplicate effects

Apply when retrying or re-entering an operation can change the outcome. Derive the promised delivery
semantics and the identity of a logical attempt before deciding which repeats are defects.

- **Unknown outcome.** Compare refusal before execution, a reported failure, a busy response and
  a committed effect whose reply is lost. Interrupt one boundary at a time while the others work.
  Include an unreadable or oversized reply. Check the distinction reaches the final caller.
- **Execution ownership.** Retry from the same actor and an independent actor while execution is
  active, after completion but before acknowledgement, and after restart. Attempt recovery from a
  different actor during execution. Count effects where they happen. Local exclusion alone cannot
  guarantee uniqueness across independent executors.
  For single-use input, start two consumers before either receives a reply. Pause the first
  after selection and again after its lock is released. Replace the value under the same owner.
  Let either consumer fail first. Verify no version is consumed twice, a failed multi-item
  claim strands no other items and an old acknowledgement cannot erase a later update.
  Contrast with deliberately shared reads and independent work that must still proceed.
  Hold the reply after the executor releases its claim. Have a second actor acknowledge the first
  attempt and immediately retry. Verify who can release the shared claim, then disconnect the owner.
  Check that recovery neither erases a later warning nor leaves the operation permanently blocked.
  Repeat with clients that share an executor but no local state. Drop the acknowledgement itself.
  Check that recovery targets one attempt and cannot trigger a new effect. Test the promised
  limits on retention and capacity, including a change of client version.
- **Crash window.** When safe replay depends on recorded state, delay or deny its write. Interrupt
  before and after dispatch, then retry from a fresh process. Verify the promised protection survives
  the relevant failure boundary. Check an independent operation can still proceed as intended.
  Identify the last refusal before execution and the first externally effective step. Fail
  persistence on each side. Confirm no effect escapes without required evidence and a refusal
  cannot turn into a false report of execution. If crash durability is promised, distinguish
  process restart from power loss and check publication of both content and its name.
- **Lost evidence.** Remove shared evidence while a result is outstanding, then lose the reply.
  Compare absent, unreadable and newer evidence. Re-read and retry. An unresolved effect must stay
  subject to the required reconciliation even if another actor cleared its own warning.
  Attach a new observer during the gap. Check that refreshing shared state preserves the live
  owner's ability to finish the original operation and report its outcome.
- **Stale recovery.** Race competing reservations. Lose a cleanup reply after deletion commits.
  Complete an old success, release or acknowledgement after a newer failure. Confirm later protection
  survives, unrelated work remains isolated and a confirmed recovery permits legitimate progress.
  Lose the reply to a committed reservation, then prevent its compensating release from arriving.
  Recover with the original owner still alive. Verify no work ran and a new attempt can proceed.

## 6. Authority and trust boundaries

- **Enforcement.** Identify who can request, approve and perform each action. Exercise equivalent
  entry points and the enforcing boundary directly with controlled inputs. Check each operation's
  actual grant, including inspection, mutation, removal, indirect actions and early returns.
  Separate permission to start work, see another actor's evidence and release a retry block.
  Try the exact valid identifier from a different principal, a restricted client and a read-only
  session. Test any authorized transfer separately. Check the identity proved by the enforcing
  side, including requests that bypass the usual interface and legacy records without an owner.
- **State-dependent rights.** Compare provisional, completed, failed, cancelled and recovered states
  where supported. Repeat with a prior grant and a new target. Check which operations actually take
  effect. Being able to inspect partial data need not confer permission to act on it.
  Pair a failure status with a well-formed payload and a success status with a failed inner
  result. Verify which evidence authorizes follow-up work and which only explains the failure.
  Compare advertised operations with actual admission during initialization and after transition.
  Issue one request immediately. If deferred, test success, failure, cancellation, overload
  and teardown. Verify an intentional local action can still work when remote work is unavailable.
  Check implicit effects before success, including requests triggered by parsing, rendering,
  loading dependencies or restoring cached content. Observe outbound traffic and exposed data
  with explicit actions disabled. Verify the promised provisional experience still works with
  safe inputs. Check success enables the intended behavior and failure never does.
  If a verified fallback is supported, change its content and policy independently. Confirm
  which rights survive and which sensitive inputs stay unavailable.
- **Validity at use.** Change the owner, revision or permission during the last asynchronous step,
  including work hidden inside an implementation. Verify the required authority before protected reads,
  disclosure and irreversible effects according to the contract. Compare with an unchanged valid request.
  Pause inside discovery, queue admission, confirmation and final dispatch. Separately change the
  underlying result while approval is open and the owner while the reply is returning. Inspect
  every consequence, including remembered trust, saved drafts, caches and acknowledgements.
  Repeat for already trusted callers. Check both caller cancellation and owner retirement.
- **Origin and intent.** Determine which evidence an untrusted participant can supply, observe or reuse.
  Check the binding of approvals to subject, action, parameters, lifetime and permitted uses. Exercise
  replay after replacement and deferred handling through caller-controlled callbacks. Verify a legitimate
  event cannot accidentally grant reusable authority.
- **Interpretation.** Compare the value checked by policy with the value ultimately resolved or used.
  Include normalization, aliases, relative references and alternate encodings. Verify data is represented
  safely for each destination's syntax and that refusal occurs before the protected effect.

## 7. Entry points and interaction

- **Coverage.** Enumerate callers, alternate routes, supported implementations and deployment modes
  that share the behavior. Compare their effective results, permissions, errors and recovery. Respect
  intentional differences. Include secondary routes that bypass the usual presentation.
  Feed the same record to each early return or alternate layout. Check that each required
  result appears once, including when optional details are suppressed.
- **Whole selection.** When one view combines items from different owners, compare the visible
  selection with the exact members the executor can act on. Exercise individual and bulk paths
  with a mixed selection, a fully eligible one and a restricted item outside the selection.
  Change membership after the action is offered but before invocation. Verify what is offered,
  dispatched and actually affected. If partial success is supported, check how the caller learns
  which items are excluded. An atomic operation over a subset can still break a whole-set promise.
  Establish whether membership is fixed at selection or follows the collection until commit.
  After dispatch, pause destination setup and source release separately. Try creating an item
  visible only to the initiator and moving an existing one from another collection. Include
  implicit placement and stale targets. Check both owners and the user's result after success,
  refusal and interruption. If new work is blocked, retry after each exit and verify unrelated
  items remain usable. Respect deliberate snapshot semantics.
  Repeat from a different participant and from the enclosing collection's return or close action.
  Add an item known only to the source after separation. Try a stale or empty inventory at the
  coordinator. Before discarding the source, verify that each promised item arrives or the
  source stays usable and the initiator learns why. Classify each exit by what it promises to
  preserve. A close action that hands work back is a transfer, even if it is labeled as a close.
  Replay the same mixed state through the normal action, a host-initiated close and any other
  supported exit that can still be cancelled. Include indirect teardown when moving the last
  tracked item. Repeat with one tracked item remaining to detect overblocking.
  Check that refusal prevents the final teardown,
  then remove the blocker and retry. Contrast with explicit discard and recovery after loss
  of the source, where the same guarantee may not apply.
  Delay a new arrival through the final handoff and exercise cancellation, retry and teardown.
  Mix populated and empty subcollections. A transfer that enumerates only items can leave an
  empty owner behind. Verify that a surviving owner accepts new work even after reported success.
- **Event ownership.** For nested or delegated handling, vary who consumes, cancels or forwards the
  event and when each participant runs. Verify the intended handler still gets its chance before a
  fallback takes over. Compare an action consumed internally with one that reaches a limit and
  changes nothing visibly. Check which pending work should continue or stop in each case. Repeat
  for alternate inputs and modes, including hidden state and unrelated concurrent activity.
  Separate stopping propagation from cancelling the underlying operation. Check each independently.
  Let an earlier participant replace or remove a destination without cancelling the action.
  Change its resolution context too. Check the effective destination at the point the fallback
  takes over, including a replacement that is no longer eligible.
  Compare the effective target at dispatch, default activation and delayed execution. Exercise
  delegated handlers, nested controls with their own default, hidden descendants and unrelated
  siblings. Try a late cancellation and one the platform ignores. Observe actual effects using
  the native event path where synthetic input cannot supply the same authority.
  Where direction matters, derive the real limits and test both origins, including reversed ranges.
  Vary coordinate transforms, writing direction and nested boundaries. Compare each input
  method separately. Distinguish intent, effective movement and permission to forward. Check
  that observing or annotating an event source cannot repeatedly trigger the observer itself.
- **Priority and access.** Where interactions compete, exercise alternate input methods, focus changes,
  overlapping contexts and dismissal. Check the intended recipient retains priority, especially during
  approval, and normal access returns afterward.
- **Retained state.** Where state must survive hiding, recycling or detachment, make an unsaved change,
  force the original owner out of active use and deliver a result or cancellation. Reopen after a failed
  refresh and recovery. Verify actual state, delivery count and bounded resource use.
  Change layout, size and focus while the original item is outside the visible range. Confirm
  which instance retains state and where measurements, dismissals and later updates land.

## 8. Compatibility and evolution

- **Mixed versions.** Pair old and new producers and consumers in both directions where supported.
  Exercise missing capabilities, rejected fields, unavailable dependencies and empty success separately.
  Check initial reads, follow-up actions and the final part of a result. A shared version label alone
  does not establish support for a specific operation.
  Cross every supported input format with each validation mode. For each new field, test the last
  unsupported version, the first supported version and an old input without the field. Preserve
  intentional differences between strict publishing and permissive reading. Check optional APIs
  independently when older consumers can use them without opting into the new format.
  Take legacy controls from existing producers or fixtures. Keep their original minimum versions,
  including declarations tolerated before validation existed. Removing the new field from a modern
  example can hide a check that now rejects unrelated legacy fields.
  Compare a fresh process with a retained connection that negotiated older capabilities.
  Finish existing work during a transition and try the first new operation. Include clients
  that cannot send a newly introduced acknowledgement.
- **Legacy identity.** Try the same older request against original data and a replacement with stricter
  identity or authorization requirements. Check which operations remain safe. Incompatible callers
  should receive a usable recovery path without gaining broader access.
  With healthy storage and permissions, compare individual actions on old and new records.
  Try the older handler against the same record when it can bypass newer safeguards. If recovery
  requires reissuing the record, test a producer unable to do so. Disclose permanent limitations
  and distinguish restoring visibility from restoring the original action.
- **Rollback.** In isolation, have the previous implementation consume newly persisted data, including
  incomplete, cancelled and replaced state. Follow ignored fields through replay, rewriting and the
  final decision. Verify that an older consumer cannot perform an action the new contract forbids.
  Include a valid legacy control. Distinguish new writes from existing records and verify the supported
  downgrade path or document which versions and data must stay isolated. Account for changes made
  since the last compatible snapshot.
  Test the supported rollback target separately from an unmodified older release. If an older
  reader can only show a limited representation, verify what remains visible, which operations
  are refused and what survives when the current writer opens the data again.
  Check changes in meaning even when no permissions change.
  Save a mixed record with identity, relative placement and local metadata. Use the previous reader
  and writer to edit a different item, then reopen with the new version. Verify the edit and the
  original item together. Repeat with an intentional deletion by the new writer to detect unintended
  restoration. Cover full and incremental writes where they have different paths.
  If recovery relies on neighboring records, have the old writer remove the immediate anchor
  while a more distant one survives, and add a new neighbor in the same edit. Repeat with no
  original anchor left. Check recovered relationships and order alongside the newer edits after
  another save and reload. Verify the fallback when exact placement is no longer meaningful.
  Restoring the item alone can mask a lost relationship or a resurrected deletion.
  Compare the public recovery promise with each property that survives. State separately which
  identities, metadata and relationships can be restored when every reference has been replaced.
  Check a documented fallback against the recovered result and the user's intervening edits.
  Repeat with an inactive parent containing only the new kind. Let the old writer omit empty
  collections and the parent itself. Contrast a still-existing parent with a deleted one and a
  namesake in another scope. Identify the independent evidence of existence used for recovery.
  Save and reopen again to catch silent loss or resurrection on the next rewrite.
  If versions can overlap, pause an old writer across a migration or deletion, then resume it
  and deliver an earlier event. Check the changed record and a still-valid neighbor independently.

## 9. Delivery and evidence

- **Shipping artifacts.** Verify the final integrated revision using the supported checkout and build
  process. Check affected generated outputs for reproducibility, including platform conversions,
  packaged resources and shared dependencies.
  After moving or extracting code, compare the old and new membership of generated policy lists.
  Check for protections lost through file boundaries, annotations or discovery rules even when
  regeneration succeeds. Verify retained entries as well as intended additions and removals.
  Trace warnings in generated code to the exact producing source and compare the flagged operation
  with the base. Rebuild with pinned inputs. Separate byte equality, renaming by a minifier and
  behavior changes. Record unexplained differences even when an existing pattern predates the patch.
- **Public contract.** Trace added or changed options through discovery, validation, tooling, tests,
  documentation and examples. Try accepted and refused combinations. Confirm diagnostics explain the
  restriction and old names remain only where compatibility requires them.
- **Regression evidence.** Exercise the real decision and inspect the next consumer. Include both
  directions of reversible changes. Separate verified outcomes from simulations, inferred behavior and
  unavailable environments. Check that claims and links describe the final revision.
  Keep all preceding prerequisites valid when injecting a fault. Prove the same fixture succeeds
  before removing just the evidence under test. A rejection at an earlier guard can hide a broken
  later check. Inspect the final consumer for false success, silent loss and duplicate delivery.
- **Cost and maintainability.** Identify work multiplied by input size, frequency, fan-out or repeated
  registration. Compare realistic load and resource use with the base. Trace divergent implementations
  and duplicated policy to a concrete failure or maintenance burden. Separate measurement from inference.
  Check existing abstractions and platform-specific lifecycles before proposing another dependency.

## Illustrative translations

These examples demonstrate how to select a probe. Substitute the mechanisms present in the diff.

| Guarantee | One way to exercise it | A different setting |
| --- | --- | --- |
| The same input keeps its meaning | Round-trip a boundary value through a Rust codec | Compare a Python importer's empty field with a database null |
| One operation has one intended effect | A browser link has both a delegated handler and a default action | A Java consumer retries a write after losing a broker acknowledgement |
| Ownership is valid when work takes effect | Replace a C++ object before an old callback runs | Revoke a grant while a Go worker waits for a dependency |
| An inner action leaves unrelated work alone | Scroll inside a closed shadow root during outer navigation | Let a nested command handler consume a cancellation before the parent sees it |
| A fallback stays eligible until the preferred route succeeds | Refuse a reservation when a queue is full | Decline a request in a middleware chain before a worker accepts it |
| A live consumer can recover from incomplete evidence | Publish a corrected balance after cache eviction | Finish a build after a watcher reports missing output |
| Old readers preserve the contract | Reopen migrated records with an older service | Load a new configuration with an older CLI that ignores unknown fields |
| A restricted view keeps only valid references | Export a filtered graph and resolve every edge | Restore a selection after removing unsupported content types |
| A decision remains valid until use | Interleave two reservations with a commit and a rollback | Change eligibility while a background task is queued |
| A pending action blocks only conflicting work | Try a second submission while the first is saving | Cancel one consumer of a shared stream |
| Pending effects stay recoverable | Lose a payment reply in a Go service, then run account cleanup | Interrupt a Python export after publication and rotate its job history |
| Approval belongs to the original operation | Replace a Java worker while an approval waits | Change a Rust client's active profile while a response is in transit |
| A retry preserves unsent work without repeating an effect | Close a Python print connection before writing and after the spooler accepts a job | Disconnect a Go uploader before sending and after storage |
| Provisional output stays useful within its permissions | Inspect network activity in a document preview before trust is granted | Inspect a package manifest without running installation hooks |

A pure transformation with no shared state or side effects can need boundary and representation checks
without any retry or authorization scenario. A system that explicitly permits repeated delivery may
accept duplicate messages while still requiring a single durable effect.
