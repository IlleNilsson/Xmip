# ADR-0018: The Xmip Service and the Xmip Host Services

- Status: Accepted, with open questions recorded at the end
- Date: 2026-08-25
- Related: ADR-0012 (module boundary), ADR-0014 (operator surfaces),
  ADR-0024 (a claim at the endpoint; a Journey's claim through Xmip Storage,
  amendment 2026-10-01),
  ADR-0015 (amendment 2026-10-01: Xmip Storage; RocksDB always the embedded
  runtime engine),
  ADR-0052 (the operator surfaces read what `xmip-service` publishes; amendment 2026-09-30),
  ADR-0056 (amendment 2026-10-01: clause 10a's combination is the executing role),
  ADR-0016 (amendment 2026-11-20: the one workspace whose root holds the two build profiles)
- Read by: ADR-0027 clause 4, which makes the execution tree this record builds
  the one scope tree everything observable is addressed against

## In brief

- Theme: What Xmip is at runtime
- Subject: One Service per node, and it stays out of the message path
- Name: The Service and the Host Services
- Order: 5
- Concepts: Budget, what a node holds beside its pools; Ceiling, one Message held whole; turned away, a caller; Durable, a Publication
  answered before its sync; Host Service; Service, the Xmip Service

The Xmip Service is the master and the only thing the operating system starts.
It reads the node configuration, builds and validates the execution tree, then
supervises the Xmip Host Services. **No Stream, Message or Journey passes
through it.** It loads no Modules and executes no Extensions.

## Context

`terminology.md` defined System Process, Host Process, Xmip Process and Xmip
Subprocess. It never defined **Xmip Service**, which is the term carrying the
whole runtime model — used twice in passing and specified nowhere. Two people
reading the same documents disagreed about which way the containment ran, and
the code implemented one reading while the manifest descriptions implied the
other.

BizTalk is the reference and the warning. Its Host Instances are Windows
services, which is right: they are long-running, the operator starts and stops
them, and the service manager supervises them. They were all called
`BTSNTSvc.exe` and named `BTSSvc$BizTalkServerApplication`, which told an
operator nothing about which one was doing FTP and which was running
orchestrations. Diagnosis required opening the Administration Console.

## Decision

**1. The Xmip Service is the master. One per node.** The operating system
starts it and nothing else. It reads the node's configuration, builds and
validates the execution tree, then registers, starts and supervises the Xmip
Host Services.

**2. The Xmip Service is never in the message path.** No Stream, no Message, no
Journey passes through it. It loads no Modules and executes no Extensions. Same
principle as ADR-0014 clause 4 holds for observation, and for the same reason.

**3. An Xmip Host Service is a long-running service, not a child process.**
Registered with the service manager, started and stopped by name, supervised by
the operating system. Many per node. Each hosts its configured Modules and does
the work: Receive Locations, Xmip Processes, Send Locations. Each holds
the claim on what it is working on, per ADR-0024 — taken at the endpoint rather
than from a lease store inside Xmip.

**4. Startup is nine phases, split between the two.**

Xmip Service:

```
1  read-configuration      the node's configuration, whole
2  build-execution-tree    what this node is supposed to be
3  validate-startup        fail here, before anything is registered or started
4  plan-host-services      which Host Services, with what character and Modules
5  start-host-services     register what is missing, start in configured order
```

Xmip Host Service, each within itself:

```
6  load-modules            its own Modules, ABI-verified per ADR-0012
7  register-capabilities   into its capability registry
8  verify-extensions       verified, not loaded
9  accept-work             Receive Locations poll, Send Locations ready,
                           Xmip Processes runnable
```

Phase 3 is the gate. The master proves the whole node's configuration coherent
before registering or starting anything, so a bad configuration fails as one
clear error rather than as four half-started services.

**5. Losing the master must not stop the node.** The Xmip Service is a
supervisor, not a participant. When it dies, Host Services keep receiving,
processing and sending, and keep their claims — which are held at the endpoint
and owe the master nothing. What is lost is supervision and reconfiguration, not
work.

**6. The master re-attaches; it does not re-spawn.** On restart it enumerates
the services it registered, adopts those already running, and starts only what
is missing. Because Host Services are registered services rather than child
processes, the service manager already holds this state and Xmip does not need
to keep its own record of what it started.

**7. The service name is composed from configuration, and Xmip guarantees it is
legal.**

```toml
[default.host]
serviceNamePattern   = "xmip-host-{host}"
serviceNameSanitizer = "[^a-z0-9-]"
```

Variables: `{host}` `{cluster}` `{node}` `{id}` `{trust}` `{bitness}`
`{latency}` `{index}`. The template composes, the sanitizer regex replaces what
is not legal, and a validator that Xmip owns — not the operator — checks the
result against the platform's rules. An operator who could configure the
validator could configure a name that registers on Windows and fails on Linux,
and find out in production.

**8. An unnamed host falls back to its identifier, which lives in
configuration.** A GUID minted at spawn time changes on every restart and
traces to nothing. A GUID assigned when the host is declared is stable and
matches back by construction:

```toml
[host.orders]
id = "3f2a9c14-8d51-4b0e-a6f7-1c2d3e4f5a6b"
description = "Order intake and EDI translation"
```

**9. The description always carries the readable identity.** Whatever the
service is called, the description names the host and says what it does, so a
service list stays diagnosable even when the name is a GUID:

```
xmip-host-orders    Xmip Host Service 'orders' — Order intake and EDI
                    translation, 12 Modules, trusted, 64-bit
```

Where the operator has written a description, that is used. Where nobody has,
one is generated: module count, character, and which of Receive, Process and
Send this host actually does. Three facts an operator can act on, rather than a
list of forty Modules nobody will read.

**10. Every Host Service runs the same executable, so the command line carries
the host.** `xmip host --host orders` (one executable with a `host` subcommand,
as `registration.rs` invokes it — not a separate `xmip-host` binary). Otherwise
`ps` and Task Manager show identical entries and the BizTalk complaint returns
intact.

**10a. Latency is bought with isolation, and the currency is process hops.** A
Journey whose receive, process and send all run in one Host Service crosses no
process boundary. Split across three Host Services it pays serialization, a
copy and a context switch at every hop, and it is no longer low latency
whatever anybody labels it.

So there is no `low_latency` flag on a Host Service and no `low_latency_capable`
on a Module. Neither was ever a property of the thing it was attached to. What
exists instead is the role combination already in
`runtime-roles-and-isolation.md`: a host configured as Reader, Executor *and*
Writer runs a whole Journey without a hop, and a host configured as Reader only
cannot.

The trade is real and belongs to the operator, not to a boolean. One Host
Service doing everything is the fastest and shares a process between an
untrusted transport and the routing it feeds. Three Host Services isolate that
and cost three hops. Which is right depends on the workload, which is why
BizTalk separated hosts by workload in the first place.

**11. Supervision is `xmip-core-resilience`, by configuration.** Restarting a
dead Host Service is retry with backoff. Giving up and reporting the node
degraded is a circuit breaker. Waiting for drain is a timeout. Not restarting
six at once is a bulkhead. A Host Service that will not start at all is a
fallback. No new concept: the primitives already exist, applied to services
instead of to messages.

**12. Shutdown drains.**

```
drain      the master tells Host Services to stop accepting new work
finish     in-flight Journeys complete or checkpoint
release    claims released at the endpoint explicitly, not left to expire
exit       Host Services stop, the master stops last
```

**13. Configuration that no longer names a Host Service is reconciled.** A host
renamed or removed leaves a registered service behind. The master drains and
deregisters services it registered that configuration no longer names,
otherwise the service list accumulates ghosts and an operator cannot tell a
live host from a dead one.

## Consequences

- `xmip-core-service` and `xmip-core-host` are not separate repositories. Both
  are modules inside `xmip-core-runtime`, which already owns `ExecutionTree`,
  `StartupValidationReport`, `HostProcessPlan` and `HostBitness`. Ten kilobytes
  that always change together do not need three repositories, three CI
  pipelines and three submodule mounts.
- `xmip-core-runtime` depends on `xmip-core-configure` and
  `xmip-core-resilience`. Platform on Platform, still acyclic.
- The crate layering `xmip-service → xmip-host → xmip-runtime` is correct and
  survives the fold as module layering inside one crate.
- `terminology.md` gains **Xmip Service** and **Xmip Host Service**, and
  **Host Process** is narrowed to the System Process a Host Service runs as.

## Open

**Registration needs elevation.** Creating a Windows service requires
administrator; writing a systemd unit and reloading requires root. Proposed,
not yet accepted: the master runs elevated and the Host Services run under
configured least-privilege accounts. The master is small, loads no Modules and
is not in the message path; all untrusted code is in the children. That is how
IIS, systemd and SQL Server are arranged. The alternative is a small privileged
helper, which is safer on paper and one more thing to install and get wrong.

**An operator stopping a Host Service.** Proposed, not yet accepted: respect
it and report the divergence rather than restarting. If the master overrides a
deliberate stop, nobody can take a host out of service to investigate, which is
a daily operational need. BizTalk leaves it alone.

**What the spawn plan depends on beyond the node's own configuration.** Cluster
membership, node role, capability and load may all bear on which Host Services
a given node should run. Deferred deliberately: the node-local case is settled
and sufficient to build against, and the cluster-wide case needs its own
decision rather than an assumption made here.

## Amendment, 2026-09-06: phases 4-5 renamed to host-services

The startup phases 4 and 5 were named `plan-system-processes` /
`start-system-processes`, and the code mirrored them
(`StartupPhase::PlanSystemProcesses`, `XmipServiceState::ReadyToStartSystemProcesses`).
That carried the exact "Process" overload the owner flagged: terminology.md is
explicit that a Host Service is **not** a System Process (a Host Process is the
operating-system process a Host Service runs as). ADR-0035 settled that
terminology.md arbitrates such a collision, so the phases are renamed to
`plan-host-services` / `start-host-services` — they plan and start **Host
Services**, which is what phase 3's tree already validated. The state and phase
enums in `service.rs` were renamed to match. No behavior changed; the names now
say what the phases do.

## Amendment, 2026-09-26: the executable is the estate root's

The Xmip Service had no executable. The owner, 2026-09-26, chose from two
(the root `xmip` crate, or a new repository): **the root crate.** `xmip-service`
is a binary of the estate's root crate, the assembly that already carries the
modules' features; it links the technologies a deployment needs by
build feature, because `xmip-core-runtime`, a Platform crate, may depend on
no technology. The runtime stays a library the binary drives.

## Amendment, 2026-09-28: the nine phases run

The owner, 2026-09-28: *The runtime starts on a node, loading all modules
needed to work according to dependencies and configuration.*
`xmip-core-runtime`'s `running::Running::start` runs clause 4's nine phases
over a node's configuration and the technologies the program starting it
linked (`linked::Linked`): phases 1 to 3 read, build and validate — every
Location held to its technology's settings declaration, and a transport, an
accepted mechanism or a filter name the program was not built with refused
there; phase 4 plans the Host Services the started Modules need
(`host::plan`, one host-type rule); phase 5 starts the one this process is,
the in-process host, and refuses a Module needing a Host Process of its own,
which nothing spawns yet; phase 6 loads each technology the configuration
names once and opens each started library once (ADR-0025, ADR-0057); phase
7 registers each capability once; phase 8 is the execution tree's; phase 9
builds each Location's transport once and serves every Receive Location on
a thread of its own. `Running::stop` is clause 12 for one process: drain
(each Receive Location takes nothing more once its current receive
returns), finish (what it took is carried whole), release (transports and
Modules let go), exit.

What is not built: the master supervising Host Processes, registration
(`registration.rs` generates what a service manager is told, and nothing
applies it), and the executable the amendment of 2026-09-26 decides —
`xmip-service` in the root crate — so the program starting a node today is
the runtime's own test. `service.rs` keeps the phase names; the plan type
and the service state that restated phases 1 to 3 are deleted, and
`start::start`, what `xmip_start_v1` runs, is those three phases alone.

## Amendment, 2026-09-28: `xmip-service` runs a node on all three platforms

The owner, 2026-09-28: *the runtime starts on Windows, Linux and OS X. So the
equivalent for all three OSes.* `xmip-service` is built in the estate root
crate (`.src/service/`), as the amendment of 2026-09-26 decided:

```text
xmip-service --configuration <path> [--console] [--purpose test|runtime]
xmip-service --configuration <path> --definition
```

It calls `Running::start` with the technologies its build linked: the
transports its site names, of `file`, `http`, `tcp` and `udp`, each a
feature of the root crate (ADR-0015, amendments 2026-10-01 and
2026-10-19). It serves
until a stop arrives and then calls `Running::stop`, which is clause 12's
drain for one process, and exits 0. Every stop arrives on one channel and is
the same drain:

- **Windows**: the Service Control Manager's Stop or Shutdown (the
  `windows-service` crate's dispatcher and control handler). The service
  reports start pending, running once the node accepts work, stop pending
  and stopped.
- **Linux, as a systemd unit, and macOS, as a launchd daemon**: SIGTERM,
  which is how both stop a service. The unit is `Type=notify`, and systemd
  hears `READY=1` once phase 9 accepts work and `STOPPING=1` when the drain
  begins.
- **A console, `--console`, on every platform**: Ctrl+C, and on Linux and
  macOS SIGTERM and SIGHUP as well (the `ctrlc` crate).

A node it cannot start is refused in words with exit code 2
(`registration::REFUSED`). The unit carries `RestartPreventExitStatus=2`,
so a service manager does not restart a configuration that will still be
wrong. Nothing in Xmip restarts anything; the service manager owns restarts.
The process declares itself as `xmip:///<cluster>/node/<node>` (ADR-0053)
and audits its start, its stop with whoever stopped it, how long the drain
took, what became of every Stream, and every failure (ADR-0062).
`--definition` prints what `registration.rs` generates for this platform, so
an installer registers what the runtime writes rather than a copy of it.
Registering remains the installer's job, and elevation remains open.

A test in the root crate (`.src/test/service/stop.rs`) starts it in a
console over loopback, carries Messages to it, sends Ctrl+C on Windows and
SIGTERM on Linux, and holds the drain, exit code 0 and the audit to a bound.
The Service Control Manager's controls are tested at the handler.
macOS compiles by `cfg` and has not been run.

What it cannot do yet: the build links no authenticator, policy or
identifier, because a node configuration cannot yet say how one is set up.
A Receive Location that accepts nothing therefore refuses every Stream at
its gate. The node receives and counts every Message, and carries none
onward until the configuration can name its gates.

## Amendment, 2026-09-30: `xmip-service` opens the node's runtime store

Since the amendment of 2026-09-30 to ADR-0013 a paused Subscription holds
what it matches in the runtime store, so the pause and what it holds survive
a restart. `xmip-service` opened no store: no node configuration could name
one, and a node it ran held in memory for its own life. Now:

- **The configuration names the store** in `[store]`
  (`xmip-core-configure`'s `store.rs`, `node-configuration.md`): `engine`
  and `key_store` by module name, as a Location names its transport, and
  `place` and `keys`, where each keeps its bytes, relative to the
  configuration file. Every key may be left out. The defaults follow the
  records: the engine is `xmip-core-persist-rocksdb`, the runtime store's
  (ADR-0015, amendment 2026-09-25), at `<data>/persistence-rocksdb`, the
  installed layout's (`deployment-model.md` section 6); the key store is the
  platform's (ADR-0063 clause 4) — `xmip-core-secret-dpapi` on Windows,
  `-keychain` on macOS, `-file` on every other Unix — keeping its keys at
  `<data>/key`, under the key-encryption key `runtime`. `<data>` is the
  node's data directory, `[service] data`, relative to the configuration
  file and `../data` when absent: in the installed layout (ADR-0015 clause
  10) the `data` beside the `config` the file is in. An engine other than
  the default names its `place`, since a default place is the default
  engine's.
- **The runtime opens it** (`xmip-core-runtime`'s `store.rs`). The program
  links engines and key stores as it links transports (`Linked::engines`,
  `Linked::key_stores`); phase 3 refuses a `[store]` naming one the program
  was not built with, and phase 9 opens persist's `EncryptedStore` over the
  engine and refuses a store that does not open — its directory, the
  engine's lock held by another process, a key that does not unwrap —
  before anything serves. A program that linked no engine, starting a node
  that names no store, holds in memory as before; a program that opened a
  store itself (the System Tests) hands it over and that one is the node's.
- **`xmip-service` links them by build feature**: `persist-rocksdb` for a
  server or hosted site, `persist-sqlite` for an edge or computer site
  (ADR-0015, amendment 2026-10-01), and with either the
  platform's key store. A refused store is the refusal every node that
  cannot start gets: words on stderr, exit 2 (`registration::REFUSED`), and
  the failure audited (ADR-0062). The start record says the store, and the
  console says where it is.
- **It takes orders.** An operator's pause or resume of a Subscription
  reaches the service as an `observe::Order` left in `<data>/orders`, which
  the service declares (ADR-0053, `orders`) and looks in between its waits
  for a stop, every ten milliseconds; each is applied through the runtime's
  act (`Pickup::act`), audited as `subscription.pause` or
  `subscription.resume`, and said on the console. An order for an Event
  subscription is refused in words: this process keeps no hub.

The root crate's test starts the service over a configured store, pauses a
Subscription by an order, stops it the operating system's way, starts it
again, and hears the Subscription answer a second pause as already paused;
a store naming an engine the build left out, and one that does not open,
are refused with exit 2. What the pause held is not seen there: the build
links no authenticator, so every Stream is refused at its gate before
routing (the amendment of 2026-09-28), and that a held Message survives a
restart is proved where Streams route, in the runtime's `pickup` and the
System Tests.

Provenance: the owner, 2026-09-30, *Sort what you can*, after the gap was
reported. The keys, their defaults, the data directory, the order place and
the look of ten milliseconds are the assistant's drafting from the records
named, for the owner to overrule.

## Amendment, 2026-09-30: `xmip-service` publishes its node

`xmip-service` ran a node, kept its store and took its orders, and published
nothing: no operation surface could see a real node — its Monitor, its
Topology, its Subscriptions — and a surface had nowhere to read where to
leave a pause. Only the System Tests' rolls published. Now the service
publishes its node through the one publication there is (ADR-0052;
`observe::Publication`, ADR-0027):

- **What.** The runtime says what a running node is
  (`xmip-core-runtime`'s `Running::publication`, `running/publication.rs`):
  records beneath its location — itself, its System Process alive, what it
  declares at `capability` (ADR-0056: receive where a Receive Location
  starts, process where a Subscription routes, send where a Send Port
  starts), each module loaded, each Location, each Subscription Fine or
  Paused by whom — the figures its tally counted at the stage that counts
  each kind (Streams at receive, Journeys at process, Messages at send, and
  what failed at the node), its Subscriptions with their standing, and the
  node drawn as a topology. The drawing is `observe::topology::draw` and
  `party`, the one every publisher calls, moved there from the System Tests
  (ADR-0052, amendment of this date). A node's configuration names no Party
  yet, so the Party on each side is drawn as `any-party`. What moved over
  the drawing is stated since the amendment of 2026-11-10, over the window
  the service keeps.
- **Where.** `<data>/snapshot.xmip`, beside `<data>/orders`, in the node's
  data directory, and the publication's `orders` names that directory, so
  a surface leaves a pause where the node takes it. The service declares the
  file (ADR-0053, `snapshot`); `Get-XmipProcess` lists it as `Snapshot`, and
  `Start-XmipOperationWeb` binds it by name, so an operator opens the web
  over a node with
  `Get-XmipProcess -Name 'xmip-service*' | Start-XmipOperationWeb`, or with
  `Start-XmipOperationWeb -Snapshot <data>/snapshot.xmip`.
- **How.** Whole or not at all: `observe::publication::write_atomic`, the
  one writer, moved there from the System Tests, which call it too.
- **When.** As the node starts to accept work; at the look after an order
  was applied, so a pause shows in the next publication, not a round later;
  otherwise every quarter of a second, the System Tests' round. Once more
  after the drain, saying the node stopped — the node, its System Process,
  its modules and its Locations Done, what it declared and its
  Subscriptions' standing kept (`running::publication::stopped`) — so a
  surface over the file shows a stopped node, never a running one that went
  quiet. It is written on the service's own thread between its looks for a
  stop; no Receive Location, routing or departure waits for it. A write a
  reader refuses for the instant it reads — Windows refuses a rename over a
  file open without delete sharing — is asked again at the next look; one
  still refused a round later is audited as the failure to `publish`, once,
  not at every round (ADR-0062).

The root crate's test (`.src/test/measured/publication.rs`) starts the
service over loopback with a store and a Subscription, reads the snapshot
where the service declares it through observe's reader — the function the
runtime's library forwards to every .NET surface
(`xmip_publication_read_v1`) — carries Messages and sees them counted, leaves
a pause where the publication says as a surface does, sees the next
publication say paused within a quarter of a second, and after the stop
reads the node Done and the pause standing.

What it does not do: it writes no history or activity beside the snapshot,
so the Monitor's curves and recent activity over a service node are empty;
and two nodes of one cluster are two publications of one cluster, which a
web host refuses to hold at once (ADR-0052, amendment 2026-09-19).

Provenance: the gap, reported on 2026-09-30, is sorted under the owner's
*Sort what you can* of that day. The file's name and place,
the quarter-second cadence, the publication at an order and at the stop,
`any-party`, and the figures' stages are the assistant's drafting from the
records named, for the owner to overrule.

## Amendment, 2026-10-01: the combination in clause 10a is the executing role

Clause 10a says a host configured as Reader, Executor *and* Writer runs a
whole Journey without a hop. Those three words were `deployment-model.md`
section 3's, and the owner, 2026-10-01, gave the node one vocabulary: *Leave
Executing as a sum of Receiving, Processing and Sending. Executing would be
used for Low Latency.* The combination clause 10a describes is now named:
**executing**, a node role (`node::NodeRole`, ADR-0056, amendment
2026-10-01) — receiving, processing and sending in one process. A node that
declares only one of the three hands every Journey on to another process, and
pays the hops this clause prices. Still no `low_latency` flag: the role is the
choice, and the trade stays the operator's. The clause's reasoning stands;
only the names changed.

## Amendment, 2026-10-01: pools per step, the Ledger, and claims through Xmip Storage

**Provenance.** The owner, 2026-10-01, validated part by part with the
assistant, and re-decided for storage later the same day; his words are
quoted where they decided.

**Threads, not fibers.** The owner asked *What about using Fibers instead of
Threads?*; threads were agreed, fibers to be revisited only if measurement
shows thread switching dominating.

**A Host Service runs a dynamic, bounded pool per step** (the owner: *Go with
the dynamic, bounded pool*): a bounded pool of I/O threads per Receive
Location, routing inside it (amendment 2026-10-03), a pool for the
Xmip Process step, a Send pool. A
CPU-bound step's pool is capped at the core count. An I/O-bound step's pool
grows while work waits, up to a configured maximum — the bulkhead of clause
11 — never below one thread, and shrinks after a configured idle time.
Threads are started ahead of need, never per Message. Steps hand on through
the Ledger, serialized through Xmip Storage and deserialized by the next
step's thread (the owner: *every sub action starts a new thread, in between
the stream shall be serialized and then on every sub a new thread
deserializes the message from RocksDB* — realized as pools, which he
accepted). A waiting Xmip Process and a retry waiting for its backoff hold
no thread; their state and due time are in the Ledger. A Stream is written
in chunks sized from the memory available, never whole in memory
(`runtime-model.md` section 3).

**Clause 10a's executing role** — receiving, processing and sending in one
Host Service for low latency — is the amendment of 2026-10-01 above.

**Every Ledger write counts only once the database has it durably** (the
owner: *Safe way*), the hand-ons between steps included: behind a database
server its commit, on the embedded Storage node a sync to disk, where group
commit lets concurrent writes share one sync.

**Clause 3's claim, for a Journey, is taken through Xmip Storage**, not at an
endpoint: a conditional update in the database behind it — set the owner
where the owner is empty or lapsed — time-limited and renewed while the work
runs (ADR-0024, amendment of this date). Clause 3 stands for arrivals, whose
claim is the endpoint's.

**Clause 5, sharpened.** The Xmip Service dying stops no work, as before. A
Host Service dying stops renewing its claims; they lapse, and any capable
node resumes from the last finished step. A Storage node dying stops no work
while another is left, every node reaching the next round robin; the
database server's failover is IT's, and an embedded Storage node has none
(`deployment-model.md` section 9).

**Clause 12, sharpened.** Every hand-on is one atomic write — the result, the
next Journey and the claim released together. On start a Host Service starts
its pools, finds lapsed work, restores checkpoints, resumes or keeps waiting,
and continues the audit. Shutdown drains and gives its claims back
explicitly — *release* in clause 12 — rather than leaving them to lapse.

**The store's engine is no longer a choice.** The amendment of 2026-09-30
named the engine in `[store] engine`, defaulting to RocksDB and allowing
SQLite, with `persist-sqlite` built for an edge or computer site. That choice
is superseded: a node calls Xmip Storage and opens no database of its own;
an embedded Storage node's runtime database is always RocksDB, with SQLite
as its administration database (ADR-0015, amendment of this date). A
Storage node under test keeps its administration database in SQLite in
memory and its runtime database in RocksDB on disk in the test's directory
(the owner: *for testing purposes the Xmip Nodes of Storage type can use
SQLite in memory for administration and RocksDB for runtime*).

**Configuration is TOML, read as a Host Service starts; the Subscriptions
are shared through Xmip Storage** (the owner, 2026-10-02: *Routes are
defined in TOML, read into Storage at Xmip Host Service startup, read from
Storage when needed and kept in memory until "not used for a while"*, and
*They are shared*). Each node reads its TOML configuration as it starts and
holds its Locations, Xmip Processes and Send Ports as its **execution
tree**, which `build_execution_tree` in `xmip-core-runtime` builds. Its
Subscriptions it writes into Xmip Storage's administration database, so any
node with a routing role routes a Message another node received; routing
reads them from Xmip Storage when it needs them, compiles their filters and
keeps them in memory until they have not been used for a while. The
operation tools and editors change the TOML file, never a database, and a
changed TOML file takes effect when the Host Service that reads it is
started again, never mid-flight (ADR-0031, amendments 2026-10-01 and
2026-10-02). So a Host Service takes up a
changed configuration only when it is started again, under clause 6's reattach and clause 13's
reconciliation; nothing changes beneath work in flight.

**A node finds its Storage nodes from its TOML** (the owner, 2026-10-01,
asked whether a node should find them from a list of their addresses in its
TOML, tried round robin: *Yes*): the node's configuration lists their
addresses, for example
`[storage] nodes = ["storage-1.example:7443", "storage-2.example:7443"]`, and
the node tries them round robin. This closes the question this amendment had left open; the node
configuration's document follows in the build. The code follows this
record.

## Amendment, 2026-10-03: no routing pool

Routing runs inside the receive cycle, on the Receive Location's pool, before
the sender is acknowledged (the owner, 2026-10-03: *Go with A*; ADR-0013,
amendment of this date). The amendment of 2026-10-01 named a routing pool
among the pools per step; there is none. The pools are one per Receive
Location, one for the Xmip Process step and one for send.

## Amendment, 2026-10-05: another runtime runs out of process

The owner, 2026-10-05, asked whether an Xmip Process should run in a
process engine on another runtime: *Xmip Service or Xmip Hosts does not run
other runtimes inhouse, they run outhouse. I know that is a performance
penalty but that is what it takes. The only runtime, for now that I'd
considder taking inprocess is dotnet. We will see, we can have a
configurable switch. InProcess = true | false*

- No Xmip Service or Xmip Host Service loads another language runtime — a
  JVM, a Go or Node runtime — into its own process. Such a runtime runs in
  a process of its own beside it, and Xmip talks to it out of process (over
  gRPC on a named pipe on one machine, on TCP between machines; ADR-0052,
  amendment 2026-10-05). The cost in speed is accepted.
- **Rust runs on threads within the Xmip Host Process; .NET is invited
  unless excluded; every other runtime is invited only by configuration.**
  The owner, the same day: *Read it as InProcess with threads is default
  true, any other runtime has to be opt in by configuration*; *As long as
  they are on the perimeter they are within Xmip Processes, otherwise they
  have to be exclusively invited. I do not like JVM or dotnet Runtime within
  our perfect Rust code*; and, correcting the assistant's reading: *I said
  that dotnet runtime was invited unless excluded.* So `InProcess`
  defaults to `true`, and .NET runs on threads within the Xmip Host Process
  unless configuration sets it `false`; a JVM, Go, Python or any other
  runtime is never loaded into an Xmip process unless configuration
  explicitly invites it. Where `InProcess` lives is not decided.
- A program in another language at the perimeter — one that calls Xmip
  from outside, an Event subscriber among them — is its own process and
  needs no invitation.

## Amendment, 2026-10-06: every process is a process

The owner agreed the process vocabulary anew on 2026-10-06. Four terms, each
a process:

- **Xmip Service** — the main service on each node.
- **Xmip Host Service** — loaded according to configuration to carry out
  work on incoming, executing and outgoing payload.
- **Xmip Host Subprocess** — for things we do not want to execute within an
  Xmip Host Service. It spawns with a name of its parent's name, a dash and
  something readable but short (ADR-0053, amendment 2026-10-06).
- **Xmip Work Process** — a process that does work the designer, developer
  or end user has defined; it may run in-process of an Xmip Host Service or
  an Xmip Host Subprocess. The owner: *In this case it means a Process that
  does work that the designer, developer or end user has defined.* The
  name is his, correcting a draft that wrote Worker the same day: *I
  requested Xmip Work Process*.

What follows from it:

- The Xmip Work Process is what this record and the estate called an
  Xmip Process: the integration process defined by configuration and artifacts.
  "Xmip Process" names nothing any more; a node's `[[xmip_processes]]` is
  `[[work_processes]]`, and every type, symbol, command word and label
  follows (`WorkProcessConfiguration`, `WorkProcess`, `work-process`).
- The **Xmip Subprocess**, a configured child part of an Xmip Process
  (`xmip_subprocesses`), is deleted with every use, its type, its validation
  and its tests. Pre-GA it is deleted, never deprecated (CONTRIBUTING).
- The **Host Process**, the System Process a Host Service runs as, goes:
  the Host Service is the process.

Nothing spawns an Xmip Host Subprocess yet
([decided, not built](../architecture/estate-map.md#host-subprocess)).
`doc/terminology.md` carries the four terms.

## Amendment, 2026-10-06: a Publication is written once, and a lost claim stops its work

A review whose findings the owner approved for repair on 2026-10-06 found
two holes in the amendment of 2026-10-01 — *every hand-on is one atomic
write* and *renewed while the work runs* — where an answer was lost or
dropped.

**Clause 12's atomic writes include the Publication, once.** A Publication
is known by its Message. Its one write keeps, with the rest, that it was
written and the digest of what was asked; asked again — a node's request
repeated after its answer was lost — it writes nothing and answers the
claims of it its node still holds, and the node sends only those. Until
then a repeated Publication wrote its Journeys again, so one another node
had completed meanwhile was reset, queued again and sent a second time.
Another Publication of the same Message is refused; publishing a business
Message again stays what it was, another Message with an identifier of its
own (ADR-0013 clause 4c).

**Clause 5's renewal is answered, and its answer obeyed.** A renewal that
finds the claim another's ends the work there: no further attempt is made
from this node and nothing is written for it, the loss counted and
audited. A renewal Xmip Storage does not answer leaves the claim
unconfirmed, and its Send Port is Done from the first unanswered renewal,
its evidence naming Xmip Storage as what did not answer and since when — the
owner, 2026-10-06: *Storage is not here is a flat-out error* — on every
surface while it lasts; the window that follows bounds attempts and softens
no mood: the node goes on only
while a lease from the request that last confirmed the claim lasts, on its
own clock, never comparing it with the Storage node's, and past it presumes
the claim lost, audits it once and attempts nothing more until a renewal
is answered. An external operation already under way is not called back:
it carries the Journey's identifier, the transports' deduplication key, so
the delivery semantics of `runtime-model.md` section 15 stand — exactly once
where the far end deduplicates, at least once elsewhere, never at most once.

`runtime-model.md` section 9 and section 10, *Corrected 2026-10-06*, say
how each runs; `xmip-core-persist` (`storage::publication`) and
`xmip-core-runtime` (`send_step::renewal`) hold them.

## Amendment, 2026-10-08: a renewal speaks for its own claim, and never shortens one

A second outside review, its repairs asked for by the owner on 2026-10-08,
found clause 5's renewal still racing what follows it.

**A renewal's answer is obeyed only for the claim it asked about.** Every
answer, lost and unanswered as well as renewed, is applied only while the
node holds the Journey under the token the renewal asked with; an answer
for a claim since ended and taken again under another token says nothing
of the new one.

**A renewal never shortens a claim.** Xmip Storage renews a claim to the
later of a lease from now and the deadline it holds, so a claim kept to a
retry's due time keeps it and no node takes the Journey up before its
backoff ends.

**A node's renewals are one request.** `XmipStorage::renew` takes every
claim in flight and answers those still held, so one slow answer costs one
wait, never one per claim, and a round ends inside the lease.

`runtime-model.md` section 10, *Corrected 2026-10-08*, says how each runs.

## Amendment, 2026-10-13: an installer registers through `xmip-service --install`

ADR-0015's amendment of this date gives every package one command to run,
`xmip-service --install`, and its removal `--uninstall`. Registering stays
the installer's job, as the amendment of 2026-09-28 said: the package's
installer runs the command in its elevated step, and `xmip-service` applies
the definition `registration.rs` writes — `sc.exe create` with its
description and environment, a systemd unit enabled and restarted, a
launchd daemon bootstrapped — and the definition `--definition` prints is
the same one. `ServiceDefinition` gains the service's environment, which
carries `XMIP_AUDIT_DIRECTORY` (ADR-0062). The Open question above, whether
the master runs elevated, is not answered by it: the installer is elevated,
the running service is whatever account it is registered under, and which
account that should be is open (ADR-0015, amendment 2026-10-13).

## Amendment, 2026-10-15: a stop drains what the far end already let go of

Clause 12's drain stops accepting new work, and its finish completes what is
in flight. A Stream whose sender was told it went through is in flight,
whether or not the node has accepted its connection yet. Raw TCP's sender is
done once its kernel took the bytes (`xmip-core-transport-tcp`'s
`AT_MOST_ONCE`), so a connection the operating system completed and queued
in a Receive Location's backlog before the stop is such a Stream. The
amendment of 2026-09-28 had `Running::stop` take nothing more once each
Location's current receive returned, and the listener was closed with its
backlog in it: the root crate's stop test lost 7 of 50 Streams on the CI's
Linux runner and 32 on its macOS one, and none on Windows, which drained
faster than the test sent.

A Location whose receive waits for what arrives (`transport::Waiting::Waits`)
and whose far end let go of what it handed over
(`transport::Acknowledgement::at_most_once`) now goes on receiving after
the stop until a receive finds nothing, which its own wait bounds, and never
past `[tuning] receive_drain` from the stop (a second by default; asked,
the owner chose it, 2026-10-15: *1 second*), so senders that never
pause cannot hold the stop. A polled Location, and one whose far end is
told, stops as before: its far end keeps what it holds and sends it again.
The rule is the runtime's, once (`xmip-core-runtime`'s `receiving::drain`),
so every technology of that kind drains alike: the TCP family, datagrams,
pipes and Unix domain sockets. `runtime-model.md` section 5, *A stop drains
what the far end already let go of*, says how it runs; the runtime's
`tests/ledger/drained.rs` fills a backlog before the stop on every machine,
rather than leaving it to how fast one runs.

## Amendment, 2026-10-17: the service is told, it never looks

The amendment of 2026-09-30 had `xmip-service` look in `<data>/orders`
between its waits for a stop, every ten milliseconds: a hundred wakes a
second on a node nothing asked anything of, and an order acted on up to ten
milliseconds after it was left. Two rules already said otherwise. ADR-0052,
amendment 2026-09-15: *Polling is not preferred unless really needed* —
recorded there as *Told, not asked*, with a published snapshot file *watched
by the file system*. And CONTRIBUTING.md, the owner 2026-09-26: *if
something takes more than a millisecond, apart from load, something is
wrong.* A node is told as a surface is.

- **One wait for everything that tells it.** While it serves, the service
  waits on one channel (`run::Told`) and is woken the moment each arrives:
  a stop — the Service Control Manager's Stop or Shutdown, SIGTERM from
  systemd or launchd, the console's Ctrl+C — an order left where it takes
  them, and an act taken over its operate listener. Only the publication's
  round of a quarter of a second wakes it otherwise; between them it uses
  no processor. A burst of changes is heard as one.
- **An order is told by the operating system.** The node's own directory
  beneath `<data>/orders` (`observe::Order::place`, the one place it is
  written) is watched by the runtime's `directory_watch`: a change
  notification on Windows (`ffi/directory_watch.rs`, among the runtime's
  unsafe calls), inotify on Linux and Android, kqueue on macOS and the BSDs.
  The watch's thread waits in the kernel and tells the service of each
  change; orders left before the watch began are taken as it serves. A
  place that cannot be watched refuses the node before it accepts work,
  exit 2, as every refusal at start does.
- **An act over the plane is told too.** The listener tells what it answers
  from that an act was taken (`Published::acted`), and the service publishes
  at once, so a surface following the node sees its pause in the next
  revision rather than a round later.
- **A refused write is asked again a millisecond later** (`publication::AGAIN`),
  not at a look that no longer exists.

The root crate's `.src/test/measured/told.rs` holds both halves. An order is
measured from left to its answer heard, the fastest of five beside a plain
wake (`xcore::latency`), and held under a millisecond plus four plain wakes
plus what reading and removing its file takes, measured beside it by
`observe::Order::take`: measured on Windows the same day at 0.8 ms, the file
alone 0.9 ms. An idle service's processor time over a second, read by the
operating system, is held under a tenth of a second: what is left is the
publication's round, building and writing the snapshot four times a second,
measured at 0 to 80 ms in the 15.6 ms steps Windows counts it in, and none
without the round.

What it does not do: the round stays, as the amendment of 2026-09-30 set it,
so an idle node still writes its snapshot four times a second; a
publication told by what changed in the node, and none when nothing did,
waits on the runtime telling of its figures. Taking a pause that changes
the Subscription's standing writes Xmip Storage first, measured at ten
milliseconds, which is the runtime's to answer.

Provenance: the coordinator's brief of 2026-10-17, under the rules quoted.
The channel, the watch, `acted` and the bounds are the assistant's, for the
owner to overrule.

## Amendment, 2026-10-19: a node's budget beside each pool

**Provenance.** `open-problems.md` problem 38, raised by the outside review
and the performance review of 2026-10-12: *the send pool admits a bounded
number of Journeys, and each reads its Message whole*; *each Receive
Location has a pool of its own, so a node of many Locations has no ceiling
of its own: needed is a node-wide execution and memory budget beside each
Location's isolation*. The coordinator's brief of 2026-10-19 asked for it
built, every hardware assumption a default only in `[tuning]` (ADR-0031,
amendment 2026-10-03).

The amendment of 2026-10-01 bounds each step's pool by threads — the
bulkhead of clause 11 — and leaves what those threads hold unbounded. Beside
every pool a node now keeps budgets (`xmip-core-runtime`'s `budget`), each
a quantity held at once:

- **The arrivals it carries**, across all its Receive Locations
  (`[tuning] node_receive_threads_per_hardware_thread`, four per hardware
  thread by default). A receive asks its transport for no more arrivals
  than its Location's pool has threads free and the node has places, and
  waits for a place where the node has none; what it does not take stays at
  its far end (`Transport::receive_up_to`; ADR-0024, amendment 2026-10-19).
  Each Location keeps its own pool, its isolation; the node's places are
  shared, first come.
- **The bytes those carries hold** (`receive_chunks_per_thread`, chunks per
  arrival carried at once): a carry holds its charge while it carries and
  lets it go before its turn to tell its far end, so an arrival waiting to
  tell never holds back one carrying.
- **The bytes the sends hold**, beside the Send pool's count of Journeys
  (`send_chunks_per_thread`, chunks per thread of the pool): a send holds
  what its transport holds of the Message — the whole of it where the
  transport gathers it (`transport::Sending`), what reading it holds where
  the transport streams — and waits for room before the transport's I/O,
  its claim renewed and asked again after the wait.

A holder with no room waits for a holder to let go: nothing is dropped,
refused or taken from a far end without room, and a charge above a whole
budget waits until it is alone and holds all of it, so nothing is too large
to go. What a carry and a streamed send hold is counted as measured: a carry
of a 64 MiB Stream held seven chunks at most, counted as eight
(`budget::CARRY_CHUNKS`); a send that streams a 64 MiB Message a little
over five, counted as six (`budget::STREAM_CHUNKS`).

Proved by `xmip-core-runtime`'s `budget` tests and `tests/ledger/roomed.rs`
and `send_streamed.rs`, what this process allocated counted by the test
program's allocator: two Locations of 32 threads each on a node of 16
places never had more than 16 arrivals taken and untold at once; 32
Streams of 4 MiB on two Locations, 128 MiB whole, held 2.3 MB at most under
a byte budget of 4.1 MB; four sends of one 64 MiB Message held 1.1 MB at
most; and two sends whose transport gathers a Message as large as the whole
budget went one after the other.

What it does not do: the C ABI's transport table has no place for a
technology's `sending` or a receive's bound (ADR-0057, amendment
2026-10-19); a transport that hands over a whole message holds it before
its carry begins, bounded by the room it was asked for, not by bytes.

The defaults — four places per hardware thread, eight chunks a carry,
sixteen chunks a send thread — are the assistant's drafting, for the owner
to overrule.

## Amendment, 2026-10-19: `xmip-service` links its gates and receives from a Party

What the amendment of 2026-09-28 said it could not do yet, it now does for
one mechanism (open problem 33): the build links `identify/certificate`,
`authenticate/mutual-tls` and `authorize/location` by feature, its tcp
terminates TLS where a Receive Location says `tls = true` with the node's
`[provision.receive]` certificate, and a Receive Location accepting
`mutual-tls` from a Party `[[parties]]` declares receives that Party's
Stream and refuses any other at authentication, audited (ADR-0019 and
ADR-0033, amendments 2026-10-19). `.src/test/service/accepted.rs` starts the
service and proves both. A Location accepting a mechanism that needs a
credential store is still refused as the node starts, and a Message routed
onward is refused at send authorization: no policy speaks for a Send
Location yet.

## Amendment, 2026-10-20: one node carries a file in to a file out

The last sentence of the amendment above no longer holds: the `location`
policy admits each Send Location the node starts (the owner, 2026-10-19;
ADR-0050, amendment 2026-10-20), so a Message routed onward is sent. Every
build of `xmip-service` carries the authenticate capability and its
`circumstance` authenticator, so a file Receive Location accepting
`circumstance` takes a dropped file on an installed node (ADR-0019,
amendment 2026-10-20), and a file Send Location writes each Message in the
directory its address names under the name it was received under
(ADR-0024, amendment 2026-10-20). `.src/test/measured/carried.rs` starts one
node, its roles executing and storage, and proves a file dropped in arrives
whole in the send directory under its name, counted in its audit; Xmip's
own work around the payload measured 6.7 to 9.8 ms, the fastest of five,
across seven runs, of which the sent file's own write, sync and rename took
3.3 to 4.8 ms — over the millisecond, a defect to find (open problem 33). A
Location accepting a mechanism that needs a credential store is still
refused as the node starts.

## Amendment, 2026-10-20: a departure behind the shared read reads what it missed, and comes back

**Provenance.** The amendment of 2026-10-19 above had a fan-out's departures
share one read of their Stream (`xmip-core-runtime`'s `stream_share`; open
problem 38). On the landing of 2026-10-20 its test,
`departures_at_their_far_ends_pace_share_one_read_of_each_chunk`, read 264
or 528 chunks for 132 beside the runtime's other tests and 132 alone: the
read kept two chunks, less than a millisecond of a far end's pace, so a
departure begun a little late or kept from its processor fell behind, read
the Stream again from its first chunk, and never came back. The owner,
2026-10-20: *a departure that falls behind starts reading at the chunk it
reached, catches up from Storage over only the chunks it missed, and
rejoins the shared read. It must never re-read from chunk 0 or the whole
Stream* — and the test is to hold under load with its bound as it was,
neither isolated nor loosened.

- **What is kept is what the departures' own reads would have held.** The
  one read keeps the chunk it took last for a departure reading alone and
  five more for each other departure reading it
  (`stream_share::KEPT_PER_READER`, `budget::STREAM_CHUNKS` but for the
  chunk lent): a departure taking lent chunks holds no read of Xmip Storage
  of its own, and what its budget counts for one is the room the kept
  chunks take. No departure waits for another, clause 11's bulkhead.
- **One behind reads from where it is.** A departure whose place is not
  among the kept chunks asks Xmip Storage for the chunk it reached and the
  ones after it (`persist::storage::ChunkReader::shared_from`, held to the
  Stream's length with the bytes it took before), never for a chunk it took.
- **And comes back.** Before each chunk it reads by itself it asks whether
  its place is among the kept chunks again, and once it is takes from the
  one read, its own let go.

Proved by `stream_share`'s tests — a departure fallen behind asks Xmip
Storage for exactly the chunks it missed, comes back and stays — and by the
same `send_streamed` test, unchanged: within the full runtime suite in
parallel, on this machine with its desktop work and four processor-bound
jobs beside it, it read 132 to 176 chunks for 132. At a machine's pace —
a far end as fast as Xmip Storage is read,
`a_fan_out_of_a_large_message_is_sent_in_bounded_memory` — departures begun more than the kept chunks apart read side by side and do
not come back, since one reading by itself is no faster than the read it
would join: 4,134 reads for 1,045 chunks, from the chunks each reached,
held within the same memory (1.6 to 1.8 MB of four sends of 64 MiB).

Provenance: the ruling and the test's terms are the owner's, 2026-10-20;
the size of what is kept and how one behind comes back are the
assistant's. **Decided by the owner, 2026-10-21:** the default of five kept
chunks for each other departure.

## Amendment, 2026-10-20: a Publication is answered before its sync, and a far end sees it only once durable

Measured against the millisecond rule on the getting-started node
(`.src/test/measured/carried.rs`), a file took 6.2 ms, the fastest of five,
from its claim to its file whole in the send directory, of which the sent
file's own write, sync and rename took 2.8 ms: some 3.4 ms of Xmip's own.
Profiled step by step, the gates, the route and the hand-offs between
threads were each tens of microseconds; the Publication's sync of the
write-ahead log was 1.6 to 2.1 ms of it, and the send began only after it.

- **The writer answers once written, and syncs after.** The embedded
  Storage node's one writer writes a batch unsynced, answers every write in
  it with the batch's durability (`persist::storage::Durable`), then syncs
  the write-ahead log (`persist::Engine::sync`: `RocksDB`'s `flush_wal`, a
  full checkpoint of `SQLite`'s log). Every write but a Publication is
  waited on until durable, as before (`Committer::submit`); a Publication
  is answered with its claims and its durability (`XmipStorage::publish`).
  A Storage node reached over the network answers once durable there.
- **The receive cycle still ends once durable.** It hands the Journeys it
  claimed to the send step as soon as the Publication is decided, then
  waits for its durability before the sender is acknowledged; a sync that
  fails fails the cycle, and the sender sends again.
- **No far end sees a Message the Ledger could lose.** A technology whose
  send keeps what its far end sees back says so (`Transport::holds_back`)
  and is handed the Message at once, waiting for it to be durable
  (`Outgoing::kept`) before the step that lets the far end see it: the file
  transport writes and syncs its file beside the target while the Ledger
  syncs, and renames it into place last. Every other technology is handed
  the Message once durable (`departure::depart_one`), so nothing changes
  for it.
- **A file send makes its directory only where it is not there**, rather
  than asking the file system on every send.

Measured after (2026-10-20, three runs): 3.68 to 3.87 ms the fastest of five,
the sent file's own work 2.06 to 2.08 ms beside it and the Ledger's own
durable copy — the payload appended to a file kept open and synced, as the
write-ahead log keeps it — 0.98 to 1.06 ms: what is left, Xmip's own share,
is 0.60 to 0.83 ms. `carried.rs` holds it under a millisecond beside the
machine's own wake for each of the path's five hand-offs between threads
(`xcore::latency::PlainWake`), and runs alone: it and `told.rs` are the
root's timing program, `measured` (`.src/test/measured/main.rs`), which a
plain `cargo test` leaves out and the landing runs after every other test of
the root, never beside them, one test at a time (2026-10-31: run in the same
program as the others, under a lock that kept them out while it measured, it
still went 7 to 11 ms over in landings, and passed alone; 2026-11-01: the
rule holds for every module, `rust-style.md` section 5c).
Since 2026-11-01 the node counts the share itself, as the owner set it that
day: *the processor time its threads spent working for the Message*, on the
optimized build. Each thread that works for a Message counts its processor
time into the Message's account, except inside the payload's I/O — its
Stream read, the Ledger's appends and syncs, its send — and the Storage
node's writer shares each batch's among its writes; the node reports the
fastest of five as `Outcomes::own_share`, which `carried.rs` and the
runtime's loopback node test hold under a millisecond, with no allowance
for a wake. Not counted: the scheduler's and an interrupt's time charged to
a thread it wakes, and what a transport does before it hands a Message
over (open problem 33, *Counted by the node itself*). The transport's
telling of its far end and its Stream's closing are its I/O as its Stream's
read is, so neither is the share; counted, the telling — a drop folder's
file deleted — landed in it or not by which thread came first, which a
loaded machine decided; and on x86-64 a count is turned into time at the
time-stamp counter's rate, which no preemption moves (open problem 33,
*Measured again*). Beyond the
sent file alone it is 1.6 to 1.8 ms, the Ledger's own sync among it: the two
syncs land on one disk, which takes them one after the other, so the sent
file's sync waits for the Ledger's. Taking the Ledger's sync off that path
would mean letting a far end see a Message before the Ledger holds it, a
duplicate after a crash; that is the owner's to decide (open problem 33).

Provenance: the measurement and the rule are the owner's, 2026-09-26 and
2026-10-20; answering before the sync and holding a far end back are the
assistant's, 2026-10-20, for the owner to confirm or strike. **Decided by
the owner, 2026-10-21:** the Ledger's disk sync counts as load for the
millisecond rule.

## Amendment, 2026-10-20: one kept from its processor holds the one ahead back a while, and no write waits on another's sync

**Provenance.** Three defects of the runtime suite under load, each found
on the landings of 2026-10-20 and passing alone: the paced fan-out read 425
chunks for 132 where under 264 is allowed; the loopback node's Message took
about 1.2 ms over its load and its millisecond; and the suite's library
tests once hung for 41 minutes beside eight processor-bound jobs. The
owner's terms: fix the underlying problem, never isolate or loosen a test,
and over a millisecond beyond load is a defect.

- **Departures paced alike never close a gap a stall opened.** Profiled,
  the departures of one fan-out fell behind at chunks 17, 24 and 31 within
  ten milliseconds of each other, each kept from its processor longer than
  the kept chunks take to pass, and each read the rest of the Stream by
  itself: one behind came back only where the one read's kept chunks came
  back to it, which at one pace they never did. What is kept cannot grow to
  cover a stall: it is what the departures' own reads would have held,
  which `a_fan_out_of_a_large_message_is_sent_in_bounded_memory` holds.
- **So one about to be left behind holds the one ahead back a while.** A
  departure about to let go of the chunk another of its read takes next
  waits for that one to take it (`stream_share::one_read`, on
  `xcore::wake::Wake`), for at most what the kept chunks take the read to
  pass at its own pace, summed over the whole Stream for each departure
  waited for. A slow or stuck Send Port holds the others back no longer
  than that, once, and is then left behind to read by itself: clause 11's
  bulkhead, bounded, where the amendment above had no departure wait.
- **And the reads of a Stream come together.** One behind every read reads
  on from its place, from a read of its Stream that reaches it — a chunk it
  keeps, its next, or one ahead it reads on to within what it may keep —
  and from one of its own only where none does, which the next behind
  shares; before each chunk a departure moves to a read that reaches it and
  that more departures read, or as many and opened before, and a read none
  takes from is let go.
- **A write never waits on another thread's sync.** Profiled step by step,
  each Message's Stream chunk, written unsynced, waited about a millisecond
  for the previous Message's Journey hand-on to finish its sync: on Windows
  a write to the write-ahead log's file waits while another thread flushes
  that file. Answering before the sync did not cause it; a synced hand-on
  held the next write back the same way before. The embedded Storage
  node's `RocksDB` now writes its log to the file at a sync alone
  (`manual_wal_flush`): a write before it waits in `RocksDB`'s own buffer.
  What is lost is what was never durable: a write not yet synced goes with
  its process, as the chunks of a receive killed before its Publication now
  do (`tests/ledger/killed.rs`), and nothing anyone was told of. The
  node test's measurement stands: its load, a durable write and two
  loopback connections made as a Message arrives, waits out that same
  hand-on's sync, and the median is held as before.
- **A stop wakes an accept until it has heard.** The hung tests waited in
  the stop of an operate listener whose one wake connection was given up
  before it was accepted, the machine's ports in use: the accept waited for
  good, and one connection made to it by hand ended the hang. Every
  listener's stop now knocks until its accept has ended
  (`net::accepting::woken`, one copy, with the loopback address a wake
  reaches, `net::accepting::wakeable`, which three listeners wrote apart):
  the runtime's operate listener, the Storage node's server, the cluster's
  Event listener and the ACME challenge listener.
- **A dropped watch is measured once it watches.** Under the same load the
  directory watch's drop measured the start of its thread, not its two
  wakes: each round now drops a watch whose thread was told of a change.

Measured after (2026-10-20), the full runtime suite in parallel, its three
test programs at once, beside four processor-bound jobs, six runs: the
paced fan-out read 132 to 196 chunks for 132 (before, 207 to 433); the
loopback node's Message took 0.23 ms less to 0.02 ms more than its load
(before, 0.8 to 2.8 ms more), within its millisecond in every run; the
fan-out of 64 MiB held 1.26 to 1.33 MB at most; nothing hung. Beside eight
processor-bound jobs the library tests ran fifteen times without a hang,
the last of them with the machine's ports in use, as when the hang came;
what failed there failed to connect at all.

Provenance: the defects and the terms are the owner's; holding one ahead
back, its bound, the reads coming together, the log written at a sync and
the stop's knock are the assistant's, 2026-10-20. **Decided by the owner,
2026-10-21:** the bounded fan-out wait — one about to be left behind holds
the one ahead back, for at most its bound — and that unsynced writes are
lost with the process. The reads coming together and the stop's knock stay
the assistant's, for the owner to confirm or strike.

## Amendment, 2026-10-21: connections are kept, a test's port block is held, and a passed deadline cancels until heard

**Provenance.** Four defects of the runtime suite run back to back, beside
processor-bound jobs, on the landings of 2026-10-20. The owner's terms, as
the day before: fix the underlying problem, never isolate or loosen a test,
and over a millisecond beyond load is a defect.

- **Connections are kept, not spent a Message each.** After many runs the
  machine held some 13,000 connections waiting to close and the runtime's
  connects failed. Counted per test program, one run of the library tests
  left 1,259 waiting on the side that closed first, every one a raw TCP
  Stream's sender — the tests' own sends to a node, and the node's to its
  far end: a connection frames the Stream, so its sender closes first and
  holds its port two minutes on Windows. The Ledger tests left 33, the
  plane's 12. The owner, 2026-10-21: *a tcp arrival closes normally again*
  — the reset after the sender's close that was drafted here is deleted
  with every use — and the pile-up is fixed where it belongs: *tests that
  send to a node reuse a connection*, and *Xmip-to-Xmip sends reuse kept
  connections where the protocol allows*. The runtime's test of eight
  senders now carries its 400 Messages over HTTP, each sender keeping its
  one connection and the node's Send Port keeping its own
  (`running.rs`, `node_keeping_connections`); MLLP, syslog over TCP, WebSocket, SMTP,
  Modbus, DNP3, IEC 60870-5-104 and SECS/GEM keep their connections, or
  their sessions, at both ends — a sender's through `transport::pool`, a
  Receive Location's through `transport::serving`, one Message a receive —
  each proved by a hundred sends opening one connection. A kept connection
  that breaks after a Message was written carries it again at once on a new
  one, at least once; IEC 104, whose station closing unacknowledged is its
  failure, fails the send retryable instead. Raw TCP frames a Stream by
  its close and so cannot: one connection a Message stays its nature,
  said in its README.
- **A busy connection freed while a receive waits is waited on at once.**
  Found carrying the eight senders over HTTP: a Receive Location's wait
  leaves a connection out while its exchange is unanswered, and the answer,
  written on another thread, freed it while the next receive already
  waited on the others, so a caller's next request on it waited out the
  Location's whole wait — a tenth of a second a Message here, and for good
  where a Location waits as long as it takes. The answer now tells the
  wait (`transport::serving::Freed`, a datagram to a loopback socket of the
  wait's own, which leaves nothing waiting to close), and the wait takes
  the connection in again, held by
  `a_connection_freed_while_a_receive_waits_is_waited_on_at_once`.
- **The loopback node test stays on raw TCP, and spends 480 connections a
  run.** Moved to HTTP with kept connections, its load shrank to what the
  path's requests cost — a request on a kept connection about 0.3 ms where
  a connection made and closed cost about 0.4 to 0.5 — and Xmip's own work
  on the receive cycle showed over the millisecond: in the test build the
  arrival 0.15 to 0.3 ms, the Publication built 0.3 ms and its write
  through the Storage node's writer, answered before its sync, 0.65 to
  1.1 ms (deciding 0.1 to 0.25, the due places 0.1 to 0.2, sealing and
  writing 0.2 to 0.35), the send step's hand-over 0.1 to 0.15 — 1.0 to
  1.3 ms over its load in three runs in four. The test's measure is kept as
  it was; the path's processor time is open problem 33's, the owner's.
- **A test process holds its block of ports.** `net::fixture::unheld`
  gave each test process the block its process id named and counted from
  its first port, so two test programs run at once shared a block whenever
  their ids met in it, and each found free the port the other was about to
  bind (`plane`'s read after the node was not there, 2026-10-20). The
  block's first port is now listened on while the process runs, a process
  whose block another holds takes the next free one, and the ports handed
  out are the rest of it.
- **A passed deadline cancels until its call has ended.** A local call on
  a named pipe is ended by cancelling its read from the deadline's thread,
  and a cancel reaches only a read in flight: one made while the call was
  still connecting, or before its thread began the read, was lost and the
  read waited for good. The deadline now cancels again each millisecond
  until the call disarms it (`plane::deadline`), held by
  `a_read_begun_after_its_deadline_passed_is_cancelled_still`. Beside
  eight jobs the deadline test also hung where its stand-in node's accept
  was joined bare: a pipe client gone before the accept began is passed
  over by it, which then waits for the next. The tests join it through
  `net::accepting::woken`, knocking until it has taken one.
- **The loopback node's Message is Xmip's own processor time, not its
  wakes.** Measured beside the node test round by round: a plain wake took
  17 to 19 µs at the median beside eight jobs and the whole suite, so the
  path's hand-offs between threads — the accept to a receive thread, to
  the Storage node's writer and back, to the send step's dispatching and
  its send thread, and the durable sync's wake — cost about a tenth of a
  millisecond together. The path's own processor time is what the load
  does not count: in the test build, with the runtime itself unoptimized,
  a Message took 2.4 to 2.6 ms of the process's processor time where its
  load took 0.8 to 0.9 ms, of which the carrying thread took about 0.3 ms
  (the gates 8 µs, the Stream into the Ledger 60 µs, the Publication
  built about 0.1 ms) and the send thread, beside its connect and write,
  about 0.1 ms. On an idle machine the Message took 0.45 to 0.55 ms more
  than its load, the fastest of five, and 0.8 ms at the median; beside
  four jobs and the suite, 0.16 to 0.92 ms at the median, within its
  millisecond in five runs of five; beside eight jobs and the suite, where
  that processor time waits its turn on a machine of sixteen hardware
  threads, it passed six runs in ten. Fewer hand-offs would not mend it;
  less processor time on the path would. The test's margin stands.
- **Linux, the same day.** The cfg(unix) code built and linted clean in the
  AlmaLinux 10 guest, and net, the transport capability and tcp passed
  there. The runtime's node test and its eight senders failed there by
  about 3 ms, a reset or a close alike, so not this amendment's doing; and
  the deadline test needs `/run/xmip`, which the guest does not have.
  Answered 2026-11-15 (ADR-0014, amendment 2026-11-15): a run no service
  manager started names its folder with `XMIP_RUNTIME_DIRECTORY`, and with
  `$XDG_RUNTIME_DIR/xmip` the deadline test and every plane test pass in the
  guest as the user, without root.

Measured (2026-10-21), the full runtime suite, its three test programs at
once, the loopback connections waiting to close
(`Get-NetTCPConnection -State TimeWait`) a run: with the reset deleted and
nothing else changed, 1,306; after, 522 to 526 in three runs back to back,
climbing by that much a run and let go two minutes on, so a run every ten
seconds holds some 6,300, against the 16,384 ports Windows hands out. On
Linux, the AlmaLinux 10 guest, every runtime test passed but the loopback
node test (9.7 ms a Message against 5.7 ms of load), as before this
amendment; the eight senders, which failed there by about 3 ms over raw
TCP, pass over HTTP.

Provenance: the defects and the terms are the owner's, and so are, on
2026-10-21, the reset's deletion and where the pile-up is fixed; the held
block, the repeated cancel, the freed connection's word and the reading of
the node test's numbers are the assistant's, 2026-10-21, for the owner to
confirm or strike.

## Amendment, 2026-10-21: the Storage node syncs on a thread of its own, and a key is set up once

**Provenance.** The loopback node's Message still went one to two
milliseconds over its load beside other jobs, and the amendment above left
most of its processor time unexplained. The owner's terms, as before: fix
the underlying problem, never isolate or loosen a test, and over a
millisecond beyond load is a defect.

- **Where the processor time went.** Sampled thread by thread (each
  thread's cycles, and its stack suspended and walked where they grew), the
  embedded Storage node's writer took about 40 percent of the test
  process's processor time, the test's own sends and accepts — its load —
  about 25, the carrying and sending threads the rest. A Message is two of
  the writer's batches, its Publication and its Journey's hand-on, each
  some 0.25 ms deciding (the due places found again, `due::settle`, half of
  it), some 0.24 ms sealing and writing, and some 0.32 ms in the sync's own
  call into the kernel; about a fifth of the writer's time was the heap.
- **The test build is not what made it slow.** Built whole at
  `opt-level = 3`, the runtime included, a Message took 2.96 ms of the
  process's processor time where the test build took 3.1 to 3.5 ms: the
  path's work is in its dependencies, `xmip-core-persist` and RocksDB,
  which the test profile builds optimized already
  (`[profile.dev.package."*"]`). No profile changes.
- **A Publication no longer waits out the previous Message's sync.** The
  writer synced each batch itself before it took the next, so the next
  Message's Publication, arriving while the previous Message's hand-on
  synced, was decided only after that sync: answered in 0.53 ms at the
  median with a pause between Messages, and 1.2 ms back to back. The sync
  is now a thread of its own (`xmip-storage-sync`,
  `persist::storage::commit::Syncer`): the writer hands it each batch's
  `Durable` once the batch is written and takes the next, and one sync
  makes every batch handed over meanwhile durable together — group commit
  of the syncs, as a batch is group commit of the writes. A sync makes
  durable everything written before it began, and a batch reaches the
  thread only once it is written, so the sync that tells it holds it; the
  thread syncs whatever it was handed before the writer's thread ends.
- **A key's cipher and keyed hash are set up once.** `secret::DataKey`
  set up AES-256-GCM and HMAC-SHA-256 (keyed BLAKE3 since ADR-0063's
  amendment of 2026-11-02) from its bytes for every seal, open
  and keyed hash, some sixty a Message; it keeps them now, set up at their
  first use, and seals and opens in place, one allocation each.

Measured after (2026-10-21): the test process's processor time per Message
went from 3.0 to 3.1 times its load's to 2.8 to 2.9 times. The full runtime
suite, five runs back to back beside four processor-bound jobs: the
Message took 0.47 ms less to 0.32 ms more than its load (before, 0.31 to
0.91 ms more alone, and up to 2 ms more beside jobs), and every test
passed but, once each, the paced fan-out (304 chunk reads for 132) and
the plane's local connection (1.28 ms of processor time). Beside eight
jobs, five runs: the Message 0.52 ms less to 0.23 ms more than its load,
five runs in five where it passed six in ten before; the plane's local
connection failed four runs in five (1.24 to 1.44 ms), open problem 35's
to answer.

Provenance: the defect and the terms are the owner's; the sync's thread
and the key set up once are the assistant's, 2026-10-21, for the owner to
confirm or strike.

## Amendment, 2026-10-22: a node a test started stops at the end of its input

`xmip-service --console --purpose test` also stops — the same drain, by
*its input ending* — when its standard input ends: a test's rig, which has
no console of its own to press Ctrl+Break in, starts the node with its
input held open and ends it to stop it, and a node whose rig went stops
with it. Without `--purpose test` a console node reads nothing of its
input. The root's service tests hold every node's input open and still stop
it with Ctrl+Break; the System Tests end it (ADR-0028, amendment of this
date). The assistant's, 2026-10-22.

## Amendment, 2026-10-27: one behind holds the one ahead back while it is still taking

**Provenance.** The paced fan-out (`send_streamed.rs`,
`departures_at_their_far_ends_pace_share_one_read_of_each_chunk`) read more
than twice its chunks in 4 of 20 runs on the Linux guest beside other
builds. The bound of the amendment of 2026-10-20 — one ahead holds back for
one behind at most what the kept chunks take the read to pass at its pace —
is time, and a machine under load stretches a send's turn past it however
it is measured: the one behind was left behind while still taking.
Decided, 2026-10-27: *the bulkhead stays, counted in chunks, not time.*

- **What a read keeps is counted in chunks.** A read keeps the chunks it
  kept before: one where a departure reads it alone and
  `KEPT_PER_READER` for each other. A departure about to let go of the
  first kept, which another of its read takes next, waits for that one to
  take it, for as long as that one keeps taking: each chunk it takes is a
  word to the one waiting (`stream_share::one_read`, `Source::waits`).
  Departures paced alike by their far ends go side by side, however long
  the machine keeps either from its processor.
- **One that takes nothing for the stall is left behind.** A departure that
  took no chunk for `[tuning] stream_stall` since its last — its far end
  stopped, not slowed — is left behind, and the one ahead goes on; the one
  left reads what it missed from Xmip Storage from its place and comes back,
  as the amendment of 2026-10-20 says. A stalled Send Port holds the others
  back for the stall, once: clause 11's bulkhead, bounded by the far end
  stopping, never by the machine's pace
  (`a_stalled_far_end_frees_the_other_sends_of_its_stream`).
- **`[tuning] stream_stall`**, a duration, `100ms` by default
  (`stream_share::STREAM_STALL`), set per cluster and node in the Cluster
  TOML like every `[tuning]` key. *The 100 ms is a draft for the owner.*
- **Deleted:** the read's pace and the time each departure was waited for,
  which the bound of 2026-10-20 measured.

## Amendment, 2026-11-01: a Storage batch is decided on the thread of the caller that leads it

**Provenance.** `carried.rs`, alone, read Xmip's own share of a file at
0.68 ms on a quiet machine and 1.15 ms on one hot from building. Measured
by phase on each thread, the embedded Storage node's Publication batch was
about half of it, and every step of the batch ran three to five times
slower than the same step on a thread that had just run: each write woke
the writer's own thread, on a processor whose caches had gone cold, and the
batch's first read alone took some 30 µs. Run on the calling thread instead,
the same batch took about 40 percent of its time.

- **The caller that finds no batch being decided leads.** There is no
  writer thread any more (`xmip-storage-commit` is deleted). A write joins
  the queue of writes waiting (`persist::storage::commit::Waiting`); where
  none is being decided, its caller decides every write waiting as one
  batch, on its own thread, under the batch's own account
  (`xcore::spent`), so its Message is not charged with the others' work.
  Writes that arrive meanwhile wait, and are the next batch: group commit,
  as `RocksDB`'s own write group is led. Once its own write is answered, a
  leader hands the lead to the first write still waiting, whose caller it
  wakes, so no caller decides others' writes for long.
- **Nothing else changes.** Each write is still answered once its batch is
  written and synced after, on the sync thread, with the batch's `Durable`;
  a batch is still one engine write; claims are still decided one after the
  other, and the first wins.
- **A batch that panics answers every write in it**, with an error, and
  the writer reads its audit sequence again from what was written; the lead
  goes on, so no caller waits for an answer that never comes.
- **Also taken off the path:** a Publication is handed to Xmip Storage by
  value and never copied (`XmipStorage::publish`); SHA-1 runs its eighty
  rounds as four runs of twenty, never asking which round it is in
  (`codec::sha1`, 23 µs to 6 µs over a Publication's 2.4 KB); and `RocksDB`
  keeps a Bloom filter over whole keys in its memory table and its table
  files, so a read of a record that is not there, most of a Publication's
  reads, searches neither.

Measured after (2026-11-01, `carried.rs` alone, the optimized build): 0.44,
0.29, 0.24, 0.27 and 0.25 ms on a quiet machine, and 0.34 to 0.48 ms with it
36 to 43 percent busy with other programs, against 0.68 ms before on a quiet
machine; the runtime's
loopback node test, alone, 0.24, 0.28 and 0.28 ms, against 0.71 to
0.87 ms. Storage keeps the same records in the same tables.

## Amendment, 2026-11-09: a storage device's sync is the disk's time

The owner, 2026-11-09, agreed: *time spent waiting for the storage device
to sync* — `fsync`, `FlushFileBuffers`, a directory's sync — *is the disk's
time*, measured and reported apart from Xmip's own share; the millisecond
holds Xmip's own work only, and no limit is raised. It widens the decision
of 2026-10-21, that the Ledger's disk sync counts as load, to every sync:
the sent file's, the directory's it is renamed in (synced since
2026-11-07), the Ledger's.

- **Xmip's own share already leaves every sync out.** It is processor
  time, which a thread waiting on a disk does not run, and every sync is
  inside the payload's I/O (`xcore::spent::on_io`): the file send whole,
  its file's and directory's syncs among it (`departure::depart_one`), the
  Storage node's sync on its own thread, which works for no Message
  (`persist::storage::commit::syncer`). Nothing changes in how it is
  counted.
- **Measured (2026-11-09, `carried.rs` alone, twenty runs, a quiet
  machine):** Xmip's own share 331 to 724 µs, median 430 µs, every run
  under the millisecond; the 0.9 to 1.44 ms seen before was read beside
  other builds. On the same machine a file send's two syncs take about
  2.4 ms (the file's 1.3 ms, the directory's 1.1 ms), outside the share.
- **The disk's time is reported beside the share (2026-11-09).** Every
  sync Xmip makes — the sent file's and its directory's
  (`transport-file`'s `sending`), the Ledger's (`EncryptedStore::sync`), a
  standby's (`storage::standby::copies`), a private file's and its
  directory's (`secret`'s `private_file`), a pinned key's
  (`transport::pinned`), a publication's (`observe::write_atomic`) — waits
  through one helper, `xcore::spent::on_sync`: the sync runs as the
  payload's I/O, and the time it waited, by the clock, is added to the
  disk's time of the Message the thread works for (`Spent::disk_sync`), or
  to nothing where it works for none. The Storage node's sync thread
  counts each sync on an account of its own and shares its wait equally
  among every write it made durable (`persist::storage::Durable::synced`),
  as the writer's work is shared (`Durable::worked`). The node keeps the
  fastest of five as `Outcomes::disk_sync`, says it as its stop record's
  `disk_sync_ns` beside `own_share_ns` and on the console's stop line, and
  `carried.rs` prints it beside the share, asserting nothing of it. A
  rename is not a sync, and an engine's write that is durable on return
  (`Engine::apply`, which no Message's path makes) is a write and its sync
  in one call: both stay the payload's I/O, out of the share and out of
  this figure.

## Amendment, 2026-11-10: a node's drawing says what moved over it

The node drawn in its publication (the amendment of 2026-09-30, **What**)
said a rate of zero on every link and an activity of one on the node
while its System Process was alive, whatever it carried: only the
System Tests' roll stated what moved, and a surface over a node read nothing
moving at all. `Running::publication` now takes the window its publisher
keeps — `observe::topology::window::Window`, the one every publisher states
its drawing over (ADR-0052, amendment of this date) — and states on the
node's drawing what moved over the last thirty seconds of its
publications: each Party link's rate, from what its stage counted, and each
drawn thing's activity, the most of the Streams, Journeys or Messages
counted beneath it, or what its links carried in or out, the more of the
two, where that is more — how an `any-party` Party, with nothing counted
beneath it, moves — per second. `xmip-service`'s publisher holds the window
from one publication to the next; it keeps about one reading a second
however often the service publishes, so the publications at once after
every order or act add nothing to what it holds. What the node leaves once
it has stopped (`running::publication::stopped`) is drawn without one:
nothing on a stopped node moves.

Proved by the runtime's `running/publication.rs` (what the node counted
moves its drawing over the window) and `tests/running` (what a running node
received moves the drawing `Running::publication` states through its
publisher's window, a test that fails where the publication states nothing),
and the root crate's `.src/test/measured/publication.rs` (the service's
Party link moves as it receives).

## Amendment, 2026-11-11: a node processes where it routes, and counts at each Location

Every slice carries every Subscription, so every node of the System Tests'
cluster declared processing and drew a Work Process stage — the Storage
nodes, the operational node and the sending nodes too — against ADR-0056's
amendment of 2026-10-01 and the paragraph *What* above (*process where a
Subscription routes*). Routing runs in a Receive Location's receive cycle
(`message_path`), so:

- **Processing is declared where routing runs:** where a Receive Location
  starts, or a Work Process runs (`running::starting::routes`), decided once
  as the node starts. **The rule is the pickup's, once:** a node that routes
  by none takes its Subscriptions up as none (`Pickup::routing_none`), so
  its publication, `xmip_operate.h` section 14 (`xmip_subscriptions_v1`)
  and an operator's order agree: it lists none, and a pause or resume on
  one is refused in words, *routes by no Subscription*.
- **What it counts, where it is counted.** The tally resolves, as the node
  starts, a counter per Receive Location and one per (Location,
  Subscription), and adds to them atomically per Stream (`outcome::placed`,
  built by `Tally::of`; the millisecond rule). A Subscription is found by
  the id its evaluation names, never by where it stands in a list. The
  publication counts Streams at `<node>/receive/<Location>` and the Streams
  routed at `<node>/process/<Subscription>`; each stage keeps only what no
  Location or Subscription counted, as the send stage already did for each
  Send Port, so one Stream measures one, never two. A Stream a Send Port
  Group's Subscription routes counts once on its link, which says *routed*.
- **The node draws what feeds what.** The process stage's endpoints are the
  Subscriptions the node published (its Subscription table), and nothing
  else a scope beneath the stage holds (`observe::topology::draw`); the
  node draws a link from each Receive Location to each Subscription it
  routed by, publish → consume, carrying the Streams routed along it, and
  each Party link says the transport its Locations' addresses chose — `file`,
  or *N transports* — never a Location's name, which its evidence carries
  (`running/publication/drawn.rs`, `topology::party::Party::over_locations`).
  `ANY_PARTY` is observe's (`topology::party`), since a roll drawing the
  nodes it reads calls it too (ADR-0028, amendment 2026-11-11).
- **A Send Location of a Port named apart from it is published beneath that
  Port**, `<node>/send/<Port>/<Location>`, started or not
  (`ExecutionTree::beneath`): the send stage's children are its Send Ports,
  what a Subscription routes to (ADR-0027, amendment 2026-11-11).

Not yet: a Party per Location waits for the owner's answer on a designed
Party key (open problem 33).

The stage itself reads as the Work Process on every surface since the same
day (ADR-0052 and ADR-0027, amendments 2026-11-11), the rename of 2026-10-06
above reaching the labels at last.

Tested in the runtime (`outcome::placed`: two Locations by three
Subscriptions, a Stream routed at the second by the third counts there
alone, and a Subscription is found by its id whatever order routing asked
in; `running::publication::drawn`: one Stream at a Location measures one at
the stage, never two, a routed Stream draws its Location to its
Subscription, and the Party link says its Location's transport;
`start`: a failover Location sits beneath its Send Port;
`tests/running/drawing.rs`: a node that starts no Receive Location
declares no processing, publishes no Subscription, section 14 lists none of
its file and a pause is refused in words), observe (`topology::draw`: a
Subscription the node published is drawn beneath its process stage, a
transport's name is not; `topology::party`: one Location facing a Party
gives its transport, never its name) and the System Tests (`topology`: a node
the run reads is drawn with any-party on each side it faces).

Provenance: the judged design of 2026-11-11 found the false Work Process
stage; the build is the assistant's, the same day, and its review the same
day corrected it: the pickup's rule, the order-free counters, the
Subscriptions beneath the stage, the Party's transport and the Send Ports.

## Amendment, 2026-11-12: a node waits on its queues in Xmip Storage

Open problem 46: a Journey published on one node and sent by another
waited for the sending node's send scan, since Xmip Storage told no node of
a write another made — about 630 ms across nodes against 7 ms on one node,
the median, measured 2026-10-22, and half a second to three quarters on the
demo's board of 2026-11-11 (ADR-0028, amendments of both dates). The queue
of a Work Process waited on the same kind of scan (ADR-0066, amendment
2026-10-22). Beyond a millisecond and apart from load, so a defect. Built
as the record proposed: a wait on a queue asked of the Storage node,
answered as soon as a write puts a Journey in that queue, which the scans
wait on; the interval stays only as the bound on one wait. The node-to-node
sync plane (ADR-0067) is not built for it.

- **The wait is an operation of Xmip Storage**,
  `XmipStorage::wait_queues` (wire operation 37, its answer 26): queues,
  each with where its waiter last saw it stand — `Position`, the place the
  queue's next entry takes, which only a write that puts an entry in it
  moves — and a bound. It is answered with every queue that stands
  elsewhere now: at once where one already does, so a Journey that lands
  between a scan and the wait after it is never waited past; else the
  moment a Publication, a hand-on, a turn or a Replay puts an entry in
  one; and with none once the bound passes — empty, never an error.
- **The one writer tells** (`persist::storage::watch`). The embedded
  Storage node's writer reads, as it decides a batch, every queue whose
  next place it moves, and once the batch is in the engine and readable
  tells every waiter on each of them, each by a wake of its own: many
  waiters on one queue are all woken, a waiter on another is not, and a
  batch that takes an entry out moves no place and tells no one. A waiter
  is listed before the store is read, so a write between the two is read
  or told, never lost. Readable is soon enough: what a woken node finds it
  sends only under a claim, and a claim is answered once its own batch is
  durable, after the batches before it. The watch keeps where its writer
  left each queue a node has waited on, so a wait reads the store only for
  a queue none waited on before, never once per queue per wake.
- **A node is not woken by what it claimed itself.** A waiter is a node's
  (`Waiter::of`, the holder its claims name). A batch whose every Journey in
  a queue that one holder claimed in the same write — a Publication into a
  Send Port the publishing node sends, its claims taken in it — tells that
  holder's waiter where the queue stands without waking it, and wakes every
  other; what is told quietly is said with the waiter's next answer. Until
  this was corrected the same day each such Publication woke the node's
  own watch, and its send step read the queue over the wire only to find
  its own claims.
- **Every Storage arrangement the runtime has answers it.** An embedded
  Storage node answers in process; one serving others answers over the
  wire, each wait held as a `Waiter` of its own by a token its node chose,
  at most the Storage node's `[tuning] storage_wait` (a minute by default,
  `storage::HOLD`), after which it answers none and the node asks again;
  Storage nodes in front of one database are told by its one writer
  whichever node a write came through; a Storage node of several answers
  it as its primary, a standby refusing it as it refuses every operation,
  and the wait holds no loan of the primary's databases, so a primary's
  stop waits for no waiter. **A Storage node that stops, or a primary that
  steps down, refuses every wait it holds as a standby's**
  (`PersistError::Standby`), so the node waiting asks the next Storage
  node at once, and rests its bound only where every one refused; a node
  that is itself the Storage node that stepped down asks the new primary
  over the wire at once (`Delegated::wait_queues`). A node's client asks
  round robin as every request and reads the answer for at most the bound
  and its `storage_timeout`; **no node looks whether its waiter stopped**:
  a waiter stopped ends its wait at the Storage node holding it, by its
  token asked over another connection (wire operation 38), on a thread of
  its own, and the answer the wait owes comes at once; a connection whose
  read failed or timed out is never kept. Until the same day's correction
  the client read the answer in looks of 50 ms, a receive timing out on
  each and the connection kept after it — a timing assumption no `[tuning]`
  set, and a connection Microsoft's documentation calls indeterminate once
  a blocking receive has timed out (`SO_RCVTIMEO`).
- **The steps wait on a thread of their own** (`runtime::queue_watch`):
  the send step on every queue it sends, the Work Process step on every
  queue of a Work Process it runs, each a wait at a time, each queue that
  moved read at once — what is due in it, and, on the send step, not its
  failed Messages, which no write that puts a Journey in it fails (an
  operator's Retry on another node, which clears one, is read at the next
  scan, as before). Their scans of every queue stay, at `[tuning]
  send_scan` and `work_scan` (the latter new, a second by default,
  ADR-0031): recovery, a claim lapsed on a node that died being a write no
  one makes, and the bound on one wait. A step's close stops its waiter,
  ending its wait at once.
- **Never asked without pause.** A wait no Storage node answers rests its
  bound before it is asked again; one answered with nothing before its
  bound rests the rest of it — so a node whose scan is longer than its
  Storage nodes' `storage_wait` is woken at once only within that much of
  each scan, and at the scan for the rest; and a bound of nothing is no
  watch at all, as `[tuning]`
  refuses every duration of nothing in any case (`Tuning::read`).
- **Three races a scan every second had hidden**, found once it no longer
  came: a turn that waited for another of its Instance, the other written
  and its queue read again while the first was still held, was read again
  only at the next scan — a turn that waits is now read again where
  another of the node's turns was written while it was held
  (`WorkStep::disown`); a Storage node that was stopping answered every
  wait at once and the node waiting asked again at once, so that node
  never stopped — it now refuses the wait, and a refused wait rests; and
  a read of a Send Port's queue begun as the wake asked it set how many
  wait for a retry to its own count, so a hand-on that noted one during
  the read was lost, or counted twice where the read had already found
  it. Its first correction kept the count no lower than the hand-ons
  noted since the read began, which said three where three were found and
  a fourth was noted; now how many wait is what the latest begun of two
  reads said — a read of the whole queue, and the read of the queue's
  retries a hand-on that set a Message waiting makes once Xmip Storage
  took it, past every Message due since it was held, which begins after
  that hand-on and so counts it once (`send_step::due`,
  `send_step::reading::waiting`).

Tested in persist (`storage::watch`: a queue standing elsewhere than seen
answered at once, a Message landing between a read and the wait not waited
past, a queue waited on before read no more from the store, one
Publication waking three waiters on its queue and none on another, one its
holder claims whole waking every waiter but that holder's, a hand-on that
queues a Message waking its queue and one that sends moving none, a wait
ending at its bound with none, a stopped waiter ending at once and waiting
no more, what ends a wait over the wire called once, a refused watch ending
the wait under way; `storage::server`: an end that came before or after its
wait ending it, a stop ending every wait held, a wait capped at the
server's most, a stopping server's wait refused as a standby's;
`storage::client`: a wait through one Storage node woken by a Publication
through the other in front of one database and ended where it is held as
its waiter stops, a wait a stopping Storage node refuses moving to the next
at once, and refused where every one refuses; `storage::standby`: a wait on
a primary that steps down, and on one that stops, refused at once;
`storage::wire`: the request, its end and its answer cross a frame) and in
the runtime (`queue_watch`: each queue another writes to asked at once,
never one nothing moved, the watch ended at once by its stop, a wait
Storage does not answer rested twice and asked again, and a bound of
nothing asking nothing; `tests/ledger/woken.rs`: a Message published on a
node that sends nothing sent by the node that sends its Send Port, and a
client's Messages turned and their batch published where the Work Process
runs, each published only once the taking node's first scan found nothing
and taken up before any second scan, both failing without the watch, the
wake reading no failed Messages; and a node's own Publications into a
queue it sends reading nothing of it; `tests/ledger/send.rs`: a retry
counted waiting as soon as its pass ends; `send_step::due`: a read that
found two waiting and a third hand-on
after it counting three, a read begun before that count saying nothing of
it however late it ends, and how many wait being every retry held but
those due and the failed; `tuning`: a scan of nothing and a
`storage_wait` of nothing refused; `storage`: a node's Storage node holding
no wait longer than its `storage_wait`).

**Measured**, the timing run of 08:11 on 2026-11-12, each program alone:
persist's (`tests/measured`) wakes a wait in process 86 µs after the
Publication into its queue was asked, the median of two hundred, the 99th
percentile 191 µs; the root's (`.src/test/measured/woken.rs`) tells a node
waiting over the wire on the primary of two Storage nodes 0.26 ms after the
Publication was asked, before the writing node has its answer, which comes
1.49 ms after it was asked with its sync, and 1.70 ms after a claim and a
hand-on were asked, answered in 2.93 ms; and the runtime's
(`tests/measured/woken.rs`, new) sends a Message another node published
through one Storage node on `RocksDB` over the wire 3.21 ms after its carry
began, against 2.85 ms where the sending node published it itself, the two
carried in turn, 0.36 ms apart and held under a millisecond, the sending
node's Storage calls for it timed one by one — what is due 0.14 ms, the
claim with its sync 1.93 ms, the Message's place 0.12 ms, its Journey
0.09 ms and its Message 0.09 ms — most of them overlapping the publishing
node's sync. The System Tests'
delivery medians across nodes, still 4 to 8 ms beyond one node's, are
ADR-0028's amendment of this date, and what is left of open problem 46 is
that problem's.

Provenance: the proposal is open problem 46's, scheduled ahead of the demo;
the operation, its position, the writer's telling at readable, the waiters
a server holds by token and ends, the refusal as a standby's, the quiet
tell of a holder's own claims, the kept places, `storage_wait`, the watch
threads, `work_scan` and the three corrections are the assistant's,
2026-11-12, the second half after that day's review, for the owner to
overrule.

## Amendment, 2026-11-12: the wait answers with what is due, and waits on what holds a Journey back

What open problem 46 named as left after the amendment above, built the
same day through the one wait — no second mechanism beside the watch, the
node-to-node sync plane (ADR-0067) not built — except the claim's sync on
the path before the send, which changes what a claim answers and is the
owner's to decide.

- **The wait answers with what is due.** A wait says how many of what is
  due in a queue its answer is to carry, and each queue that moved comes
  back with the first of what is due in it, read by the Storage node as it
  answers (`persist::storage::Moved`): the woken step reads its queue from
  that page and asks for no page of its own first — a round trip of
  0.14 ms over loopback after every wake until now. The embedded node
  answers so in process, a Storage node in front over the wire, alike. The
  page may be older than the claim taken on it, as any page may; every
  claim reads its Message's place again under it.
- **A wait names more than queues** (`persist::storage::Watched`): a
  queue's tail, as before; a queue's head, counted by how many entries were
  ever taken out of it (`queue::Places::taken`), which only a take-out
  moves — a sequence's head moving on; a Work Process Instance, by the turns
  it took; and a key of the Instance Key table, one where an Instance holds
  it and none where none does. The one writer tells every waiter on what a
  batch moved once it is readable, as it tells a queue's; it tells in the
  order it writes, so the watch keeps what it was told last, never the
  highest, a key going back to none where it is let go.
- **What holds a Journey back is waited on** (`runtime::queue_watch::
  QueueWatch`): a Message the send step passes over behind another Stream
  of its sequence names each head it does not hold, as read
  (`sequence::behind`), and its queue is read again the moment any node
  lets the place ahead go; a turn its Instance does not take names that
  Instance as it read it, and where no key named one, each key it
  correlates by (ADR-0066, amendment of this date). Each is let go of once
  it moved. A step's watch is renewed when it names one (`Waiter::renew`),
  its wait under way ended at once — at its Storage node too, by its token
  — and asked again naming it; a renewal before the watch asks again is
  held by the wait it asks (`Waiter::asking`), so none ends a wait that
  names what it was renewed for, and a rest after a wait answered with
  nothing ends at a renewal. Until now a Journey another node let go on
  waited for the next scan, a second by default.
- **What a Message is acted on under its claim is one request**
  (`XmipStorage::read_claimed`, `Claimed`; wire operation 39, answer 27):
  its place in its queue, its Journey, the Message the Journey holds last
  and the record of the Stream that Message's first Section is over, each
  found by what Xmip Storage keeps of it in columns, never by reading a
  body. Asked one by one until now, four round trips after the claim — in
  the System Tests 0.77 to 0.96 ms together, one request 0.28 to 0.47 ms
  (ADR-0028, amendment of this date). Where nothing answers it whole the
  four reads are its default; a Message or Stream not among what it read
  is read as before.
- **Each send is timed step by step on the sending node**
  (`send_step::Steps`): the wake reaching the read of its queue, what is
  due where it was read, a send thread taking it up, the claim, its place,
  Journey and Message, its sequences, its Publication made durable, the
  send itself and the hand-on; and each Send Port's record says the median
  of each over its latest hundred sends (`STEPS_KEPT`), handed in memory
  and taken from its queue apart — on every surface, which shows a Port's
  evidence. The send itself counts its far end's file made durable after
  that far end can see it, so it is no part of a delivery's time alone.

Decided by the assistant within the records, each in a line: the wait
says how many of what is due it wants, a page as the steps read one (64),
and a queue that moved by a write its node claimed whole carries its page
too; a head is counted by take-outs, which the writer derives from places
it already writes, so no record changes form; an Instance by its turns,
read without its state; a key by whether an Instance holds it, waited on
only where none did; the names a step adds are one-shot, let go of once
they moved, unbounded beyond what its queues hold; the steps' window is
a hundred sends each way, a constant beside `OWN_SHARE_FIVES`, since it
bounds memory, not time; the read under a claim is a new operation with
a default, so every implementation that does not answer it whole stays
correct.

Tested in persist (`storage::watch`: a wait answered with what is due in
each queue that moved, none where none is asked; a queue's head moved by an
entry taken out and never by one put in; an Instance moved by a turn over
it and a key by its giving and its letting go, not by a turn that keeps it;
a renewed waiter ending the wait under way at once, and every wait until
its caller asks anew; `storage::claimed`: a Journey, its last Message and
that Message's Stream read with its place, across a frame as they were;
`storage::wire`: the wait with what it watches and its answer with what is
due, and the read under a claim, across a frame; `storage::client`: a wait
over the wire answered with what is due, and a renewed one ended where its
Storage node holds it; `storage::server`: a wait answered with what is due)
and in the runtime (`queue_watch`: each queue another node writes to asked
with what is due in it, and a head named while waiting waited on at once,
its queue asked as it moves and let go of; `tests/ledger/woken.rs`: a
Message another node published sent with no read of what is due after the
wake; `tests/ledger/woken_behind.rs`: a Message behind a Stream another
node ends sent, and one bound for a Work Process turned, each before any
second scan, both failing without the head waited on; and a turn its
Instance does not take naming the Instance at the turn it read;
`send_step::steps`: each way's median of each step, and the latest
kept).

**Measured**, each timing program alone on 2026-11-12 after the change:
persist's wakes a wait in process, its answer carrying what is due —
up to 64 entries in a queue that only grows — 282 µs after the Publication
was asked, the median of two hundred (99th percentile 341 µs), and a wait
on a head 185 µs after the claim and hand-on taking its first out were
asked (252 µs); the root's tells a node waiting over the wire on the
primary of two Storage nodes of a Publication 0.57 ms after it was asked,
its answer carrying what is due, before the Publication's own answer at
1.56 ms, and of a head moved by a hand-on before the hand-on's own answer
(0.26 ms that morning, carrying nothing); the runtime's sends a Message another node
published through one Storage node on `RocksDB` over the wire 3.07 ms after
its carry began against 2.90 ms where the sending node published it
itself, 0.17 ms apart (0.36 ms that morning), reading nothing of what is
due after the wake, its claim 1.86 ms and its place, Journey and Message
one request of 0.19 ms where the three reads were 0.13, 0.09 and 0.10 ms.
The System Tests' rolls before and after, and each step on its sending
nodes, are ADR-0028's amendment of this date; what is left is open problem
46's.

Provenance: open problem 46's proposals of 2026-11-12 — the wait answering
with what is due, and a wait that answers where a sequence's head moves and
for a turn that lost its Instance — and the owner's task of that day to
break the System Tests' gap down per step and cut any round trip needing no
decision of his; how each is built, the read under a claim and the steps'
timing are the assistant's, the same day, for the owner to overrule.

## Amendment, 2026-11-12: a claim a send is taken under is answered once readable, and its far end sees the send once the claim is durable

What open problem 46 left on the sending node was the claim, 3.4 to 5.8 ms
in the System Tests, its sync on the path before the send; the amendment above
left it to the owner, since it changes what a claim answers. The owner,
2026-11-12: *Do as you recommend*, to a transport that can hold its last
step sending under a readable claim and every other keeping the wait; and
*Go ahead*, to the design of that day, with the claim asked ahead for every
transport and no byte of one that cannot hold sent before the claim is
durable, and without the Publication answered early over the wire.
Agreed: a technology that can hold its send's last step
(`Transport::holds_back`, `Outgoing::kept`, built for the Publication by the
amendment of 2026-10-20) sends under a claim answered once readable, and
lets the send out only once the claim is durable and still its node's; a
claim lost or refused before it is durable abandons the held send, so its
far end never sees it. Agreed besides: the claim is taken ahead for a
technology that cannot hold too, and it sends no byte before the claim is
durable. Not agreed, and left out: a Publication answered early over the
wire — a Storage node reached over the network still answers a Publication
once durable (amendment of 2026-10-20).

This corrects the first amendment of this date, *a claim is answered once
its own batch is durable, after the batches before it*: the claim a send
scan takes is answered once readable. What that sentence relied on holds
still, at the send instead of the answer: no far end sees a send before its
claim is durable, and a claim decided in a batch after its Publication's is
durable only after that Publication is, since the one writer's batches are
synced in order and a sync covers every write before it. *Every Ledger write
counts only once the database has it durably* (runtime-model section 3)
stands: the claim counts toward a far end only once durable.

- **`XmipStorage::claim_ahead`** answers a claim once decided and readable,
  with when it is durable (`Durable`). Its default is `claim`, answered once
  durable, so every implementation that cannot answer sooner stays correct,
  as `read_claimed`'s default keeps it. The embedded Storage node answers it
  from its writer's `ahead` (`Embedded::claimed_ahead`, which `claim` waits
  on: one place), and a claim asked again under its token is the same claim,
  durable with the batch that took it. A Storage node of several lends its
  primary for the answer alone (`Delegated::claim_ahead`): the durability
  outlives the loan, and a primary stopping in order syncs what its writer
  was handed before it lets go.
- **Over the wire, one request and two frames.** Wire operation 40
  (`ClaimAhead`), admitted as a claim (`write`, `claim`), is answered with
  the claim once readable (answer 4) and, where it was taken, with a second
  frame once the Storage node's wait on its durability ends (answer 28,
  `Kept`: nothing where durable, why where not). A claim another holds, a
  standby's refusal and a failure are one frame. **A connection that carried
  the first frame is asked nothing before its second is read**: the client
  holds it out of its idle connections and hands it to the claim's `Durable`
  (`Durable::fetching`), whose first wait reads the second frame within
  `storage_timeout` and only then puts the connection back; a Durable never
  waited on drops it with its last clone, closing it, and a read that fails
  or times out drops it too, so no second frame is ever read as another
  request's answer.
- **The send step claims ahead** (`send_step::scan`). The Message's place,
  Journey and Message are read under the readable claim, its sequences
  checked and its send prepared while the claim syncs. A technology that
  holds back waits on the claim's durability at its last step
  (`Outgoing::kept`), as for a Publication handed in memory; every other
  waits before its first byte (`departure::depart_one`). Once durable, the
  claim is asked again whether it is still surely its node's
  (`SendStep::holds`), so a claim a renewal found another's is never let
  out. Where either fails, nothing reached the far end: the Location's try
  is not counted, the pass ends `Untried`, its claim is given back where
  Xmip Storage answers, and its queue is read again. Until now a Publication
  not kept counted a retryable try.
- **A write that ends the claim waits on its durability first** — the
  release of a claim a scan passes over, a hand-on, the release of a pass
  that tried nothing — so its word is read and its connection reused. It
  costs the path nothing: that write is durable only after the claim in any
  case.
- **No asking again after a lost word.** A claim asked again under its token
  after a Storage node lost the unsynced one is taken anew with the same
  fence, and its taking does not say the Publication survived; a word that
  never came, or a failed sync, abandons the held send.
- **The steps** (`send_step::Steps`): the claim is its readable answer, and
  `Durable`, said *durable in the Ledger*, is the wait for its Publication on
  a send handed in memory and for its claim on one taken from its queue,
  each beyond the send's own work meanwhile. Handed and taken are told apart
  by `Departure::handed`, no longer by whether a send carries a durability.
- **The file transport holds already**: its rename is its last step. SFTP,
  FTP and FTPS, and the SQL family learn to hold theirs in pieces of their
  own (the design's order); until then they send no byte before the claim
  is durable.

Decided by the assistant within the agreement, each in a line: a failed
durability counts no try for a technology that holds and for one that does
not alike, since nothing reached a far end; no new step, the `Durable`
step's words widened; the second frame only where the claim was taken; a
`Kept` frame that says why the claim is not durable is read whole, so its
connection is put back; every write that ends the claim waits on its word
first; the claim a node asks for is formed once (`Claim::asked`);
`client/operations.rs`, at the size gate, gave its answer readers to
`client/expected.rs`, and `client.rs` its statement's pinning to
`client/statement.rs`. The kill test the design proposed — a sending node
killed between its far end's write and the claim's sync, the Ledger opened
again lacking the claim — needs a far end outside the killed process, which
the runtime's tests do not link; the conservative choice proves the loss
through a sync that fails and a word that never comes instead, and leaves
the kill for the piece that brings a holding far end of its own.

Tested in persist (`storage::durable`: a read from afar run once for every
waiter and never where none waits, what it holds let go of with the last
clone; `storage::embedded::submitted`: a claim ahead answered while its
sync is held and not durable before it, asked again under its token the
same claim durable with it, another holder refused, and one whose sync
fails never durable; `storage::wire`: operation 40 admitted as a claim, and
answer 28, across a frame; `storage::client::ahead`: over the wire, a claim
answered while its sync is held, its word read only once synced and its
connection back for the next request, one frame where another holds it; a
connection whose word was never read closed, never asked again, the next
request answered with its own answer; a word that never comes and a sync
that fails, never durable; `storage::client`: Storage answering no claim
ahead answering it once durable) and in the runtime
(`tests/ledger/claim_ahead.rs`: a far end that holds back written while the
claim's sync is held and taking nothing until it is let go, the taken
send's steps saying *durable in the Ledger*; one whose claim's sync fails
abandoning what it wrote, unseen, the pass `Untried`; a far end that cannot
hold reached only once the claim is durable, though the Message was read
under the readable claim; over the wire, a send let out on the claim's
second frame, and one whose word never came abandoned and sent once after,
its Journey counting one try).

**Measured:** not yet. The timing programs — persist's, the runtime's
(`tests/measured/woken.rs`) and the root's (`.src/test/measured/woken.rs`) —
each run alone, and the System Tests' rolls before and after, are ADR-0028's
to record and open problem 46's to cut by.

Provenance: the design of 2026-11-12, *early send under a readable claim*,
the assistant's; agreed by the owner the same day, as quoted above; how it
is built and the decisions marked above are the assistant's, the same day,
for the owner to overrule.

## Amendment, 2026-11-12: the watch keeps what none waits on within a bound

**Provenance.** The owner, 2026-11-12, brought a review of the estate,
*Here are some thoughts*, and gave the order its findings are taken up in;
one finding, verified the same day, was this defect. The bound, the order
it lets go in, its key and its default are the assistant's, decided while
designing, for the owner to overrule.

Until this day a Storage node's watch (`persist::storage::watch`) kept
where its writer left everything any wait ever named: a wait added its
count to the watch, and the last waiter letting go took the waiter out and
left the count. Nothing bounded what was kept and nothing let one go, so
it grew with every Instance, correlation key and sequence head ever waited
on — with every conversation the node carried — never with the waits under
way. The first amendment of this date, *the watch keeps where its writer
left each queue a node has waited on, so a wait reads the store only for a
queue none waited on before*, holds for what is waited on now and is
bounded for the rest:

- **What is waited on now is always kept.** A waiter is listed before the
  store is read, and a count it lists is kept as its writer tells it or the
  read found it, a tell winning. Let go between the two, it would come back
  as the read found it, older than a write told meanwhile, and the next
  wait would wait past that write. A listed count is never let go: the
  order counts are let go in holds only those none waits on, it lets one go
  only where the count's own stamp still matches, and the read after a
  listing fills a count only where it is kept, never puts one back.
- **What none waits on now is a cache, and bounded.** The writer tells the
  watch even where none waits, so an unlisted count is only where its
  writer left it. Let go, the next wait on it reads the store as the first
  wait on it ever did, listed first, so a write between the two is read or
  told whichever way they fall — told before the listing, between the
  listing and the read's standing, read before and told after, or both
  after the read. The latest of them are kept, at most `[tuning]
  storage_unwaited` (`persist::storage::UNWAITED`, 16,384, about 3 MB;
  0 to 4,194,304), and **the longest unwaited goes first**, stamped as its
  last waiter lets go: a step's queues, waited on again at every wake, stay
  the newest, and an Instance, key or head named once ages out first;
  writes do not count as use. One that holds nothing — its read failed, or
  its writer told it unreadable — is let go at once.
- **Storage owns the bound**, every Storage node alike: the only one sets
  it as it opens (`Embedded::keep_unwaited`), and a primary among several
  as it is promoted, from what bounds its dealings with the others
  (`standby::Timings::unwaited`, filled by the runtime's
  `Tuning::storage`). What a node keeps is at most what is waited on now
  and the bound. A bound below the queues a cluster's steps wait on costs a
  read per such queue per wake, never a lost wake.

Decided by the assistant within the review's finding, each in a line: the
cache moved to `persist/.src/storage/watch/known.rs` and the wire forms of
what a wait watches to `watch/form.rs`, so `watch.rs` stays under the size
gate; the key is the primary's of several as well as the only node's, the
standby work that held those files having landed first.

Tested in persist (`storage::watch::tests::kept`: a hundred distinct
Instances made, watched and ended leave the watch at its bound of eight,
the latest kept and read no more, the longest unwaited read again as it
stands; a count let go read again, its racing write answered in all four
orders; a count waited on never let go at a bound of none; waits on the
real node racing writes while another thread lets counts go all along,
none missed; `storage::standby::tests::waited`: a primary among several
keeps its node's bound) and in the runtime (`tuning`: the key's default is
the constant, and what a node says reaches the only Storage node and a
primary among several alike). Every wait test before it runs at the
default bound unchanged.

## Amendment, 2026-11-13: a caller's own failure ends its connection, not its Receive Location

A design review held to the owner's aim that every protocol comes straight
into the node and is safe on an open network (2026-11-10) found one caller
able to stop a Receive Location for every other Party. A failure on one
caller's connection — a head past its bound, bytes that are not the
protocol, a read past the Location's timeout, a request its technology
refused at the door, an answer to a caller that hung up before its verdict
— was the receive's failure, and the runtime stops a Location on a failure
that saying again will not mend.

- **Decided once, where connections are kept.**
  `transport::serving::Serving` lets go of a connection whose readying
  (`socket::accepted`), opening or turn fails, keeps its caller as turned
  away — the address it called from and why (`transport::turned`, the
  first `MOST_HELD`, 64, kept and the rest counted) — and goes on waiting
  for the others. Only the listener's own failure, its bind, its wait or
  its accept, is the receive's.
- **Refused at the door.** A technology riding on HTTP refuses a request
  that is not its message with `http::inbound::Heard::Refused`: answered
  with the refusal as the connection's last, and its caller turned away
  the same way. AS2, AS4, MSMQ, SNS's subscription and Event Grid's webhook
  refuse through it.
- **An answer not given is its caller's.** Every answer on a caller's own
  connection is written through `transport::answer::Answer::with`, whose
  failure is retryable whatever it was — a caller that hung up, or reset
  its HTTP/2 stream, before its verdict — so it is a telling that may mend,
  audited once per reason, never a stop; the caller, not told, sends again.
  A broken pipe and a socket no longer connected are retryable wherever
  they are met (`transport::error`). A machine out of descriptors or
  network buffers (`EMFILE`, `ENFILE`, `ENOBUFS`) is retryable too: they
  come back as other sockets close, so a flood of callers no longer stops
  the Location for good.
- **The runtime is told through the trait.** `Transport::turned_away`,
  defaulting to nobody, hands over the callers turned away since it was
  last asked (ADR-0068 clause 3); every technology serving through
  `Serving` forwards its own — HTTP and every technology receiving through
  `http::inbound`, MLLP, SMTP, syslog over TCP, WebSocket, Modbus, DNP3,
  IEC 60870-5-104 and SECS/GEM. After every receive the Location audits
  each as a refusal of that caller, a Warning naming the Location and the
  caller's address (`receiving/refusal.rs`, ADR-0013 clause 1).
- **Bounded the next day:** a caller that sent part of an exchange and
  stopped held the turn for as long as a read waits — the Location's
  `timeout`, or for good where it sets none — and every other caller
  waited behind it (open problem 69); since the amendment of 2026-11-14 a
  turn is bounded whole.

Proved by the runtime's `tests/ledger/turned_away.rs` (a caller whose head
runs past `net::read::MAX_LINE` is turned away and audited, the next caller
is served on the same Location, and a listener that cannot bind still stops
it), by `transport::serving`'s tests (a broken turn, a refused opening, a
listener that cannot bind), `transport::error`'s (a peer gone, a machine
out of descriptors), `transport::answer`'s (an answer not given is
retryable, failing first), `http::inbound`'s (a head past its bound, a request
refused at the door) and AS2's and AS4's (a POST that is not their message
turns its caller away and the next is taken).

The assistant's, 2026-11-13, carrying the review's fix; no decision of the
owner's was needed.

## Amendment, 2026-11-13: the runtime writes a process's declaration

The amendment of 2026-09-28 has `xmip-service` declare itself (ADR-0053);
`xmip-core-node` wrote the file. A Foundation crate opens no file
(ADR-0058 clause 1, amendment of this date), so the file is the runtime's,
the crate Service and Host were folded into: `xmip-core-runtime`'s
`declared` writes it, takes it away when what it answered is dropped, and
lists every declaration standing in the directory.

- **The service declares through it** (`.src/service/run.rs`,
  `declared::declare`) once the node accepts work, and drops what it
  answered after the drain, as before.
- **The rest of the runtime reads through it**: section 13's exports
  (`ffi::process`), and a surface's local call, which learns the wait the
  node serving it declared (`plane::deadline`).
- **What a declaration says stays the node's**: `Declaration`, `Purpose`,
  `to_toml` and `Standing::read`.
- **Nothing a reader sees changes**: the file, its name, its directory and
  its text are as they were.

The assistant's, 2026-11-13, carrying the placement review the owner asked
for (*Good that you found it, fix it*); no decision of the owner's was
needed.

## Amendment, 2026-11-14: a caller's turn is bounded whole

The first amendment of 2026-11-13 left one caller able to hold a Receive
Location: a caller that sent part of an exchange and stopped held its turn
for as long as a read waits — the Location's `timeout`, or for good where
it sets none — and one that sent a byte inside each read's wait held it as
long as it liked, every other caller waiting behind it (open problem 69).
Decided by the owner, 2026-11-14: a deadline for the whole turn, its
default in `[tuning]`, set per cluster and per node in the Cluster TOML.

- **Every read of a turn waits only what is left of it.**
  `transport::serving::Serving` hands every connection it accepts to its
  technology as a `transport::deadline::Within`, and gives it a deadline
  before each turn, the turn's span from then. A read waits at most what is
  left where that ends before the Location's own wait would — one
  `setsockopt` for each such read, none otherwise — and a read past the
  deadline answers `TimedOut` without reading: the caller is turned away
  and audited as any failure of its own is, and the others are served. The
  Location's `timeout` still bounds each read; between turns the socket
  waits as it says.
- **Every technology serving through `Serving` reads through it**: HTTP
  and every technology receiving through `http::inbound` — AS2, AS4, MSMQ,
  Peppol, SNS's subscription and Event Grid's webhook — MLLP, SMTP, syslog
  over TCP, WebSocket, Modbus, DNP3, IEC 60870-5-104 and SECS/GEM. One
  accepting a single connection alone, as a far end does, reads it through
  a `Within` no turn is given.
- **DICOM, COTP and DNS over TCP serve through `Serving` too**, decided the
  same day, so one serving rule bounds every listening caller; each had
  accepted one connection per receive and read it on the Location's own
  thread. A DICOM association's opening — its request answered, its
  command read — is its one turn, its data set read off it outside the
  turn (`dicom`'s `association`); a COTP connection is kept between its
  messages, its CR one turn and each message one more (`cotp::Caller`); a
  DNS client's TCP connection is kept between its updates, each one turn,
  taking no next message until it is answered (`dns::Client`). Each
  forwards the callers it turned away (`Transport::turned_away`), where a
  caller's failure had stopped the Location.
- **The span is `[tuning] receive_turn`**, `transport::serving::TURN` by
  default: a minute, enough for `net::MAX_BODY`, 64 MiB, at ten megabits a
  second — the assistant's drafting; the span is the owner's to set. The
  runtime hands it to every transport it builds, once, as it builds it
  (`transport::Configured::turning_within`, from `linked::open`), and each
  technology serving through `Serving` hands it to its serving wait
  (`Serving::turning_within`).
- **Not carried:** a deadline bounds one caller's hold; many slow callers
  still take their turns one after another. Raw TCP and a Unix domain
  socket stay outside `Serving`, decided the same day: each hands its
  connection to the runtime as the body it reads on a carry thread, so a
  slow sender holds that carry, not the Location.

Proved by `transport::serving`'s tests (a caller sending a hundred bytes
twenty milliseconds apart is cut at a turn of 200 ms and the next caller
served; one sending steadily within its turn is served),
`transport::deadline`'s (a read past the turn reads nothing; the
Location's wait is put back between turns, and left alone where it ends a
read first), `http::inbound`'s (a head sent in part is cut at its turn and
its caller turned away), DICOM's, COTP's and DNS's (half a request, a CR
or an update sent and stopped, cut at its turn and the next caller
served), the runtime's `tuning` tests (`receive_turn` read
from the Cluster TOML, the node's own winning, defaulted, refused out of
bounds), and measured in transport's timing program (a thousand exchanges
whose every read the turn shortens, within a second).

