# ADR-0027: The operator boundary, and what a measurement is

- Status: Accepted
- Date: 2026-09-03
- Related: ADR-0014 (the operator surfaces), ADR-0012 (the module boundary),
  ADR-0018 (the Service and the Host Services), ADR-0022 (identity classes),
  ADR-0052 (amendments 2026-09-24: clause 3's containment once, in
  `observe::Scope`, and the surfaces call the runtime's exports; the earlier
  one that had two writers is struck; and the last copies, the same day),
  ADR-0041 (a mood's color name and its rollup), ADR-0056 (the stage words,
  a node's evidence and its run entry; amendment 2026-10-01, the role
  words, their parse and the stages a role serves), ADR-0062 (section 9, a program's
  audit record), ADR-0065 (section 11, Events subscribed)
- Amends: ADR-0012 (a second header, and one rename in the first)

## In brief

- Theme: Operating Xmip
- Subject: The operator boundary, and what a measurement is
- Name: The operator boundary
- Order: 4
- Concepts: Operator boundary, `xmip_operate.h`; Xmip URI, scope; Throughput, measurement, window; Health, worst active state

`xmip_module.h` is the boundary things plug **into**. There was never one to
drive Xmip **from outside**, which is why `xmip`, the PowerShell module and the
GUI could only answer questions about themselves: `abi`, `status` and `probe`
all describe the binding, and not one of them talks to a running Xmip.

**`xmip_operate.h` is the second boundary**, beside the first and versioned
apart from it, sharing only the primitives — `XmipStr`, `XmipStatus` and the
reader and writer pair. Above those the two have nothing in common: a Module
implements a table Xmip calls; a surface calls functions Xmip implements.

It carries four things an operator needs. **Health** as
observability-model.md already defines it, green through red, worst state
winning upward, every state drilling to its evidence. **Measurement**, which is
never a bare number: a scope, the thing counted, its unit and the window it
covers, because a Stream at a Receive Location and a Journey in a Process are
not the same quantity and Xmip does not pretend they are. **Reports**, the
historical counterpart. And **configuration** read, validated and reloaded —
never authored, because the node configuration format is still an open question
and a boundary that picks one closes it by accident.

**Scope is one tree, and it is the execution tree** ADR-0018 already builds and
validates at startup. A Party is a filter across that tree rather than a level
in it, because a Party is reachable through many endpoints on many nodes.

**Nothing here asks the hot path.** The runtime publishes snapshots and the
boundary reads them, which is section 6's rule — the thing that watches must
not be able to stop the thing it watches — stated as a property of the boundary
rather than as an aspiration in a document.

## Context

ADR-0014's amendment of 2026-08-26 made `xmip-core-abi` the interface *into*
Xmip — configuration, runtime, observing, eventing, auditing — and not only the
boundary Modules plug into. It recorded the consequence and left it open:

> **The ABI serves two audiences.** Module authors plug *in*; operator surfaces
> drive *from outside*. One header, two consumers, different stability
> expectations — a versioning question ADR-0012 did not have to answer when the
> boundary faced one way.

Nobody filed it, so the register never carried it. Meanwhile `xmip_module.h`
grew to twelve sections and every one of them faces inward: version, primitives,
status, descriptor, streams, host, module handle, vtable, and the transport,
message, path and contract traits. There is no connection to a node, no node
identity, no observation, no measurement, no report.

That is why both operator surfaces offer exactly `abi`, `status` and `probe`.
All three describe the binding. **Neither surface can reach a running Xmip**,
and the eighteen tests added to the PowerShell module on 2026-09-03 test a
binding with nothing behind it.

The requirement is the owner's, stated 2026-09-03: a command line and a
PowerShell module have to control configuration, get stats, and show the health
of the cluster and its nodes — with throughput reported for every kind of
thing, Cluster, Node, Receive, Process and Send.

Almost all of that is already architecture. observability-model.md section 6
defines health and its propagation; section 8 governs the Reports;
deployment-model.md section 8 says desired-state tooling places the TOML and the
TOML stays the source. What none of it has is a boundary.

## Decision

### 1. A second header, sharing primitives and nothing else

`include/xmip_operate.h` in `xmip-core-abi`, beside `xmip_module.h`.

It includes sections 2, 3 and 5 of the module header — `XmipStr`, `XmipStatus`,
and the reader and writer pair — and defines nothing that duplicates them. A
status means the same thing to both audiences or it means nothing to either.

Above the primitives they share no shape, because the direction is opposite. A
Module **implements** a `repr(C)` table that Xmip calls. A surface **calls**
functions Xmip implements. ADR-0012 clause 4 still holds for both: no
`dyn Trait`, no Rust layout, ever.

### 2. It versions independently

`XMIP_OPERATE_VERSION`, separate from `XMIP_ABI_VERSION`.

This is the versioning question ADR-0014's amendment left open, answered the
plain way. A module estate and an operator estate move at different speeds: a
surface gains a command far more often than a trait gains a method, and one
constant for both would force a module recompile for a change no module can
see.

### 3. Scope is the Xmip URI

The addressing form in observability-model.md section 7 becomes normative here,
which also gives it the decision record it never had:

```text
xmip://[userinfo@][host][:port]/path?query#fragment
```

Omitted userinfo means the caller's identity; omitted host means estate-wide.
Every call across this boundary that names a thing names it this way.

### 4. One scope tree, and it is the execution tree

```text
installation → cluster → node → host service → receive location
                                             │ xmip process
                                             └ send location
```

**This corrects observability-model.md, which carried two trees.** Section 6
said observation is navigable "from installation through Clusters, Nodes,
Parties and Endpoints"; section 7 said the hierarchy is
`installation → cluster → node → module → action`. Below the node they are
different trees, in one document, which ADR-0020 exists to prevent.

They were never rivals. Containment is what the Xmip Service already builds and
validates at startup — ADR-0018's execution tree, and real code. Effective
policy resolves down it, most specific winning, exactly as section 7 says.

