# ADR-0031: Configuration is TOML; JSON is transport

- Status: Accepted
- Date: 2026-09-05
- Related: ADR-0011 (module and repository naming), ADR-0030 (prefix external
  names), ADR-0028 (the Xmip System Tests), ADR-0029 (observation has history),
  ADR-0015 and ADR-0018 (amendments 2026-10-01: Xmip Storage, and a node's
  configuration read into memory)

## In brief

- Theme: The shape of the estate
- Subject: What Xmip configures itself in, and what it moves data in
- Name: Configuration is TOML; JSON is transport
- Order: 6
- Concepts: Configuration, TOML; Transport, JSON

**Xmip configures itself in TOML and never in JSON. JSON is for transport —
content in memory or on the wire — and never for configuration.** The estate's
own files on disk are TOML; JSON that appears does so as data being carried or
validated, not as a file Xmip reads its settings from.

## Context

The owner's rule, stated repeatedly across 2026-09-04 and 2026-09-05 and each
time after the assistant reached for JSON where it did not belong: *"Xmip does
not use JSON for configuration at all, anywhere"*; *"there will always be JSON
transport"*; *"we only want JSON in memory or on the network, not as
configuration."* It is written down here so it is not re-litigated a fifth time.

The estate already lived this before it was recorded: `architecture.json` was
deleted for `architecture.toml`, and the .NET hosts read `gui.toml` through
a TOML configuration provider rather than `appsettings.json`.

## Decision

### 1. Configuration is TOML

Everything Xmip reads its own settings from is TOML: `architecture.toml`, node
configuration, `gui.toml`, and any file that follows. There is no JSON
configuration anywhere in the estate, and none is to be added.

### 2. JSON is transport

JSON is for data in motion — content on the wire, a message body, a payload a
Contract validates. That is the case the estate keeps JSON for, and it is always
available: Xmip has to speak JSON to the world.

### 3. On disk is TOML, even for data the estate writes for itself

A file the estate persists — configuration or its own runtime data, like the
System Tests' snapshot and history — is TOML. JSON is reserved for what lives in
memory or on the network. A persisted file is neither, so it is TOML. (ADR-0029
clause 5 applies this to the history file.)

### 4. What is not Xmip's to choose

Two kinds of JSON are outside this rule because Xmip does not own their format:

- **Foreign tooling files.** `global.json`, `launchSettings.json` and
  `packages.lock.json` are .NET SDK artifacts in fixed formats. They are not
  Xmip configuration and cannot be TOML; they stay as the SDK requires.
- **Content that happens to be JSON.** A Stream whose payload is JSON is data
  being carried or validated, not a file the estate configures itself from —
  clause 2, not a violation of clause 1.

## Consequences

- A new setting goes in a TOML file; a new persisted artifact is written in TOML;
  a new data exchange with the outside may be JSON.
- The distinction to check is not the format but the role: is this Xmip reading
  its own settings, or Xmip moving data? The first is TOML, the second may be
  JSON.

## Provenance

The rule is the owner's, stated across 2026-09-04 and 2026-09-05 and finally
*"write every decision down."* Clauses 1 to 4 are the assistant's drafting of it,
on that instruction.

## Amendment, 2026-09-24: an Xmip Process's lists default to empty

The owner, 2026-09-24, on open problem 25 row (b): an Xmip Process's
`required_modules`, `xmip_subprocesses` and `extensions` **default to empty
when the document omits them**, as the document's top-level lists
(`modules`, `xmip_processes`, `receive_locations`, `send_locations`) already
do; an Xmip Subprocess's `required_modules` and `extensions` likewise. An
Xmip Process that needs no module and has no Subprocess or Extension says
nothing about them, and the desktop editor does not have to write three empty
lists for an Xmip Process it adds.

What the runtime cannot start without still has no default: the `start` of
an Xmip Process, and a Location's `transport`. A document without them is
refused, never completed. A Location's `start` has a meaning when absent
since 2026-10-13 (ADR-0014, amendment of that date): only `true` starts a
Receive Location, Send Port or Send Location, and nothing or `false` leaves
it known and not started (`configure::NOT_STARTED`). Both are read by
`xmip-core-configure`, which reads the one document, and so by
`xmip_validate_v1` for every surface
(ADR-0027, amendment 2026-09-05).

The format itself is still open problem 14; this settles what one key means in
the shape that exists. Held by
`module/platform/configure/src/lib.rs`
(`a_process_that_names_no_list_reads_them_as_empty`) and
`module/platform/runtime/src/start.rs` (`a_minimal_process_validates`);
described in `module/platform/configure/doc/node-configuration.md`.

Provenance: the ruling is the owner's, 2026-09-24; the wording is the
assistant's.

## Amendment, 2026-09-26: configuration lives in files, never in a database

The owner, 2026-09-26: *the route rules shall be stored in the TOML
configuration files. We do not want configuration in a database like
BizTalk. Databases are for runtime and history, not configuration.* Every
piece of configuration — a node's, an Xmip Application's routes and
everything a designer draws (ADR-0064) — is a TOML file in the repository,
read by `configure`. No database holds configuration, and nothing is
configured by writing a row. The stores ADR-0015 names hold what happens:
RocksDB the runtime's state, SQLite its history and the records an operator
queries — never what was configured.

## Amendment, 2026-10-01: a node holds its TOML as its execution tree

The owner, 2026-10-01: *The TOML configuration should be read to an in memory
database. The TOML configuration can be changed by operation tools or
editors, but will not go in use until thread or process is started, reused.
I guess that's why SQLite was there. But runtime matter has to be central so
other nodes with matching NodeRoles can pick up.* Later the same day he
decided: *So no in-memory database it is.*

- **Each node reads its TOML configuration once, as it starts, and holds it
  as its execution tree in memory** — its Locations, its Subscriptions with
  their compiled filters, its Xmip Processes, its Send Ports — which
  `build_execution_tree` in `xmip-core-runtime` already builds (ADR-0018
  clause 4, phase 2). That tree is the node's configuration at runtime, and
  routing matches against its compiled filters (`runtime-model.md`
  section 9).
- **No in-memory database.** One would be a second copy of the tree. It is
  added only if something needs to query configuration in ways the tree does
  not answer.
- **A changed TOML file takes effect when the thread or Host Service that
  uses it is started again**, reused, never mid-flight. The operation tools
  and editors change the TOML file, never a database.
- **Nothing configured is central.** Xmip Storage (ADR-0056, amendment of
  this date) keeps runtime matter centrally — the Ledger, its claims and its
  state — so another node with matching node roles can pick up, and its
  administration database keeps what must be shared and kept over time:
  audit history, operator state (what is paused, by whom, when, which every
  node honors), deployment state and cluster membership. It holds no
  configuration (`deployment-model.md` section 7).

This agrees with the amendment of 2026-09-26: *Databases are for runtime and
history, not configuration.* It settles the question a record of earlier the
same day had raised, that a central database would hold configuration loaded
at startup.

Provenance: the owner's rulings, quoted. The list of what the tree holds is
the runtime's own; the wording is the assistant's.

## Amendment, 2026-10-01: where the runtime's settings are configured

**Provenance.** The owner, 2026-10-01, on six settings the runtime needed and
configuration had no place for: *sort it and present a solution*. The
assistant presented one, and the owner: *If there are no questions, write it
down.* Two points were then asked one at a time, and the owner answered
each *Yes*: processing depth sits on the Receive Location, as
`runtime-model.md` section 6 says (the interaction type beside it was taken
off on 2026-10-29, ADR-0013's amendment: every transport is
request-response); and audit policy
works like retention, `[audit] default` per node, overridable per Port and
per Location. The key names are the assistant's drafting.

The keys, all TOML (`runtime-model.md` section 20, *Where the runtime's
settings are configured*):

- **An Xmip Application's document.** `[[receive_ports]]` with `name`; each
  `[[receive_locations]]` names its `receive_port` (refused without one) and
  states `depth` (`transfer`, `light`, `context`). `[[send_ports]]` gains
  `send_locations` (tried in order), `retry = { attempts, backoff }` on the
  active Location, `failover` (`next`, `none`), and `correlation`,
  the cluster's set its Journeys pass it by one at a time per key (the
  amendment of 2026-10-22 below).