The owner's decision, 2026-11-14, built by the assistant the same day.

## Amendment, 2026-11-14: the Storage node's writer reads nothing a batch makes new, and keeps each queue's due places

**Provenance.** Xmip's own share of a carried file was some 0.6 ms at the
median, and a profile of it, phase by phase on the embedded Storage node's
writer, found some 260 µs of the writer's work on each Message's
Publication: its queue's places by when each is due read and decrypted
every batch, every record the Publication made read before it was written
— a read of nothing — and decoded and encoded again to be stamped, and the
whole Publication written out again and hashed to recognize a repeat.

- **The writer keeps each queue's places by when each is due**
  (`persist::storage::due::Kept`): read from the store the first time one of
  its batches writes a held Message of the queue, and kept as each batch
  leaves them once the batch is in the engine, so a batch refused keeps what
  the store keeps. The writer is their one writer: a Storage node opened
  anew — restarted, or a standby promoted, which copied its primary's writes
  beneath no writer of its own — reads each again, and a writer that
  panicked forgets them. How many queues it keeps is a hardware assumption:
  `[tuning] storage_due_places`, set per cluster and per node in the Cluster
  TOML, 16,384 by default (`persist::storage::DUE_QUEUES`, some 100 bytes
  each; 0 to 4,194,304, 0 keeping none), handed to the only Storage node as
  it opens and to a primary among several as it is promoted
  (`Embedded::keep_due`, `standby::Timings::due_places`); past it the first
  kept is let go of first, read again by the next batch that writes it. A
  queue a batch
  leaves holding none finds each part's first where its next place is, with
  no range read. Since 2026-11-15 they are kept among every record the
  writer wrote (`persist::storage::commit::kept`), bounded in bytes by
  `[tuning] storage_writer_kept` in place of `storage_due_places`
  (amendment 2026-11-15).