**A Party is not a level in it.** A Party is reachable through many endpoints on
many nodes, so it is a filter across the tree, and section 6's navigation is a
second axis rather than the same one. Both are true; only one is containment.

### 5. A measurement is never a bare number

What crosses is a scope, the thing counted, its unit and the window:

```text
scope    an Xmip URI
counted  streams | messages | journeys | bytes | retrying | failed
unit     count | bytes
window   the interval the value covers, and when it was taken
```

**Because throughput is not one quantity in Xmip's own vocabulary.** A Stream
arrives, becomes a Message, and produces Journeys. At a Receive Location you are
counting Streams and bytes; in an Xmip Process, Journeys; at a Send Location,
Messages and bytes. terminology.md keeps those three words apart on every page,
and a boundary returning "throughput" as one number would conflate exactly what
the estate refuses to conflate.

Cluster and Node figures are **sums over that tree**, not a separate concept and
not a separate call. That is what makes "throughput for every kind of thing"
one mechanism rather than five.

An unpublished figure is absent, never silently zero. Every surface says the
six under their own names — there is no Received, Processed or Sent, because
those are the words this clause exists to keep apart (amendment of 2026-09-14).


### 6. The boundary reads snapshots and never counts on demand

The runtime publishes measurements asynchronously; this boundary reads what was
published. There is no call that makes execution wait for a number.

observability-model.md section 6 states the rule — *the thing that watches must
not be able to stop the thing it watches* — and section 5 says the same of
audit. Stated in a document it is an aspiration. Stated as a property of the
boundary it is a thing a reviewer can check, and a synchronous count becomes a
change somebody has to argue for rather than one that arrives by convenience.

Every measurement therefore carries when it was taken. A reader that cannot see
staleness will eventually mistake a stalled publisher for an idle estate.

### 7. Health is surfaced, not redefined

Green, yellow, red; worst active state propagating upward; every state drilling
down to its evidence. observability-model.md section 6 decided it and this
record does not reopen it — it gives it a C surface over the tree in clause 4.

### 8. Cluster health is aggregated by the surface

A node answers for itself. A surface asking about a cluster asks each node.

**There is no inter-node protocol.** Open problem 19 records it, ADR-0024
dissolved the lease that would have needed one, and this record does not
introduce one — a control-plane protocol is precisely what ADR-0014 says Xmip
does not define. Remote operation rides PowerShell Remoting over WinRM or SSH,
and the CLI over SSH, as already decided.

This is better than aggregating server-side and not merely cheaper. **A surface
that asks each node itself can tell "unreachable" from "reports itself
healthy".** A node aggregating for its cluster cannot: it has one answer for a
peer that is down and a peer that is lying. Unreachable is health information,
and the design that loses it is the worse one.

### 9. Configuration is read, validated and reloaded — never authored

Three operations: return the effective configuration, validate a proposed
document without applying it, and reload from what is on disk.

**Writing TOML through this boundary is refused**, and not on taste. The node
configuration format is open problem 14 with three competing shapes and no
resolution order between them. A boundary that accepts a configuration document
has chosen one, and a question closed by an implementation detail is a question
nobody decided. deployment-model.md section 8 already says desired-state tooling
places the configuration and the TOML remains the source; this agrees with it.

Validation is the half worth having now: an operator finding out at startup that
a node TOML is wrong is the failure this removes.

### 10. `XmipNode` is renamed to `XmipValue`

In `xmip_module.h` sections 10 and 11: `XmipNode` becomes `XmipValue` and
`XmipNodeKind` becomes `XmipValueKind`.

It is a node in a parsed representation — null, bool, number, string, binary,
sequence, map — and an operator boundary needs a handle on an Xmip **Node**, the
machine running the Xmip Service. terminology.md: one term for one concept, in
code, configuration, documentation and diagnostics.

Renamed now, while one crate and two surfaces consume it and ADR-0005 still
permits reshaping freely. After the operator boundary ships, the collision is in
two normative headers and every module author has read both.

## Amendment, 2026-09-05: the lifecycle exports, and who authors

Clause 9 said configuration is read, validated and reloaded — never authored —
and left where authoring happens implicit. The desktop editor made it concrete
(ADR-0014: the desktop host configures, the web host only watches, DSC deploys
at scale), and two runtime exports carry it:

- `xmip_start_v1(path)` reads a saved node configuration, validates it, and
  publishes what it planned as health. It takes a filesystem path — a saved
  file — because starting a node runs what is on disk.
- `xmip_validate_v1(configuration, …)` takes the configuration **text** the
  editor is holding, validates it, and publishes nothing. This is clause 9's
  "validate a proposed document without applying it": the editor's Validate
  button, checking a document before it is saved, against the same runtime that
  would start it. The report crosses as UTF-8, one problem per line.

Both are separate exported symbols, not entries in the `XmipOperate` table an
observer holds — an observer watches, a configurer acts, and the table stays
the watcher's. Authoring itself is still not on the boundary: the editor writes
the TOML file directly, and validation is the only configuration act the
runtime performs for it. Header section 6.

## Amendment, 2026-09-05: three states, no fourth

`XMIP_HEALTH_UNREACHABLE` is removed from `xmip_operate.h`. The owner's call:
common terminology, Green, Yellow and Red. A node that does not answer is
**Red**, with "no answer" as its evidence — a surface aggregating a cluster
says that about the node it could not reach, and an operator reads it the way
they read every other red.

Clause 8's reasoning stands unchanged: the surface is still the only thing
that can tell a node that did not answer from one that claims to be well. What
changed is the word it uses for the first, not the fact that it knows.

## Consequences

- `xmip-core-abi` gains `include/xmip_operate.h`, the Rust side of it, and a
  second version constant. Its specification document gains the second audience.
- `xmip-core-observe` publishes the snapshots clause 6 reads. Nothing about the
  message path changes; the publishing is the asynchronous path it already has.
- `xmip-core-cli` and `xmip-core-powershell` gain commands that reach a running
  Xmip for the first time. Their present three describe the binding and stay.