- **A node's configuration.** `[[parties]]` with `name` and `identities`
  (ADR-0019), so `[receive_locations.accept] party = [...]` names them;
  `[retention] default`, overridable per Port; `[audit] default`,
  overridable per Receive or Send Port and per Location.

Each is read into the node's execution tree as it starts, like everything
else configured (the amendment above).

Built 2026-10-03, the Application's keys: an Xmip Application is a section
of `cluster.xmip` (the amendment of 2026-10-03, ADR-0064), and
`xmip-core-configure` reads its `[[receive_ports]]`, each Receive
Location's `receive_port` and `depth`, and each Send Port's
`send_locations`, `retry`, `failover` and `correlation` (`port.rs`). A
Receive Location without its Port, naming one the Application does not
declare, or without its depth, is a problem of the
Application, refused at startup phase 3; the execution tree holds the
Receive Ports a node's bound Receive Locations are at and the Send Ports
it takes, with their policy. How a Send Port's `send_locations` relate to
the one Send Location its binding gives it is not yet decided. The node's
keys — `[[parties]]`, `[retention]`, `[audit]` — are not read yet.


## Amendment, 2026-10-02: Subscriptions are shared through Xmip Storage

The owner, 2026-10-02: *Routes are defined in TOML, read into Storage at
Xmip Host Service startup, read from Storage when needed and kept in memory
until "not used for a while".* Asked whether they are shared across the
cluster: *They are shared.*

- **A Host Service writes its Subscriptions — the routes — into Xmip
  Storage's administration database as it starts.** They are shared: any
  node with a routing role routes a Message another node received.
- **Routing reads the Subscriptions from Xmip Storage when it needs them,
  compiles their filters, and keeps them in memory until they have not been
  used for a while**; the next use reads them again. **A while is one
  hour** (the owner, 2026-10-02, on the assistant's calculation: a miss is
  one read from a Storage node, about 1 ms; a compiled filter is a few KB,
  so 10,000 Subscriptions are about 40 MB; an hour keeps every route that
  runs hourly or more often in memory, and a daily route pays one miss a
  day).
- **A Host Service that writes changed Subscriptions makes every node drop
  the ones it holds** (the owner, 2026-10-02), so a route in constant use
  does not stay stale. Xmip Storage keeps a generation of the Subscriptions,
  raised by each change, and answers it with every Ledger write; a node
  that sees a newer generation drops what it holds and reads again. No
  extra round trip is made for it.
- **TOML stays the only place configuration is written.** Xmip Storage holds
  what the Host Services read from their TOML at start, never a change of
  its own; the operation tools and editors change the TOML file, never a
  database. A changed TOML file takes effect when the Host Service that
  reads it is started again, never mid-flight.
- The rest of a node's configuration — its Locations, Xmip Processes and
  Send Ports — is held as its execution tree in memory, as the amendment of
  2026-10-01 says.

This narrows the amendment of 2026-10-01, *Nothing configured is central*,
and that of 2026-09-26, *No database holds configuration*: the
Subscriptions are central, as a copy of the TOML that is never edited where
it is held.

Provenance: the owner's rulings, quoted; the wording is the assistant's.

## Amendment, 2026-10-03: one `cluster.xmip` per cluster, sliced to each node

**Provenance.** The owner, 2026-10-03: *All these outwards, hardware
assumptions and calculations should be configurable per cluster and node.
Kept in the Cluster TOML file*; *There is one xmip.toml file per cluster.
When deployed the sections regarding a node will be sliced to that node.*

- **A cluster's configuration is one file, `cluster.xmip`.** What the whole
  cluster shares is in it once; what concerns one node is in that node's
  sections, `[nodes.<name>]`.
- **Deployment slices it.** Desired state (`deployment-model.md` section 8)
  writes each node the cluster's shared sections and that node's own, and
  the node reads its slice at start, as it reads its configuration today
  (the amendment of 2026-10-01). Where both say a value, the node's wins.