- **A place a batch makes new is never read** (`Batch::absent`): a queue's
  next place; and a Publication's Message, its Journeys, their claims, the
  places it holds of them or of its Message, its Dead Message Queue entry
  and the holder record of the Journeys its Message is the origin of —
  their identifiers drawn fresh (`UUIDv7`), the premise the Publication's
  own record, by its Message, rests on already. A Publication of one Message
  held in one queue reads two records from the store, its own record and its
  queue's places, where it read seven.
- **A record a batch makes new is laid out as it is made**
  (`Batch::created`, `Columns::laid`): a Publication's Message and Journeys
  and every queue's entry are stamped and their index entries taken from
  them as they are, never decoded and encoded again for their columns; one
  stamping (`columns::searched::lay`) serves a record read from its bytes
  and one made new.
- **A Publication is known again by its identifiers**
  (`publication::identity`): the SHA-1 of its Message, each Journey, each
  place it holds and its queue, its Dead Message Queue entry's queue, its
  audit record, each claim it asks for by its Journey, its holder and its
  token, and its lease. One asked again carries the same; one built again
  draws a new audit record and new claim tokens and is refused, as before.
  One differing only in its bodies under every same identifier is taken for
  the one asked again: only a caller reusing identifiers makes one. A
  Publication record written before keeps the digest of the whole; before
  the first release nothing migrates it.