- observability-model.md sections 6 and 7 are corrected to one tree with Party
  as a filter. That is a documentation change this record makes rather than
  leaves to be discovered.
- The Xmip URI stops being a concept with no record. The ADR index listed it
  under *no decision recorded yet*; that entry goes.
- **The identity question ADR-0014 raised is not settled here and blocks
  shipping.** A surface holding runtime state in-process is a host process, and
  ADR-0022 clause 3 says different identity contexts must not share one. This
  record adds a second reason to settle it and settles nothing.
- Native libraries per platform and architecture, which ADR-0015's packaging
  does not yet cover, now apply to a second header as well.
- `Test-XmipModule` still cannot verify a .NET module, so every change to either
  surface lands under `-All`, unverified. That gate has to grow before this
  boundary carries weight.

## Amendment, 2026-09-14: two outcome counts

Clause 5 named four counted things when it was accepted: streams, messages,
journeys, bytes. It now names six, corrected in place. `XMIP_COUNTED_RETRYING`
is the number of work items awaiting another attempt; `XMIP_COUNTED_FAILED`
is the number of outcomes that ended unsuccessfully in the measurement window.
Both are counts, unit count, and they cross the way the four do: a scope, the
thing counted, the unit and the window. They do not change the words. What is retrying or
failed is a Journey or a Message, and the item behind the figure is ADR-0032's
business, not the figure's. The runtime maps both and publishes neither yet; a
surface shows an unpublished figure as absent, never as zero.

Proposed by an assistant session on 2026-09-12, in five pull requests that
merged without the record. The owner accepted the two counts on 2026-09-14 and
declined the rest of the proposal — ADR-0052's amendment of the same date says
what and why.

## Amendment, 2026-09-24: section 7, the rules a surface calls

The owner, 2026-09-24: *Code shall be uniquely placed, used by others, who in
turn have unique code used by others. It is common sense.* The surfaces wrote
again what the runtime's crates already decide — whether one scope is beneath
another (clause 3), the stage words, what a mood is called and painted, which
record is the worst — and a language boundary was the reason given. It is not
one: the boundary is crossed. `xmip_operate.h` gains a section 7 of eight
exported symbols, each a thin forwarder into the crate that owns the rule and
no rule of its own:

| Symbol | Forwards to |
|---|---|
| `xmip_scope_contains_v1` | `observe::Scope::contains` |
| `xmip_scope_parts_v1` | `observe::Scope::segments` |
| `xmip_stage_words_v1` | `node::Stage::WORDS` |
| `xmip_stage_declared_v1` | `node::Stage::declared` |
| `xmip_health_word_v1` | `observe::Health::word` |
| `xmip_health_named_v1` | `observe::Health::named` |
| `xmip_health_color_v1` | `observe::Health::color` |
| `xmip_health_order_v1` | `observe::Standing::worst_first` |

**Versioned by clause 2's own rule, additively.** Each is a separate optional
symbol with its version in its name, as `xmip_wait_change_v1` was: the
version-1 table is untouched and `XMIP_OPERATE_VERSION` stays 1, because no
existing symbol changed shape. A runtime that predates section 7 lacks the
symbols, and a surface binding them says which one is missing rather than
failing on a call. A change to one of them is a `_v2` beside it.

**Pure, and outside clause 6's concern.** None reads the snapshot or holds a
table, so none can make execution wait; each may be called from any thread,
before any node started. Strings come back borrowed from the caller's own
input or static in the library, and nothing handed back is freed by the
caller. Every call returns a status: `XMIP_E_MALFORMED` for text that is not
UTF-8, `XMIP_E_INVALID` for a mood section 3 does not define or a declaration
naming a word that is no stage — its REFUSED sentence written into the
caller's buffer the way `xmip_validate_v1` writes its report — and
`XMIP_E_NOT_FOUND` for a word that names no mood.

The runtime's `rule.rs` (now `src/ffi/rule.rs`, ADR-0050, refined 2026-09-25) implements them; `xmip-core-abi`'s `operate::rule`
declares their shapes, and the runtime's tests fail to compile if an export
drifts from them; `Xmip.Abi`'s `RuntimeRules` binds them once for every .NET
surface. ADR-0052's amendment of the same date says who calls each.


## Amendment, 2026-09-24 (later the same day): section 7 grows, and section 8 reads a publication

ADR-0052's amendment "the last cross-language copies, and a publication read
once" moved seven more rules to their owners. Section 7 gains seven symbols,
each a separate optional export under the same rules as the first eight —
pure, a thin forwarder, `XMIP_OPERATE_VERSION` unchanged:

| Symbol | Forwards to |
|---|---|
| `xmip_health_rolled_v1` | `observe::Health::rolled` |
| `xmip_counted_word_v1` | `observe::Counted::word` |
| `xmip_stage_counted_v1` | `observe::Counted::at` |
| `xmip_stage_pausable_v1` | `node::Stage::pausable` |
| `xmip_stage_location_v1` | `node::Stage::location` |
| `xmip_capability_published_v1` | `observe::capability::declared` |
| `xmip_capability_entry_v1` | `node::Capability::from_entry` |

A word that is no stage is `XMIP_E_NOT_FOUND`; a record that is no
capability record is `XMIP_E_NOT_FOUND`; a declaration naming a word that is
no stage is `XMIP_E_INVALID` with the node's name still written and the
refusal written as `xmip_stage_declared_v1` writes one.