- **Every outward and hardware assumption is configured there**, per
  cluster and per node: the TCP segment and the segments a chunk holds
  (`runtime-model.md` section 3), the receive pool's threads per hardware
  thread and its idle time, the Send pool's likewise and a send's claim
  lease and scan (`send_threads_per_hardware_thread`, `send_idle`,
  `send_lease`, `send_scan`, built 2026-10-03 with the send step,
  `runtime-model.md` section 10), the Work Process step's scan of its
  queues (`work_scan`, built 2026-11-12; ADR-0066, amendment 2026-11-12;
  until then a constant), the Work pool's threads per hardware thread, the
  most turns that step holds at once (`work_threads_per_hardware_thread`,
  built 2026-11-12; ADR-0066, third amendment 2026-11-12; until then the
  Send pool's figure), a polled Receive Location's rest after a
  receive that found nothing and after a failure that may mend
  (`receive_poll`, `receive_backoff`, built 2026-10-12, `runtime-model.md`
  section 5), the recovery sweep of a Location whose far end tells it of a
  change (`receive_sweep`, built 2026-10-20; ADR-0024, amendment
  2026-10-20), how long a stopping Receive Location drains what its far end
  already let go of (`receive_drain`, built 2026-10-15, the same section),
  how long each read of a TLS handshake a Receive Location terminates waits,
  apart from the Location's own wait (`receive_handshake`, built
  2026-10-20; ADR-0033, amendment 2026-10-20), the most one caller's turn
  on a Receive Location takes (`receive_turn`, built 2026-11-14; ADR-0018,
  amendment 2026-11-14),
  how many of the oldest failed Journeys of each Send Port a node keeps
  (`failed_window`, built 2026-10-16, `runtime-model.md` section 10),
  the node's budget beside its pools — the arrivals it carries at once
  across all its Receive Locations, the chunks those carries hold, and the
  chunks its sends hold (`node_receive_threads_per_hardware_thread`,
  `receive_chunks_per_thread`, `send_chunks_per_thread`, built 2026-10-19,
  `runtime-model.md` section 3; ADR-0018, amendment 2026-10-19), the
  ceiling of one Message a step that must hold it whole takes, by default
  the smaller of those byte budgets (`whole_chunks`, built 2026-12-02;
  ADR-0018, amendment 2026-12-02; the owner, 2026-12-02: *Yes, go
  ahead*), the large lane's carries, places and chunks
  (`large_threads`, `large_chunks_per_thread`, built 2026-12-03; amendment
  2026-12-03 below), the window and the share load is said by
  (`pressure_window`, `exhausted_share`, built 2026-12-03; ADR-0076;
  amendment 2026-12-03, pressure, below),
  the Storage client's timeouts and
  pass-over, and the longest a Storage node holds one node's wait on its
  queues (`storage_wait`, built 2026-11-12; ADR-0018, amendment
  2026-11-12), and how many of what no node waits on a Storage node keeps
  (`storage_unwaited`, built 2026-11-12; ADR-0018, amendment 2026-11-12),
  how many bytes of the records it wrote a Storage node's writer keeps
  (`storage_writer_kept`, built 2026-11-15 in place of the due places it
  kept by the queue since 2026-11-14; ADR-0018, amendment 2026-11-15),
  and how every TCP connect of the node's process sends a SYN nobody
  answered again (`connect_retransmit`, `connect_retransmissions`, built
  2026-11-14; ADR-0044, amendment 2026-11-14)
  — under `[tuning]` for the cluster and `[nodes.<name>.tuning]`
  for a node (the key names are the assistant's drafting). The built-in
  values are the defaults where neither says; a new assumption of this kind
  gets its key in the change that brings it.

This answers open problem 14 (the node configuration format): one cluster
file, not three, and the node's section wins.

## Amendment, 2026-10-05: Prepare, Contract, Promote, Transform and Demote on the Port and the Location

**Provenance.** The owner, 2026-10-05, asked how a Receive and Send
artifact configures Prepare, Promote, Demote and Transformation: *Look at
BizTalk how it is done, Prepare would be PipelineComponent, Transform would
be Map, Promote, Demote are the same terminology.* Weighing his design
against BizTalk's: *I have a nagging feeling that one wants to be able to
perform all these steps on the Port & Location. Let's say you have two
Receive Locations in one Receive Port. The format on one Receive Location
may not be the same as for the other. The format shall end up as the same
in the Receive Port. The reverse goes for Send*; on Prepare, *There could be
cases where one wants to prepare on both levels*; on Contracts, *I think that
needs to go on both places for both Receive & Send. Then the designer,
developer, end user has a possibility to place functionality where it
belongs for the current case*; and on validation: *Contracts do not
decide whether validation should be done or not. It is the configuration of
the Receive Port, Receive Location, Send Port and Send Location*; *there
might or might not be a contract configured. During development validation
by a contract is default on for Receive. For Send there might or might not
be a contract configured. During development validation by a contract is
optional*; asked whether that meant the designer's default or the
runtime's: *Yes on all.* The order of the steps within a level and the key
names are the assistant's drafting.

- **Each of the four artifacts — Receive Port, Receive Location, Send Port,
  Send Location — may configure Prepare, a Contract, and Transform; the
  receive pair Promote, the send pair Demote.** Every one is optional. The
  Location speaks the format of the world outside — the Party's, the
  endpoint's — and the Port speaks the one format of its purpose: two
  Receive Locations of different formats meet in one format at their
  Receive Port, and a Send Port's one format leaves through Send Locations
  that each speak their endpoint's. BizTalk has a Location's pipeline and a
  Port's maps; Xmip has every step at both levels.
- **Receive runs the Location, then the Port; send runs the Port, then the
  Location.** Prepare works on the Stream, never on a Message
  (`runtime-model.md` section 8), so the Port's Prepare is the inner layer:
  on receive it runs after the Location's and before Message creation, on
  send after the Location serializes and demotes and before the Location's.
  ```text
  Receive  Location prepare -> Port prepare -> Message creation, default promotion
           -> Location: Contract, validate, promote, transform
           -> Port:     Contract, validate, promote, transform -> Publication
  Send     Port:     Contract, validate, transform, demote
           -> Location: transform, Contract, validate, serialize, demote
           -> Port prepare -> Location prepare
  ```
- **Validation is the artifact's choice, never the Contract's.** A Contract
  is structure the artifact may also use only to deserialize and promote.
  Where a Receive Port or Location names a Contract, it validates unless it
  says `validate = false`; where a Send Port or Location names one,
  validation is optional and off unless it says `validate = true`. The
  designer writes the same: `validate = true` when a Contract is added on
  the receive side, the choice left open on the send side.
- **A Transform is compiled at design time** (ADR-0066 clause 1); the
  artifact names it. **Promote and Demote** use Content Selectors
  (`module/core/capability/promote/doc/content-selector.md`); the Port
  promotes and demotes in its format, the Location in its own.
- **Startup checks the chain**: what a Location hands its Receive Port, a
  Transform's output and what a Send Port hands its Send Location must be
  what the next Contract names, where both are named; a mismatch is refused
  at start, never at the first Message. A Transform, a validation or a
  promotion that needs the content materialized is refused on a Receive
  Location at `transfer` or `light` depth (`runtime-model.md` section 7).

```toml
[[receive_ports]]
name     = "Orders"
contract = "xmip-core-contract-json-schema"     # the Port's one format
contract_settings = { reference = "schemas/order.json" }
promote  = { OrderNumber = "order.number" }     # Content Selectors

[[receive_locations]]
name         = "OrdersEdi"
receive_port = "Orders"
contract     = "xmip-core-contract-edifact"     # the Party's format
validate     = false                            # receive: true unless said
transform    = "EdifactOrderToOrder"            # compiled at design time

[[receive_locations.prepare]]                   # in order
step     = "xmip-core-prepare-decompress"
settings = { format = "gzip" }

[[send_ports]]
name      = "ErpOut"
transform = "OrderToErpOrder"
demote    = { OrderNumber = "order.number" }

[[send_locations]]
name     = "ErpPrimary"
contract = "xmip-core-contract-xml-schema"
validate = true                                 # send: off unless said
demote   = { OrderNumber = "headers['X-Order']" }
```

This replaces `runtime-model.md`'s single receive gate and single send
validation with one per level, and answers which artifact configures a
Preparation Step, a promotion, a demotion and a Transformation. Not built.

## Amendment, 2026-10-05: only `cluster.xmip` is edited

**Provenance.** The owner, 2026-10-05: *node TOML files shall not be
edited, only cluster TOML files, the files are sliced / node and
distributed. […] Of course the node TOML files can be changed, but that
breaks configuration rules.*

- **`cluster.xmip` is the one configuration anyone edits** — by
  hand, in the VS Code designer or in any tool. A node's `node.xmip`
  is the slice desired state writes from it (the amendment of 2026-10-03,
  `deployment-model.md` section 8), never edited.
- **A node's file changed by hand breaks this rule**: the next deployment
  writes the slice over it, and until then the node runs what its cluster's
  file does not say. No Xmip tool offers to edit a node's file.

- **Save slices and ships.** The owner, the same day: *When editing is
  done, the cluster TOML file is sliced into node TOML files and shipped to
  each node on save.* Saving the cluster's file slices it through the one
  slicing, `configure::slice`, and puts each node's slice on that node; a
  changed slice takes effect as the amendment of 2026-10-01 says, when what
  reads it starts again.

The Operation Desktop's Configure page edited a node's own file, against
this rule. The owner: *Change it, we edit the cluster TOML file, drilling
down to nodes and artifacts from the overview of the cluster.*

Built 2026-10-05, the Operation Desktop: its Configure page opens the
cluster's file `gui.toml`'s `ClusterConfiguration` names, on an
overview of the cluster, and drills to a node, to artifacts by kind and to
an entry, every view and edit through `xmip_operate.h` section 10; a
node's own document is shown with the slicing's refusal and never edited.
Save writes the file, validates it, slices it per node through the new
`xmip_cluster_slices_v1` and writes each slice to
`<SliceDirectory>/<node>/node.xmip`, each step audited per node; the
desktop's own node (`Node`) is shipped and started from its slice, every
other node is *sliced, not shipped* until a node's slice can be placed
remotely (open problem 31). `NodeConfiguration`, `ConfigStore` and the
node-file editor are deleted.

## Amendment, 2026-10-05: a save is previewed, versioned, confirmed, watched and restarts only what changed

**Provenance.** The owner, 2026-10-05, on the cluster's file against a
BizTalk Group's management database: *Compare it to BizTalk, BizTalk Group
but better.* The assistant proposed five points and asked them one at a
time; the owner answered each *Yes*. The wording is the assistant's.

1. **Preview before save.** Before a save the editor shows, per node, what
   its slice changes and which threads or Host Services must start again
   for it to take effect.
2. **Every save is a version.** A save is numbered and audited with who
   saved it; each node keeps its previous slice, and a node can be rolled
   back to it.
3. **A node confirms its slice.** A node reads and validates a slice
   shipped to it before it uses it and answers accepted or refused, with
   the reason; the editor shows the answer per node. Waits on open problem
   31, placing a slice on a remote node.
4. **Drift is seen.** Each node reports a fingerprint of the slice it runs;
   the Monitor flags a node whose slice is not what the cluster's file
   slices to it — one edited by hand among them.
5. **Only what changed starts again.** A changed slice restarts the threads
   and Host Services whose configuration changed, never the whole node; the
   rest runs on untouched (narrowing the amendment of 2026-10-01: *a changed
   TOML takes effect when the thread/Host Service using it restarts*).

BizTalk applies a change from its Administration Console without preview,
keeps no history, tells no one whether a host instance took it, cannot
drift because every host reads one database — and stops when that database
does — and restarts whole host instances. Not built.

## Amendment, 2026-10-05: the Xmip Service beside the editor ships the slices

The owner, 2026-10-05, asked which side starts a slice's journey to a node
on another machine: *The Operation Desktop, or rater the Xmip Service where
the Operation Desktop is running on ships it.* The Xmip Service on the
machine the editor runs on pushes each node's slice to that node's Xmip
Service, over gRPC on TCP between machines (ADR-0052, amendment
2026-10-05); the node validates it and answers accepted or refused (the
amendment above, point 3). The editor never ships a slice itself. Open
problem 31.

Where each node is: the owner, asked whether its address is written under
`[nodes.<name>]`: *The cluster knows the addresses.* The shipping Xmip
Service learns each node's address from cluster membership — node
registration in the administration database (`deployment-model.md`,
*The administration database holds*) — not from `cluster.xmip`.

## Amendment, 2026-10-22: no Pipeline, the attachment keys decided, and debatching on both sides

**No Pipeline concept.** The amendment of 2026-10-05 already breaks
BizTalk's Receive and Send Pipelines into steps every Port and Location may
configure, and Xmip has no Pipeline beside them. BizTalk's stages, the
owner's mapping of 2026-10-22:

| BizTalk pipeline stage | Xmip |
| --- | --- |
| Decode, Encode | Prepare — a Receive or Send Preparation — and message security |
| Disassemble, Assemble | the Contract, with its deserialization or serialization |
| Validate | validation (`runtime-model.md` section 20, *Validation gates*) |
| Resolve Party | ADR-0019's identity steps: identify, authenticate, authorize |
| Pre-assemble | Transform and Demote, on send |

**The keys are decided** (ADR-0066, amendment of this date): each step is a
call to a compiled unit, an entry of `[[preparation_steps]]`,
`[[promotions]]`, `[[demotions]]` or `[[transformations]]`, and a Port or
Location attaches entries by name — `prepare = [...]`, `transform`,
`promote` on receive, `demote` on send. The inline `promote` and `demote`
tables of Content Selectors and the `[[…prepare]]` tables of a step and its
settings drafted on 2026-10-05 are replaced by them. `contract`,
`contract_settings` and `validate` stay as drafted; reading them is still
decided, not built.

**Debatching, on both sides.** Asked whether debatching belongs in the
receive or in an Xmip Work Process, the owner, 2026-10-22: *I'm not sure,
can we go with both?* So both: in the receive, streamed — each record
published as a Message of its own as soon as it is complete, a failure
reported for each record — and in an Xmip Work Process. One splitting
implementation, placed once, is called from both.

**Batching only in an Xmip Work Process.** The owner: *I'm not sure that I
want Debatching and Batching without a Xmip Work Process. It is not stream
friendly.* Batching gathers Messages over time, which a stream does not
wait for; it is a Work Process's.

Built in a Work Process: a Batch and a Debatch, the splitting placed once
in `xmip-core-runtime`'s `split`. The receive's debatching, its key and
its all-or-nothing rule are the amendment of 2026-10-27's.

## Amendment, 2026-10-22: Correlations replace a Send Port's ordering keys

The owner, 2026-10-22: *A default correlation set is its receive location
name. … I can widen and strangle parallelism at any configurable point.*
`cluster.xmip` declares `[[correlations]]` — `name`, `keys`,
`on_failure` (`block` where it says nothing, or `skip`) — once for the whole
cluster, and a Receive Location, a Receive Port, a Work Process or a Send
Port names one by `correlation` (ADR-0024 and ADR-0066, amendments of
this date). The Send Port's `execution_style`, `order_key` and
`on_failure` and the Work Process's `execution_style` are deleted with every
use: a Send Port that sends one at a time names a set keyed by `send-port`.
A set that is not declared, declared twice, with no key or with a key that
is no key word is refused at validation and as a node starts. A
Work Process names its compiled flow by `module` and `unit`.

## Amendment, 2026-10-27: debatching is all or nothing, and the records keep their order

The owner, 2026-10-27, agreed the three drafts of this amendment's
predecessor as proposed, and decided two points beside them: *If one
fails, they all fail*; *Sequence is in order found in inbound stream,
message*; and *It can be routed if all splits are done and validated, from
there on they have their own journeys. Context variables keeping them
together that makes a Work Process to handle them.* This replaces the
amendment of 2026-10-22's *each record published as a Message of its own
as soon as it is complete, a failure reported for each record*.

- **A splitting unit declares the capability `debatch`**, serving the
  stages `receive` and `process` alone (ADR-0066, amendment of this date).
- **A Receive Location or Receive Port attaches one** by `debatch =
  "<entry>"`, naming an entry of `[[debatches]]` — `name`, `module`, `unit`
  and `settings`, as the other calls are — in its own document. A Send
  Port or Send Location attaching one is refused in words.
- **Where it runs on receive**: after Prepare and Message creation, before
  the Contract.
- **Split as the chunks arrive, routed at the end.** Each record is written
  into the Ledger as a Stream of its own as soon as it is complete, so
  memory stays bounded by a record. Every record is split and validated
  by its Contract before any is routed; then all are routed in one write,
  in the order they had in the inbound Stream or Message, and from there
  each is a Journey of its own.
- **All or nothing, every failure reported.** Where any record fails,
  nothing is routed, the records written are removed, and the received
  Message fails as one. The splitting goes on past a failed record, every
  record still split and validated, writing nothing more, and the failure
  is reported once: a summary — how many records, how many failed —
  followed by each failed record's position and reason (the owner, the
  same day: *Failures … shall be accumulated*; ADR-0013, amendment of this
  date). In a Work Process the Debatch throws `record-refused`, that
  report its reason, for the design's error boundary.