- **Sealing was verified and left alone.** The cipher is set up once per
  data key (amendment 2026-10-21), never per record. Per record, measured
  the same day: a nonce drawn 0.19 µs, a keyed hash 0.21 µs, a seal
  0.68 µs (16 bytes, an index entry) to 0.89 µs (300 bytes); some 25 seals
  a Publication's batch. A nonce drawn once a batch would save at most
  5 µs and change how every record's nonce is made: not done.
- **A Message's hand-on is in its own share** (amendment 2026-11-15). A
  Message is two of the writer's batches, its Publication and its Journey's
  hand-on after the send (amendment 2026-10-21); its Stream's chunks are
  written to the engine on the receiving thread, no batch, and counted
  there. Found here: only the Publication's batch share entered the node's
  own share, read once the far end had the Message, and the hand-on — the
  send thread building it and its batch, some 150 to 250 µs — was counted
  nowhere. Since 2026-11-15 the share is read once the hand-on is
  answered, with both batches' shares (`XmipStorage::hand_on` answers its
  `Durable`).

Measured (2026-11-14, the owner's daytime load on the machine, each pair
alternated in the same minutes, three rounds; a bench outside the estate:
an embedded Storage node over `RocksDB`, one Publication and one hand-on
per Message, two thousand Messages): the writer's work on a Publication's
batch (`Durable::worked`) and the calling thread's processor time across a
hand-on, medians.