**Section 8, a publication read by the runtime.** A surface that reads the
file a publisher wrote — a node's or a roll's snapshot — hands the text to
`xmip_publication_read_v1` and gets back a handle; `_head_v1`, `_records_v1`,
`_counts_v1`, `_nodes_v1`, `_links_v1` and `_run_v1` hand out what it read as
the header's values in section 5's fill shape (the records as
`XmipHealthEntry`, the counts as `XmipMeasurement`, the topology as the new
`XmipTopologyNode` and `XmipTopologyLink` with `XmipTopologyKind`,
`XmipTopologyOrigin` and `XmipCommunicationPattern`, the run's lists by
`XmipRunList`), and `xmip_publication_free_v1` releases the handle and
everything borrowed from it. A curve — the history file beside a
publication (ADR-0029), `observe::Curve` — is read the same way:
`xmip_curve_read_v1` into a handle, `xmip_curve_points_v1` as
`XmipMeasurement`s at the curve's node, `xmip_curve_free_v1`. Unlike section
7 it holds something, and says
so: every string borrows from the handle, and nothing is valid after the
free. It touches no running node, so clause 6 is not in play. A text that is
no publication is `XMIP_E_INVALID` with the reader's own words, as
`xmip_validate_v1` reports.

The runtime's `rule.rs`, `rule/node.rs`, `publication.rs` and `curve.rs` (all under
`src/ffi/` since 2026-09-25)
implement them;
`xmip-core-abi`'s `operate::rule`, `operate::publication` and the section 6
declarations beside them (`StartFn`, `ValidateFn`, which the language server
now calls through) declare their shapes; `Xmip.Abi`'s `RuntimeRules` and
`PublicationReader` bind them once.


## Amendment, 2026-09-25: section 9, a program's audit record

ADR-0062: every Xmip program audits through `xmip-core-audit`, and a .NET
program and PowerShell reach it through the runtime's library as they reach
section 7's rules. `xmip_operate.h` gains a section 9 of one symbol,
`xmip_audit_v1`, a thin forwarder into
`audit::program_audit::ProgramAudit::record` under section 7's rules — a
separate optional symbol, `XMIP_OPERATE_VERSION` unchanged, pure in clause
6's sense: it reads no snapshot and holds nothing afterwards.

It takes the program's name, the directory it was told (empty lets the
capability decide), the action, an `XmipPhase` and an `XmipSeverity`, a
message and the properties as key-then-value strings; it answers with an
`XmipKept` — suppressed, persisted, or held by the operating system's log
because the sink could not keep it — and, when not the sink, where and why
as UTF-8 in the caller's buffer, the way `xmip_validate_v1` writes its
report. `XMIP_E_INVALID` for a phase or severity the header does not define
or an odd property count; `XMIP_E_IO` when neither the sink nor the
operating system's log kept it. The record, its policy, the file sink and
the fallback are the capability's, never the forwarder's. Section 9 also
declares `XMIP_EVENT_SOURCE`, the Windows Event Log source the fallback
writes under, so the capability, the .NET fallback and the prerequisite
installer name it from one place.

The runtime's `src/ffi/audit.rs` implements it; `xmip-core-abi`'s `operate::audit`
declares its shape and its three enumerations, and the runtime's tests fail
to compile if the export drifts; `Xmip.Abi`'s `RuntimeAudit` binds it once,
reached as `RuntimeRules.Audit`, and `Xmip.Surface`'s `ProgramAudit` is what
every .NET program and both PowerShell modules call.


## Amendment, 2026-09-25: section 7 says where a scope sits

Open problem 25, row q: `Xmip.Surface`'s `ScopeTree.Node` took a scope's
first segment for its node, so the Monitor named the cluster as the node of
every record a roll publishes, and the PowerShell prompt looked for the
literal `node` segment itself — the scope's shape known in two surfaces and
known differently. Clause 4 puts the node beneath the cluster, and ADR-0053
gives a node the location `xmip:///<cluster>/node/<name>`; which segment that
is, and the stage of the message path beneath it, are `observe::Scope`'s now
(`node`, `stage`). Section 7 gains one symbol under its rules — a separate
optional export, pure, `XMIP_OPERATE_VERSION` unchanged:

| Symbol | Forwards to |
|---|---|
| `xmip_scope_node_v1` | `observe::Scope::node` and `observe::Scope::stage` |

It writes the node, borrowed from the scope, and the stage's static word,
each empty where there is none: the cluster is never a node, and a
cluster's or a node's name is never a stage. The runtime's
`src/ffi/rule.rs` implements it, `xmip-core-abi`'s `operate::rule` declares
its shape (`ScopeNodeFn`), and `Xmip.Abi`'s `RuntimeRules.Node` binds it;
ADR-0052's amendment of the same date says who calls it.


## Amendment, 2026-09-26: section 11, Events subscribed

ADR-0065: Events are subscribed from any language, in process through this
boundary. `xmip_operate.h` gains a section 11 of six symbols, each a separate
optional export under section 7's rules — `XMIP_OPERATE_VERSION` unchanged —
and each a thin forwarder into `xmip-core-event`'s process hub:

| Symbol | Forwards to |
|---|---|
| `xmip_event_subscribe_v1` | `event::hub::Hub::subscribe` |
| `xmip_event_listen_v1` | `event::hub::Subscription::listen` |
| `xmip_event_next_v1` | `event::hub::Subscription::next` |
| `xmip_event_batch_free_v1` | releases what `next` handed over |
| `xmip_event_unsubscribe_v1` | drops the subscription or listener |
| `xmip_event_publish_v1` | `event::hub::Hub::publish` |

**Unlike section 7 it holds something, and says so, as section 8 does:** a
subscription is a handle, and a drained batch is a handle whose Events borrow
from it until it is freed. The header adds `XmipAction` and `XmipOutcome`,
the `XmipEvent` and `XmipEventFilter` structs and a callback type. A
subscriber is a Party, authorized by the gate when it subscribes; a refusal
is `XMIP_E_AUTH` with the gate's sentence written as `xmip_validate_v1`
writes its report. Subscribe and listen take no Party (amendment
2026-11-11, below). It touches no snapshot, so clause 6 is not in play: a
publisher never waits for a subscriber, and `next` wakes on arrival.

The runtime's `src/ffi/event.rs` and `src/ffi/event/crossing.rs` implement
them; `xmip-core-abi`'s `operate::event` declares their shapes, and the
runtime's tests fail to compile if an export drifts; `Xmip.Abi` binds them
once for .NET, and C, C++, Java and Python bind the header beside it.