- **Kept together by context**, decided by the owner the same day on
  Spring Integration's model — its `correlationId`, `sequenceNumber` and
  `sequenceSize` headers. Each record carries its Message's context and
  three values tying it to its batch, so a Work Process can take the
  records up together, by a Correlation keyed on them: the received
  Message's identifier (the batch), the record's position from one, and
  how many records there are. There is no flag for the last record: the
  position and the count say it. The key names were decided with the
  owner's leave, 2026-10-27: `debatch.message`, `debatch.position` and
  `debatch.count`.

Built 2026-10-27: the capability (`abi::UnitCapability::Debatch`), the
`[[debatches]]` list and the `debatch` attachment with their refusals and
the designer's Debatch view (`configure::step`, `configure::kinds`), the
one splitting implementation (`xmip-core-runtime`'s `split`: records
written as they complete, made Messages with the three values once all
are split, every failure gathered in `xcore::Outcomes`) and the
Work Process's Debatch through it. Decided, not built: the receive's call of it, which needs
the Contract run on receive, one write routing several Messages, and the
removal of written records from Xmip Storage (open problem 47); until
then a node refuses to start a Location or Port attaching a Debatch, as
it refuses every unit attachment (`configure::step::unrun`).

## Amendment, 2026-11-04: an Xmip file ends in `.xmip`; it is TOML inside

The owner, 2026-11-04: *It should be .xmip but it is toml inside.* Asked
which files and whether their names change, he chose every TOML file Xmip
owns, and names without the prefix the extension now says.

- **Every file Xmip owns ends in `.xmip`** and is TOML inside, read and
  written as TOML as before: a cluster's `cluster.xmip` (was `xmip.toml`), a
  node's slice `node.xmip` (was `xmip-node.toml`), the surfaces' `gui.xmip`,
  `cli.xmip` and `powershell.xmip`, the deploy profiles and sites, what the
  runtime and the System Tests persist, and the estate's own
  `architecture.xmip`, `prerequisite.xmip`, `asset/brand/brand.xmip` and
  `doc/planning/allocation.xmip`.
- **What another tool names stays**: `Cargo.toml`, `rust-toolchain.toml`,
  `.cargo/config.toml`. The `toml` Contract technology checks TOML content,
  not Xmip's files, and keeps its name.
- **Editors read it as TOML**: the VS Code extension maps `.xmip` to TOML and
  validates every `.xmip` document; `.gitattributes` has GitHub show it as
  TOML.

Narrowed by the amendment of 2026-11-10: only what describes an installation
ends in `.xmip`.

## Amendment, 2026-11-05: one module reads, handles and saves configuration

The owner, 2026-11-05: *we need one module, functionality that reads,
handles and saves configuration*; and on how a machine with nothing yet
installed reads `prerequisite.toml`: *Do your best.*

- `xmip-core-configure` is that module for every file Xmip owns, `.xmip`
  and `.toml` alike (amendment 2026-11-10): it knows each
  file's name and place, reads it, validates it, and saves an edit with
  `toml_edit`, keeping comments and layout. The surfaces reach it in the
  order ABI, CLI, PowerShell, GUI; nothing else parses TOML or builds a
  file's path.
- A machine without cargo takes the module prebuilt, from Xmip's own
  release, as it later takes `xmip-service`; the estate builds its own once
  cargo is there. There is one reader either way.
- Not built: the estate's PowerShell still reads through `Read-XmipToml`
  and PSToml. Their replacement follows.

## Amendment, 2026-11-06: a node runs only the slice its cluster signed