| Change | Publication batch | Hand-on |
| --- | --- | --- |
| Due places kept, a new place never read | 266 → 247 µs (−12 to −27) | 445 → 372 µs (−67 to −87) |
| A made record laid out as made | 272 → 263 µs (−2 to −19) | +16 to −7 µs, unchanged |
| Identity hashed, made places never read | 223 → 173 µs (−37 to −64) | −6 to −81 µs, its code unchanged: the load falling |
| All of them, eight pairs of a thousand | −21 to −65 µs, −31 at the median | −3 to −65 µs |

Xmip's own share of a carried file as the node reports it (`carried.rs`,
ten alternated rounds, the service built before and after over the same
runtime): 727 → 643 µs at the median, routed by its context, and 762 →
715 µs routed by its EDIFACT order's content; the load moved single rounds
by up to 0.6 ms, both builds alike.

Proved by persist's tests: what the writer keeps is what the store holds
after every write that moves a due, a write the engine refused, and a
restart (`due::kept`), and after a standby's promotion
(`standby::tests::due`) — each failing when the writer keeps what it
settled before the batch is in, or never keeps it; a Publication of a new
Message reads two records and one range (`publication`); a Publication
asked again is answered as written, and one built again — another audit
record, claim token, place, lease or Journey — is refused.

Provenance: the millisecond rule and its terms are the owner's; the
profile, the three changes and the sealing verified are the assistant's,
2026-11-14, for the owner to confirm or strike.

## Amendment, 2026-11-15: the service's timing figures are held by the one wait rule

**Provenance.** The coordinator's brief of 2026-11-15, after the wait rule
of 2026-11-14 (`doc/governance/rust-style.md` section 5c): every timing
test holds its figure so that a landing under the owner's daytime load
fails only on a real defect; no bound raised, no timeout lengthened. Which
hold each test takes is the assistant's, for the owner to overrule.

- **An idle service's processor time** (`.src/test/measured/told.rs`, the
  amendment of 2026-10-17) is read over five windows of a second, each per
  second of the window read, and held under a tenth of a second at the
  fastest of five (`xcore::latency::spread`). Until this day one window was
  read, and one busy second failed it.
- **A Storage call over the wire** (`.src/test/measured/wire.rs`): each of
  500 writes, then 500 reads, made of the node in process and of the
  primary over the wire in turn, the wire's under a millisecond beyond the
  process's, the fastest of five each. Until this day the medians, every
  call in process timed before the first over the wire.
- **A node told of a write on a queue it waits on**
  (`.src/test/measured/woken.rs`, open problem 46): the telling beyond the
  write's answer, the fastest of five, under a millisecond plus a plain
  wake for each of its two wakes, measured beside each round
  (`xcore::latency::woke_beside_a_plain_wake`); until this day the median,
  flat. Only the wall clock is held: both Storage nodes run in the test's
  process, and the primary's copy to its standby lands in the same rounds.
- **A caller's turn** (the amendment of 2026-11-14): transport's thousand
  exchanges on a kept connection, each read bounded by the turn or not,
  are a thousand rounds beside a plain wake (`xcore::latency::Rounds`, two
  wakes each), the wall clock and this process's processor time each under
  a millisecond beyond the plain wake's; until this day the thousand were
  held within a second together.
- **The runtime's node** (`xmip-core-runtime`, `tests/measured/running.rs`,
  the eight senders `side_by_side.rs` since the same day):
  Xmip's own share of a Message, as the node's stop record says it, within
  a millisecond of this process's processor time across a plain wake
  measured beside each Message (`xcore::latency::worked_beside_a_plain_wake`),
  its hand-on counted (the amendment below); until this day under a
  millisecond flat. Eight senders side by side: each post answered within
  five milliseconds, the fastest of five, sender by sender; until this day
  the four hundred were timed together and their mean held. Each post is
  answered once its Stream is carried and its Ledger write synced, so the
  post shows the receive side side by side, where eight carried one at a
  time would each wait out the others' syncs; from a post to the far end
  taking it is said beside it, for information, the four hundred waiting
  their turn at the one far end.
- **A Work Process's turn and a hop's sequence check**
  (`tests/measured/work_turn.rs`, `sequenced_cost.rs`): their medians were
  held only where `debug_assertions` is off, a release build, which the
  estate never builds (`doc/governance/rust-style.md` section 5b), so the
  holds never ran. A turn waits on Xmip Storage's writer for its claim and
  for its write, six wakes, each turn a round (`xcore::latency::Rounds`); a
  check reads in process and waits on nothing, the fastest of five under
  the millisecond.
- **The rest of the runtime's timing program**: a give-up at a hung node's
  wait (`deadline.rs`), five, each at a hung node of its own, the fastest
  of five, until this day one; a session's own share proven to the nodes
  (`relayed.rs`) by the processor-time half beside a plain wake, and a
  node's check by the fastest of five, until this day the fastest of all
  thirty-one; a delivery across nodes beside one on a node (`woken.rs`),
  the fastest of five each, until this day the medians; an act's path
  beyond Xmip Storage's own calls, its pickup and a dropped watch
  (`acted.rs`, `directory_watch.rs`) by the wall-clock half, a copy of it
  until this day; and the operate plane's rounds (`plane.rs`,
  `clustered.rs`) by `Rounds::round`, a copy of it until this day.