## Amendment, 2026-09-30: the library stays loaded

The runtime's library runs threads of its own that outlive every call: the
audit keeper that section 9's records are handed to, and a listening Event
subscription's thread. The C and C++ bindings closed the library after their
last unsubscribe, which unmapped the code the keeper runs, and the keeper
faulted on waking (an access violation in the bindings' verification). So
the library stays in the process once loaded, stated in section 1: on
Windows it pins itself as it loads (`src/ffi/resident.rs`, `DllMain`), on
ELF systems it is linked `-z nodelete` (`build.rs`), and on macOS dyld never
unloads a library holding thread-local variables. `FreeLibrary` and
`dlclose` release a reference and never unmap it; a binding may still close
the library. A test pins a system library and proves it stays mapped after
it is freed; `verify-event-bindings.ps1` loads and closes the real one.


## Alternatives considered

**One header for both audiences.** Rejected. It forces one version constant on
two populations that move at different speeds, and it puts the inward and
outward halves of the boundary in one file where a reader cannot tell which
direction a declaration faces.

**Aggregating cluster health on a node.** Rejected — clause 8. It needs an
inter-node protocol that does not exist, and it destroys the distinction between
a node that is unreachable and one that claims to be well.

**Throughput as a single counter per scope.** Rejected — clause 5. It reads as
the simpler design and it is simpler only because it has thrown away which
quantity it counted.

**Counting on demand at the boundary.** Rejected — clause 6. It is the obvious
implementation, it gives an exact answer, and it makes the observer able to
stall the observed. Snapshot staleness is the price and it is the right one.

**Writing configuration through the boundary.** Deferred, not rejected — clause
9. It becomes possible the day open problem 14 is decided, and not before.

## Provenance

The requirement is the owner's, given 2026-09-03: control configuration, get
stats, and show the health of cluster and nodes, with throughput reported for
Cluster, Node, Receive, Process and Send. Clause 5 exists because of the last
half of that sentence.

Clauses 1 to 10 are the assistant's drafting of it, on the owner's instruction
to settle the scope-hierarchy contradiction in this record rather than in a
separate one.

The reasoning in clause 8 about unreachable being health information is the
assistant's and is the clause most worth arguing with: it decides that the
estate has no cluster-wide view except the one a surface assembles, and an
operator who wants a single pane of glass will feel that before anyone else
does.

## Amendment, 2026-10-01: section 7 reads roles, not stage words

A node declares its roles now, and the stage words it used to declare are
gone (ADR-0056, amendment 2026-10-01). Section 7 changes with it, each
symbol still a thin forwarder and `XMIP_OPERATE_VERSION` unchanged:

| Symbol | Forwards to |
|---|---|
| `xmip_role_words_v1` | `node::NodeRole::WORDS` |
| `xmip_role_declared_v1` | `node::NodeRole::declared` |
| `xmip_role_stages_v1` | `node::NodeRole::stages` |

`xmip_stage_declared_v1` is deleted, not deprecated: pre-GA, a wrong thing
goes with every use. `xmip_stage_words_v1` stays — the stage words are the
scope segments a stage is named by. `xmip_capability_published_v1` and
`xmip_capability_entry_v1` keep their shapes and fill the node's roles where
they filled its stages; a word that is no role is `XMIP_E_INVALID` with the
refusal written as `xmip_role_declared_v1` writes one. Section 8's run list
`XMIP_RUN_CAPABILITIES` is `XMIP_RUN_ROLES`, the same value, read from
`[run].roles`.

## Amendment, 2026-10-06: a reading names its artifact by kind and name

The owner, 2026-10-06: *from an operator view the technology is not
important, it is what is failing. The readings should be like xmip uris.*
Beneath the cluster, and beneath a node where one is named
(`xmip:///<cluster>/node/<node>`, ADR-0053), two segments name an artifact:
its kind, then its name.

```text
xmip:///<cluster>[/node/<node>]/ReceivePort/<name>/ReceiveLocation/<name>
xmip:///<cluster>[/node/<node>]/WorkProcess/<name>
xmip:///<cluster>[/node/<node>]/SendPortGroup/<name>
xmip:///<cluster>[/node/<node>]/SendPort/<name>/SendLocation/<name>
```

- **The node is optional.** Without it the URI names that artifact on every
  node of the cluster running it.
- **A Port contains its Locations**, so clause 4's tree gains the Port as a
  level.
- **A Send Port Group stands beside its Send Ports, not above them.** A
  Subscription to it takes the Message to each Send Port, each with a
  Journey of its own: fan-out, not containment.
- **A Party is never a segment** (clause 4). Where a configured Party is
  involved, the reading shows it, on its face or in a tooltip.

The stage segments written today, `…/receive/<Location>`,
`…/send/<Location>` and `…/process/<name>`, are replaced, not kept beside
([decided, not built](../architecture/estate-map.md#artifact-scope)).

## Amendment, 2026-10-12: sections 17 and 18, a node reached at its operate address

ADR-0014's amendment of this date moved the remote surfaces off SignalR onto
gRPC to a node's operate listener (ADR-0067); the surface's end is the
runtime's, so every language follows a node the same way.

- **Section 17, a node reached at its operate address.**
  `xmip_remote_open_v1` over `host:port`, presenting a PEM certificate with
  its key and trusting PEM anchors; `xmip_remote_publication_v1` reads the
  node's publication as its file holds it, for section 8's reader;
  `xmip_remote_wait_v1` waits on the follow, which holds the node's wait on
  a connection of its own and recovers on its own loop (ADR-0052, note of
  2026-10-05); `xmip_remote_act_v1` asks an act on section 14's nouns as the
  identity the certificate proves; `xmip_remote_end_v1` and
  `xmip_remote_free_v1` end it. A program hosting a node through the
  boundary serves it on `xmip_operate_serve_v2`, posts what it publishes
  with `xmip_operate_post_v1` and stops with `xmip_operate_serve_stop_v1`.
- **Section 18, a person's security role and the one gate.**
  `xmip_security_role_named_v1`, `xmip_security_role_words_v1` and
  `xmip_act_admitted_v1`: the rule `GatedOperator` wrote in .NET moved below
  the boundary, so a node's operate listener and every screen refuse an act
  in the same words (ADR-0009). Named for the security role, apart from
  section 7's node roles (`xmip_role_words_v1`).

Optional symbols, as section 7's; `XMIP_OPERATE_VERSION` is unchanged.

## Amendment, 2026-11-10: the protocols between nodes

Clause 8 says there is no inter-node protocol. Since ADR-0067 a node has
one address and its planes are listeners on it: the Storage listener is
built (ADR-0067, amendment 2026-10-22), and a node reaches Xmip Storage on
another over it; the sync and alive listeners are decided and not built,
and the sync plane is part of the cluster consolidation open problem 19
records. Clause 8's rule, that a surface asking about a cluster asks each
node, is not reopened here.

Provenance: the assistant's, 2026-11-10, bringing the record to what is
built.

## Amendment, 2026-11-11: subscribe and listen take no Party

Section 11's `xmip_event_subscribe_v1` and `xmip_event_listen_v1` named the
subscribing Party as text, and the runtime made it a proven identity no
gate had proven. Under the owner's rules of 2026-11-10 — a Party only from
what the sender proved, and no Guest fallback (ADR-0019, amendment
2026-11-11) — that argument is deleted, changed in place and not as a
`_v2`, in the header, `operate::event`'s shapes and every binding:

- The subscriber is the account the operating system says the calling
  process runs as, proven as `peer-credentials` and resolved to the one
  Party of the nodes serving in that process whose identity names it
  (`plane::caller::subscriber`). One no Party holds, one more than one
  holds, and a process where no node serves are refused `XMIP_E_AUTH` with
  the sentence in `said`, and audited in the program's audit with who
  asked and what for.
- Only code in a node's own process can be such a subscriber. No export
  lets a node serve in a surface's process — `xmip_start_v1` validates and
  plans and runs nothing (open problem 20) — so a surface subscribing
  through section 11 is refused today (ADR-0065, amendment 2026-11-11;
  open problem 66).

`XMIP_OPERATE_VERSION` is unchanged: the symbols keep their names, and
their argument lists are the boundary's own, held by the runtime's tests.

Provenance: the defect is the trust path review's, the rules the owner's,
2026-11-10; the in-place change is the assistant's, 2026-11-11.

## Amendment, 2026-11-11: a stage's title, and what is configured at it

The owner, 2026-11-10, of what the demo shows: *it is "Work Process", never
"Process"*. A surface capitalized the stage word, so the middle card read
`Process`. Section 7 gains one thin forwarder, `XMIP_OPERATE_VERSION`
unchanged and the symbol bound as required, as every section 7 symbol is:

| Symbol | Forwards to |
|---|---|
| `xmip_stage_title_v1` | `node::Stage::title`: Receive, Work Process, Send |

`xmip_stage_location_v1` keeps its shape and now answers in the owner's
capitals what sits directly beneath each stage today: Receive Location,
Subscription, Send Port. A Subscription routes to a Send Port, never a Send
Location, so the runtime publishes a Send Location of a Port named apart
from it beneath that Port, `<node>/send/<Port>/<Location>`
(`ExecutionTree::beneath`; ADR-0018, amendment 2026-11-11), and the Send
card counts Ports alone. The scope keeps its stage word, `process`, until
the kind-and-name layout of 2026-10-06 is built, so clause 4's drawing reads
`receive location | subscription | send port` beneath a node, and clause
5's "in an Xmip Process" is in a Work Process. `English.Stage` reads the
title through the runtime and no .NET code capitalizes a stage word any
more; one rule in `Xmip.Surface`, `ScopeIndex.Label`, reads a stage segment
by its title wherever a surface shows one — a crumb, a drill row, a
Configuration row. The prompt keeps its letters R, P and S, the stage
word's first, as the owner set them (ADR-0052).

**The owner decides the words.** *Subscription* for the process stage's
children and *Send Port* for the send stage's are the assistant's reading
of the records, not the owner's call, which the ERP design's review asked
to be his (*let the owner decide whether the card words become Subscription
and Send Port*). He is asked in one line; his answer is recorded here. Until
then the Work Process card says *Subscription ×N · no Work Process placed*
while no Work Process is placed on any node
(`IOperatorSurface.NoWorkProcessPlaced`), so it never teaches that a
Subscription is a Work Process.

**Section 8 gains `xmip_publication_from_to_v1`,** and section 14's list
gains `send_ports`, `XMIP_OPERATE_VERSION` unchanged, both bound as section
8's and 14's other symbols are:

| Symbol | Forwards to |
|---|---|
| `xmip_publication_from_to_v1` | `observe::topology::from_to`: where the work observed at a scope of a read publication came from and went — `from`, `to`, `hops`, `unrouted`, `line`, `path`, every word the runtime's |
| `send_ports` in `xmip_subscriptions_v1`'s and `xmip_publication_subscriptions_v1`'s list | `ConfiguredSubscription::ports`: the Send Ports a Subscription's destination reaches |

`Xmip.Abi` asks the first for every thing a publication's topology draws as
it reads it (`TopologySnapshot.Paths`), and `IOperatorSurface.FromTo` answers
a scope with the nearest drawn thing's at or above it, which every row,
command and cmdlet shows (ADR-0052, amendment 2026-11-11). Section 14 lists
no Subscription of a node that routes by none, and refuses an act on one in
words (ADR-0018, amendment 2026-11-11).

Provenance: the owner's words of 2026-11-10; the symbols are the
assistant's, 2026-11-11 (ADR-0052, amendment 2026-11-11); the review the
same day moved the send stage's word to Send Port, put the label rule in one
place and added section 8's from and to.

## Amendment, 2026-11-12: a node waits on its queues over the Storage listener

The amendment of 2026-11-10 lists what passes between nodes. One exchange
is added over the Storage listener, and nothing else: a node holds a
bounded wait open on a Storage node, naming the queues it takes from and
where it last saw each stand (wire operation 37, admitted as `read`
`wait_queues`), answered with the queues that moved (answer 26) as soon as
a write on any node puts a Journey in one, with none once its bound or the
Storage node's `[tuning] storage_wait` passes, and refused as a standby's
where that Storage node stops or is the primary no more, so the node asks
the next; a node whose waiter stops ends its wait by its token over another
connection (operation 38, `read` `end_wait`). Until then Xmip Storage told
no node of a write another made (open problem 46; ADR-0018, amendment
2026-11-12). The sync and alive listeners stay decided and not built
(ADR-0067, amendment 2026-11-12); clause 8's rule, that a surface asking
about a cluster asks each node, is not reopened.

Provenance: the assistant's, 2026-11-12, bringing the record to what is
built.

## Amendment, 2026-11-12: the wait over the Storage listener answers with what is due

The same exchange carries more, and nothing else new passes between nodes
(open problem 46; ADR-0018, second amendment 2026-11-12): a wait (operation
37) names, beside the queues a node takes from, the heads of the sequences
and the Instances and keys of the Instance Key table that what it passed
over waits on, each with where it last saw it stand, and how many of what
is due in each queue that moved the answer is to carry; the answer (26)
carries, for each that moved, where it stands, and for a queue, the first
of what is due in it as the Storage node read it answering. Both are
`read` as before. A node that names more while its wait is held ends that
wait by its token over another connection (operation 38), and asks again
naming it. One request is added, a read (operation 39, `read`
`read_claimed`, answered 27): what a node acts on under the claim it took
on a Journey — its place in its queue, the Journey, the Message it holds
last and that Message's Stream's record — which it asked as four reads one
after another until then.

Provenance: the assistant's, 2026-11-12, bringing the record to what is
built.

## Amendment, 2026-11-13: a monitoring node gathers the cluster's view

Clause 8 is reopened for one role. The two amendments above said it was
not; the owner decided otherwise on 2026-11-12, agreeing to the design of
that day: *may a monitoring node gather the cluster's view, asking each node
as a surface would, saying what it could not reach? Recommended: yes.*

- **A node declaring the monitoring role gathers**
  (`node::Capability::gathers`, by the role, never a name). It follows
  every member of its cluster — who they are is its membership through
  Xmip Storage (ADR-0056, amendment 2026-11-13) — over each member's
  operate listener as an Observer there, exactly as a surface follows a
  node, and itself in process through its own publication, never over its
  own listener. It assembles the cluster's view with the one gatherer
  (`runtime::plane::gather`): each member's own snapshot merged, the
  cluster's rollup, the drawing by role, and each member's `<node>/reached`
  — reached where it is, *did not answer* and why, or *stopped in order*
  and when. What this clause protects stays: unreachable is health
  information, told apart from a member that reports itself healthy.
  When the membership changes, the members are followed anew
  (`runtime::plane::monitoring`).
- **A vantage point, said.** The gathered publication's scope is the
  cluster's, and its source names who gathered it and how many members it
  reached: *CL1, gathered by OP1: 9 of 9 nodes reached*. A partition can
  make the monitoring node and an operator see differently; the source
  says whose view it is, and every surface may still follow any node
  itself.
- **A call of its own.** The operate listener answers `Cluster` and
  `ClusterWait` only at a node declaring monitoring; every other refuses
  both in words naming the role, after the caller's own role is judged, so
  a caller holding none learns nothing of the node's roles. `Publication`
  stays the node's own, so a monitoring node gathering another reads that
  node's own publication and never a copy of a cluster. Each view is
  written once, as the text a publication file holds, and every call
  answers from that text.
- **Section 17.** `xmip_remote_cluster_v1` reads it: `XMIP_E_UNSUPPORTED`,
  with the node's refusal, where the node gathers none, so a surface
  follows the node's own publication there, decided by that answer and
  never by a name. That answer is a kind of its own on the wire, and
  everything decides by the kind, never by its words, which are for a
  person. `xmip_remote_wait_v1` takes `follows`, which publication it
  follows — `XMIP_REMOTE_FOLLOWS_NODE`, `XMIP_REMOTE_FOLLOWS_CLUSTER`, or
  `XMIP_REMOTE_FOLLOWS_ANSWERED`, the cluster's where the node answers one
  and else its own, decided by the runtime from the node's answer as each
  connection is made, so no surface asks again and again which — and says
  which it follows in `out_follows`; both changed in place before general
  availability as subscribe was (amendment 2026-11-11). A handle follows
  what its first wait names. `xmip_operate_post_cluster_v1` lets a
  program hosting a node serve a cluster's view it gathered the same way:
  it gathers by posting one, and until then its listener refuses `Cluster`
  in the same words. Optional symbols; `XMIP_OPERATE_VERSION` is unchanged.
- **Still no protocol of its own.** The monitoring node reads over operate,
  as an Observer, rather than over the sync plane, which is not built
  (ADR-0067, amendment of this date). Every node lists the monitoring
  nodes as Observers, written with the environment (ADR-0009, amendment of
  this date).

Built 2026-11-13, the runtime's half, the assistant's: the calls
(`plane::call`, `plane::role`, `plane::served::read`), the follow of either
publication (`plane::remote::cluster`), the gathering
(`plane::monitoring`, `running::gathering`) and the exports
(`ffi::remote::cluster`, `ffi::served::cluster`). Held by the runtime's
tests (`tests/plane/clustered.rs`; the exports' own across the C boundary)
and by its timing program (`tests/measured/clustered.rs`: `Cluster`
answered from a view of nine members within the millisecond over loopback
TLS). The operator surfaces read it through section 17 (ADR-0052).

## Amendment, 2026-11-13: a scope's rule is Foundation's

**Provenance.** The owner, 2026-11-13: *Do we have all code in the
modules, repos that we should. This is a refactoring statement*, and *fix
it*. Where the scope rule sits is the assistant's, in the placement plan
put to him the same day.

- **`Scope` and the one wildcard are `xmip-core-node`'s**: `node::Scope` —
  a scope read as its path, its segments, containment (clause 3), the node
  it is on and its stage (clause 4) — and `node::wildcard`, beside
  `node::Stage`, which a scope's stage is read as. The Event's filter is
  Foundation and asks containment, and a Foundation crate depends on
  Foundation and Library alone (ADR-0058 clause 3); observe, the audit and
  the runtime ask the same rule from above it. What an operator acts with
  (`Act`, `Noun`, `Order`), what is unheard, the Event subscription's
  record, the pause state and whether a hidden run is shown stay
  `xmip-core-observe`'s.
- **Section 7 forwards to it**: `xmip_scope_contains_v1` to
  `node::Scope::contains`, `xmip_scope_parts_v1` to
  `node::Scope::segments`, `xmip_scope_node_v1` to `node::Scope::node`
  and `node::Scope::stage`, and `xmip_scope_matches_v1` to
  `node::wildcard::matches`. The symbols, their signatures and every
  answer are unchanged, and `XMIP_OPERATE_VERSION` with them.
- **Section 11 forwards to the cluster's hub**: Events are delivered by
  `xmip-core-cluster`'s `delivery` since the same day (ADR-0065, amendment
  of this date), so `xmip_event_subscribe_v1`, `xmip_event_listen_v1`,
  `xmip_event_next_v1` and `xmip_event_publish_v1` forward to
  `delivery::hub::Hub` and its `EventSubscription`, unchanged at the
  boundary.

Built 2026-11-13, the assistant's. Held by `xmip-core-node`'s tests of
`scope.rs` and `wildcard.rs`, the runtime's tests of the exports
(`src/ffi/rule.rs`) and `Xmip.Surface.Test`'s `ScopeTreeTest` and
`ScopePatternTest`.

## Amendment, 2026-11-16: `xmip_operate.h` is implemented by xmip-core-operate

**Provenance.** The owner, 2026-11-13: *Do we have all code in the modules,
repos that we should. This is a refactoring statement*; shown the placement
review, *Good that you found it, fix it*; and on 2026-11-16, *Go ahead*, to
the repository it names. Where each file went is the assistant's.

- **Where the boundary is implemented.** Every export of this header lives
  in xmip-core-operate (Operation, `module/core/operation/operate`), in its
  one folder that may hold unsafe code, `src/ffi/` (ADR-0050, amendment of
  this date), over xmip-core-runtime, which never depends on it (ADR-0058,
  amendment of this date). Until this day they were the runtime's
  `src/ffi/`; every file moved whole and nothing was copied. The table's
  state, what a surface's table answers from and what `xmip_start_v1`
  publishes, moved with them (`operator.rs`), and so did the header's
  integers for the crates' enums (`wire.rs`).
- **The library is `xmip_core_operate`**: `xmip_core_operate.dll`,
  `libxmip_core_operate.so`, `libxmip_core_operate.dylib`, and for iOS
  `xmip_core_operate.xcframework`; the runtime is an rlib alone. Section 1
  is the library's own: it pins itself as Windows loads it
  (`ffi/resident.rs`) and is linked `-z nodelete` elsewhere (its
  `build.rs`). Every surface finds it by the rule it always did
  (`RuntimeLibrary`, `XMIP_RUNTIME_LIBRARY`, `xmip.runtime.library`), the
  setting and the variable keeping their names.
- **The boundary itself is unchanged.** The same 119 `xmip_*` symbols, and
  `DllMain` on Windows, with the same signatures, and
  `XMIP_OPERATE_VERSION` with them; the remote build (`remote`) exports the
  same 66 of them it did. The loader that opens a module's library is the
  far side of `xmip_module.h`, not of this header, and stays the runtime's.

Built 2026-11-16, the assistant's. Held by xmip-core-operate's tests of
every export, the runtime's tests of the plane and the loader, the .NET
surfaces' tests over the library, and `test/Unsafe.Test.ps1`.

## Amendment, 2026-12-03: what a figure and a mood mean, and the pressure on one line

ADR-0076 clause 5: every surface shows the pressure on what a node bounds,
every item carrying its meaning as its tooltip (ui-style.md section 1), the
runtime's words and never a second copy of them. Section 4 gains the ten
pressure kinds, `XMIP_COUNTED_THREADS` (7) to `XMIP_COUNTED_ROOM_BYTES`
(16), and three thin forwarders are added, `XMIP_OPERATE_VERSION`
unchanged, each bound as required as every symbol of its section is:

| Symbol | Section | Forwards to |
|---|---|---|
| `xmip_counted_meaning_v1` | 7 | `observe::Figure::of`'s description: what a counted kind's figure means, in one sentence |
| `xmip_health_meaning_v1` | 7 | `observe::Health::meaning`: what a mood means, in one sentence |
| `xmip_pressure_line_v1` | 28.3 | `operate::surface::english::pressure`: the published pressure figures on one line, `threads 40  threads_most 48` |

The two meanings are static, `XMIP_E_INVALID` for a value section 3 or 4
does not define. The line takes ten flags and ten values in section 4's
order, `XMIP_COUNTED_THREADS` first, and writes nothing for a figure not
published. A screen gives a mood its meaning and its evidence as the mood's
tooltip and each figure its meaning; a text surface prints the same words
beside them (`xmip show`, `Get-XmipScope`'s `MoodMeaning` and each
`PressureFigure`'s `Meaning`).

Built 2026-12-03, the assistant's. Held by xmip-core-abi's tests of the
header, xmip-core-operate's tests of each export, `Xmip.Abi.Test`,
`Xmip.Operate.Test`, `Xmip.Surface.Test`, `Xmip.Gui.Test`, the command
line's tests and the PowerShell module's.