The owner, 2026-11-06: *Having a cluster.xmip file is good, but not all. If
we have multiple nodes in a cluster, performing the same work we have a
problem. What if someone goes in and edit the node.xmip file and it should
not have been done.* Asked which way, he left it to the assistant, who
recommended a signed slice; the owner: *Go ahead.*

Seeing drift (the amendment of 2026-10-05, point 4) tells of an edit after
the node ran it, and a digest anyone may compute again proves nothing. So
the node itself refuses:

1. **A slice is signed as it is sliced to be placed.** Under the slice's
   text, a `[signature]` table holds `cluster`, the SHA-256 of the
   `cluster.xmip` it was sliced from (which save it is), `by`, the SHA-256
   of the signing certificate, and `value`, the cluster authority's
   signature over the text above the table and `cluster` together. The
   signing key is the cluster's authority (`provision::Issuer`, the
   `authority` folder beside the configuration), kept on the node that keeps
   the authority and on no other. A one-node install makes that authority
   as it is installed and signs its starter slice by the same code.
2. **A node runs only a slice that verifies.** As it starts, a node checks
   its `node.xmip` against the authority's certificate in the `authority`
   folder beside it, a certificate the file itself never names. One that
   verifies is kept as the node's accepted slice,
   `<node>.accepted.xmip` in its data directory. One that does not —
   edited by hand, unsigned, signed by another authority — is refused in
   words and audited, and the node runs its accepted slice instead; with
   none accepted, it does not start (`runtime::signed`, `start::read`).
3. **Every node says which save it runs.** A node reports `cluster` from
   its accepted slice; the Monitor flags one whose save is not its peers'.
4. **The file is the node's alone to write.** The install makes
   `node.xmip` writable by the node's service account and administrators
   only.

Signed with the authority's P-256 key, the signing `provision` has; a
hybrid ML-DSA signature beside it follows once Xmip signs with ML-DSA, not
only verifies.

Neither competitor signs: a BizTalk host reads one management database and
stops with it; MuleSoft's Runtime Manager writes over a local change at the
next deployment and runs it until then.

Every writer of a slice signs it through `runtime::signed`: the install's
starter, `xmip-service --slice` (with the authority beside the cluster's
file, made there where none is), the System Tests, and the Operation
Desktop's save (`xmip_cluster_signed_slice_v1`), which writes the
authority's certificate beside each slice it delivers. A test writes its
node through `runtime::fixture::write_signed`.

The desired-state templates slice and sign on the machine the environment
is deployed from, never on a node: `xmip-service --slice --authority`
signs each node's slice with the environment's authority there, the one
`New-XmipCertificate -Node` issues the nodes' certificates from, and a node
is shipped its slice and that authority's certificate alone
(`Xmip.Environment/Slice` and `Xmip.Node/Slice` in Microsoft DSC v3; the
role `xmip_node`'s `tasks/slice.yml` in Ansible). `--install` writes a
starter `cluster.xmip` only for a node that has no slice yet.

Point 4 is built in both desired-state templates (2026-11-07): `node.xmip`
is, on Linux, the node's account's, group root, mode 0640, and on Windows
inherits nothing, SYSTEM and the administrators in full control and the
node's account with Modify. In Ansible the role `xmip_node` sets it, the
package's starter included; in Microsoft DSC `Xmip.Node/Slice` sets it as
it places the slice, the file being its own, and its get and test report
it, out of the desired state where it differs. The virtual account's SID
is computed in the resource as Windows computes it, since the account
exists only once the package has registered the service. DSC's own
`Microsoft.Filesystem/ACL` is not used: it takes the whole access list as
SDDL, and 3.4.0-preview.2 ships it in none of its packages.

Not built: point 3.

## Amendment, 2026-11-07: the node pins its authority, its name and its serial

A review of the signed slice found five ways past it. The anchor was read
from the `authority` folder beside the slice it checked, so whoever could
write the configuration folder replaced both and the node took the forgery.
The signature carried no serial, so an older slice the same authority
signed ran again. It carried no node, so another node's slice ran. The
accepted slice was written as an ordinary file, and where it was written was
the data directory the unverified file named. So, in place of point 2's
anchor and keeping:

1. **The signature says which node, which serial and when.** Beside
   `cluster`, `by` and `value`, the `[signature]` table holds `node`, the
   slice's `[service]` `node_name`; `serial`, strictly increasing from one
   signing to the next (the signer's clock in nanoseconds, one above the
   last it gave where the clock has not moved); and `issued`, Unix seconds.
   The signature is over the text and every one of them but `by` and
   `value`. A slice naming no node is not signed.
2. **The node holds its trust outside the configuration folder.** Its
   accepted slice is `<stem>.accepted.xmip`, after the configuration file's
   stem, in the default data directory, `../data` from the configuration
   folder: found from where the configuration is and never from what a
   slice says, and written by the node alone, as a private file
   (`secret::private_file`). That folder is the node's own and the slice's
   writers — the deploying machine, the Operation Desktop, an administrator
   — write the configuration folder, so a file that changes the one cannot
   change the other. The accepted slice's signature is the pin: its `by`,
   the authority's fingerprint; its `node`, the node's name; its `serial`,
   the last accepted.
3. **A slice runs only where it follows the pin.** The certificate beside
   the configuration must be the one the pin names, or the node does not
   start and says so. The slice must verify against it, be signed for the
   node the pin names, and carry a serial above the pin's, or be the
   accepted slice itself again. Anything else is refused in words and the
   node runs its accepted slice.
4. **The first slice a node accepts pins all three.** Every deployment
   starts the node as it installs it, so that slice is the administrator's.
   An authority replaced on purpose is taken by removing the node's
   accepted slice, which pins the next.
5. **Only the running node keeps.** `runtime::signed::accepted` checks and
   keeps; `runtime::signed::checked` checks the same and writes nothing,
   and is what `start::read` uses: a plan, `xmip-service --install` running
   as an administrator, and a surface.

Every signer is unchanged in how it is called (`runtime::signed::sign`,
`xmip-service --slice`, the System Tests, the Operation Desktop's
`xmip_cluster_signed_slice_v1`), and the desired-state templates still
ship `node.xmip` and `authority/authority.pem` alone.

The serial is the signer's clock: a deploying machine whose clock is set
back signs slices a node refuses until the clock passes the pin, said in
words where it happens. Not built: the deployment seeding the pin itself
rather than the node's first start.

## Amendment, 2026-11-10: only what describes an installation ends in `.xmip`

The owner, 2026-11-10: *I did not want to change the extension from .toml to
.xmip for all .toml files, just the ones that need to be associated with VS
Code designer and other tools.* `.xmip` is for what describes an
installation, the files the designer and Xmip's tools open; everything else
Xmip keeps is `.toml` again. The amendment of 2026-11-04 stands as the record
of what was done; this one narrows it.

- **`.xmip`, unchanged**: a cluster's `cluster.xmip` (and the System Tests'
  `<cluster>.xmip`, the test clusters' and the samples'), a node's slice
  `node.xmip` and its accepted copy `<stem>.accepted.xmip`, a node
  configuration the runtime reads (the System Tests' `authority/operator.xmip`),
  a snapshot (`snapshot.xmip`, `<cluster>-snapshot.xmip`, a node's
  publication), and a site, `deploy/site/<name>.xmip`.
- **`.toml` again**: the estate's `architecture.toml`, `prerequisite.toml`,
  `asset/brand/brand.toml`, `asset/brand/presentation/story.toml` and
  `audio/timing.toml`, `doc/planning/allocation.toml`; the deploy profiles,
  `deploy/profile/role/<role>.toml` and `deploy/profile/target/<target>.toml`;
  the desired-state environments, `deploy/dsc/hyperv.example.toml` and
  `libvirt.example.toml` and the copy `Deploy-XmipEnvironment` reads
  (`.local-work/deploy/hyperv.toml`, `libvirt.toml`), the one file that says
  which technology makes an environment and which node runs on which
  machine, from which the YAML DSC and Ansible read is written (ADR-0015,
  amendment 2026-11-11); the surfaces' `gui.toml` (the phone's
  `android-gui.toml` too), `cli.toml` and `powershell.toml`; the landing's
  `.local-work/landing/patch.toml`; `audit.toml`; the System Tests' records,
  `<cluster>-history.toml`, `<cluster>-activity.toml`, `roll-<pid>.toml`,
  `build-<start time>.toml` and `estate-<start time>.toml`; a process's
  declaration, `<name>-<pid>.toml`; an operator's order,
  `<nanos>-<sequence>-<act>.toml`; a test suite's declaration under
  `test/suite`; a module's manifest, `xmip-module.toml`, and the designer's
  `module.toml`.