- **Xmip Storage's own** (`xmip-core-persist`, `tests/measured`): a read of
  what is due, a page across a gap of a million places and the writer's
  removal before it, and `RocksDB`'s range from its first kept key
  (`xmip-core-persist-rocksdb`), each an answer from what is held, the
  fastest of five (`xcore::latency::at_once`), each a copy of it until
  this day; a node's row of the `membership` table beside Xmip Storage's
  own write of an administration record, the two in turn, the fastest of
  five each, until this day the medians, each write's two hundred after the
  other's.

Built 2026-11-15, the assistant's; each program run once under the day's
load and passing, a quiet machine's run still owed before the landing.

## Amendment, 2026-11-15: a Message's hand-on is in its own share, and the Storage node's writer keeps what it wrote

**Provenance.** The amendment of 2026-11-14 found a Message's hand-on in
no one's share: its own share was read once the far end had the Message,
with the Publication's batch alone. The millisecond rule is the owner's
(`CONTRIBUTING.md`, *Rust is here for one reason*); counting the hand-on,
and paying for it in the same change, is the assistant's, for the owner to
confirm or strike.

- **Counted.** `XmipStorage::hand_on` takes the hand-on by value, as
  `publish` does, and answers once durable with its `Durable`: what the
  writer's batch worked for it (`Durable::worked`) and its sync's share
  (`Durable::synced`). Over the wire it answers `Durable::kept()`, no
  figures, the wire unchanged. The send thread works for its Message from
  its sequences read to its hand-on's answer (`runtime::send_step::pass`),
  and the share is read then: its account, with its shares of the batches
  of what it was sent under and of its hand-on; the disk's time beside it
  likewise. A batch that writes nothing — a request asked again, found
  written — is durable with the latest batch but says its own figures
  (`Durable::beside`), never the latest batch's.
- **The writer keeps what it wrote** (`persist::storage::commit::kept`):
  each record a later batch decides a condition on — a claim, a Journey, a
  queue's entry, its index and its places, its places by when each is due,
  a holder's count, the audit sequence, a failed Message's and a Dead
  Message Queue's records, a Work Process Instance and its keys — as the
  last batch left it, kept only once that batch is in the engine, and read
  by every batch after (`Batch::before`), neither from the engine nor
  decrypted again. Not kept: a Message, a Stream and its chunks, an audit
  record and a Publication's own record. A Storage node opened anew — a
  restart, or a standby promoted, which copied its primary's writes beneath
  no writer of its own — keeps none; a writer that panicked forgets them.
  The 2026-11-14 cache of each queue's due places is folded into it, and
  deleted.
- **The trade, decided by the assistant.** A record read from what the
  writer keeps is the writer's own copy of what it sealed, not
  authenticated against the store again; every other read is, as before. A record changed in the
  engine beneath a running writer is not seen by it until the writer lets
  it go; nothing in Xmip writes those kinds beneath it.
- **Bounded in bytes**, a hardware assumption: `[tuning]
  storage_writer_kept`, set per cluster and per node in the Cluster TOML,
  16,777,216 by default (`persist::storage::WRITER_KEPT`, some eight
  thousand Messages between their Publication and their hand-on; 0 to
  68,719,476,736, 0 keeping none), handed to the only Storage node as it
  opens and to a primary among several as it is promoted
  (`Embedded::keep_written`, `standby::Timings::writer_kept`); past it the
  first kept is let go of first. It replaces `storage_due_places`, with no
  alias.
- **A record replaced is laid out once** (`Batch::replaced`,
  `Columns::laid`): stamped over what the batch read of it — the Journey
  `origin::counted` decodes, a queue's entry a retry's due time or a
  failure's mark changes — encoded once, and only the index entries the two
  differ in written. Where the batch wrote the place already, it is written
  as any record is.
- **A place is found by its bytes** (`EncryptedStore`'s place, now the
  crate's): a batch's maps, the writer's and the laying out are keyed by
  it, made on the stack once a lookup, and each value a batch writes is
  kept once, where `written` finds it in `changes`.
- **The Journey is moved, not copied**: the send thread appends the send's
  entry to the Journey it moves out of the departure, and puts it back.
  After a hand-on not taken only its identifier is read, and its Message
  is read again from the Ledger and sent again.
- **Sealing on the thread that makes a record does not lower the share**:
  a lone write's batch is charged to its Message wherever its seals run,
  and the writes of a batch share it whole; only work not done lowers it.
  Moving the seals helps the writer's serial time, for when writes queue
  behind it, and is not built.

Measured before (2026-11-15, the day's load on the machine, a bench outside
the estate: the runtime's loopback node over `RocksDB`, two hundred
Messages over TCP, probed phase by phase, three runs, medians). A hand-on's
batch, 151, 200 and 179 µs: its claim read 12 to 17, its Journey counted —
its record, its holder's count and the Stream's place in its sequence, five
reads — 34 to 45, its Journey written 5 to 6, its place let go of, three
reads, 19 to 26, the queues' due places 10 to 13, the laying out 31 to 39,
sealing and the engine's write 18 to 23 µs; nine reads from the store, each
a record its Publication wrote. The send thread's build of it, 43 to 60 µs,
23 to 31 µs of it the call to the writer beside the batch. The Publication's
batch 130 to 168 µs; the share as the test then read it, without the
hand-on, 227 to 299 µs, the fastest of five.

Measured after, the same bench and the same load, three runs: a hand-on's
batch 156, 128 and 113 µs, no record read from the store; its claim read 4
to 6, its Journey counted and laid out once 29 to 41, its place let go of
7 to 10, the laying out 16 to 22 µs, and what the writer keeps of the
batch, kept, 9 to 13 µs where the watch alone was 4 to 6. The send
thread's build 29 to 44 µs. The Publication's batch 124 to 167 µs, one
record read from the store where it read three. The share, its hand-on
counted now, 390 to 555 µs, the fastest of five; the runtime's own timing
test the same hour, unprobed, 370 µs. A file carried (`carried.rs`) read
643 µs at the median without its hand-on (amendment 2026-11-14): some
0.15 to 0.25 ms more is expected of it, under the millisecond on a quiet
machine, the owner's run to say; should it not be, the seals move to the
thread that makes each record next, and only then.

Proved by persist's tests: a Publication asked again says its own batch's
figures and is durable with the first; a hand-on answers durable with what
its batch worked, and none over the wire; what the writer keeps is what the
store holds after every write that moves a due, a write the engine refused,
and a restart (`due::tests::settled`), a standby's promotion as before
(`standby::tests::due`); a writer that panicked keeps nothing; a hand-on of
a Message just published reads no key from the store; a record laid out
once over the one it replaces leaves what a whole rewrite leaves, writing
fewer index entries. By the runtime's: a Message's hand-on is in its own
share (`tests/running`, Xmip Storage spinning 3 ms before each hand-on); a
hand-on Xmip Storage did not take settles Unwritten, and its Message is
sent again (`tests/ledger/send.rs`).

Found by the first landing of this change and the ledger suite run four
copies at once, each in code it did not touch (the same stress failed at
the 2026-11-14 tree, and with the writer keeping nothing), repaired:

- **A Work Process's pass waited for a place no turn was left to free.**
  A round that admitted a turn into every place and found none for the
  next entry was kept as waiting only after its turns ran, and where every
  one ended first nothing freed a place again: the pass stood for good
  (`work_bounded`, *turns another node holds*). It waits now only while
  none is free, under the lock its turns give their places back under
  (`work_step::admission`, `WorkStep::round_went`). And a turn that
  unwound was counted before its place was given back, so a read asked
  between the two passed it over as still in a turn (`work_panicked`); its
  place is given back first.
- **A Send Port's claims lapsed before their first renewal.** The renewer
  waited a third of a lease after it began, and a loaded machine began it
  up to 186 ms after it was spawned, past a test's 300 ms lease for what a
  Publication claimed meanwhile (`send_bounded`, *a Publication claims no
  more*). Its first round is at once, and it is spawned first
  (`send_step::renewal`, `send_step::dispatch`).
- **A Send Port's count of failed Messages went back.** Reads of its index
  made side by side, a hand-on's each, landed in any order, and one landing
  late kept a count already passed; the later read is kept
  (`send_step::figures`).

Found the same way after the landing:

- **A scan took for a moment what its node had settled after its read.**
  A scan whose read of the queue came before a pass's hand-on landed found
  the Message, once the pass was settled, neither failed nor sent here,
  took it and held a claim on it while it read it under that claim: an
  operator's act on a failed Message in that moment was refused as claimed
  by another (`message_act`), and another node could not claim a Message
  waiting for its retry (`send`, *a retry waiting for its backoff*). A
  scan now takes nothing this node settled after its read began. The send
  step keeps each settle of a queue, and when, while a read of that queue
  begun before it is under way — a scan of it, a page a wake brought of
  it, or the watch's wait, whose answer the Storage node read no earlier
  than the wait was asked — and lets it go once none is: what it keeps of
  a queue is what it settles of it within one wait of the watch, at most
  `[tuning] send_scan`, and the scan that reads past it. A scan reading a
  wake's page tells each entry apart from what was settled since that wait
  was asked; only a page read before a settle no longer kept is read again
  (`send_step::settles`). Nothing waits for the moment, for there is none.
  Kept first only while a scan was in flight, it refused the page of every
  Message sent while the next was published, whose wait was asked before
  the first settled, and read the queue again after each wake: the next
  landing's timing program found it (`woken`, 2.7 ms at the fastest of
  five, where a millisecond is the bound).
- **Every test that serves a Receive Location raises its stop however it
  ends**, its wait for the stop bounded by the test's patience
  (`stopped::until_stopped`; `untold`, `turned_away`, `drained`), and the
  paced test's wait for its first receive is bounded likewise (`paced`).
- **A Work Process's turn was counted at its advance, not its place.** A
  backlog in one Work Process holds back another's first turn by one
  share at most, and it did: the turn had its place in the first round,
  the ninth handed to the pool of sixteen. The test read the order turns
  reached their flow, after three Storage asks each, and a thread stalled
  in them on a loaded machine was passed by two shares more. Each turn now
  waits at a gate once it reaches its flow, so none ends and none passes
  another while the order is read, its bound sixteen as before
  (`work_bounded`, *a backlog in one Work Process*).
- **A test that failed waited for good instead.** A test of what the
  carries hold stopped its Locations only once their backlogs were taken;
  its wait, past its patience on a loaded machine, panicked, and it then
  waited on Locations still serving, and the test that started it on it,
  two and a half hours. The stop is raised however the wait ends, saying
  what was left, and a test run in a process of its own is ended and fails
  past a minute (`roomed`, `bounded::alone`).

Built 2026-11-15, the assistant's; the root's `carried.rs`, the runtime's
`running.rs` and persist's timing program are timed on a quiet machine
before the landing.

## Amendment, 2026-11-15: the send side keeps up

**Provenance.** The owner agreed on 2026-11-15 that the far end is never
idle beyond a millisecond while Messages wait for it, that Xmip's own share
per send is under a millisecond, and that where the 57-61 ms of a Message of
eight senders at once went is found (the runtime's timing program,
`tests/measured/side_by_side.rs`, from its post to the far end taking it, the
fastest of five). The coordinator decided the same day, in the words of that
agreement, *the send side keeps up*: the mechanism that follows. And the
owner decided the same day, asked whether the next Message of a sequence may
go once its predecessor's hand-on is written and before it is durable:
*Wait for the disk* — a successor's first byte waits until its
predecessor's hand-on is durable, so the order survives any crash, and a
backlog drains at the disk's speed.