- **No compatibility**: no reader takes the old `.xmip` name of a file that
  is `.toml` again.
- **Editors**: the VS Code extension maps and validates `.xmip` alone; a
  `.toml` file is TOML to every editor, and `.gitattributes` keeps showing
  `.xmip` as TOML on GitHub.

## Amendment, 2026-11-12: a node trusts a slice before it runs it, and keeps the last that ran

**Provenance.** The owner, 2026-11-12, brought a review of the estate,
*Here are some thoughts*; one finding was this defect, and the order he
gave for it is what follows: separate accepting a slice as trusted from
activating it; keep the pin and the anti-replay state apart from the last
configuration that activated; validate a candidate before it replaces the
recovery configuration; say what happens when activation fails; runtime
startup owns all of it. The policy for a failed activation (point 5) is
the assistant's, decided while designing, for the owner to change.

Until this day the running node kept a slice that verified as its accepted
slice before anything read it (amendment 2026-11-07, point 2), and only
then ran ADR-0018's phases over it. A correctly signed slice naming a
technology the build lacks replaced the accepted slice and was then
refused at phase 3, and the slice that ran before could not be placed back,
its serial now below the pin's. The fallback protected against a bad
signature, not against a configuration the node cannot run. The
amendments of 2026-11-06 and 2026-11-07 stand as the record of what was
done; this one narrows 2026-11-06 point 2 and 2026-11-07 points 2 to 5.

1. **Three states, two files the node writes.** The *candidate* is
   `node.xmip`, which the deployer writes and the node never does. The
   *pin*, `<stem>.pin.toml`, holds the authority's fingerprint (`by`), the
   node (`node`), the highest serial seen in a slice that verified
   (`serial`) and that slice's file's SHA-256 (`slice`); a record, so
   `.toml` (amendment 2026-11-10). The *active configuration*,
   `<stem>.active.xmip`, is the signed file of the last slice that ran; it
   replaces `<stem>.accepted.xmip`, which no reader takes. Both are private
   files the node alone writes (`secret::private_file::replace`), in the
   default data directory, found from the configuration's place alone.
   Their names and the pin's form are `configure::signed`'s
   (`pin_at`, `active_at`, `Pin`); the trust rules `runtime::signed`'s.
2. **Trust first, pinned as seen.** The anchor beside the configuration
   must be the pinned one, or the node does not start. `node.xmip` byte for
   byte the active configuration is no candidate. Otherwise it is admitted
   where it verifies, names the pinned node, and carries a serial above the
   pinned one, or the pinned serial and the pinned slice's digest: the same
   candidate, seen and not yet run. Anything else is refused in words and
   never runs. A candidate above the pin is pinned as seen before anything
   reads it; a node with no pin pins the first slice it admits, the
   candidate, or else the active configuration. Removing the pin re-pins on
   purpose, as removing the accepted slice did.
3. **An attempt, serving nothing.** Every startup phase runs over the
   candidate, and then the program's own steps that can refuse: the
   operate listeners, the cluster authority's serving and the orders watch.
   `Running::start` builds and serves nothing; `Running::activate` first
   replaces the active configuration with the candidate's file, then
   serves, and the program then says it accepts work. The order is
   `runtime::running::activation::started`.
4. **The fallback.** A candidate refused at any step is let go, its Storage
   node stopped as it is dropped, and the same attempt is made over the
   active configuration, verified again against the pinned anchor and node,
   in the same process. With none, or where it refuses too, the start is
   refused with exit code 2 and both refusals in words.
5. **The policy, decided while designing.** A refusal before the node
   accepts work refuses the attempt, not the node, whether the
   configuration or the machine caused it. A refused candidate is never
   made active, stays in `node.xmip`, and is tried again at the next start,
   so one a passing cause refused takes once the cause is gone. Once a node
   accepts work under a configuration nothing later demotes it. Rolling
   back means signing the earlier `cluster.xmip` again, under a fresh
   serial; an older slice placed back is refused as replayed, even above
   the active configuration's serial. The alternative, refusing the whole
   start on a refusal the machine caused, was rejected: it leaves the node
   down with its recovery configuration on disk.
6. **Every node says what it runs.** `<node>/configuration` is Fine saying
   *active: serial M of save sha256:…*, or *activated: serial N of save …,
   replacing serial M of save …*; Stressed saying *candidate refused: …;
   the node runs its active configuration, serial M of save …*, or that
   the candidate runs and could not be kept. A stopped node keeps it. Every
   surface reads the snapshot, so none keeps words of its own. The
   activation is audited as `configuration`, a refused candidate as its
   failure. Point 3 of 2026-11-06 is built in part: a node says which save
   it runs; the Monitor's comparison of peers needs a structured value and
   is not built.
7. **The deployer can tell.** `xmip-service --configuration <path>
   --activation` says the node's standing in its words, from its
   publication, and exits 0 only where the slice at `<path>` is the active
   configuration. Microsoft DSC's `Xmip.Node/Slice` and Ansible's role
   `xmip_node` ask it after the restart: the node is out of its desired
   state until the shipped slice is active, and a run again restarts it.

A node that holds `<stem>.accepted.xmip` has no pin and pins the first
slice it is given; the environments deployed before this day are deployed
again. Not built: the deployment seeding the pin itself (as 2026-11-07).

## Amendment, 2026-11-13: a node's save is compared with its peers'

Point 3 of the amendment of 2026-11-06 is built, through the cluster's
membership (ADR-0056, amendment 2026-11-13). The structured value the
amendment of 2026-11-12 said the comparison needed is each node's row of
the `membership` table: the save and the serial of the slice it runs
(`Slice::which`), written as it is activated. Each node follows the
members, and its record `<node>/membership` is Stressed where the save it
runs is not its peers': the save most of the running members run, alone at
the most, and where two saves are run by as many members each, none
(`runtime::membership::peers_save`). The record names each running member
on another save, so the Monitor, and every surface, shows which node runs
what; a node stopped in order is not compared. A rolling deployment flags
its nodes until every one runs the new save, which is what it is meant to
show.

## Amendment, 2026-11-17: one reader for the runtime, the surfaces and the tooling's configuration

What the runtime reads is what a surface reads, and what the estate's tooling
reads of a configuration Xmip runs, by one parser: `configure::document`
reads a document's TOML, writes one, and sets or removes one key of its text
in place, the comment trailing a value kept with it. xmip-core-operate exports
the three as `xmip_document_read_v1`, `xmip_document_write_v1` and
`xmip_document_set_v1` (`xmip_operate.h` section 27), answering JSON in
memory, as clause 2 has every crossing do; a remote build carries them, so
the phone reads its own document.

- **The .NET surfaces** read their documents and the Desktop's preferences
  through them and link no TOML package (ADR-0052, amendment of this date).
- **The estate's PowerShell** reads and writes a cluster's `cluster.xmip`
  and a node's document through them, over the operator module
  (`Read-XmipConfiguration`, `Write-XmipConfiguration`): a test run's
  cluster file (`Write-XmipTestCluster`, `Read-XmipTestCluster`,
  `Read-XmipSystemTestCluster`) and the System Tests authority's
  `operator.xmip`.
- **The estate's own files stay on PSToml**: its manifests
  (`architecture.toml`, `allocation.toml`, `prerequisite.toml`), its run and
  build records, its profiles, sites and deployment environments, read by
  `Read-XmipToml`. The tool that builds the runtime reads them — a site is
  `Build-XmipService`'s input — so it cannot need the runtime to read them
  (open problem 25, row u).

## Amendment, 2026-11-19: the trust reads the candidate, and a missing one falls back

**Provenance.** An outside review of the estate, its findings confirmed
against the source on 2026-11-19, found that the running node read
`node.xmip` before its trust did
(`running::activation::started`), as did whoever reads a configuration
without running it (`start::read`): a candidate absent or unreadable
refused the whole start at read-configuration, though an active
configuration was there to run, the case point 4 of the amendment of
2026-11-12 exists for. This narrows that amendment's points 2 and 4; the
rest stands.

1. **Where each file is.** None is found from the candidate. The anchor is
   `<config>/authority/authority.pem`, in the `authority` folder beside the
   configuration (`runtime::signed::AUTHORITY`). The pin,
   `<data>/<stem>.pin.toml`, and the active configuration,
   `<data>/<stem>.active.xmip`, are in the default data directory, `../data`
   from the configuration folder, `<stem>` the configuration file's stem
   (`configure::signed::pin_at`, `active_at`).
2. **The trust reads the candidate, and nothing reads it before.**
   `runtime::signed::admitted(path)` and `checked(path)` take the
   configuration's place alone. A candidate absent or unreadable is refused
   there in words, `<path> is refused: it cannot be read: <why>`, as one the
   trust refuses is, and the active configuration runs, verified against the
   pinned anchor and node as before; with none, the start is refused at
   read-configuration with both refusals. A refusal says whether the node
   tries the candidate again at its next start (`signed::Refused`,
   `again`): it does where the file could not be read, a cause that may
   pass, and does not where the trust refused it.
3. **What is said.** `<node>/configuration` is Stressed saying *candidate
   refused: `<path>` is refused: it cannot be read: …; the node runs its
   active configuration, serial M of save …, and tries the candidate again
   when it starts again*. `start::read`, a surface's and a plan's, reads the
   active configuration's text where the candidate cannot be read: the
   slice the node would run.

`running::activation::activation`, which `xmip-service --activation` asks,
still reads the file at its path itself: it asks whether the slice shipped
there is the one that runs, and with no file there it has nothing to ask
about.

Signing a person's request reads `[provision.operator]` the same way
(`runtime::operator_certificate::sign` through `start::read`): the table is
part of the node's signed slice, declared for a node in the cluster's file
as `[nodes.<name>.provision.operator]`, so a slice edited by hand or
unsigned is refused, or the active configuration's table is read (open
problem 79, the owner's choice A, 2026-11-19; ADR-0009, amendment
2026-11-19).

Shown by `xmip-core-runtime`'s `running` tests, an unreadable candidate
being a folder where the file goes, which no platform reads as a file, and
an administrator's account reads past a file's permissions. Written first
and run against the code before this change on 2026-11-19 on Windows
(`cargo test -j 2 --config .local-work/landing/patch.toml --test running
-- activated:: --test-threads 2` in `module/platform/runtime`):

```text
test activated::no_active_plus_missing_candidate_is_refused_at_read_configuration ... FAILED
test activated::valid_active_plus_missing_candidate_runs_active_with_the_fallback_recorded ... FAILED
test activated::valid_active_plus_unreadable_candidate_likewise ... FAILED
refused at read-configuration: cannot read …\Temp\xmip-running-none-10956\config\node.xmip: The system cannot find the file specified. (os error 2)
the active one runs: Refusal { phase: ReadConfiguration, problems: ["cannot read …\\Temp\\xmip-running-missing-10956\\config\\node.xmip: The system cannot find the file specified. (os error 2)"] }
the active one runs: Refusal { phase: ReadConfiguration, problems: ["cannot read …\\Temp\\xmip-running-unreadable-10956\\config\\node.xmip: Access is denied. (os error 5)"] }
test result: FAILED. 3 passed; 3 failed; 0 ignored; 0 measured; 13 filtered out; finished in 5.91s
```

and after, with the `signed` tests
`a_missing_candidate_is_refused_by_admission_and_the_active_is_what_runs`
and `an_unreadable_candidate_likewise`, which call `admitted(path)`, absent
before (`cargo test -j 2 --config .local-work/landing/patch.toml --lib
--test running -- --test-threads 2`):

```text
test signed::tests::a_missing_candidate_is_refused_by_admission_and_the_active_is_what_runs ... ok
test signed::tests::an_unreadable_candidate_likewise ... ok
test result: ok. 316 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.82s
test activated::no_active_plus_missing_candidate_is_refused_at_read_configuration ... ok
test activated::valid_active_plus_missing_candidate_runs_active_with_the_fallback_recorded ... ok
test activated::valid_active_plus_unreadable_candidate_likewise ... ok
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.72s
```

## Amendment, 2026-11-21: DSC's ACL resource ships, and the slice still sets its own permissions

The amendment of 2026-11-06 gave two reasons Microsoft DSC's own
`Microsoft.Filesystem/ACL` is not used for `node.xmip`: it takes the whole
access list as SDDL, and 3.4.0-preview.2 shipped it in none of its
packages. The second no longer holds. The absence was a packaging defect,
PowerShell/DSC#1793, filed by Xmip: preview.2's binaries were built before
the commit its tag points to. The maintainer closed it on 2026-11-09, *"I
believe we should be back in sync with next preview planned this week"*,
and 3.4.0-preview.3, released 2026-11-11 and the floor since (ADR-0021,
amendment 2026-11-21), ships it on Windows and on Linux, in
`file_dsc.dsc.manifests.json`:

```text
$ dsc resource list 'Microsoft.Filesystem*'      (3.4.0-preview.3, Windows and Linux)
Microsoft.Filesystem.File/Content 0.1.0
Microsoft.Filesystem/ACL          0.1.0
```

The first reason still decides it, and the decision stands:
`Xmip.Node/Slice` sets the slice's permissions as it places the slice.
The resource's one property beside the path is the whole list; its
manifest says *"The complete discretionary access control list in SDDL
form. Setting this property replaces the existing DACL, including its
protection state."* A document would carry the node's virtual account's
SID typed into that string, where `Xmip.Node/Slice` computes it as Windows
does, the account existing only once the package has registered the
service. The manifest tags the resource `windows`, and it sets no owner,
group or mode, so the AlmaLinux machines would still need the Xmip
resource, while one document serves both families (`node.dsc.yaml`).

**Provenance.** PowerShell/DSC#1793 and its closing comment, the
v3.4.0-preview.3 release, and `dsc resource list` on both systems,
2026-11-21; the reading is the assistant's, at the coordinator's order.

## Amendment, 2026-11-25: an authority no folder is named for is kept in the account's own

A slice named no folder for its cluster's authority in two places:
`xmip-service --slice` without `--authority`, and the Operation Desktop
saving `cluster.xmip` through `xmip_cluster_signed_slice_v1`. Both signed
with the authority in the `authority` folder beside the cluster's file,
made there where none was, its private key among it. On 2026-11-24 a
check of `--slice` against the System Tests' cluster file made one in
`test/core/system-test/configuration/authority`, a tracked folder nothing
ignores, and the next landing would have committed the key (open problem
181). A cluster's file is a design, and a design is kept in a repository.

Asked where it goes instead, the owner, 2026-11-25: *Yes*, to the
assistant's suggestion. Where no folder is named, the cluster's authority
is kept in `authority/<cluster>` of the account's own Xmip folder on the
machine slicing: `%LOCALAPPDATA%\Xmip` on Windows, and elsewhere `xmip` in
`$XDG_STATE_HOME` or `~/.local/state`, where the machine deploying an
environment keeps its private state too. It is made there where none is,
a private directory as every authority's is, so a machine signs every
slice of a cluster with its own, as the amendment of 2026-11-06 has the
machine deploying an environment do. It is never kept beside the
cluster's file.

1. **One place decides it.** `runtime::signed::sliced_signed` keeps the
   authority in the folder named, else in `signed::own_authority`'s, and
   answers which, so the certificate a surface writes beside a slice is
   read from the folder that signed it.
2. **A cluster without a name is refused** where no folder is named: the
   folder is the cluster's, so its name, from the file or the
   environment's `--cluster`, is needed, and a name that is no single
   folder's is refused too.
3. **The cluster's path is no longer an argument.**
   `xmip_cluster_signed_slice_v1` takes `{"node"}` with `"name"` and
   `"authority"` where given, and `RuntimeDesign.TrySignedSlice` no path.
   `SliceDelivery` takes the folder; the desktop names none, and its tests
   name one of their own, so no test writes to the account's folder.
4. **A one-node install is unchanged.** `xmip-service --install` signs its
   own node's configuration with the authority beside it
   (`signed::signed_beside`): its configuration folder is the machine's
   own, never a design.