**Where the time went** (2026-11-15, a probe outside the estate, the
eight-sender run, 400 Messages). The far end worked 41 ms of 410 and stood
idle 369 ms while Messages waited; its gaps 138 µs at the median, 2.9 ms at
p90, 6.9 ms at worst. Each sender's Messages go one at a time end to end
(the Receive Location's correlation), and a sender's next send waited for
its predecessor's hand-on to be durable (3.2 ms at the median), then for a
read of its queue, a claim again and that claim's own sync (1.9 ms), then
its send (0.5 ms): 7.75 ms a Message a sender, so eight passed one in
0.97 ms where they posted one in 0.56 ms, and the backlog grew to some two
hundred. And every read of the queue — one after each sequenced send —
claimed again every Message waiting behind, read it under the claim, found
it still behind and gave the claim back: 3.5 claims and 3 releases a
Message, each a write and a sync's wait, slowing every hand-on and every
Publication.

- **What waits behind is taken up once what it waits on moves**
  (`send_step::behind`). A Message found behind a head is claimed by no
  read of its queue until that head moves, and then only the first behind
  it, by a read begun after the move — told apart from one begun before it
  by a count of the moves the step was told of, under its lock, never a
  clock's reading (ADR-0068, amendment 2026-11-15): a queue keeps the order of the places
  its Messages hold in each sequence, so the next of a sequence is the
  first of its queue behind its head. The watch waits on the head again
  where more wait behind it (`queue_watch::Woken::moved`), and a head named
  again is waited on from where the earliest of its namers saw it, the wait
  under way renewed where that is earlier (`QueueWatch::wait_on`): one read
  just before a move was otherwise passed over for one read after it, and
  waited for good. And a pass found behind has its queue read again once it
  is let go of, under the same lock: a read begun while it was still owned
  passed it over, a head's move or its heading by then unseen. Both were
  found by the ledger suite run four copies at once. A read of every queue
  (`[tuning] send_scan`) forgets it all, the bound on a wake that never
  came; no `[tuning]` key, default or range changes.
- **The next waits beside the send ahead of it** (`send_step::beside`). A
  Message whose pass finds it behind, where the one heading each sequence
  it waits in is in its send on this node and the Message is second there,
  keeps its claim and waits in memory beside that send — owned, its claim
  renewed, its place in the Send pool held, no thread — one beside each
  send. The moment that send's pass ends, its hand-on answered, it is
  passed again on the same thread. One that heads its sequences by the
  time its pass settles goes on at once, its claim kept. As a Message heads
  its sequences here, and as its pass ends with nothing beside it, the next
  behind it is taken up from its queue at once, so a sequence that fell
  behind is carried one beside the other again. Everything else gives its
  claim back as before, and a stop gives back the claim of what waits
  beside a send.
- **The owner's: wait for the disk.** Every send reads from the Ledger that
  it heads its sequences, and its first byte waits until its predecessor's
  hand-on is durable, wherever the predecessor was sent. A place let go of
  is readable before its sync, so the read of a sequence's head says when
  the write that last moved it is durable, where it is not yet
  (`XmipStorage::read_head`), and the send waits for that beside its own
  Publication's or claim's sync, one rule for a Message its own
  Publication handed on, one a scan took and one waiting beside a send.
  The Storage node's one writer knows each head a batch moves, with the
  batch's durability, before the batch is readable, and forgets it once
  synced (`persist`'s `commit::moving`); over the wire the Storage node
  answers the read once that write is durable there. Where no write under
  way moved the head, as is common, the read is the one it was and nothing
  more is read or waited for. Until this day a Message published while its
  predecessor's hand-on was being written, and handed on in memory, sent
  once its own Publication was durable, which could be before that hand-on
  was: beside the send ahead where that was this node's, before another
  node's hand-on was durable where it was that node's (and a claim a scan
  took before such a hand-on was no surer). A head that a crash could still
  move back is no longer remembered as headed by the process that read it.
- **Held.** `tests/ledger/send_beside.rs`, the one sequence of a Receive
  Location, its far end holding each send until the test lets it go:
  sixteen Streams each received while the one ahead is held reach the far
  end in order, none given back, at most a claim each (none was asked);
  twelve, five behind the one held, in order, each given back and taken up
  at most twice — once on a quiet machine, ten and ten; under the suite run
  four copies at once one taken up while the one before it is still being
  claimed is given back once more — where the code before this day gave
  back fifty, and both tests fail on it; the ledger suite run four copies
  at once, forty rounds, 160 runs, none failed.
  `tests/ledger/send_after_durable.rs`, two nodes on one Storage node
  whose syncs the test holds: the second node's own Publication hands on
  the next of the sequence while the first node's hand-on ahead of it is
  written and syncing, and its far end takes nothing until that hand-on is
  durable — the code before this day let it out at once. Persist's own: a
  head moved by a hand-on under way is read with its durability, and over
  the wire answered once it is durable; a batch refused tells a read that
  took it so. `tests/measured/side_by_side.rs`,
  eight senders: a sender's next Message, posted and answered before its predecessor's
  hand-on was durable, from that hand-on's answer to the far end taking it,
  the fastest of five within a millisecond beyond a plain wake (the Rounds
  rule, `xcore::latency`); the far end idle while a Message waits for it,
  the same; Xmip's own share per send under a millisecond beside a plain
  wake's processor time; from a post to the far end, and each sender's
  Messages one after the other at the far end, printed for information.
  The test's Xmip Storage counts a claim given back (`fixture::Operation::
  Release`) and says when each hand-on was answered, by its Journey
  (`fixture::Failing::handed_on`); the far end reads the Journey from the
  send's `Idempotency-Key`.

Measured the same evening, the machine otherwise quiet, three runs each,
the code before this day alternated with a prototype of this change, then
this change as built:

| | Before | After |
| --- | --- | --- |
| A Message from its post to the far end, fastest of five | 60 to 126 ms | 16.7 to 24.7 ms |
| A sender's next at the far end after its predecessor's hand-on, fastest of five | 1.41 to 1.53 ms | 0.30 to 0.33 ms |
| The same, median | 4.3 to 5.0 ms | 0.82 to 0.88 ms |
| The far end idle while a Message waits, fastest of five | 62 µs | 190 to 220 µs |
| Claims and releases a Message | 3.5 and 3 | about 0.5 and 0.5 |
| Xmip's own share per send, fastest of five | 444 to 655 µs | 582 to 738 µs |
| A post answered, fastest of five | 3.0 to 4.2 ms | 3.7 to 4.2 ms |

The far end's idle gap, the fastest of five, was within the millisecond
before as well: its gaps come in bursts, and it is held beside the new
figure, which the code before this day fails. The own share now counts
more Messages: one passed again beside its predecessor keeps the account
its receive opened, where one claimed again from its queue had none.

**What remains is the disk's, as the owner decided.** A sender's next
Message waits for its predecessor's hand-on sync — 3.9 ms at the median
under this load, one and a half syncs, as its post waits for its
Publication's — so the send side keeps pace with the receive side, and a
backlog a hiccup leaves drains at the disk's speed, which while the senders
post at full speed is no faster than they post: some 15 to 25 ms behind for
the senders it touched. Sending the next once its predecessor's hand-on is
written and before it is durable, which would drain it faster, would let a
far end see the next before a crash undoes its predecessor's hand-on: the
owner chose the order (*Wait for the disk*), and it is not built.

Provenance: the measurements, the two changes and their tests are the
assistant's, 2026-11-15; the mechanism, *the send side keeps up*, is the
coordinator's decision, and *Wait for the disk* the owner's, the same day.

## Amendment, 2026-11-16: a Receive Location listens once its transport is opened

The timing program found on 2026-11-14 that a node said it had started
before its listening Receive Locations listened (open problem 71). Each
bound its listener on its first receive, on the Location's own thread,
after the node had started and been activated, so a caller that connected
the moment the start returned could be refused. Windows had hidden it by
asking a refused connect again for two seconds, until `net::connect`
answered a refusal at once (ADR-0044, amendment 2026-11-14); from then the
tests asked again through `fixture::until_listening`. The owner chose
between binding as the transport is opened and saying the Location does
not listen until its first receive, 2026-11-16: *Bind at open*.

- **Bound at phase 9, through the transport's one seam.**
  `transport::Configured::listening` binds what a technology's receive
  waits on — a listener, a datagram socket, a pipe, kept in
  `transport::kept::Kept` or `transport::serving::Serving` — and says
  where it listens; by default it binds nothing. The runtime calls it once
  for each Receive Location as phase 9 builds its transport, once the node
  has given it everything but its secret (`linked::built_on`), and never
  for a Send Location. A receive takes
  what it bound (`Kept::listener`) and binds nothing: `Serving::next` and
  `http::inbound::Inbound::next` take no bind. So a node listens when
  `Running::start` returns, before its activation serves; a caller that
  connects then waits in the listener's backlog and is taken once the node
  serves.
- **A port that is taken refuses the start at phase 9.** `accept-work`
  refuses the attempt naming the Location, and the bind's failure names
  the address and, where another holds it, the port: *the Location 'In':
  binding the listener at 127.0.0.1:50123: port 50123 is taken*
  (`transport::socket::bind_tcp`, `bind_udp`). It is refused as every
  other Location that fails to open is, and a candidate's attempt falls
  back to the active configuration (ADR-0031, amendment 2026-11-12). Until
  this day a taken port stopped the Location after the start.
- **Opening binds nothing else.** `Configured::open` builds a transport
  and binds nothing, so a surface validating a Location
  (`xmip_validate_v1`), or the runtime asking whether a Location waits
  (`linked::LinkedTransport::waits`), takes no port.
- **Thirty technologies listen, and every one bound on its first
  receive.** Through `http::inbound`: HTTP, AS2, AS4, Peppol, MSMQ, SNS's
  subscription and Event Grid's webhook. Through `Serving`: COTP, DICOM,
  DNP3, IEC 60870-5-104, MLLP, Modbus, SECS/GEM, SMTP, WebSocket, and DNS
  and syslog over TCP. Through `Kept`: TCP, UDP, a Unix domain socket, a
  named pipe, BACnet, CoAP, DDS, DHCP, KNX, mDNS, SNMP, SSDP, and DNS and
  syslog over UDP. None bound at open. A Unix domain socket's Location is
  refused at phase 9 on a system without them, as its receive was. A
  technology that sends only, or receives by connecting out, is
  unchanged.
- **A test connects once.** `fixture::until_listening` is deleted with the
  retries of every caller: the runtime's running, ledger and timing tests
  and the root crate's service tests, the TLS one's own loop included,
  send to a node they just started once.

Proved by the runtime's `tests/running/listening.rs`: over TCP and over
HTTP, a caller that connects the moment the start returns is taken on its
first connect and its Message reaches the far end, and a port another
holds refuses the start at `accept-work`, naming the Location, the address
and the port, on Windows and in the Linux guest; by `transport::kept`'s (a
receive takes what the open bound and binds nothing),
`transport::serving`'s (a listener that cannot bind fails its open, and a
receive binds nothing), `transport::socket`'s (a taken port named, over
TCP and UDP) and `http`'s (a Location listening once opened, a taken port
refusing it).

Provenance: *Bind at open* is the owner's decision, 2026-11-16; the seam,
the thirty technologies and the tests are the assistant's, the same day.

## Amendment, 2026-11-17: Xmip's own share of a file is cut at its sources

**Provenance.** The root's timing program (`.src/test/measured/carried.rs`)
held a file's own share within a millisecond of a plain wake at full clock
(520 to 590 µs) and failed when the laptop's clock fell toward its base:
687 µs at 130 to 149 %, 870 µs under 130 % (2026-11-17, logs
`ab-carried-2026-11-17-a.log` and `-b.log`). The owner's millisecond rule
and *Speed it up*; the bound is never raised. The coordinator set the aim,
350 µs at full clock, and the owner decided, asked about a faster
allocator: *Sort it* — no allocator dependency; cut allocations and work
where they are made.

**Where the share went** (a probe build outside the tree, each thread's
processor time by stage while it works for a Message's account, the
probe's own cost calibrated and taken off; a counting allocator beside
it; means over 45 files of the carried test, 2026-11-17 morning, about
148 % clock): of some 750 µs, Xmip Storage's writer about 370 (laying
records out 85, sealing records and index entries 45, the due places
settled 32, what it keeps 26, each batch's begin and end 42), the
receiving thread about 200 (the Stream into the Ledger 50, the
Publication's audit record 20, its line-up and records 35, three wakes
28), the send thread about 150 (the sequence's head read 50, 33 of it a
range of the queue's index; the hand-on built and asked 45). 863 heap
allocations a file, each some 110 to 130 ns with its free on this machine
(a micro-benchmark, the same build flags), and some 300 SipHash lookups of
about 90 ns: a sampled profile put the operating system's heap at a fifth
to a quarter of the working samples.

What changed, each at its source:

- **A sequence's head is read where it is** (`persist::storage::queue::
  page`). One entry asked for from the place a queue keeps as its first —
  no entry is held before it — is read at that place; only where none is
  held there, a place taken out ahead of the rest, is the range of the
  index read. The same answer as the range in every state a queue is in:
  held, waiting for a retry, failed, claimed by another node, settled in
  turn and out of it, emptied and held again (`queue/head.rs`, which also
  says no range is read where the first is held).
- **The writer keys its maps by places kept inline** (`encrypted_store::
  place::PlaceMap`): a batch's writes and reads, what it laid out, and what
  the writer keeps, each place as made on the stack, never copied to the
  heap, hashed a word at a time. A place is a kind and identifiers Xmip
  drew or named, never bytes a far end chose, so no seed is kept against
  chosen collisions. A batch and each operation's stage are made with room
  for a Publication's records.
- **An index entry's key is written once, in room for it**
  (`storage::columns`), never one vector a column.
- **A queue's due places are settled from each entry's standing alone**
  (`Held::standing`, `storage::due`): whether it failed and when it is
  due, read past its body without copying it; the watch reads whose claim
  holds an entry the same way, and decodes the batch's claims only where a
  tail moved (`storage::watch::moved`).
- **A record is written in the room its form says** (`codec::form::Form::
  capacity`, 64 bytes unless a form with a body says more: a Stream's
  chunk, a Message's and a Journey's records, a held entry, an audit
  entry), never grown from eight bytes by doubling; a queue's keys are made
  on the stack. What the writer keeps is counted against `[tuning]
  storage_writer_kept` as memory holds it: each place inline twice and the
  room its value was written in (`commit::kept`), so the bound stays the
  bytes it says.
- **A TOML basic string is escaped by runs** (`codec::toml`): each run of
  text that needs no escape written whole, every escaped character being
  ASCII.
- **A thread's processor time is read once at each change of account**
  (`xcore::spent`): the reading that credits the account left is the mark
  of the one entered.

Not changed: what is written, read, sealed, synced or sent, in what order,
and when anything is durable; every surface and record. Nothing reads a
record from the writer's map that it did not read before.

**Measured** (the carried program, unprobed, the service built before and
after over the same tree and alternated round by round, ten rounds each,
the fastest of five as the node reports it, routed by context and by its
EDIFACT order's content; the machine shared with another worker's builds,
its clock's % Processor Performance beside each): the head read, the
writer's index keys and places and the due places alone, at 142 to 149 %,
579 and 588 µs before, 551 and 582 µs after (fastest rounds 493 and 525
before, 427 and 481 after); with the forms' room, the hasher and the
watch, at 118 to 120 %, 990 and 955 µs before, 713 and 730 µs after;
everything above, under the heaviest load of the day (99 to 114 %), 1,053
and 1,165 before, 897 and 929 after. Heap allocations a file: 863 before,
577 after. The aim of 350 µs at full clock is not reached by these cuts;
what remains, by the probe, is the writer's sealing of each record and
index entry (an AES-GCM seal, a keyed hash and an operating system nonce
each, two allocations), its laying out of each searchable record (a row
of its columns, their words copied), each batch's begin and end (a wake of
the sync thread each), the receiving thread's Stream digest and its three
wakes, and the send thread's call into the writer.

A faster allocator for the service was measured outside the tree (a
further 10 to 15 %) and is not adopted: the owner's decision, 2026-11-17.
Windows' segment heap was measured too and was slower.

Provenance: the profile, the cuts and their tests are the assistant's,
2026-11-17; *Sort it*, no allocator dependency, is the owner's, the same
day.

## Amendment, 2026-11-19: a path a listener binds is claimed before it is bound

An outside review found, and the coordinator confirmed against the source
on 2026-11-19, that a listener bound at a path on Unix took the path
whatever was there. A Unix domain socket's Receive Location removed what
was at its path before it bound: an ordinary file, or the socket of a
listener still answering, which went on running and was reached by nobody.
The named pipe's FIFO took an ordinary file at its path for itself. A
node's local operate endpoint asked a socket there whether anything
answered, so a node already listening was handed an empty connection by
every start that asked, and two starts at once could each find the path
empty and bind in turn. Each removed its path as it went, whatever had
taken its place. Since the amendment of 2026-11-16 a taken port refuses
the start at phase 9; a taken path now does too.

- **One claim of a path, `net::socket_file`** (`xmip-core-library-net`,
  Unix alone). `SocketFile::bind` claims the path and binds a Unix domain
  socket there; `net::pipe` makes its FIFO through the same claim. It is a
  listener's hold on its own path, not ADR-0024's claim of an artifact.
  1. **The lock.** `<path>.lock` beside the path, opened without following
     a link and held with `flock` while the listener lives. Where another
     holds it, the start is refused (`AddrInUse`) and the holder is never
     asked, so its listener takes no connection of a start's. Once a start
     has the lock, it compares the file it locked (`fstat`) with the one
     at `<path>.lock` (`lstat`), device and inode; where they differ, or
     nothing is there, it closes the file and opens the lock anew, eight
     times at most, and past that is refused (`AddrInUse`) in words.
  2. **What is there**, looked at without following a link. Nothing: the
     listener is made. A file of another kind — an ordinary file, a
     directory, a link, a FIFO where a socket goes — is refused
     (`AlreadyExists`) naming its kind, and kept. A socket is asked with a
     connect: one that answers refuses (`AddrInUse`) and goes on
     answering; one that refuses the connect (`ConnectionRefused`) is a
     stopped listener's, stale, and is removed; any other answer refuses.
     A FIFO has no listener to ask, so a FIFO whose lock is free is a
     stopped one's, and is made anew, its owner's alone.
  3. **Only its own file goes.** A listener knows its file by device and
     inode from the moment it made it, and as it goes removes the path
     only where that file is still there; the lock is let go after.
  4. **Every refusal names the path**, also one in the system's own
     words, which name none: a node's refusal said its path before, and
     says it still.
- **The lock file goes with its listener** (the coordinator's decision,
  2026-11-19): after its own socket or FIFO, the listener removes
  `<path>.lock` while it still holds the lock, where that file is still
  its own, and only then closes it and lets the lock go. Removed without
  the inode check, a lock file could be locked both by a start that
  opened it before the removal and by one that made it anew after, each
  then holding the path; a FIFO, which has no listener to ask, would be
  taken from the one that bound first. The check closes that: the early
  start finds that the file it locked is no longer `<path>.lock`, and
  opens the lock anew, where it is refused by the one that holds it. A
  claim by a hard link instead (`link(2)` of a file of the listener's own
  to the path, which fails where anything is there) still races on a stale
  socket: the stale one must be removed before the link, and between the
  removal and the link another start can remove and link the same. A
  node's lock is in its own folder (ADR-0014, amendment 2026-11-15); a
  Location's beside its socket or FIFO. A lock file stays only after a
  listener that was killed, and the next start takes it as it is.
- **Every listener bound at a path claims it here.** The Unix domain
  socket transport's Receive Location and each loopback far end, whose
  name for the standard library's listener and own socket file guard are
  deleted; the named pipe transport, through `net::pipe`; and the
  runtime's local operate endpoint on Unix, whose probe and removal are
  deleted. A Location whose path is held, answered on or taken by a file
  of another kind is refused at phase 9 naming the path, as a Location
  whose port is taken is.
- **Cost**: a start's, at phase 9 — an open, a lock, two looks at the
  lock file and one at the path and, where a socket was left, a connect;
  a stop's, an unlink more. Nothing on the message path.

Proved in the AlmaLinux-10 guest by `net::socket_file`'s
`an_ordinary_file_at_the_path_is_refused_and_kept` (and kept by a listener
whose socket it replaced, as that listener goes),
`a_socket_something_answers_on_is_refused_and_still_answers`,
`a_stale_socket_nobody_answers_is_replaced` (its lock file gone with it),
`of_eight_simultaneous_starts_exactly_one_binds` (and the one that bound
asked by none), `an_ordinary_file_where_a_fifo_goes_is_refused_and_kept`,
`a_refusal_in_the_system_s_own_words_names_the_path`,
`a_bind_and_its_release_leave_no_lock_file` (a socket's and a FIFO's) and
`a_start_racing_a_release_never_holds_a_removed_lock` (eight rounds, a
socket and a FIFO by turns: a start opens the lock while the first
listener holds it, the first lets go, a second binds, and only then does
the early start take its lock, which it must not hold, and is refused as
it starts over);
the Unix domain socket transport's
`a_location_over_an_ordinary_file_is_refused_at_open_and_the_file_kept`;
and the runtime's `a_second_node_on_the_same_endpoint_is_refused`, whose
first node's first connection is a caller's. On the code of this morning,
`cargo test --lib socket_file` in `xmip-core-library-net`, the tests run
against the transport's remove-and-bind moved as it was:

```text
test socket_file::tests::a_socket_something_answers_on_is_refused_and_still_answers ... FAILED
test socket_file::tests::an_ordinary_file_at_the_path_is_refused_and_kept ... FAILED
test socket_file::tests::an_ordinary_file_where_a_fifo_goes_is_refused_and_kept ... FAILED
test socket_file::tests::of_eight_simultaneous_starts_exactly_one_binds ... FAILED
test socket_file::tests::a_stale_socket_nobody_answers_is_replaced ... ok
  left: 3
 right: 1
test result: FAILED. 1 passed; 4 failed; 0 ignored; 0 measured; 134 filtered out
```

The stale socket's test passes on both, as it must: the old code removed
whatever was at the path, a stale socket among it, and the claim still
replaces one. On the same code the Unix domain socket transport's
`cargo test --lib a_location_over_an_ordinary_file` bound its Location
over the file:

```text
test tests::a_location_over_an_ordinary_file_is_refused_at_open_and_the_file_kept ... FAILED
refused: Some("/tmp/xmip-unix-ordinary-5473-1795083017088920470.sock")
```

and the runtime's committed tree of this morning, the test added,
`cargo test --lib -- plane::local::system`, handed the first node the
second start's probe, which had hung up, as its first connection:

```text
test plane::local::system::tests::a_second_node_on_the_same_endpoint_is_refused ... FAILED
the caller's byte: Error { kind: UnexpectedEof, message: "failed to fill whole buffer" }
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 314 filtered out
```

The lock file's two tests, `cargo test --lib socket_file` in net: on the
claim as first drafted that day, which kept the lock file,

```text
test socket_file::tests::a_bind_and_its_release_leave_no_lock_file ... FAILED
in.sock.lock is left behind
test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 134 filtered out
```

and on one that removes it without the inode check:

```text
test socket_file::tests::a_start_racing_a_release_never_holds_a_removed_lock ... FAILED
a lock on a removed file was held for /tmp/xmip-net-racing-78954/in.sock
test result: FAILED. 7 passed; 1 failed; 0 ignored; 0 measured; 134 filtered out
```

`of_eight_simultaneous_starts_exactly_one_binds` passes on both, as it
must.

After the claim, in the guest, `cargo clippy --all-targets --all-features
-- -D warnings` is clean and `cargo test --all-features` passes in net (153
passed), the Unix domain socket transport (10) and the named pipe transport
(11), and `ls /tmp/xmip-*.lock` finds none after them; the runtime's
`cargo test --lib -- plane::local` passes 12, and its
`cargo clippy --all-targets -- -D warnings` is clean. On Windows, where the
claim is compiled out, the three crates' fmt, clippy and tests (153, 5 and
11 passed) and the runtime's clippy and `plane::local` (5 passed) are clean
too.

Provenance: the defect is the outside review's, confirmed by the
coordinator, 2026-11-19; the lock file removed with its listener, behind
the inode check, is the coordinator's decision, the same day, on the
assistant's proposal; the claim, its tests and the rewiring are the
assistant's, the same day.

## Amendment, 2026-11-19: a test steps the Stream share's Clock without the read's lock

`stream_share`'s
`one_that_stops_taking_holds_the_one_ahead_back_until_its_stall_passed_on_the_clock`
(the amendment of 2026-10-27; ADR-0068, amendment 2026-11-16) hung on the
Linux build machine: over an hour in a full `cargo test --all-features`
under heavy load, and once in five runs alone. It was neither a lost wake
nor a race in the Stream share. The test waited, without a bound, for the
lock that the departure it held back keeps.

- **How it hung.** The test parks the share's Clock,
  `xcore::clock::Stepped`, a nanosecond short of the stall. The one
  ahead, held back for the one stopped, waits what is left of the stall
  on the operating system's time (`Wake::wait_timeout`; a wait the
  operating system makes reads std's `Instant`, ADR-0068, amendment
  2026-11-15) and looks at the Clock again. On Linux, where `Instant`
  counts nanoseconds, a wait due in one nanosecond is past before it
  begins, and `Wake` returns at once with the lock still held, as
  `Wake::wait_until` says it does: "Past already, it does not wait." The
  stepped Clock never moves by itself, so the one ahead looked again and
  again, holding the read's lock throughout. The test's own thread looked at the read's
  window under that same lock, in an unbounded loop, to know when to step
  the Clock: where the one ahead was held back before that thread looked,
  the thread never had the lock again, never stepped the Clock, and
  neither went on. Caught on the build machine three seconds into a hung
  run: the test's thread asleep on the lock (`futex_do_wait`), the one
  ahead running, 3.04 s of processor time in those 3 s. On Windows, `Instant`
  counts in the performance counter's 100 ns steps (10 MHz on the machine
  measured), so a wait due in a nanosecond usually begins, and lets go of
  the lock; the test never hung there.
- **Not a defect of the Stream share; no production code changed.** On a
  node's Clock, `SystemClock`, whose monotonic reading is that same
  `Instant`, a wait past at once is followed by a look that finds the
  stall passed: the lock is held for one look more, as it is for any. A
  Clock that lags the operating system's leaves more than a reading to
  wait, and `Wake` waits it with the lock let go of.
- **The test steps the Clock without the read's lock, and every wait in it
  is bounded.** The share's Clock is a stepped one that tells the test of
  each reading (`Told`, the test's own). The one ahead first takes, on the
  test's thread, all the read keeps and the next chunk, which lets go only
  of the chunk the one stopped took; it goes on in a thread of its own,
  which hands it back over a channel. Held back, it looks at the Clock
  twice and asks Xmip Storage for no chunk more; one that went on would
  ask before its second look, so the order is the test's, never its luck.
  The test then steps the Clock the last nanosecond and checks every
  byte, in its place, and the one stopped still on the read, left behind.
  Each wait is a `recv_timeout` within five seconds (`BOUND`), so a
  defect fails rather than hangs; it holds no figure.

Before, on the Linux build machine, Rust 1.99.1, the binary of
`cargo test --lib --no-run` in `module/platform/runtime` run with
`--exact stream_share::tests::one_that_stops_taking_holds_the_one_ahead_back_until_its_stall_passed_on_the_clock`,
each run stopped after 20 s by `timeout 20`, 30 runs one at a time and 40
runs eight at once:

```text
alone: 24 passed, 6 failed or hung
before, 8 at once: 24 passed, 16 failed or hung
```

On Windows the same test, the same way, through a PowerShell 7 loop that
kills a run after 20 s: 200 runs one at a time and 100 eight at once,
`passed=200 failed=0 hung=0` and `passed=100 failed=0 hung=0`. The
sequence, made deterministic by a test written for the purpose and
deleted after: the old test's look at the window, made once the one ahead
was held back (two readings of `Told`), with `try_lock` for at most five
seconds. On Linux, three runs of three:

```text
test stream_share::tests::demonstration_the_original_look_once_the_one_ahead_is_held_back ... FAILED
assertion `left == right` failed: the original look had the read's lock within 5s
  left: None
 right: Some(5)
```

and on Windows, three of three, `... ok`.

After, the same runs of the new test. On Linux, Rust 1.99.1, `stream_share`
whole (`9 passed; 0 failed`), then:

```text
after, alone: 200 passed, 0 failed or hung
after, 8 at once: 104 passed, 0 failed or hung
```

and the same on Rust 1.100.0 (`after 1.100, alone: 200 passed, 0 failed or
hung`; `after 1.100, 8 at once: 104 passed, 0 failed or hung`). On
Windows, Rust 1.99.1, `stream_share` whole (`9 passed; 0 failed`),
`passed=200 failed=0 hung=0` alone and `passed=104 failed=0 hung=0` eight
at once. Clippy over every target,
`cargo clippy --keep-going --all-targets --all-features -- -D warnings`,
finds nothing in the library or its own tests on Windows (1.99.1) or Linux
(1.99.1 and 1.100.0), and `cargo fmt --check` is clean.

Provenance: the hang is the coordinator's report, 2026-11-19; the cause,
the test's rewrite and the measurements are the assistant's, the same day.

## Amendment, 2026-11-20: nothing a Message's batches write is copied or grown to be written

**Provenance.** Open problem 82: the root's timing program failed once at
landing on Windows, `carried 50 files: 22.6763ms fastest of five, Xmip's
own share 1.140289ms`, the plain wake at 123.32 µs, the machine as a whole
slow; on a quiet machine the same test had passed at 411 to 725 µs. The
coordinator's brief of the same day: cut Xmip's own work per Message, the
Storage writer's batches first, so the share keeps room under load; no
bound raised, `xcore::latency`'s rule and what each test measures kept,
and none of Xmip's own computation moved into `xcore::spent::on_io`, which
covers the payload's own I/O alone.

**Where a batch's time went.** A probe build outside the tree, deleted
after: a copy of `xmip-core-persist` patched into the root's timing
program, each phase of the writer's batch timed on the thread deciding it,
a counting allocator beside it, and one batch of each kind's allocations
traced by size; the carried test's 50 files, the first ten batches of each
kind left out, medians, the machine 18 % busy. A Publication's batch was
157 µs and 192 allocations, a hand-on's 122 µs and 145; the engine's own
write, 74 and 86 µs, is I/O and in neither:

| Phase of the batch | Publication | Hand-on |
| --- | --- | --- |
| its account, its stage, the stage taken | 10.8 µs, 7 allocations | 12.4 µs, 7 |
| deciding and laying out its records | 57.3 µs, 106 | 39.0 µs, 63 |
| its own Publication record read (a miss) | 9.3 µs, 1 | — |
| due places settled, what moved collected | 16.9 µs, 20 | 14.5 µs, 23 |
| the rest laid out (`Columns::written_over`) | 7.2 µs, 6 | 13.7 µs, 19 |
| sealing | 26.2 µs, 52 | 20.7 µs, 33 |
| what the writer keeps, the sealed batch freed | 12.1 µs | 11.6 µs |

What the traces found, beside the work itself:

- **Every varint took a `Vec` from the heap.** `codec`'s
  `ByteWriter::varint` wrote `varint::encode(value)`, ten bytes allocated
  and freed, for every counted field and text: 24 of a Publication's
  batch's allocations, ten of them its audit record's alone, and the same
  for every record any thread writes — a Stream's chunks, its Message and
  Journeys, an audit record.
- **Records grew from too little room.** A Message's record and a
  Journey's said 64 bytes for their facts and grew once (507 to 1,014
  bytes); a boxed audit record grew from 64 bytes three times, `Form` for
  `Box<T>` saying no room of its own; a claim's stored form from one byte
  four times; the Publication's identity from 128 bytes once.
- **Each record and index entry was sealed into allocations of its own**:
  its keyed hash and its sealed value two, an index entry's key copied
  behind the index mark a third — 52 of the Publication's 192, 33 of the
  hand-on's 145, each freed again once the engine had copied it into its
  own write.
- **A lone operation's stage was moved into its batch one place at a
  time** (5.7 µs), into maps made with room they never used; three of a
  Message's five index keys were made and dropped, its record lacking their
  column; a queue's hold was copied, body and all, to be kept, and a claim
  to be written; a batch's reads and its laid-out records grew a step at a
  time, and `written_over` moved every change to a list of its own.

**What changed**, each in the lowest layer that owns it:

1. **A varint is written from the stack** (`codec::varint::encoded`): one
   loop, which `encode`, `encode_into` and `ByteWriter::varint` each write
   from; only `encode`, which answers a `Vec`, allocates.
2. **A boxed value's room is the value's**, and a run's its count's and
   each value's (`codec::form`, `Form` for `Box<T>` and `Vec<T>`).
3. **Each record says its room** (`Form::capacity`): a Message's and a
   Journey's record their identifier, their body and their facts, their
   words counted at their longest (`persist::storage::facts::word`); an
   audit record its body, the Message it carries with its Streams and its
   facts; a claim its holder. A claim's stored form is written in that
   room, from the claim, never a copy of it (`claim::hold`); the
   Publication's identity in the room it takes.
4. **A batch that wrote nothing takes its first stage's writes as they
   are** (`Batch::taken`), and is made with no room of its own; its reads
   and its laid-out records are made with room for a Publication's at the
   first.
5. **No index key is made for an index whose column the record lacks**,
   and a record replaced is laid out taking the keys it takes out, never a
   copy (`Columns::laid`); the rest are stamped where they lie, the entries
   made with room (`Columns::written_over`).
6. **A queue's hold is kept as it came** (`hold::keep` takes it).
7. **A batch is sealed into one buffer of engine keys and one of sealed
   values**, each made once with the room the batch takes
   (`persist::encrypted_store::sealed`, `secret::DataKey::seal_into`), and
   an engine is handed each change borrowed where it lies
   (`persist::BorrowedChange`, `Engine::apply` and `apply_deferred`, in
   `xmip-core-persist-rocksdb` and `-sqlite`, the fixtures and a standby's
   `Copied`); what a standby is shipped stays owned (`persist::Change`,
   `persist::owned`). An index entry is sealed with its whole key as
   associated data, read from that buffer.
8. **What the writer keeps is found once** a place (`Kept::keep`).

Not changed: what is written, read, sealed, synced or sent, and in what
order; when anything is durable; a store stopped refusing each seal; every
surface; what any timing test measures and holds; what `on_io` covers.

**Measured after**, the same probe, the machine 6 to 15 % busy: a
Publication's batch 132 µs (157 before; 140 in a second run before, 57 %
busy) and 92 allocations, a hand-on's 115 µs (122 and 129) and 95; 187
allocations a file where there were 337. By phase, before and after:
the account, stage and take 10.8 → 6.5 µs (hand-on 12.4 → 8.3); laying
out the Publication's records 57.3 → 47.1 µs, 106 → 62 allocations; the
rest laid out 7.2 → 4.0 (13.7 → 11.0); sealing 26.2 → 19.6 µs, 52 → 4
allocations (20.7 → 19.3, 33 → 4); what the writer keeps 12.1 → 9.9
(11.6 → 9.8). What stays is the work itself: about 25 seals and keyed
hashes a Publication, its one read of its own record from `RocksDB`, a
hand-on's Journey decoded, counted and laid out (31 µs, 36 allocations),
and the wake of the sync thread after each batch (9 µs).

Xmip's own share of a carried file as the node reports it, the build
before (cfa167a) and after, alternated forty rounds, each order in turn,
every run alone with the machine under 40 % busy (the carried tests of
`cargo test --test measured --features node,audit,observe,authenticate,transport-tcp,transport-file,identify-ip,identify-certificate,authenticate-mutual-tls,authorize-location,persist-rocksdb,persist-sqlite,provision-internal-ca,route-content,path-edi -- carried --test-threads=1 --nocapture`):

```text
routed by its context:          before median 535 µs (356 to 825), after 487 µs (348 to 598)
routed by its EDIFACT content:  before median 553 µs (355 to 724), after 525 µs (349 to 716)
```

One build's own runs spread over 350 to 650 µs on a quiet machine, more
than the cut. Three rounds run first, the build after always in the wake
of the one before, read it 30 % worse; alternating the order took that
away.

Through the estate's command, the whole timing program three times after,
each alone with the machine under 40 % busy, from the estate's root:
`& (Import-Module ./Xmip/Xmip.psd1 -PassThru -Force) { Test-XmipMeasuredProgram -ManifestPath Cargo.toml -Feature @('node','audit','observe','authenticate','transport-tcp','transport-file','identify-ip','identify-certificate','authenticate-mutual-tls','authorize-location','persist-rocksdb','persist-sqlite','provision-internal-ca','route-content','path-edi') -Through @('--config','.local-work/landing/patch.toml') }`
said `test result: ok. 6 passed; 0 failed` and `True` each time. The
command builds what the tree holds, so the build before ran as its
executable, as the command runs it (`--test-threads=1`), three times
alternated with those; each with `--show-output` for its figures, Xmip's
own share of a carried file routed by its context and by its content:

```text
before: 484 and 556 µs, 720 and 668, 626 and 786
after:  552 and 796 µs, 502 and 624, 480 and 503
```

Xmip Storage's own timing program and the runtime's, through the same
command from each module's root (`-Feature @('test-support')`, and
`-Feature @('node','remote','loader','dynamic-loading','test-support')`),
three runs each alone after: `test result: ok. 6 passed; 0 failed` and
`test result: ok. 19 passed; 0 failed`, `True` each time.

Verified: `xmip-core-library-codec` 108 tests, `xmip-core-secret` 26 on
Windows and 24 on Linux, `xmip-core-persist` 221, `-rocksdb` 3, `-sqlite`
5, each passing on Windows and on the Linux build machine (Rust 1.100.0),
and `cargo clippy --all-targets --all-features -- -D warnings` finding
nothing in any of them on either. New tests, each run failing against the
code before it:
`codec::form::tests::a_boxed_value_and_a_run_are_written_in_the_room_their_values_say`
(`left: 64`, `right: 310`), `persist`'s
`record::tests::each_record_of_a_message_is_written_in_the_room_its_form_says`
(`record 0: 486 in 364`) and
`commit::batch::tests::a_first_stage_is_taken_whole_and_the_next_after_it`
(`left: 0x80004fd890`, `right: 0x8000506110`), and passing after;
`varint::tests::a_varint_written_from_the_stack_is_the_one_encode_writes`,
`secret`'s `values_sealed_into_one_buffer_each_open_where_they_lie` and
`encrypted_store::tests::a_batch_is_sealed_into_room_made_for_it_once`
hold what was added.

Provenance: the probe, the cuts and their tests are the assistant's,
2026-11-20, for the owner to confirm or strike.

## Amendment, 2026-11-20: the millisecond rule is measured in `measured`; every other build compiles the estate at opt-level 1, with line tables

**Provenance.** The owner's rule of 2026-11-01, *the millisecond rule is
measured on the optimized build*, set every debug build of the estate to
`opt-level = 3` (`.cargo/config.toml`; rust-style.md section 5b; the
amendment of 2026-10-20 above, *on the optimized build*). On 2026-11-20 the
owner approved the recommendations that lowered it for every build that
does not measure — *Go with recommendations* — and then: *I need the faster
compiles with Rust then!* The rule stands: what is measured against the
millisecond is built optimized; only the builds that measure pay for it.

**Two builds**, both in the root `Cargo.toml`, the estate's one workspace's
(ADR-0016, amendment 2026-11-20):

- `dev`, every correctness build — a landing's tests and lints, a worker's,
  a person's `cargo test`: the estate's own crates, every member of the
  workspace, at `opt-level = 1`; every third party at 3, as since
  2026-09-26 (`[profile.dev.package."*"]`). Level 1, not 0: unoptimized, the
  codec's base64 took seconds where it takes milliseconds (2026-09-26), and
  the estate's tests run its codec, its Storage writer and its parsers.
- `measured`, the millisecond rule's build: every crate at `opt-level = 3`,
  debug assertions and overflow checks kept as rust-style.md section 5c asks.
  Every timing program runs in it (`Test-XmipMeasuredProgram`, `cargo test
  --profile measured --all-features --test measured -- --test-threads=1`),
  and so do the System Tests' roll, cluster and node and the `xmip-service` a
  roll starts, whose latency the board and the demo read
  (`Get-XmipSystemTestLayout`; the roll, cluster and node in a build
  directory of their own, ADR-0028, amendment 2026-11-20). It is built on
  `release`, not on `dev`: a profile that inherits `dev` inherits its
  package overrides too, and would build a crate `dev` lowers at the lower
  level. Proved on a scratch pair of crates with cargo 1.100, `cargo build
  -v`, the dependency's flags:

```text
profile inherits = "dev", opt-level = 3      xmip_dep : opt-level=1 debuginfo=line-tables-only
profile inherits = "release", opt-level = 3  xmip_dep : opt-level=3 codegen-units=256 debuginfo=line-tables-only debug-assertions=on incremental
```

**Line tables only**, `debug = "line-tables-only"`, in both: a panic's file
and line are compiled in whatever the debug level, and every backtrace frame
keeps its file and line. A debugger loses its locals; a person who needs
them builds once with `--config 'profile.dev.debug="full"'`. Nothing in the
estate reads debug information.

**Measured** on the Linux build machine (20 hardware threads, Rust 1.100),
each build in a fresh build directory, `-j 8`, before the estate was one
workspace, the estate's crates lowered one by one for the measurement:

```text
                                         today's profile   opt-level 1, lines   opt-level 0, lines
cargo test --no-run --all-features
  (the root, cold)                       215.9 s           (machine shared)     151.7 s
  the same after one line in persist       5.7 s             4.5 s                5.4 s
cargo test --no-run (the runtime, after
  the root, same directory)              156.5 s            96.8 s               -
build directory after the root            13 GB              5.1 GB               4.9 GB
xmip-service                             767 MB             527 MB               534 MB
```

The opt-level 1 cold build ran while another build used the machine and is
not compared. `xmip-service` keeps 527 MB: the rest is the prebuilt RocksDB
library's own code and debug information, which no Rust profile touches.
In the one workspace, the whole estate linted again after a change: 43 s on
the Linux build machine, 14 s on Windows (`cargo clippy --workspace
--all-targets --all-features`).

## Amendment, 2026-11-25: a node's capability record says the roles its slice declares

The owner, 2026-11-25: *Also the DS2 standby node is not shown.* Looked
into the same day: the System Tests' snapshot drew DS2, but nothing said
what it was. A running node published at `<node>/capability` the roles of
the stages it served (`node::Capability::serving`, the amendment of
2026-11-11 above, *processing is declared where routing runs*), so every
Storage node and the operational node said *declares no role*, each
receiving node *receiving,processing*, and the Monitor's hover, which
takes what a node published over what its run says, said so of DS1, DS2
and OP1.

**Amends the amendment of 2026-11-11:** the record says what the node
declares, never what it serves. `Running::declared` — the roles its slice
declares, `[nodes.<name>] roles`, with its Node capabilities — is the one
declaration its capability record and its membership row both say, as a
node the System Tests simulate says its own (`--role`). Whether a node
routes is still decided once as it starts (`running::starting::routes`)
and still the pickup's rule; a Work Process stage is still drawn where the
node reports on it. `node::Capability::serving` is deleted with its one
caller, and the running node's `routes`, which only it read.

Tested in the runtime (`tests/running/drawing.rs`: a node whose slice
declares `executing, storage` publishes both, though storage serves no
stage, and one whose slice declares none publishes none, though it
receives, routes and sends; a node sending only declares sending and
publishes no Subscription).

## Amendment, 2026-12-02: the technologies that could stream a send stream it

The owner, 2026-12-02: *I thought we solved larger messages than available
memory. Streams, read in chunks and storage*, and on the work: *Yes, go
ahead*. The amendment of 2026-10-19 (*a node's budget beside each pool*)
let a transport stream its send and charged it six chunks where it did, the
whole Message where it gathered; open problem 38 recorded what remained, the
technologies that could stream and gathered: the HTTP ones, because
`net::http` wrote a request whole, its length counted from it; SMTP, to
dot-stuff its `DATA` whole; Bluetooth, which wrote a Stream's UIH frames once
it was gathered.

**Decided.** Each streams its send through `transport::Outgoing` — the
Message read from Xmip Storage a chunk at a time, its length known before
its first byte — and says `Streamed` in its `Transport::sending`, with why.
Where a protocol needs a digest or a CRC of the body before or after it, the
technology reads the Stream twice from Xmip Storage, an `Outgoing` opening
from its start, rather than hold it. A technology over HTTP that signs or
encrypts the whole message keeps gathering where streaming it would mean a
signature over a stream.

- **HTTP frames a request by its body's length and writes the body as it is
  read.** `net::http::Streamed` is a body's length and what writes it on,
  held to that length; a request's head goes framed by it, and the body
  after it, on HTTP/1.1 (`exchange_kept`) and in HTTP/2's `DATA` as the
  windows allow (`http2::Client::send_from`), each piece released to the
  connection as it is written. Bytes in memory are the same path. The http
  technology's `endpoint::Connections::exchange_from` sends an
  `endpoint::Body` over it — a `transport::Outgoing`, read from its start
  by every attempt, so a kept connection that fails on reuse carries the
  request again — and `exchange` is it over the bytes a request holds.
- **Streaming now:** http; WebDAV; Azure Blob, Shared Key signing the
  length and not the bytes (`azure::shared_key::Signer::sign_sized`);
  Google Cloud Storage; S3, which reads its Message twice, once to hash it
  for Signature Version 4 (`aws::sigv4::payload_hash`, over
  `codec::digest::Sha256` as a writer) and once as it is sent
  (`Signer::sign_hashed`); MSMQ, the SRMP envelope before the attachment and
  the closing delimiter after it (`codec::mime::leading` and `closing`, the
  one multipart writer); SMTP, its `DATA` stuffed a piece at a time
  (`transport::stuffed::Stuffing`, a line straddling two pieces carried
  across them), a Message that could not be read whole cutting its session
  off before the terminator; and Bluetooth, each UIH frame carrying the next
  N1 bytes as the Stream is read, one that could not be read whole leaving
  its data link undisconnected. Eighteen technologies stream a send.
- **Gathering still, each saying why:** AS2, AS4 and Peppol, whose message
  is signed — AS2's encrypted too — whole; and the messaging services over
  HTTP, Kinesis, SNS, SQS, Event Grid, Event Hubs, Service Bus and Pub/Sub,
  whose body travels inside an envelope the service bounds.

The byte budget follows `sending` as before: departure charges every send
six chunks of reading (`budget::STREAM_CHUNKS`) and one whose transport
gathers the whole Message besides (`departure.rs`, `budget::Budget::send`),
unchanged; what changed is what eight technologies say.

Proved by each technology's `tests/bounded.rs`, a program of one test, what
the process allocated counted (`xcore::held`), the Message made as it is
read (`transport::made`) and its far end in the process digesting what
arrives as it comes (`http::fixture::drained`, `fixture::sent`); and by
`net`'s tests of a body longer than any buffer, over HTTP/1.1 and over
HTTP/2 past its frame size and window, and the capability's of a line
straddling two pieces and a period opening one. Measured on pluto, each
the most the test process held above what it held before, its far end
included: 16 MiB posted by http, 25.8 KB; put by WebDAV, 26.5 KB; put by
Azure Blob, 27.8 KB; uploaded to Google Cloud Storage, 27.3 KB; put by S3,
read twice, 29.1 KB; MSMQ's four mebibytes at its ceiling, 28.5 KB; a
little over 16 MiB of lines each opening with a period, relayed by SMTP,
32.9 KB; and 16 MiB written by Bluetooth in 132,105 UIH frames, 0.9 KB —
where each gathered the whole Message before.

## Amendment, 2026-12-02: nothing above the ceiling is held whole

**Provenance.** Open problems 38 and 50. The owner, 2026-12-02: *I thought
we solved larger messages than available memory. Streams, read in chunks
and storage*; and, of the round that builds what stayed open, *Yes, go
ahead*. A Message streams through a node in chunks since the amendment of
2026-10-19 above; what stayed open was a step that must hold a Message
whole — a bound schema, a path language over the whole document, a
transport that gathers its body — which held it whole whatever its size,
and a budget that let a charge above it go alone, held as the whole
budget (a review of the estate, 2026-11-22, its finding 7).

**Amends the amendment of 2026-10-19, *a node's budget beside each
pool*:** a charge above a whole budget no longer goes alone held as the
whole budget. A budget answers to a ceiling: a charge above it is
refused, never held, and one up to it that is above the whole budget
waits until it is alone and holds all it charges, never counted as less
(`budget::Budget::hold`). The carries' budget answers to one carry at
least, so a carry is never refused; the sends' budget to what a send whose
transport gathers holds of a Message at the node's ceiling.

1. **The ceiling** is `[tuning] whole_chunks`, set per cluster and per
   node, in chunks — the unit the byte budgets it defaults to are counted
   in and the Ledger reads a Stream in; one Message's, not per thread,
   since it bounds one Message held whole. Left out, it is the node's byte
   budget, the smaller of its two, its carries' and its sends', so one
   Message held whole fits either (`budget::Ceiling::node`): 768 chunks,
   about 49 MB, on a machine of 24 hardware threads by default. Its words
   are the estate's one sentence of a size over its ceiling
   (`codec::ceiling`).
2. **At a Receive Location** the ceiling is the Location's own, the node's
   as it starts (`ReceiveGate::ceiling`), and arrival reads the kept
   Stream whole only up to it (`stream::Stream::whole_within`: above it a
   whole read is refused without reading, `Unread::too_large`). In the
   assembled service the step that holds a Message whole at arrival is
   routing reading a property through a path into the content
   (`route-content`); a message identifier reading its envelope is one
   wherever a program links it, and a Contract with a schema bound and a
   Transformation will be, once they run at a Location.
   Whichever first asks for the Stream whole above the ceiling is refused,
   and the arrival with it (`outcome::Refused::Ceiling`), before its
   sender is told: the receive cycle ends Refused, so the sender is not
   acknowledged and answers for its Stream still, its far end told the
   content is refused (`transport::Refusal::Unacceptable`), and it is
   audited as a refusal, with the Location and why
   (`Receiving::audit_refused`). The check is placed once, where a Stream
   is read whole; a Location with no such step takes a Message of any size.
3. **At a Send Location whose transport gathers** a Message above the
   node's ceiling fails in words as its send's outcome, never tried again
   and nothing held for it (`NodeBudget::hold_send`): its Journey waits
   Failed for an operator's Retry or Dismiss, as other send failures do. A
   transport that streams holds a few chunks of any Message.
4. **Open problem 256 lifts it** for a Location that takes large
   Messages: the ceiling is each Location's to hold, not only the node's.
5. **What streams the same day** (open problem 50): CSV validated a record
   at a time through the Foundation's streamed record walk, whose piece
   cut now reads a quote as the walk does; bare XML held well-formed a
   piece at a time (`codec::xml::well_formed`), refusing what the tree
   refuses in the same words at the same byte, the namespace rules placed
   once for both (`codec::xml::namespaces`).

Proved by `xmip-core-runtime`'s `budget` and `tuning` tests and
`tests/ledger/held_whole.rs`: a Message at its Location's ceiling routed
through a path into its content and one a byte over refused before its
sender is told, its far end told it is refused, the refusal audited; one
far over the ceiling taken where no step holds it whole, and a 64 MiB one
refused unread where one does, holding a few chunks; a send that gathers
taking a Message at the ceiling and failing one a byte over in words; no
budget holding more than its ceiling. And by `xmip-core-unit`'s
`tests/bounded.rs`: CSV, XML and JSON Streams of 1,200,000 records each
validated holding under a mebibyte.

What it does not do: a Work Process's turn reads a Message with no
ceiling; the Messages concurrent receives hold whole are each bounded by
the ceiling, not together by the receive budget, since a whole read held
from it would wait on the carries that hold it; a contract's `identify`
reads a Stream whole; and a refused far end is told the content is
refused, not that it is too large. Each is recorded in open problem 38.
The key's name and default are the assistant's drafting, for the owner to
overrule.

## Amendment, 2026-12-03: a Location or Port says whether it takes large Messages

**Provenance.** Open problem 256. The owner, 2026-12-02: *What if we would
have a switch, like Allow Large Message. Such a switch would allow large
messages*; *Put that change, with your recommendations in the work
queue. Do not forget to update all related tools, operations, VS Code
extension or what not*. The amendment of 2026-12-02 above held a Message
to the node's ceiling only where a step must hold it whole; a Location
with no such step took a Message of any size, in the same lane as every
small one.

**Amends the amendment of 2026-12-02, clauses 2 and 4.** A Message over
the node's ceiling (`[tuning] whole_chunks`) is a *large Message*, and
only a Location or Port that says so takes one. The switch is
`allow_large_message`, off by default, on a Receive Location, a Receive
Port and a Send Port (ADR-0031, amendment 2026-12-03); a Send Location
takes its Send Port's.

1. **Off, the default.** A Receive Location reads no more of a Message
   than the node's ceiling and a byte, leaves the rest unread as every
   gate before it leaves what it refuses, and refuses it in words before
   its sender is told, whatever its steps: `a Message over the 49336320
   bytes the Receive Location 'Orders in' takes: it takes no large
   Messages (allow_large_message; [tuning] whole_chunks)`
   (`budget::Ceiling::refused_by`, `outcome::Refused::Ceiling`), audited
   as a refusal with the Location. Until 2026-12-03 a Location with no
   step holding a Message whole took one of any size.
2. **On.** A Receive Location takes large Messages where it and its
   Receive Port both say so; a switched Location at an unswitched Port is
   refused as the Application is read. The ceiling is lifted for it: the
   Stream is kept a chunk at a time whatever its length. A step that must
   hold a Message whole still holds it only to the node's ceiling, so a
   message identifier reading its envelope whole refuses a large one, in
   the words of clause 2 above. **Routing reads of a large Message only
   what it carries beside its content**: a property whose route
   technology holds the content whole to read it (`route::Source::
   holds_whole`, the content technology's paths) is left unread, why
   kept (`route::Gathering::promote_large`), so a Subscription naming one
   declines it in those words.
3. **Refused at start.** A Location or Port that takes large Messages
   streams every step it configures: one whose Correlation keys on a
   property read through a technology holding the content whole is
   refused, as is a Send Port whose Send Location's transport gathers
   each Message whole (`transport::Sending::Gathered`), each in its own
   sentence (`startup::large`). A Location's compiled units and its
   Contract are refused for every Location as the node starts, until
   they run at a Location.
4. **A lane of its own.** Every Message of a Location or Port that takes
   large Messages, small ones too, takes the node's large lane: its
   carries and its sends hold a byte budget of their own,
   `[tuning] large_threads` times `large_chunks_per_thread` chunks
   (defaults 4 and 16, `budget::LARGE_THREADS` and
   `budget::LARGE_CHUNKS_PER_THREAD`), its arrivals counted against
   `large_threads` carries, and its sends against `large_threads` places
   in the Send pool, beside the small lane's (`budget::Lane`,
   `NodeBudget::lane`, `send_step::admission`). A large Message streams,
   so it holds a few chunks wherever it is, and never waits ahead of a
   small one in the small lane. The lane is the Location's or Port's,
   decided as the node starts (`ExecutionTree::lane`), never a Message's
   by its size, so a Message is admitted before its length is known.
5. **Routing by capability.** A Message over the ceiling matches only a
   destination that takes large Messages: a Send Port with the switch, or
   a Send Port Group of at least one Port, every Port with it; never a
   Work Process. Every other match is declined in words, `70000000 bytes
   is over the 49336320 bytes the Send Port 'Billing' takes: it takes no
   large Messages (allow_large_message; [tuning] whole_chunks)`
   (`sending::large_only`, `route::Routing::declining`), so a Message
   nothing takes is a Dead Message saying why, never a send that fails
   halfway. The rule is placed once, at the lowest layer that knows both
   the Port and the Group (`configure::takes_large`), and arrival, a
   Work Process's publication and a Replay route through it.
6. **No latency switch.** Latency stays the Executing role's (clause 10a,
   amendment 2026-10-01): a node doing all three on one computer takes
   large Messages in their own lane.
7. **Every surface says which endpoints take them.** A Location the node
   started publishes `started at <address>; takes large Messages` as its
   evidence, which the CLI, PowerShell, Desktop, Mobile and the web view
   show as they show every record (`running::publication`), and the
   design's route graph marks each Receive Location, Send Port and Group
   that takes them (`RouteNode::large`, `xmip_cluster_views_v1`). The VS
   Code designer says *takes large Messages* on such a node's box and
   where a Subscription's destination is chosen, with the switch's
   meaning as its tooltip, which the graph carries once
   (`Routes::large_meaning`, read from the design keys). Every key a
   designer offers or a file writes carries its meaning as its tooltip,
   the switch and the large lane's two `[tuning]` keys among them, in the
   VS Code designer and the Operation Desktop's and phone's Configure
   page alike (`design::field::Field::meaning`, given by
   `Views::offering` from the declarations its offer reads, and
   `Xmip.Surface`'s `ArtifactField.Meaning` and `OfferedKey.Meaning`). No
   PowerShell cmdlet designs a Location or a Port, so none takes the switch
   as a parameter; *Put together* in the designers (ADR-0064, amendment
   2026-12-04) is decided and not built, and offers it once it is.

Proved by `xmip-core-runtime`'s `budget`, `sending`, `startup`,
`arrival`, `execution_tree`, `send_step::admission` and
`running::publication` tests; `tests/ledger/large.rs`, a large Message
taken at a switched Location and matched by a switched Send Port, and a
Dead Message saying why where the Port takes none;
`tests/ledger/held_whole.rs`, a Message a byte over refused at an
unswitched Location before its sender is told and audited, one routed
on its content at a switched Location a Dead Message saying why, and
one a message identifier reads whole refused there; `bounded.rs` and
`send_streamed.rs`, 64 MiB carried and fanned out in the large lane in
bounded memory; and `xmip-core-test-system-test`'s timing program, the
LowLatency pairs holding every budget with sixteen MiB loads beside them.
The surfaces by `xmip-core-operate`'s `offered` and `routes` tests, the
language server's `designer` and `language` tests, the switch and the
large lane's tuning arriving offered, explained and marked through the
ABI with no code of their own, `Xmip.Surface.Test`'s
`ClusterConfigurationTest`, `Xmip.Operations.Test`'s `ConfigurePageTest`,
`Xmip.Gui.Test`'s `LargeMessageEvidenceTest` and the PowerShell module's
Pester file.

The names of the switch and the keys, their defaults, the lane taken by
every Message of a switched Location or Port, a large Message's content
left unread for routing rather than its Location refused at start, the
Dead Message's words, and the designer's mark and where it shows are the
assistant's drafting, for the owner to overrule.

## Amendment, 2026-12-03: what a node bounds says its pressure

**Provenance.** ADR-0076, accepted 2026-12-03; the owner, accepting it:
*For the rest do as you recommend*. Clause 11's bulkhead and the
amendments of 2026-10-01, 2026-10-19 and 2026-12-03 bound each pool, each
lane's carries and byte budgets, and the Send pool's and the Work pool's
places; nothing said how near its most each stood or how long work waited
for room.

1. **Each bound keeps its pressure** (`runtime::pressure`): what it holds,
   its most, the work waiting for room and since when the oldest of it
   waits. A pool and a byte budget write it in atomics under the lock
   they take anyway, and the node's publisher reads them without one;
   the Send pool's places in each lane and the Work pool's turns are read
   once a publication, under the lock their figures are read under, the
   oldest Message with no place read from when Xmip Storage held it or its
   retry fell due. A Receive Location waiting for its own pool to free a
   thread is waiting for room; one carrying in order is not.
2. **Published as figures and a mood** at `<node>/pressure/<resource>`
   (ADR-0076, clauses 1 and 2): Working while work waits and the resource
   keeps up, Stressed and Exhausted only from pressure sustained across
   `[tuning] pressure_window` (a minute), Exhausted at `exhausted_share`
   of its most (ninety percent), both per cluster and per node (ADR-0031,
   amendment 2026-12-03, pressure). Beside them at `<node>/storage`, the
   Ledger's sync time and the room left where Xmip Storage keeps its
   files.

Tests: the runtime's `pressure`, `pool`, `budget`,
`work_step::admission` and `tuning` tests, and observe's
`pressure::sustained` tests.

## Amendment, 2026-12-05: a stop drains a Location that has handed over nothing yet

**Provenance.** Open problem 84: on a loaded Linux machine the root crate's
stop and activation tests delivered over TCP, stopped the node, and heard
it say *received 0*. The amendment of 2026-10-15 drains a Location whose
far end let go of what it handed over, and the runtime learned that only
from what a receive had handed over. A Receive Location listens from the
node's start (the owner, 2026-11-16, *Bind at open*), so callers queue in
its backlog before its first receive; a stop raised before that receive
closed them away unreceived, their senders told they went through.

A Location whose receive waits now drains unless what it handed over
showed a far end that keeps it: one that has handed over nothing yet
drains as one whose far end let go does, until a receive finds nothing
and never past `[tuning] receive_drain` from the stop. A stop of a
Location that never received costs one receive's own wait, which bounds
every drain already. The runtime's `receiving::drain` holds the rule once;
its `tests/ledger/drained.rs` fills a backlog and raises the stop before
the Location's first receive.