**Provenance.** Open problem 181; the owner's answer, 2026-11-25. The
reading is the assistant's.

## Amendment, 2026-11-25: slicing never gives a node `[environment]`

The owner, 2026-11-25, of the System Tests, the Systems Tests and the demo:
*Yes* to one file, the cluster file, and one switch (ADR-0028 and
ADR-0015, amendments of this date). Where a cluster runs on virtual machines is then its file's
`[environment]` table, which the machine deploying the environment reads
and no node does. The amendment of 2026-10-03 has desired state write each
node the cluster's shared sections and its own; `[environment]` is neither.
`configure::cluster::slice`, the one slicing, never gives a node
`[environment]`, so a slice's text above its `[signature]` is the same with
the table or without it, and its `cluster`, the file's SHA-256, still says
which save it was sliced from (the amendment of 2026-11-06). A node is never
told the machine it runs on, the network's range or the other machines.

**Provenance.** The owner's answer above; the rule is the coordinator's,
2026-11-25, for the owner to strike.

## Amendment, 2026-12-02: every listener of Xmip's own parts is bounded, by one implementation

The outside review of 2026-11-28, on unbounded accepts, checked against the code:
Xmip Storage's listener (`persist`'s `storage/server.rs`, `accept`) started
a thread for every connection it accepted before TLS said who called.
`tls::server` starts no handshake, so the handshake ran inside the request
loop, whose read is tried again every 50 ms for as long as the server runs:
a peer that sent nothing, with no certificate, held a thread for good, and
enough of them the node. A failed accept was asked again at once, a loop
holding a processor on a machine out of handles. The sync listener
(`xmip-core-cluster`'s `sync/serving.rs`) had the same defect, its
handshake bounded read by read, so a peer sending a byte inside each read's
wait held its thread for good. Only the operate listener was bounded
(ADR-0009, amendment 2026-11-07), by a copy of its own in the runtime.

1. **The mechanics are the estate's one, in the lowest layer that owns
   them.** `net::accepting` holds the accept — `each`, every connection
   taken in turn until the listener stops, an accept that failed asked
   again after a pause doubling from 1 ms to 100 ms — and what a listener
   takes at once, `Counts` within its `Limits`: the connections, how many
   of them may be in their handshake, and how long a handshake may take in
   all. `take` counts a connection and its handshake until each is
   dropped, and refuses one past either count, saying which and whether it
   is the first since one was taken. `tls::bounded::handshaken` drives a
   server's handshake to its end within one deadline, each read and write
   waiting only what is left, and ends it as its listener stops. The
   runtime's copies — `plane::limits`' `Handshaking`, `Backoff` and
   `handshaken` — are deleted; `plane::limits` keeps the operate plane's
   defaults (`OPERATE`), and a web host's secure listener accepts through
   `each`. The peers a test holds a listener up with, silent or dribbling a
   ClientHello a byte at a time, are `net::fixture::holding`'s.
2. **Each plane keeps its own policy:** its limits, its keys and what it
   tells. The operate listener and the sync listener tell the first of a
   run of refusals to the node's audit, each naming its keys. Xmip Storage
   has no audit; it says so while it refuses (`StorageServer::refusing`),
   and its node publishes it at `<node>/storage`, where it says what its
   Storage is.
3. **Xmip Storage's listener** is held to `[tuning] storage_connections`
   (1,024), `storage_handshakes` (64) and `storage_handshake` (five
   seconds), per cluster and per node, handed to `StorageServer::limit` as
   the node serves (`persist::storage::LISTENER`, the defaults). A
   handshake is finished within its deadline before a request is read; a
   stop ends one in progress at its next look, every 50 ms, and joins every
   connection's thread. The defaults: a node holds a connection for each of
   its threads asking at once — its receive, send and work pools, two a
   hardware thread each — and so does every node of the cluster; it opens
   them one at a time as its threads need them; and five seconds is a
   node's own wait on a Storage node (`storage_timeout`).
4. **The sync listener** is held to `[tuning] sync_connections` (256, each
   other member linking once) and `sync_handshakes` (32, an operate
   listener's), and `sync_handshake` (five seconds) bounds a handshake it
   answers in all; a node linking to another still waits it on each read.
5. **Not built:** a web host's secure listener still starts a thread for
   every connection's handshake with no count, and bounds that handshake
   read by read (`secured::proven`), as ADR-0009's amendment of 2026-11-07
   says. Its counts need a setting the host hands it over the C ABI, since
   a web host reads no `[tuning]`, and its handshake runs over the
   recording `tls::possession` makes of it (open problem 254).

Shown by `xmip-core-library-net`'s `accepting` tests (the counts, the
accept's pause), `xmip-core-library-tls`'s `bounded` tests (a dribbled
hello cut at its deadline in all, a stop ending a handshake in progress),
`xmip-core-persist`'s `storage/server/tests/bounded.rs` on a server of its
own (silent and slow peers past either count closed and said, a dribbled
handshake cut at its deadline, a node served while silent peers fill the
handshakes and are cut, a failed accept paused, a stop joining every
connection it took, those in their handshake too, before any deadline),
the runtime's `tests/plane/bounded.rs` and `tuning` tests, and the
cluster's `tests/sync.rs`.

**Provenance.** The review's finding, confirmed against the code; the
owner, 2026-12-02: *If you agree do what Codex review found*. The keys,
their defaults and the wording are the assistant's, for the owner to
overrule.

## Amendment, 2026-12-03: `allow_large_message`, and the large lane's `[tuning]`

Open problem 256 (ADR-0018, amendment 2026-12-03) adds one switch to an
Application's design and two keys to `[tuning]`.

1. **`allow_large_message`**, a boolean, off by default, on a
   `[[receive_ports]]`, a `[[receive_locations]]` and a `[[send_ports]]`
   of an Application. A Receive Location takes large Messages, those over
   its node's ceiling (`[tuning] whole_chunks`), where it and its Receive
   Port both say so: a Location saying so at a Port that does not is
   refused as the Application is read, naming both, so the switch is
   never half set. A Send Port takes them where it says so, and every Send
   Location it leaves by with it; a Send Port Group where it has a Port
   and every Port says so. Written out only where it is on, so an
   Application that never sets it reads and writes as before. Its meaning
   is the one hover text every surface shows (`configure::port::MEANINGS`,
   read by the design's keys, `operate::design::keys`, and the VS Code
   language server's completion and hover).
2. **`[tuning] large_threads`** (default 4, 1 to 4,096) and
   **`large_chunks_per_thread`** (default 16, 1 to 65,536), per cluster
   and per node as every key of `[tuning]`: the large lane's carries and
   places in the Send pool, and its byte budget, `large_threads` times
   `large_chunks_per_thread` chunks, a carry or a streamed send holding
   more than that alone (ADR-0018, amendment 2026-12-03, clause 4).
   Declared once in `tuning::TUNING` with the rest, refused at phase 3
   out of bounds.

**Provenance.** The owner, 2026-12-02: *What if we would have a switch,
like Allow Large Message. Such a switch would allow large messages*; *Put
that change, with your recommendations in the work queue. Do not forget
to update all related tools, operations, VS Code extension or what not*.
The names, the defaults and the bounds are the assistant's drafting, for
the owner to overrule.

## Amendment, 2026-12-03, pressure: the window and the share `[tuning]` reads load by

**Provenance.** ADR-0076, accepted 2026-12-03, clause 2: *The window and
the limits are `[tuning]` keys with defaults, set per cluster and per node
like every hardware assumption*; the owner, accepting it: *For the rest do
as you recommend*.

Two keys join `[tuning]`, declared once in `tuning::TUNING` with the rest,
refused at phase 3 out of bounds, and offered with their meanings by every
surface that offers the others:

1. **`pressure_window`** (default `"1m"`, above nothing and at most an
   hour; `observe::pressure::WINDOW`): how long work must wait for room in
   a resource the node bounds — arrivals outrunning completions, the
   oldest wait growing — before the resource is said Stressed.
2. **`exhausted_share`** (default 90, 1 to 100;
   `observe::pressure::EXHAUSTED_SHARE`): the share of its most, in
   percent, a Stressed resource holds when it is said Exhausted.

The defaults and why are ADR-0076's, clause 2.
