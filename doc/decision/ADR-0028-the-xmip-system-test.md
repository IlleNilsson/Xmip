# ADR-0028: The Xmip System Tests and Systems Tests

- Status: Accepted
- Date: 2026-09-05
- Amended: 2026-09-09, decision 3a — a seventh scenario, filing, drives every
  archive technology the way pingpong drives every transport
- Amended: 2026-09-09, decisions 2 and 3a — difficulty: a stress level every
  scenario runs at, an eighth scenario, storm, and nodes that are processes
- Amended: 2026-09-30 — a test run can be hidden, by what it declares
- Amended: 2026-10-13 — the Parties built, and flows named as an ERP's
- Amended: 2026-10-19 — `accept.party` built in the node
- Amended: 2026-10-21 — one file for one computer and for machines of their
  own; a real node is used where its name resolves, built
- Amended: 2026-10-22 — every node at level 1 a process of the assembled
  service, driven; a real node driven through the Parties' far end
- Amended: 2026-11-10 — Core.Demo, the demo readiness check, a third suite
  of Xmip's own
- Amended: 2026-11-11 — the roll carries an operator's orders to the nodes it
  reads, and keeps every table of their snapshots
- Amended: 2026-11-11 — a run that reads every node carries the configured
  flows with real documents, and nothing else
- Amended: 2026-11-12 — a delivery across nodes no longer waits for the
  sending node's scan, measured before and after
- Amended: 2026-11-12 — what a delivery's time is on the sending node, step
  by step, read from the System Tests themselves
- Amended: 2026-11-12 — the claim answered once readable, measured
- Amended: 2026-11-23 — the System Tests and the demo run one fixed
  solution, the plan as processes on one computer; every node of the plan
  is optional
- Amended: 2026-11-23 — the System Tests, local, and the Systems Tests, on
  machines: two suites, Core.System and Core.Systems, everywhere
- Amended: 2026-11-23 — the internal tests by hand: Core.Internal, and both
  of their suites on another computer by -ComputerName
- Amended: 2026-11-25 — the hidden run is deleted
- Amended: 2026-11-25 — three switches, `-Process`, `-VirtualMachine` and
  `-Container`, say where the System Tests, the Systems Tests and the demo
  run, containers not built yet; the System Tests test the internals, the
  Systems Tests how nodes interact
- Amended: 2026-11-25 — `-Container` runs them in containers the run makes,
  one Linux container for every node and far end
- Amended: 2026-11-26 — the Reference Environment, Xmip's one definition of
  an environment
- Amended: 2026-11-28 — the cluster's file names the cluster, and the
  Reference Environment is every test's
- Amended: 2026-12-05 — the demo's Desktop is started as an operator starts
  it, `Start-XmipOperationWeb -Desktop`, and acts over the roll; the
  extension part builds and loads the language server's runtime library
- Related: ADR-0018 (the Service and the Host Services), ADR-0027 (the operator
  boundary), ADR-0010 (contract and transport boundaries), ADR-0025 (when a
  Module loads), ADR-0052 (the views' "show test clusters" box, its
  amendment 2026-09-30, deleted 2026-11-25), ADR-0053 and ADR-0062 (a hidden
  run's declarations and audit records said so from 2026-09-30 to 2026-11-25)

## In brief

- Theme: Operating Xmip
- Subject: The System Tests exercise everything, all the time
- Name: The Xmip System Tests and Systems Tests
- Order: 5
- Concepts: System Tests, Systems Tests, internal tests, exercise, verdict; Development node; simulated node, real node, test level; Parties' far end, placing Locations on nodes; demo readiness check, Core.Demo; Core.Internal, test computer; Cluster's name, declared by its file, the test cluster

**`xmip-test-system-test` exercises Xmip continuously.** It spawns Development
nodes as System Processes on one machine — no virtualization — and drives every
transport and every content contract through them: a Receive Location for each
transport fed with generated Streams for each contract, a Send Location watched
for what arrives, and a **verdict per (transport, contract) pair** — arrived,
routed, delivered, contract held — published as health on its own scope. The
pair that breaks turns red on the same page as everything else, and is named.

It is a **node role, not a test suite**. `NodeRole::Development` already exists
beside Operational, Monitoring and Executing; a System Tests node is a Development
node and the role is the isolation — it never touches a production node.

It is also **the source of real measurement**: Streams in, Journeys through,
Messages out, per stage and per pair, into the snapshot the operator boundary
reads. Until it runs, a throughput card shows a dash.

## Context

ROADMAP section 7 lists contract and conformance tests, failure and recovery
tests, and performance and overload tests, all as things a release does. The
owner's requirement, 2026-09-05, is the same thing running all the time: *[the System
Tests], constantly activating receive locations, monitoring send, for all
transport protocols and content contracts.*

Two facts make it cheap. `xmip-core-transport` already carries http, smtp, tcp,
udp and file as both server and client, so Xmip's own transports are the far
end of every exchange — a Receive Location is fed by an Xmip Send Location and
nothing external is stood up. And `registration.rs` already generates what a
System Process needs, so spawning a node is what the runtime does anyway.

The operator boundary landed the day before this record, with a card per stage
and nothing to count. The System Tests are what counts.

## Decision

### 1. One repository, `xmip-test-system-test`

Operations domain, an operational capability. The name is the owner's and the
proper noun is **Xmip System Tests**, in terminology.md.

**The provider segment is `test`, not `core`** — the owner's call, 2026-09-05,
renamed the same day it was created. `core` is what Xmip is; `test` is what
exercises it, and it is a namespace another provider may join with System Tests
of their own, `xmip-<theirs>-system-test`, under the estate's rules unchanged.
The `xmip.test` root is reserved: there is no `xmip-test` crate, only what sits
beneath it.

### 2. It spawns processes

Nodes, generators and watchers run as System Processes on the machine the
System Tests run on. Nothing is virtualized and nothing is containerized —
process isolation is what the operating system provides, and it is what
Development nodes get. A process that hangs is killed and restarted like any
other Host Service.

### 3. One test, over everything, over time

The **RoundTrip test** is a single integration test whose subject is every
transport the estate declares by every content contract it declares — not a
test per protocol or per contract, but one test across the whole matrix at
once. Its scenario is a round trip: send an actual Stream, catch it, check it
came back whole **and** that the contract holds over what arrived — a pair is
delivered only if both are true, which is the difference between testing a
transport and testing an integration. It runs on a Schedule and never stops;
each round folds into a running tally per pair, so a pair is judged by its
record over time rather than its last round, and one failure among thousands
stays visible until a round passes again. A pair not exercised in the last
window is stale, and the snapshot shows staleness.

The contract axis is real, not a byte comparison: bytes (no structural claim),
text (UTF-8), json (well-formed, via a real parser), xml (well-formed) and html
(markup), each a `Contract` in the estate's own trait so that when the
`xmip-core-message-*` and `xmip-core-contract-*` modules land, the probe
validates against those instead — a move, not a rewrite. A malformed Stream is a
violation, red with the parser's own reason, not a pass.

Named by the owner, 2026-09-05: *the pingpong test, an integration test over
time, for all protocols and contracts.* The scenario drives a small `RoundTrip`
adapter — send a payload, get back what returned or why it could not — and each
transport implements that adapter however its own shape demands, so the scenario
is one thing over all of them and a new transport is a new adapter, not a new
test. File was first — self-contained, no port to coordinate; **tcp, http, smtp,
udp and websocket joined 2026-09-05**, each round-tripping over a real loopback
connection (bind, send from a second thread, receive, compare) and each carrying
both the bytes and text contracts whole. Two needed a transport change first,
both landed the same day: udp gained the bind/receive split so the sender could
learn the bound address, and websocket was built from nothing — a hand-rolled
RFC 6455 handshake (SHA-1 and base64 by hand, to keep `xmip-core-transport`
standard-library only) and framing. **Every transport the estate implements is
now in the matrix.** The transports declared but not yet built join by adding an
adapter, no change to the scenario. Clause 5 governs them all.

### 3a. More than one scenario, and two time limits

2026-09-19, the owner: the old scenario wording is replaced by the test names
everywhere (round-trip, low-latency, heavy-load, retention, filing,
exclusive-claim, daily-backlog).

RoundTrip is the first test, not the only one; each asks a different
question of the same estate over the same adapters, and every roll honors
a wall-clock maximum and a factor on simulated time. What the scenarios are
and how the limits work is the System Tests' own manual,
`test/system-test/README.md`, since 2026-09-12 (ADR-0020 clause 6: a record
decides, a document describes).

### 4. A verdict is health, per stage

Each round is expanded across the message path — **Receive, Process, Send** — so
the verdict is per `(stage, transport, contract)`, scope
`xmip:///<node>/<stage>/<transport>/<contract>`. The stage is the first segment
under the node, so the landing page's Receive/Process/Send cards light up and an
operator drills stage → transport → contract to the failing leaf. Green when the
stage delivered; red when it failed, with the failure as evidence; yellow when
it has failed before and passes now. Receive counts a Stream in, Process a
Journey through, Send a Message out — the three the stage cards count.

### 4a. The world does not run green: injected faults

Loopback never fails, so System Tests of nothing but loopback prove the
transports work and proves nothing about the monitoring. So the System Tests
inject the faults a real integration suffers, on all three stages, of three
transport-and-content kinds an operator triages by: **transport** (reset,
timeout, port in use, lost datagram), **addressing** (unresolved host, no route,
rejected recipient) and **contract** (content that fails its schema). Firing is
deterministic per (stage, pair, round), so a run reproduces and a test can assert
it; rates are low, so the board is mostly green with faults surfacing over time.
`file`'s transport path carries no fault, one transport that stays green.
Identity faults are their own axis — clause 4b.

### 4b. Receive runs the identity pipeline; Send presents identity

A Receive Location does not only receive bytes: it **identifies** who is claimed,
**authenticates** the claim, and **authorizes** what it may do — the invariant
pipeline of ADR-0019, in that order. A Send Location **presents** an identity to
the far end (ADR-0033). The System Tests exercise this by driving the estate's
real gates — `identify_transport`, `authenticate`, `authorize` — with stand-in
implementers over mutual-TLS, so a fault is a genuine `Refusal` or
`Decision::Denied`, not a fabricated string. Each Receive step publishes as a
child scope `.../receive/<transport>/<contract>/{identification,authentication,
authorization}`, and Send as `.../send/<transport>/<contract>/identity`, so an
operator drills past the transport verdict into the identity step that failed.
The pipeline stops at the first failing step; the rest report *not reached*.
Identity faults — a rejected or expired certificate, a Let's Encrypt renewal
pending, a party not permitted — live with the pipeline, not in the transport
fault plan, and `file` is exempt here too. Identity children do not double-count
throughput: a Stream is received once, not once per identity step.

### 5. The far end is Xmip

Wherever a transport has both a server and a client in `xmip-core-transport`,
the System Tests use them as the counterparty. A transport that has only one
side is exercised as far as that side allows and the verdict says so. No
external broker, server or service is a prerequisite for the System Tests to run.

### 6. Measurement comes from it

The System Tests' nodes publish counts per stage into the snapshot. That is
where the numbers on the operator's page come from before any production
traffic exists, and it is how a regression in throughput is seen as a number
rather than felt as a complaint.

## Consequences

- `xmip-test-system-test` is declared in `architecture.toml` and created through
  `Sync-XmipEstate`, from the Rust template, mounted at
  `test/system-test`.
- **Xmip System Tests** is a term in terminology.md.
- Phases four to nine of startup (ADR-0018) — actually starting processes,
  loading Modules, accepting work — are what the System Tests need first and
  do not have. Their first version spawns nodes that plan and validate, which is
  what the runtime can do today, and grow with the runtime.
- The 79 declared, empty technology repositories each get exercised the day
  they gain code. The matrix is the definition of done for a transport.

## Alternatives considered

**Containers or virtual machines per node.** Rejected by the owner: the
System Tests spin processes, and the operating system already isolates them.
Virtualization would add a dependency to the one tool whose job is to have none.

**A test suite run at release.** What ROADMAP section 7 describes. Not rejected
— it still happens — but it finds a regression at release rather than the hour
it landed, and it produces no measurement in between.

**Exercising against external systems.** Real Parties, real brokers. Rejected
as the default: the System Tests have to run on a laptop with no network. Xmip's
own transports are the counterparty, and an external system is an optional
extra target when one is available.

## Provenance

The requirement and the name are the owner's, 2026-09-05: *[the System Tests],
constantly activating receive locations, monitoring send, for all transport
protocols and content contracts*, spinning processes with no virtualization,
called the Xmip System Tests. Clauses 1 to 6 are the assistant's drafting of it,
on the instruction to proceed.

## Amendment, 2026-09-09: difficulty

The owner: *incorporate higher difficulty, stress on all tests; we need about
10–40 processes emulating nodes.*

The stress level, the ceiling every transport declares, the tests at every
level, the half-of-what-is-free budget of 2026-09-11, the far end's move into
the transport under ADR-0051 and the cluster's node processes are decided
here and described in `test/system-test/README.md`, where they moved on
2026-09-12.

The decisions, in one line each: **the level** is one axis, `calm`,
`realistic`, `harsh`, `brutal`, read once, and every scenario takes its
numbers from it; **a ceiling** is a fact about a protocol, written where it
comes from, never set to make a test pass; **the suite** stays minutes, the
brutal runs are what a roll is for; **the budget** is half of what is free of
other work, measured again before every round; **the far end** is the
transport's own; **a node is a process**, and a cluster's nodes are spawned,
merged and restarted by the roll.

2026-09-19, the owner: what the System Tests spawn is a cluster and its nodes;
the word fleet is retired **here**.

Retired from the rig, not from the estate. The assistant wrote the same day
that fleet *"is in no record of the estate's vocabulary"*, and that was
false: ADR-0007's communication domain model opens its Actor hierarchy with
*Fleet owner* → *Ship owner* → *Ship* → *Captain* → *Crew*, and
`runtime-model.md` repeats it as the recursion that lets one architecture
serve a fleet operator and a sensor on a bus. ADR-0019 asks whether a fleet
certificate authenticates a ship. Fleet is the estate's word for a customer
who owns many of a thing.

What was wrong was borrowing it for a group of test node processes, which
is a cluster and was already called one. The owner, noticing the word gone
from the suites: *I used Fleet in an example.* His example stands, in
ADR-0052 and in the System Tests' README; the word keeps its own meaning
everywhere it had one.

## Amendment, 2026-09-19: even clusters are spawned as processes

The owner: *even clusters have to be spawned as processes during tests.*

Decision 2 says the System Tests spawn processes. Until this day the cluster
was not one of them: `xmip-system-test-roll` was both the test and the cluster
— it declared itself at `xmip:///<Cluster>` and spawned the node processes
itself. It is now three deep, and each of the three declares itself
(ADR-0053):

- **the roll is the test.** It chooses the scenarios, sets the stress, runs
  the tests that stay in its own process, judges, draws the board, and
  publishes `<Cluster>-snapshot.xmip` — the one file the prompt, the CLI and
  the GUI read, unchanged in path and in shape.
- **the cluster is a process the roll spawns**, one per roll (this record's
  rule is untouched: a roll is one cluster). It owns the store its nodes
  share, spawns and supervises them, restarts one that hangs, merges what each
  published, adds the rollup at `xmip:///<cluster>/node` that no node can say
  about itself, and publishes all of it to `<Cluster>-cluster.xmip`, which the
  roll merges.
- **the nodes are processes the cluster spawns**, as decision 2 and the
  2026-09-09 amendment already say.

The `stop` file in the shared directory stops the whole tree, and a cluster
stops its own nodes before it goes, however it is ended; `Stop-XmipTest` ends
the tree from the leaves up. Nothing is orphaned: `Get-Process xmip-*` is
empty afterwards.

The details are `test/system-test/README.md`, as 3a says.

## Amendment, 2026-09-19: a real node is used, a simulated one is the fallback

The owner, the same day: *if there are actual DNS names for clusters and
nodes, the test shall use them instead of spawning test processes.*

Spawning is not the point of the System Tests; having something to test against
is. A simulated node exists because there is no real one, and where a real one
exists the rig has no business inventing a second.

- **What is resolved, and only that.** The names the operator already named,
  `-Cluster` and `-Nodes`, through the machine's own resolver. Nothing else,
  and never a name the operator did not type. ADR-0045 clause 1 governs a
  node's own path and forbids resolving a **public** name at runtime; a test
  asking its resolver whether `alpha` is a machine on this network is neither
  the runtime path nor a public name.
- **Resolving is not trusting.** A name that resolves gives an address, and
  the rig still has to find Xmip there: the node must answer and declare
  itself (ADR-0053) and say what it can do (ADR-0056). A name that resolves
  to something that is not an Xmip node is REFUSED by name, not quietly
  replaced with a spawned process — the operator meant that machine.
- **The fallback is today's behavior exactly.** A name that does not resolve
  is a node the rig spawns, as it does now. An estate with no DNS, or a
  machine with no route, behaves as it does today and says so. Offline stays
  the default (ADR-0045).
- **The run says which is which.** `[run]` and the board name, per node,
  whether it is real or simulated, because a green board means two different
  things in the two cases and an operator must never have to guess which.
- **What a real node is not asked to do.** The rig does not spawn, configure
  or stop it; in a real environment an orchestrator owns a node's life, never
  Xmip (ruling 8 of ADR-0052). The rig sends it work and reads what it
  publishes.

Agreed 2026-09-19 and built 2026-10-21 (the amendment of that date). Nothing
resolved on the owner's machine the day it was agreed — `C1`, `R1` and their
kin were checked and there is no search suffix — so the rig's behavior is
unchanged until an estate has names; the environment templates give them
(ADR-0015, amendment 2026-10-21).

## Amendment, 2026-09-19: a run is found by what it declared, not by the file

Two defects, found the same day the cluster became a process of its own.

**What was wrong.** `Get-XmipTestStatus` and `Get-XmipTestNode` judged a
process by the file on disk: the image the operating system reports it running
had to be the System Tests binary under `test/system-test/target/debug`, and a
process that failed that test was dropped without a word. The owner rebuilt the
System Tests while his roll was rolling. Twenty-one processes — a roll, its
cluster and its nodes — went on running, and every cmdlet meant to manage
them answered with nothing. `Get-XmipProcess` found all twenty-one, because it
asks what each process declared of itself (ADR-0053) rather than what is on
disk.

**What it cost.** `Stop-XmipTest` reads the same lookup, so the roll could not
be stopped by its own cmdlet: the nodes had to be killed by pid. Reproduced on
cluster Y1 the same day — with the binaries replaced underneath it,
`Get-XmipTestNode` gave every node an empty `Parent`, `Get-XmipTestStatus` gave
the run an empty `Nodes`, and `Stop-XmipTest -Cluster Y1` stopped the cluster
and the roll and left three orphaned node processes behind. **A process Xmip
started and cannot find is a process Xmip cannot stop.**

**What now holds.**

- **The declaration is the truth, the name is the rule.** A process is looked
  up by the binary it declared it started from (ADR-0053 carries it), then by
  the image this machine reports, then by its name — and every System Process
  Xmip owns is named `xmip-<what>` and nothing else is. A running process is
  never dropped because the file it came from was rebuilt, renamed, moved or
  deleted under it.
- **A disagreement is said in words** (ADR-0055). Where the image is not the
  binary expected, the cmdlet warns, naming the pid, the image and the file,
  and lists the process anyway. Silence is what made this invisible.
- **A parent is named by its pid.** This machine names a parent process after
  the image file's *current* name, so renaming the binaries renamed every
  parent and no node belonged to a roll any more. Parentage is now resolved
  through the pid and the declaration, never through the file.
- **A process that declared itself is found even when this machine no longer
  calls it by that name**, and that, too, is said.

The lookup lives in `Xmip/Get-XmipSystemTestProcess.ps1`; it moved out of
`Xmip/Start-XmipTest.ps1` with this change. `test/XmipTest.Test.ps1` holds the
tests, over the judgment itself rather than over a running binary — the suite
still starts nothing.

The other defect of that day, a history file that had never held a point, is
ADR-0029's: the rule it broke is what a history point is, not what the
System Tests spawn. It is recorded there.

## Amendment, 2026-09-23: the System Tests are core's, and says so

The owner, reading the estate map: *there is no room for 3rd parties there is
test/system-test. It should be test/core/system-test so there is room for
test/3rd party/system-test. Corresponding repos would be
xmip-core-test-system-test and xmip-<3rd party>-test-system-test.*

He is right, and the reason is in the name. A repository is
`xmip-<provider>-<module>` (repository-model.md, section 2), so
`xmip-test-system-test` read as *provider `test`, module `system-test`* — and
the manifest said as much, calling `test` a provider namespace others may
join. But that left a second provider only the provider's own slot to take:
`xmip-<provider>-system-test` claims a module named system-test rather than saying
is test scaffolding, and the path `test/system-test` had no room at all.

- **`test` is the kind of work, not the provider.** The repository is
  `xmip-core-test-system-test`, declared at `xmip.core.test.system-test`,
  mounted at `test/core/system-test`. A second provider's is
  `xmip-<theirs>-test-system-test` at `test/<theirs>/system-test`, declared the
  same way under their own provider, and every rule here applies to it
  unchanged.
- **Core's own paths do not move.** A path without a provider in it means
  core, so `module/capability/transport` stays as it is; a provider other
  than core mounts under a subtree of its own. The rule is written down now
  rather than invented when the first third-party module arrives.
- **The rename kept its history.** GitHub redirects the old name, the
  submodule moved with `git mv`, and the crate is `xmip-core-test-system-test`.
  Clause 1 above still holds: one repository, optional, ADR-0036.

## Amendment, 2026-09-24: the System Tests stay at test/core/system-test

For a day the System Tests were moved to `module/core/test/system-test`, on a
reading of the owner's *provider before purpose* as putting everything a
provider ships under `module/`. The owner, 2026-09-24, asked where it belongs,
and answered: `test/core/system-test`, as placed above. A second provider's is
`test/<theirs>/system-test`.

The second bullet above no longer holds, for a different reason. Core's modules
did move: the owner's rule of 2026-09-23 is that what starts a node mounts with
no provider — `module/foundation/…`, `module/platform/…` — and everything else
with its provider first, `module/core/capability/transport`. ADR-0016,
amendment 2026-09-23, corrected 2026-09-24.

## Amendment, 2026-09-30: a test run can be hidden, by what it declares

The owner, 2026-09-29: *If you need a cluster for test purposes that is fine,
call it CT. When tests are run it's got to be hidable. Like when tests are run
include a checkbox if CT cluster should be shown or not in the operation
tools.*

The name is the owner's advice to whoever tests beside him; what hides the
cluster is not. Nothing at runtime reads meaning from a name (ADR-0053; the
owner's rule, capability not name), so a cluster called CT is shown like any
other, and a run is hidden because it said so when it was started.

- **The declaration.** `Start-XmipTest -Hidden` declares the run hidden. It
  belongs to the System Tests alone, as `-Cluster` does. The run record says
  `hidden = true`; `XMIP_SYSTEM_TEST_HIDDEN` tells the roll, whose cluster and
  nodes inherit it; the roll's `[run]` table says `hidden = true`
  (`observe::Run::hidden`, crossing section 8's head as `hidden`); the roll,
  its cluster and every node add `hidden = "true"` to their process
  declarations (ADR-0053 clause 3) and say it on every audit record they
  make (`ProgramAudit::hide`, beside `locate`; ADR-0062 clause 5). A run
  started without it declares nothing and is shown.
- **The rule, once.** Whether something a run made is shown is
  `observe::run::shown`: always where the run declared nothing, and where it
  declared itself hidden only when the reader asks to include what is
  hidden. The audit capability's query applies it to records (`hidden`,
  `include` or `exclude`); the runtime forwards it as `xmip_run_shown_v1`
  (`xmip_operate.h` section 7), `RuntimeRules.Shown` binds it, and
  `Xmip.Surface`'s `ClusterSurfaces`, `Get-XmipTestStatus` and
  `Stop-XmipTest` call that.
- **Hidden by default, everywhere.** `Get-XmipTestStatus` lists a hidden run
  only with `-IncludeHidden`, so `Get-XmipTestStatus | Start-XmipOperationWeb`
  never follows one unasked, the prompt never follows one, and a plain
  `Stop-XmipTest` leaves it running; `Stop-XmipTest -Cluster CT
  -IncludeHidden` or `-Id` stops it. `Get-XmipAudit -IncludeHidden` and
  `xmip-cli audit --include-hidden` read its records. The views are ADR-0052's
  amendment of the same date.
- **How the assistant's test cluster is started, always:**
  `Start-XmipTest -Suite Core.System -Cluster CT -Test RoundTrip
  -Nodes R1, P1, S1 -NodeCapability @{ R1 = 'receive'; P1 = 'process'; S1 =
  'send' } -Hidden`, and stopped with `Stop-XmipTest -Cluster CT
  -IncludeHidden`.

`test/HiddenRun.Test.ps1` holds the tooling's side: the declaration reaches
the roll, a hidden run is listed only when asked, and a run called CT that
declared nothing is listed like any other.

Provenance: the requirement, CT and the checkbox are the owner's, quoted
above. Hiding by declaration rather than by name is the lead's ruling under
the owner's standing rule; the word `-Hidden`, `-IncludeHidden`, the fields
and the default of hidden everywhere are the assistant's drafting, for the
owner to overrule.

## Amendment, 2026-10-06: Parties, good and bad days, and a fault every 50 seconds

The owner, 2026-10-06, on the word (there are providers and Parties, and
nothing else) and on the tests: *we are missing parties in the tests. The
tests need to cover possible scenarios and also look real*; on the scenarios
first proposed —
one Party that only fails, another always refused: *that is a bad scenario
you painted. All parties have mostly good communication there are good and
bad days over parties, transports and streams*; and: *The Monitoring &
Topology view, during tests has to show that everything is at some time.
Have a time span filter of 1 minute and inject faults every 50 seconds
would work. Then one could pause, expand the time span to investigate the
historical errors.*

- **Several Parties, each on several transports and streams, both
  directions.** No Party is the failing one: every Party communicates well
  most of the time.
- **A fault every 50 seconds**, moving across Parties, transports and
  streams — one Party's transport on one turn, another's stream on the
  next — so within any one minute the board shows trouble somewhere and,
  between faults, everything green. Clause 4a's kinds of fault and its
  determinism stand; the cadence and the spread are new.
- What an operator does with it is ADR-0052's amendment of the same date:
  a one-minute span, paused and widened to investigate. Not built.

## Amendment, 2026-10-13: the Parties built, and flows named as an ERP's

The owner, 2026-10-13, watching his System Tests run: *You have not
Implemented more Parties than Party-X. It is better, but not good enough.*
Of its Locations and Ports, one Application named after the test: *just do
not make sense*, and, asked whether to name them as an ERP's documents:
*Yes, use ERP names.* And of a name that carried its protocol: *The
protocol shall not be in the Send or Receive Port, Location. That is
inferred information, which one should see in the operation tools.*

The amendment of 2026-10-06 is built:

- **The Parties are configuration.** The System Tests'
  `configuration/Xmip-reference-environment.xmip` declares them as `[[parties]]`, each with `name` and `identities`, in the
  shape `runtime-model.md` gives (ADR-0031, amendment 2026-10-01) —
  `Party-A` to `Party-E` as shipped, renamed there. The parse is placed once,
  in `xmip-core-configure` (`configure::party`; the node document's
  `parties`), which open problem 33 named as missing: a Party without a
  name or an identity, a name twice, or an identity two Parties hold is a
  problem every node's binding reports. The cluster designer has a Party
  view (`configure::views`). Nothing in the System Tests' code or tests names
  a Party; a test reads them from the file.
- **Several Parties, each on several transports and streams, both
  directions** (`src/parties.rs`): the Party at a transport's place in the
  list sends into its Receive Locations and the next Party is delivered to
  over its Send Locations, so every Party sends and receives, over
  different transports, and every stream of a transport is its Party's.
  The identity pipeline runs per Party: the arrival claims the Party's
  certificate subject, the Receive Location accepts that Party alone and
  resolves the claim through every Party's identities, and a Send Location
  presents the same; another Party's subject is refused at authentication.
- **The fault every 50 seconds** (`src/rotation.rs`): each turn of fifty
  wall-clock seconds strikes one target for its first ten — one Party's
  transport on one turn, one stream of the next Party's on the next — round
  the Parties in order, alternating the side they send into with the side
  delivered to, with clause 4a's transport, addressing and contract faults.
  The turn is the clock's, so every node of a run agrees on it, and its
  target the turn's alone. At `realistic` nothing else is injected, so
  between faults the board is green; `harsh` and `brutal` add the realistic
  table scaled as before; `calm` injects nothing. `file` carries no fault
  at any level, as before.
- **Drawn and named per Party.** `observe::topology::party::draw` takes the
  Parties and, for each, the transports it is reached over on each side; a
  link counts what its stage counted over the Party's transports and its
  mood is the worst of the Party's endpoints. The System Tests' ledger counts
  per stage and transport, `<node>/<stage>/<transport>`, which a stage's
  figure sums. A running node still draws `any-party` over every endpoint:
  no Location says which Party it serves until `accept.party` is read. The
  roll's first lines and its `start` record name the Parties.
- **Flows named as an ERP's.** Two Xmip Applications, *Order to cash* and
  *Procure to pay*: sales orders, purchase order responses, goods receipts,
  inventory reports and remittance advices received from Parties; order
  responses, despatch advices, invoices — a second Send Location for
  failover — purchase orders, item master and payments sent to them. Their
  Subscriptions together pick up every content contract once. A name says
  the document and the Party, never the transport: that is each Location's
  configuration, and the operation tools show it — the Topology draws an
  endpoint per transport beneath each stage. The bindings are written from
  the sections, so no Location, Port or Subscription is named in code.

- **The drop box: many files, one winner each** (`src/drop_box.rs`). The
  owner, the same day: *induce multiple files for FILE and (S)FTP(S) so I
  can see that it holds up*, and *only one Rn should win.* Each Party has
  one directory per protocol, shared by every receiving node: its own file
  Receive Location under the cluster's shared directory, and an FTP, an
  FTPS and an SFTP server of its own that the roll stands up for the whole
  roll (`src/drop_box/far_ends.rs`) — Xmip's own server sides, each serving
  every receiving node at once (`transport::concurrent`), FTPS over Xmip's
  TLS with a certificate from the estate's own self-signed source — and
  whose addresses it writes beside the drop box. The roll drops a burst of
  eight files for each Party over each protocol through that transport's
  send: every round over file, every fifth over the servers, whose every
  FTP transfer and listing is a data connection and a local port of its
  own. Every node that declared receive reads every Party's directories
  through the same transports' receive — FTP and FTPS every second round —
  whose claim is the file family's turn and rename (ADR-0024, amendments
  2026-09-26 and 2026-10-13), so whichever node's rename succeeds has the
  file. The winner accepts and signs it; each node counts what it took at
  `<node>/drop-box/<protocol>/<party>`, so the board shows the split
  between the receiving nodes Location by Location; and the roll judges
  every file ten seconds after it was dropped, saying per protocol at
  `<root>/drop-box/<protocol>` and in its `stop` record either *every file
  taken by exactly one receiving node*, with the split, or each file taken
  twice and by whom and each never taken.

This supersedes ADR-0052's amendment of 2026-09-29 where it says a
System Tests cluster has one Party, `party-x`.

Proved by `configure`'s `party.rs`, `section.rs` and `views.rs`, `observe`'s
`topology/party.rs`, and the System Tests' `parties.rs`, `rotation.rs`,
`identity.rs`, `subscribing.rs`, `topology.rs`, `run.rs`, `drop_box.rs` and
`drop_box/judged.rs`.

Not built: the Receive Location's `accept.party`, so a Location named for a
Party is not yet held to it, and the `[run]` table carries no Parties.

Provenance: the owner's words above. The spread by place, the turn of ten
seconds in fifty, the alternation of sides and kinds, the ERP flows'
document names and which contract family each Subscription takes, and the
problems the Parties' parse reports are the assistant's drafting, for the
owner to overrule.

## Amendment, 2026-10-13: the build runs detached

The owner, 2026-10-13, of `Start-XmipTest` holding his console during the
first build of a roll: the build runs detached too. `Start-XmipTest` built
the roll, cluster and node binaries in the console before it spawned
anything, and a first build took minutes; the roll itself has run detached
from the start, and the estate's Pester suite since 2026-09-25.

- **`Start-XmipTest` returns at once.** It still refuses in the console,
  before anything starts — a choice it cannot run, and a cluster already
  rolling or still building — and writes the run's cluster file there. The
  build and the roll's spawn then run in a pwsh of their own
  (`Start-XmipSystemTestBuild`), which spawns the roll once cargo has
  finished (`Start-XmipSystemTestRollProcess`) and writes its run record as
  before.
- **Building is the run's state.** The build writes a record,
  `build-<start time>.toml`, beside the rolls' records, and its output to
  `build-<start time>.log`. `Get-XmipTestStatus` lists it as kind `build`,
  state `building`, with how many crates cargo has compiled and the last of
  them — cargo prints no total when its output is not a terminal, so the
  progress is counted, not estimated — until the roll is spawned and listed
  in its place.
- **A failed build says why.** It is listed `FAILED`, the reason cargo's
  first error, or that its pwsh was stopped or died, until that cluster is
  started again.
- **`Stop-XmipTest` stops a build** as it stops an estate run: the pwsh and
  everything beneath it, cargo and the compilers, then the record.

`Start-XmipTestNode` still builds the node in the console: the owner's words
were about `Start-XmipTest`. A first `Write-XmipAudit` in a session still
holds the console for the operator module's `dotnet build`, seconds rather
than minutes; that is not this amendment's.

Proved by `test/SystemTestBuild.Test.ps1`.

Provenance: the owner's words above. The record's shape, the counted
progress and the refusal of a second start while building are the
assistant's drafting, for the owner to overrule.

## Amendment, 2026-10-19: `accept.party` is built

What the amendment of 2026-10-13 left unbuilt, a Receive Location held to
the Parties it names, is built in the node (ADR-0019, amendment
2026-10-19). The System Tests' gates count a Party's identifier and resolve
a claim as a node does, through `configure::party::id` and
`configure::party::place_holding`, rather than each its own copy. The
`[run]` table carries no Parties still.

## Amendment, 2026-10-20: the Parties carry their ids and their identities' mechanism and purpose

Each of the System Tests' `[[parties]]` is written with its `id`, a UUIDv7
minted once with it, and each identity as `{ mechanism = "mutual-tls",
purpose = "receive", value = "CN=…" }` (the owner, 2026-10-19; ADR-0019,
amendment 2026-10-20). The gates resolve a claim through
`configure::party::place_holding` by mechanism and purpose and know a
Party by the id it is written with (`Parties::id`), as a node does;
`configure::party::id`, the place counted from one, is deleted.

## Amendment, 2026-10-21: one file for one computer and for machines of their own

The owner, 2026-10-21: *one TOML file that can be run for tests regardless
of node faking or actual nodes.* The System Tests' own cluster file,
`configuration/Xmip-reference-environment.xmip`, is that file. At test level 1, one computer,
its nodes are processes the System Tests spawn; at test level 2 the same file's
nodes run as `xmip-service` on machines of their own — the Hyper-V
example's XMIP-APP01 to XMIP-APP03 (Windows Server 2025), XMIP-IN01 and
XMIP-OUT01 (AlmaLinux 10) — and the same scenarios run at both levels. A
test level says where the nodes run; it is never the identity mechanism
`circumstance` (ADR-0050), which says how a file's arrival is identified.

**What the file says, and what it leaves to the environment.** It says
what the cluster is: its nodes and their roles — the test cluster's nine,
R1, R2, P1, S1, S2, L1, O1, D1 and D2, the owner's names — where each that
declares no Storage role reaches Xmip Storage, by name
(`[nodes.<name>.storage] nodes = ["D1:7443", "D2:7443"]`), where every node
is operated from (`[operate]`: the wildcard address on the operate plane's
port, its certificate, key and anchors by paths relative to the node's
configuration), its Parties and its Xmip Applications. It says nothing of
where it runs. What assumed one computer was moved out of it, or never
written into it:

- **The cluster's name.** The run names it, `-Cluster`; on machines the
  environment does, `xmip-service --install --cluster` and `--slice
  --cluster`. The file names none, and the one slicing gives the
  environment's name where the file says none and refuses a file naming
  another (`configure::slice_named`, `configure::cluster::cluster_name`).
- **The bindings and their addresses.** The run's own directories at level
  1, written by the node that declared process as it starts
  (`src/subscribing/configured.rs`, which slices through `slice_named`
  too), never the file's.
- **Paths.** Relative to the node's configuration file, so `tls/node.pem`
  is wherever the environment put that node's certificate.
- **How a node finds another.** By its name and the cluster's own
  declarations — `D1:7443` is the node D1, resolved as every name is —
  never by "it is on this machine".

What still assumes one computer is the simulation's own, and a real node is
never asked to share it: the shared directory its simulated nodes hand
pairs on through, their beats, their orders and each one's embedded store
beneath it.

**The run's nodes are the file's.** `Start-XmipTest` without `-Nodes`
spawns every node the System Tests' file declares, with the roles it
declares, where the test cluster's `test/cluster.xmip` was taken before; with
`-Nodes`, a node `-NodeRole` says nothing of takes the roles the file
declares for it. The run's cluster file is still written from what was
typed (`Write-XmipTestCluster`, `Read-XmipSystemTestCluster`,
`Join-XmipNodeRole`). `test/cluster.xmip` stays the estate's tests' cluster.

**A real node is used when its name resolves** — the amendment of
2026-09-19, built (`src/real.rs`).

- **Only the names typed.** `-Cluster`, and the nodes `-Nodes` named, which
  `Start-XmipTest` hands the roll as `XMIP_SYSTEM_TEST_NAMED`; an omitted
  `-Nodes` takes the file's nodes, names nobody typed, and resolves none.
  Each is resolved by this machine's resolver at the port the file says
  that node is operated on.
- **One that does not resolve is spawned**, exactly as before.
- **One that resolves must answer and declare itself**: over its operate
  listener, inside Xmip's mutual TLS, asked with the tester's operator
  certificate — `Start-XmipTest -Certificate <folder>`,
  `XMIP_SYSTEM_TEST_CERTIFICATE`, holding `operator.pem`, `operator.key` and
  `anchors.pem` from the cluster's own authority — its publication's scope
  must be `xmip:///<cluster>/node/<name>` and it must say what it can do,
  its `<node>/capability` record, whose roles it then runs by in the run.
  Anything else — no certificate to ask with, no answer, another node,
  nothing said of what it can do — is REFUSED, naming the name, the address
  and what was wrong, and nothing is spawned. A resolving cluster name must
  answer as a node of that cluster.
- **The run says which is which.** `[run]` names the real nodes in `real`
  (`observe::Run::real`, a fifth list crossing section 8's head as
  `XMIP_RUN_REAL`, read by `RunHeader.RealNodes`, whose line adds *real
  R1, the rest simulated* where R1 is real); every other node of `nodes` is
  simulated.
  The roll's first lines and its live board name each real node and where it
  answered, its `start` record says them, `Get-XmipTestStatus` carries
  them as `RealNodes` and shows them as `Real`.
- **What the rig does with a real node.** It reads what the node publishes,
  every round, over the operate listener, into the run's snapshot, and
  records at `<node>/reached` that it answered, or that it did not and why.
  It never spawns, configures or stops one (ADR-0052, ruling 8): the
  cluster process is given only the simulated nodes, and `Stop-XmipTest`
  reaches nothing on another machine.

**Sending a real node work** is the amendment of 2026-10-22: Xmip Storage is
reached over the wire in the assembled service, every node of the file
starts on a machine of its own, and the rig drives the nodes through their
Receive Locations.

The environment templates that put the file's nodes on machines are
ADR-0015's amendment of the same date.

Provenance: the owner's words above. Declaring the nine nodes in the file,
the five the example puts on machines, `-Certificate` and its files,
`XMIP_SYSTEM_TEST_NAMED`, `<node>/reached`, and observing rather than driving
a real node until Storage is assembled are the assistant's drafting, for the
owner to overrule.

## Amendment, 2026-10-22: at level 1 every node is a process of the assembled service, and the rig drives them

The task given 2026-10-22: the full System Tests run with every node a
process, R, S, P and L reaching D1 and D2 over the wire, over a real
loopback connection, through the same code as on a machine; and the
System Tests driving real nodes, the rig sending them work through their
Receive Locations, where they observed them.

**Every node of the run that is not real is started as `xmip-service`**
where the run is given one (`XMIP_SYSTEM_TEST_SERVICE`) and one of those
nodes declares the Storage role, which the rest reach — every node of the
file, where `-Nodes` is left out — and simulated where not
(`src/served.rs`). `Start-XmipTest` builds it as the
`personal-computer` site builds it — every stage, Xmip Storage and the file
transport — in a build directory of its own,
`.local-work/system-test/service/target`, since one shared with the
System Tests' build left rustc finding two builds of one estate crate, and
keeps it at `.local-work/system-test/service/<cluster>`, so a later build
never changes what a running roll's nodes run; the System Tests
itself and the service are built against the estate as it is on disk, every
estate crate patched to its working tree as a landing verifies
(`New-XmipLocalPatch`). The run is the nodes' environment and gives each
what an environment gives a machine's node, the file unchanged:

- its slice of the System Tests' cluster file under the run's cluster name,
  in a folder of its own beneath the run's directory, its data beside it;
- its certificate, key and anchors from an authority of the run's own
  (`provision::node`, for its name, `127.0.0.1` and `localhost`), which it
  presents on its operate listener and to the Storage nodes;
- each plane an address on loopback where a machine's node has the
  machine's: its operate listener on a port of its own, its local endpoint
  `xmip-<cluster>-<node>`, and a Storage node's Storage listener on a port
  of its own — the name of each Storage node in `[storage] nodes` resolved
  to the address it serves at, as a machine's resolver resolves `D1`;
- the bindings that place the file's Applications on the run's nodes:
  each Receive Location a file Location over a drop folder of the run's,
  accepting the folder's circumstance, on the next receiving or executing
  node; each Send Port a file Send Location over a folder of the run's, on
  the next sending or executing node (`configure::placed` since the
  amendment below, which the simulated nodes' process stage writes its
  bindings through too).

The Storage nodes start first, the rest once those accept work; every node
that keeps no Storage reaches them over Xmip's mutual TLS, the primary
asked and its standby passed over. The rig reads each one's publication at
its local endpoint, which the operating system proves the rig to, as a real
node's (`<node>/reached`, `[run] real`), and stops them by ending their
input — the stop a node a test started takes (ADR-0018, amendment of this
date) — those keeping no Storage first, each waited for to drain, one that
does not killed. A roll killed ends their input with it.

**The rig drives them: Carried** (`src/carried.rs`). Each round it drops a
file into each bound drop folder, written beside it and renamed in, the
next of the System Tests' twenty content contracts each time, named
`<contract>-<number>` (`Contract::file_name`). The cluster file's
Subscriptions route by that name — `file.name like '<contract>-%'`, what a
file Receive Location gives every Message it takes — where they read
`MessageType`, which nothing in the assembled service promotes; the
simulated process stage promotes `file.name` the same way. The file arrives
in its Send Port's folder under its name, from a sending node that took its
Journey from Xmip Storage. `<cluster>/carried` is Fine while every file
dropped arrived or is younger than five seconds, Stressed while one is
overdue, Done once one is lost — a minute — or could not be dropped, and
says how long a file took from its drop to its arrival, the fastest and the
median; the Send Ports' folders are watched, never looked in on a timer. As
the run ends it waits, for at most that minute, for every file dropped to
arrive, and its stop record says how many were carried.

**What a run of real nodes leaves out**: the scenarios a simulated node
carries — the relayed round trip, the drop box, the exclusive claim, the
daily backlog — have no node to run on, and the roll runs the round trip in
its own process, as when no node serves a stage. A node on a machine of its
own is driven through the Receive Locations its environment binds on the
Parties' far end (the amendment below).

Provenance: the task's words above. Starting every node as the service by
default, the `personal-computer` build, routing by the file's name, ending
the input to stop a node, the folders, the bounds and `<cluster>/carried`
are the assistant's drafting, for the owner to overrule.

## Amendment, 2026-10-22: a real node is driven through the Parties' far end

The owner, 2026-10-22: *I'm so eager to try it out, I want to see the
monitoring, how it works. Deploying to VMs, checking it out on a phone.* The
environment templates put the file's nodes on machines and bound none of
their Locations, so the rig read real nodes and could not drive them.

**The far end is Xmip** (clause 5), on machines too. A Receive Location on
a machine of its own that read a folder there could be reached from the
host only through a server of the machine's — a file share, an SSH server —
which clause 5 rules out as a prerequisite. So the rig is the Parties'
server, as a trading Party's own SFTP server is: it serves SFTP on the host,
port 7422 on every address (`configure::placed::FAR_END_PORT`), with Xmip's
own server, one directory to a user (`transport_sftp::serving_each`), and
each real node fetches from it and puts on it with Xmip's own client
(`xmip-core-transport-sftp`, which the `personal-computer` site now links).
The machines open no port for it; the host lets them in on 7422, an
elevated step of the owner's (`deploy/dsc/msdsc/environment/README.md`).

**One placement, placed once** (`configure::placed`): each Application's
Receive Locations go round robin, in the file's order, over the nodes
present declaring `receiving` or `executing`, its Send Ports over those
declaring `sending` or `executing`. The System Tests' `bindings.rs` and its
own placement are deleted; the nodes it starts on one computer, its
simulated process stage and the environment all place by it.

- **The environment binds** through the slice: `xmip-service --slice
  --cluster C1 --node R1 --bind 10.77.0.1 --nodes R1,S1,P1,L1,D1` places
  every Location over the environment's nodes on the far end at the host,
  each Receive Location a user of its own named for it, accepting the
  circumstance of what it fetches, each Send Port a user of its own. The
  far end's address is the environment's, written once in each template
  set (`farEnd` in the DSC parameters, `xmip_far_end` in the inventory);
  the nodes are the environment's mapping, never written again
  (`objectKeys` of the DSC parameters' `nodes`, the inventory's
  `xmip_nodes` group). `xmip-service --listening` says no port for a
  Location whose technology goes to look (`LinkedTransport::waits`, from
  the technology's own `transport::Waiting`), so a machine's firewall
  opens nothing for the far end.
- **The rig drives** (`src/far_end.rs`): where a typed name is real, it
  places the file's Locations over the real nodes by the same rule, serves
  each one's user directory, drops each round's file into the Receive
  Locations' and is told by the far end of each file a Send Location
  finished writing — never looking on a timer — and `<cluster>/carried`
  judges as at level 1. A run with real nodes starts no node as
  `xmip-service` beside them; the rest are simulated. The real nodes typed
  must be the environment's, or the two place differently.
- **A file keeps its name both ways over SFTP**: an SFTP arrival carries
  `file.name`, and an SFTP send names its file as the file family does,
  the naming placed once in the transport capability
  (`transport::file_name`), where the file transport kept its own.

Which Receive Location takes which file is the race among the Locations,
as each drops into its own directory in turn; the Subscriptions route by
`file.name` whichever took it.

What is not proven here: nothing is applied to a machine. The templates are
validated by DSC and Ansible without applying them, and the far end and the
bound slices by the tests (`test/MsdscEnvironment.Test.ps1`, the root's
`cargo test --test deploy`, configure's and sftp's own). Until the owner
decides how the Windows machines get the package — WiX 7's license, or the
portable archive — and while no `.rpm` is built, no node reaches a machine.

Provenance: the owner's words above. Serving the far end from the rig,
SFTP, the port, one user to a Location, `--bind` and `--nodes`, and
placing in configure are the assistant's drafting, for the owner to
overrule.

## Amendment, 2026-10-27: the nodes a run starts are issued under the System Tests' one authority

**Amends the amendment of 2026-10-22, *at level 1 every node is a process of
the assembled service*, where each run made an authority of its own.** That
authority lived in the run's base under the temporary directory and went
with the run, so a phone given an operator certificate, or a browser told
to trust the anchor, had to be given them again at every restart. The
coordinator, preparing the owner's demo of the four operator surfaces,
2026-10-27: *served nodes take the persistent [System Tests] authority
(.local-work/system-test/authority) instead of a per-run one, so a
provisioned phone and a trusted browser survive a restart.*

- **One authority for the System Tests**: `environment::authority`, the
  `authority` folder of the area a roll publishes in — the one
  `Get-XmipSystemTestLayout` names, which the web host is served under and a
  tester's operator certificate is signed by. Each node a run starts gets a
  fresh certificate under it, as before. `Start-XmipTest` makes the
  authority where none is kept, through `Initialize-XmipSystemTestAuthority`,
  before the run starts a node; that function alone names it, and the run
  reads the name from the authority's certificate, so the name is written
  once (the coordinator, the same day: *no second copy*).
- **It outlives the run.** The run's base still goes with the run; the
  authority is outside it. Its makers may race — two clusters' first runs,
  a run and a web host — and keep one pair (ADR-0034, amendment of this
  date).

Proved by `served::given`'s test: two runs' nodes hold the same anchor, the
System Tests' authority.

## Amendment, 2026-11-10: Core.Demo, the demo readiness check

The coordinator, preparing the owner's demo of 2026-12-18, 2026-11-10: the
demo runs from `main` (the owner, 2026-11-13: *The demo branch can be merged
to main and we can continue on the main branch*), so a check proves a tree
demo-ready: it builds what the demo runs, runs it, says each part passed or
failed in words with the reason, and stops everything it started. It is a third suite of Xmip's
own beside `Core.System` and `Core.Estate`, not a cmdlet of its own (the
owner: as few cmdlets as possible; a new act on a known noun is a
parameter).

- **`Start-XmipTest -Suite Core.Demo -Stress Realistic -Tester <person>`**
  (as the amendment of 2026-12-05 corrects it) starts it, detached in a
  pwsh of its own as the estate's suite runs (`Start-XmipDetachedShell`,
  now the one launch of all three), its record `demo-<start time>.toml` and
  its log under `.local-work/demo`. It takes `-Stress` and `-Tester`, its
  own, and at most one of `-Process`, `-VirtualMachine` and `-Container`,
  the rolls' (the amendment of 2026-11-25); an omitted `-Stress` is
  `Realistic`, the stress the demo runs at, and never the System Tests'
  hardest, which is the rule for a roll asked for by itself (ADR-0059).
  Refused before anything starts: a switch it does not take; a run of the
  check still running, since two would share one web address and one
  desktop app's folder and `gui.toml`; and a cluster that rolls or builds
  already (`Get-XmipClusterRunning`, the one answer the System Tests' own
  refusal of a second roll gives too), since a roll the check did not start
  was built from some other tree, at some other stress, and proves nothing
  of this one. Each of Xmip's suites refuses a switch another of them owns —
  *-Tester belong to Core.Demo, not Core.Estate* (`Get-XmipSuiteSwitchRefusal`).
- **Started by its name alone.** A pattern never selects it — `-Suite *`,
  `-Suite Core.*` and `Get-XmipTestResult -Suite *` mean what they meant
  before it came — because it builds and opens the desktop app, holds the web
  host's address and rolls a cluster of its own; the suite carries that as
  a capability, `ByName`, never read from its name (`Get-XmipNamedTestSuite`).
- **The parts**, in order, each OK, FAILED or SKIPPED with the reason:
  1. *roll* — the cluster rolled as `Start-XmipTest -Suite Core.System`
     rolls it, from this tree, at the run's stress; the pids of its build and
     its roll are recorded as they appear. The build is load and is waited
     for until it ends. From the roll's spawn its snapshot must be published
     within the bound a fresh roll has for its first round, ten minutes
     (`Wait-XmipSnapshot -Since`), and every node its run record declares
     must then run; the seconds from the spawn to the snapshot are said.
  2. *web* — `Start-XmipOperationWeb` over that snapshot with `-Tester`; its
     address answers https, its certificate reaching the anchor the host
     was given, which must be the System Tests' authority's. The probe stands
     where a browser stands and reaches the host through .NET's TLS client:
     the runtime's TLS is the host's side (`xmip_operate.h` section 21), no
     TLS client of Xmip's reaches the tooling, and a browser's TLS is never
     Xmip's. It trusts the System Tests' anchor alone, no operating system's
     store (ADR-0063), and presents no certificate.
  3. *desktop* — `dotnet build` of `Xmip.Operations` for
     `net11.0-windows10.0.19041.0`, the program taken from the one line
     `-getProperty:TargetPath` says that is a rooted path to a `.dll` that
     is there, whatever warning or notice comes with it; the deployed
     `gui.toml` beside its executable, never the source, rewritten through
     the TOML reader's own pair (`ConvertTo-XmipTomlTable`) to
     `Surface = "snapshot"` and `Snapshot =` the roll's; the app started and
     up for a minute. (Since the amendment of 2026-12-05 all of this is
     `Start-XmipOperationWeb -Desktop`'s, the operator's own start, and the
     deployed `gui.toml` names the roll's snapshot as its one cluster and
     the System Tests' tester directory.) **Only that it stays up was proved** (until the amendment
     of 2026-11-21, which proves what it opened): the app records
     no surface or snapshot it opened — its process declaration names the
     runtime library and its audit its start — and with a path it cannot
     read it says so on its page and stays up, so its reason says it stayed
     up and that the read is not proved. Proving the read needs the app to
     declare what it opened, a change to `module/core/operation/gui` left
     open.
  4. *extension* — `Build-XmipService -Extension VsCode` writes the VSIX;
     `xmip-lsp` is built by cargo in the extension's crate through the one
     patched build the System Tests' binaries are built by
     (`Invoke-XmipPatchedBuild`: every estate crate patched to its working
     tree; ADR-0021, amendment 2026-11-19, ended its clearing of a shared
     build directory's unhashed libraries), found where cargo says it
     wrote it, started over stdio, asked `initialize`, answering with its capabilities, then shut down and told
     to exit. (The build is `Invoke-XmipCargoBuild`'s, in the estate's one
     workspace, since the amendment of 2026-11-20; since the amendment of
     2026-12-05 the part also builds the runtime library `xmip-lsp` loads
     and proves it loads it.)
  5. *stop* — what the run started and nothing else, each only where it is
     still what the run started: its roll by `Stop-XmipTest`, where a pid
     recorded for it still rolls or builds as that cluster, never another
     roll of the name; the web host by `Stop-XmipOperationWeb`, where
     `Get-XmipOperationWeb` lists it; the desktop app where its pid is still
     that program started at that moment (`Test-XmipDetachedAlive`), and not
     at all once it ended by itself; the deployed `gui.toml` given back as
     the build deploys it. One that will not stop is FAILED and the rest are
     still stopped (`Stop-XmipDemoStarted`).

  *web* and *desktop* are SKIPPED where the roll did not pass, with the
  roll's own reason; *extension* is tried whatever the roll did. The run is
  OK only where every part is, and a run that breaks off is FAILED.
- **Observed and stopped as every run is.** `Get-XmipTestStatus` lists it,
  running, OK or FAILED, its tally the part it is on or how many were OK,
  read as every detached run is read (`Resolve-XmipDetachedRun`, the one
  reading of an estate run, a demo run and a roll's build);
  `Get-XmipTestResult -Suite Core.Demo` returns each part in the words the
  run said it; `Stop-XmipTest` stops what it started first, as its record
  names it, then its pwsh. A run whose pwsh died or was killed outside
  `Stop-XmipTest` never ran its stop part: `Stop-XmipTest -Id` stops what
  its record says it started and takes the record, and the next start of
  the check does the same before it clears it. `Wait-XmipSnapshot` asks the
  run records whether a roll is still coming, never `Get-XmipTestStatus`,
  whose rows outlive their runs. A landing never runs it; nothing starts it
  but a person.
- **Audited (ADR-0062):** the run's start, each part's verdict and its end,
  as `Test-XmipDemoReady`; the desktop app's start and the language
  server's, each with its pid (`Start-XmipDemoDesktop`,
  `Start-XmipLanguageServer`, the module's doors for them; the desktop
  app's is `Start-XmipOperationWeb -Desktop` since the amendment of
  2026-12-05); and the commands
  that audit themselves: `Start-XmipTest` and `Stop-XmipTest`,
  `Start-XmipOperationWeb` and `Stop-XmipOperationWeb`, and
  `Build-XmipService`, its extension build now begun and finished as a
  site's is. The `dotnet` and `cargo` builds the check runs through
  `Invoke-XmipTool` are not audited each; what they said is in the part's
  verdict and the run's log.
- **Not covered:** the runtime's native library (`xmip_core_runtime`) the
  web host and the desktop app load through `RuntimeLibrary.Find` is not
  built by the check: they load the one their configuration,
  `XMIP_RUNTIME_LIBRARY` or their own folder names, built from this tree or
  not. (The library is `xmip-core-operate`'s, `xmip_core_operate`. Since
  the amendment of 2026-12-05 the check builds it from this tree for the
  language server, which is told its path; the web host and the desktop
  app still load the one their configuration names.)

Proved by `test/Demo.Test.ps1` over fixtures: the refusals (a second run, a
cluster taken), the start at `Realistic`, the words, the stop when a part
fails or the run breaks off, what a run that died left, that only the run's
own roll and desktop app are stopped, the roll timed from its spawn, the
deployed `gui.toml` from either shape PSToml returns, the program dotnet
names, the language server's framing, and the https probe where nothing
answers, where a certificate reaches the anchor and where it does not; and
by `test/XmipTest.Test.ps1`: a pattern never selects `Core.Demo`, a roll
that stopped is not waited for whatever rows outlive it, and no module file
outside a `Start-*` door starts a process by `Start-Process` or .NET's own
start. The check itself was not run on 2026-11-10, the machine being busy.

Provenance: the coordinator's brief above, and a reviewer's findings on the
first draft, the same day. Making it a suite with `-Tester`, refusing a
cluster already taken rather than following it, keeping it out of patterns,
SKIPPED for the parts that read the roll, the bounds, and building
`xmip-lsp` in the check are the assistant's drafting, for the owner to
overrule.

## Amendment, 2026-11-11: the roll carries an operator's orders to the nodes it reads

The demo shows Retry, Dismiss, Replay and Pause from the Web and the Desktop
over the roll's snapshot (the amendment of 2026-11-10, Core.Demo part 3).
Two things kept them from any node the run starts as `xmip-service` or
reads on a machine of its own:

- The roll's snapshot says the cluster takes orders at `<shared>/orders`,
  and only the simulated nodes look there; `xmip-service` takes orders at
  its own `<data>/orders`, and a real node at none a surface can write to.
  So an order left for a served node lay there unread.
- The roll copied four of a snapshot's tables into its own — health,
  counts, Subscriptions, Event subscriptions — and dropped the rest, so
  the Dead Message Queue and the failed Messages a node published never
  reached the board, and nothing offered to act on them.

Now the roll **carries each order to the node it is for**: it watches the
place beneath `<shared>/orders` of every node it reads and, told by the
operating system that an order was left, takes it and acts on the node over
its operate listener (`plane::Remote::act`), as the identity the rig proves
there — the run's tester, whom every node a run starts lists among its
operators (`src/served/given.rs`), and an operator's certificate the run
names for a real node. The node applies and audits the act as any act; one
it refuses is audited by the roll as the failure to `order`
(`src/roll/orders.rs`). Each place is watched first and what was left
before taken once after, one carrying at a time, so an order left between
the two is never left waiting for the next. **Not yet: who acted.** The
order's `who` is the person who left it, and the node's audit records the
tester, since the surface reached the node through the roll: the owner's
Audit view names the rig as the operator of every Pause, Replay, Retry and
Dismiss from the Web or Desktop on a served node. Carrying the person the
act was relayed for beside the tester's proven identity is the operate
plane's (`plane::Remote::act`, the trust path's), and waits in open problem
62. And every table of a snapshot merges through **observe's one merge**,
`Snapshot::merge`; the System Tests' own is deleted with its callers.

Tested in observe (`snapshot::tests`: a merge carries the Dead Message
Queue, the failed Messages, the unheard members and a pause with what it
held) and in the System Tests (`roll::orders`: an order left before and one
after the watch are both carried to the served node and taken from its
place; one for a simulated node is left for it).

Provenance: the judged design of 2026-11-11 found both; the build is the
assistant's, 2026-11-11.

## Amendment, 2026-11-11: a run that reads every node carries the configured flows with real documents

The owner, 2026-11-10 22:40, of the System Tests: *As long as you do not get
stuck in the 'More game', that is Subscriptions functionality in the real
world. Do your [System Tests] test, promotion thing.* And of the demo, the same
day: ERP names for Receive, Work Process and Send, never test or protocol
names. A run of `xmip-service` nodes showed test and transport names
because the roll ran the round trip in its own process beside them (the
amendment of 2026-10-22, *What a run of real nodes leaves out*), and the
nodes routed by the name a file arrived under, which said nothing of the
document.

So, superseding the paragraphs **The rig drives them: Carried** and **What a
run of real nodes leaves out** of the amendment of 2026-10-22, and the
contract families the amendment of 2026-10-13 routed by:

- **The flows carry real documents.** `documents/<Location>/` holds each
  Receive Location's own UN/EDIFACT interchanges of the latest published
  directory, D.24A (D.25A is delayed: [ISO/TC 154 resolution
  P-2026-01](https://www.isotc154.org/decisions/urn:iso:tc154:resolution:plenary-45:P-2026-01);
  [GEFEG, D.24A](https://service.gefeg.com/jwg1/Current/cl/cl9.htm)),
  written by hand: orders, order responses, dispatch advices, invoices,
  remittance advices, receiving advices, inventory reports, price
  catalogues for the item master, and multiple payment orders. The company
  is `SYSTEM-TEST` in each interchange header, each Party its own name,
  qualifier `ZZZ`. Routing reads only UNB and UNH, so the directory version
  changes nothing of it; trading Parties still often use D.96A to D.01B.
- **The company's ERP is in the flows**, as configuration only, played by
  the rig: a Receive Location of its order-to-cash documents and one of its
  procure-to-pay documents, and Send Ports for sales orders, remittance
  advices, purchase order responses, goods receipts and inventory reports
  to it. Each Subscription is named by the document it picks up — Sales
  orders, Remittance advices, Order responses, Dispatch advices, Invoices,
  Purchase order responses, Goods receipts, Inventory reports, Purchase
  orders, Item master, Payments — and reads two properties promoted from the
  document, `content:edi:UNH/2/1` and `content:edi:UNB/3/1` (ADR-0046,
  amendment 2026-11-11). "Despatch" is "Dispatch", American English; the
  message keeps its own name, DESADV.
- **Carried is the Parties and the ERP** (`src/carried.rs`, its judge
  `carried/judged.rs`). Each round it drops into each placed Receive
  Location the next of that Location's documents, `<document>-<n>.edi`,
  and knows the Send Port the document is routed to by the product's own
  routing — the `content` source over the `edi` language, `route::publish`
  over the cluster's Subscriptions (`src/documents.rs`). A file must arrive
  whole, its bytes compared, where that Send Port is placed; at another, or
  with other bytes, it is Done. Each Receive Location's verdict sits beneath
  it on the node it is placed on, `…/node/<n>/receive/<Location>/delivery`,
  with the fastest and median times and the Send Ports reached;
  `<cluster>/carried` is deleted. The rig publishes no counts: the figures
  are the nodes'. Each drop and arrival is a recent item with its from and
  its to, the activity of such a run (ADR-0032). Nothing it keeps grows with
  the run's age: an arrival is let go of once judged and its file taken off
  the Send Port's folder, as the Party it was delivered to takes it, and a
  document no Subscription takes is let go of once older than a minute.
- **What a delivery's time says.** A Location whose Send Port another node
  sends shows a median of about half a second in its verdict, against tens
  of milliseconds where one node does both: the sending node finds the
  Journey on its send scan, once a second. That is open problem 46, a defect
  under the millisecond rule, known and scheduled ahead of the demo (a wait
  on the queue the Storage node answers); it is no part of this amendment.
- **The fault every fifty seconds strikes the real path.** At Realistic
  stress, during the first ten seconds of each turn of fifty, one placed
  Receive Location round them, by the turn alone, also receives a real
  document no Subscription takes (`documents/unrouted/`, a status message,
  IFTSTA). The node keeps it in its Dead Message Queue, where Replay acts on
  it, and that Location's verdict is Stressed for the strike, saying so.
  Clause 4a's addressing kind is struck; the transport and identity kinds
  wait for SFTP Locations at level 1.
- **Nothing else runs.** Where every node is read — started as
  `xmip-service` or on a machine of its own, decided by the roster alone:
  none simulated and some read (`roll::served_only`) — the roll builds no
  in-process scenarios (`roll::round::scenarios`), its snapshot starts
  empty, `[run] tests` says only `Carried`, and a test named for the run is
  REFUSED in words before anything starts (ADR-0055). Such a run with no
  Receive Location placed on its nodes is REFUSED too, never run as the
  scenarios in the roll's own process instead. The 86-transport matrix of
  the In brief and clause 3 keeps running where nodes are simulated, and in
  the cargo tests. The board then shows beneath the cluster only `node`.
- **One round, assembled in one place** (`roll::round::assembled`): the
  scenarios, the cluster process's file, what the nodes the run reads
  published and drew, Carried's verdicts — recorded before the drawing, so
  a struck Location is drawn as the Monitor shows it (ADR-0052, amendment
  2026-11-11) — and the drawing.
- **A simulated relay publishes the round's document.** A relayed pair is
  the round trip's payload over its transport; what its processing node
  publishes and routes for it is the round's document itself, the Message's
  own bytes promoted, and the pair's bytes ride beside it in what the node
  holds, handed to the send stage unchanged (`src/subscribing.rs`).
- **`Get-XmipTestResult`** reads a record beneath a Receive Location of a
  node the run reads as the verdict of the run's one test, named as its
  `[run] tests` says (Carried) and by the leaf the record carries, with the
  Stage, Location and Node; a read node's own records are no result at all.
  Neither the test's name nor its leaf is written in PowerShell, so a rename
  on either side moves nothing. `Get-XmipTestStatus` says the tests from
  the snapshot's `[run]`, never what the start record asked. The
  Configuration view lists beneath an endpoint of a read node only what the
  topology draws, so the verdict is no configuration (ADR-0052, amendment
  2026-11-11).

Tested in the System Tests (`documents`: every Receive Location has documents
and each is routed to one Send Port, a document is routed by its message
type and recipient, the unrouted one by none and a Location with none is
refused; `carried::judged`: a file at another Send Port or with other bytes
is Done, a struck turn Stressed and the next Fine, overdue and lost;
`carried::tests`: over two folders of its own, a file delivered where its
route sends it is Fine at the Location's `delivery` naming its Send Port,
its arrival let go and its file taken, and the next at another Send Port is
Done; `rotation`: the strike goes round the Locations by the turn alone;
`run`: a served run lists only Carried; `roll`: a run reading every node
refuses a scenario, and one with nothing placed on its nodes is refused;
`roll::round`: a served round over a fixture holds only `node` beneath the
root and draws a struck Location as it is; `subscribing`: a held pair's
Message is the round's document, routed by its own bytes, and the pair's
bytes go on unchanged), the root crate (`routed.rs`, ADR-0046) and
`test/XmipTest.Test.ps1` (a served snapshot gives exactly one row, the
run's test's verdict with its Stage, Location and Node, the same read under
another test name and leaf; a served snapshot's `[run]` says Carried).

Provenance: the owner's words of 2026-11-10; the build plan of 2026-11-11,
with its skeptics' findings; the documents, their ids and the ERP's
Locations and Ports are the assistant's drafting, for the owner to
overrule.

## Amendment, 2026-11-12: a delivery across nodes no longer waits for the sending node's scan

Superseding the bullet **What a delivery's time says** of the second
amendment of 2026-11-11: the sending node now waits on its Send Ports'
queues in Xmip Storage and reads one the moment another node's Publication
puts a Journey in it (open problem 46; ADR-0018, amendment 2026-11-12).
Measured with `Start-XmipTest -Suite Core.System -Cluster C1 -Stress
Realistic -Rounds 3 -Hidden`, and the same with `-Rounds 12`, the audit to
`.local-work/audit-agent`, each Receive Location's delivery verdict read
with `Get-XmipTestResult`, the median from drop to arrival, every node a
process of `xmip-service`. Only L1 both receives and sends; its Sales orders
from Party-A go out through a Send Port it sends itself, every other
delivery but part of its Order to cash documents crosses to S1, S2 or L1.
*Before* is the three-round run of 2026-11-12 made before the watch was
built; *after* are the two runs of the code this amendment and ADR-0018's
of this date describe, the roll of 07:19 (three rounds) and the roll of
07:22 (twelve). No twelve-round run was made before the watch, so the
twelve-round column has nothing beside it to compare with:

| Receive Location | Node | Before, three rounds | After, three rounds | After, twelve rounds |
| --- | --- | --- | --- | --- |
| Sales orders from Party-A, one node | L1 | 15.6 ms | 20.6 ms | 10.9 ms |
| Inventory reports from Party-D | L1 | 755 ms | 40.0 ms | 17.7 ms |
| Order to cash documents from ERP, partly one node | L1 | 755 ms | 39.6 ms | 15.0 ms |
| Procure to pay documents from ERP | R1 | 748 ms | 34.2 ms | 18.2 ms |
| Purchase order responses from Party-B | R1 | 777 ms | 35.8 ms | 16.5 ms |
| Sales orders from Party-C | R1 | 32.9 ms | 33.8 ms | 17.1 ms |
| Goods receipts from Party-C | R2 | 26.4 ms | 36.7 ms | 18.7 ms |
| Remittance advices from Party-E | R2 | 748 ms | 27.2 ms | 17.2 ms |

Before, a delivery to a Send Port L1 sends was fast only where L1's own
send of the same round read the queue again behind it; after, none waits
for a scan. Like for like, three rounds before and after: across nodes 748
to 777 ms where the scan was waited for, 27.2 to 40.0 ms after, against
15.6 ms and 20.6 ms on one node; the roll of 07:19 had a fifth of the
machine busy with other work, by its own headroom. Three rounds give each
Location two or three deliveries, the first of them opening the sending
node's connections, so the twelve rounds are the steady state: across
nodes 15.0 to 18.7 ms against 10.9 ms on one node, **4 to 8 ms apart — the
millisecond rule still fails here, and open problem 46 stays open.**

**What is taken apart, and what is not.** Over the wire on its own, the
watch path meets the rule: the runtime's timing program (`woken.rs`; the
timing run of 08:11, ADR-0018, amendment 2026-11-12) sends a Message
another node published through one Storage node on `RocksDB` 3.21 ms after
its carry began, against 2.85 ms where the sending node published it, the
two carried in turn, 0.36 ms apart. The sending node's Storage calls for it
— what is due in its queue 0.14 ms, the claim with its sync 1.93 ms, the
Message's place 0.12 ms, its Journey 0.09 ms and its Message 0.09 ms —
mostly overlap the publishing node's sync, since the wait is answered once
the Publication is readable, before it is durable: 0.26 ms after the
Publication was asked, which was answered in 1.49 ms (the root's timing
program, `woken.rs`). What the 4 to
8 ms of the System Tests is not taken apart: the deliveries compared are
different documents through different Ports, Locations and transforms on
nine processes sharing one machine and two Storage nodes, so they are not
like for like either; the claim's sync, in series after the publishing
node's where one node needs neither, is the likeliest share under that
load and is not measured there.

Provenance: the task of 2026-11-12 measuring open problem 46 before and
after; the runs, the like-for-like reading and what is left are the
assistant's, the same day, corrected by that day's review: the first draft
of this amendment set a three-round before beside a twelve-round after and
quoted figures of several runs as one.

## Amendment, 2026-11-12: what a delivery's time is on the sending node, step by step

The amendment above left the 4 to 8 ms across nodes not taken apart in the
System Tests. Each sending node now times every send step by step, each
Storage call apart, and each Send Port's record says the median of each
step over its latest sends, handed in memory and taken from its queue apart
(ADR-0018, second amendment 2026-11-12, `send_step::Steps`): a roll
publishes them with the node's other records in its snapshot, so the
System Tests say what the gap is on every surface that shows a Send Port.
Three things were built with it (open problem 46): the wait answers with
what is due, so no read follows a wake; a Journey behind another of its
sequence, and a turn its Instance did not take, wait on what holds them
back; and a Message's place, Journey and Message are read under its claim
as one request.

Measured with `Start-XmipTest -Suite Core.System -Cluster C1 -Stress
Realistic -Rounds 12 -Hidden`, the audit to `.local-work/audit-agent`, each
Receive Location's median read with `Get-XmipTestResult`, the steps from the
snapshot. *Before* is the roll of 09:01 on the code of the amendment above;
*wake* the roll of 09:45 with the wait answering with what is due and the
waits on heads and Instances; *after* the roll of 10:31 with the read
under the claim one request too, the final code. A roll at 10:02 between
them, with a quarter to three quarters of the machine busy with other work
by its own headroom, said 13.0 ms on one node and 15.6 to 22.5 ms across,
and is left out of the comparison:

| Receive Location | Node | Before | Wake | After |
| --- | --- | --- | --- | --- |
| Sales orders from Party-A, one node | L1 | 11.1 ms | 11.6 ms | 10.9 ms |
| Inventory reports from Party-D | L1 | 18.0 ms | 18.2 ms | 19.8 ms |
| Order to cash documents from ERP, partly one node | L1 | 22.9 ms | 16.5 ms | 16.3 ms |
| Procure to pay documents from ERP | R1 | 19.5 ms | 19.0 ms | 17.3 ms |
| Purchase order responses from Party-B | R1 | 16.0 ms | 19.4 ms | 17.9 ms |
| Sales orders from Party-C | R1 | 17.2 ms | 16.8 ms | 14.8 ms |
| Goods receipts from Party-C | R2 | 16.8 ms | 18.2 ms | 17.6 ms |
| Remittance advices from Party-E | R2 | 17.2 ms | 17.6 ms | 15.7 ms |

**Like for like.** Sales orders from Party-C on R1 and from Party-A on L1
go to one Send Port, Sales orders to ERP, which L1 sends: across nodes
6.1 ms behind one node before, 3.9 ms after. Across the other Locations the
rolls differ from one another by as much as the change, documents and
Ports differing, so they say no more than that.

**What it is, on the sending node** (the roll of 10:31, the median of each
step per Send Port over its latest sends; a Message taken from its queue
is one another node published, one handed in memory the node's own):

- **The claim: 3.4 to 5.8 ms** on every Port (16.7 ms on one of four
  sends' Port, Payments to Party-E), against nothing on the path handed in
  memory, its claim taken in its Publication. Its batch is synced after the
  Publication's, in series, two Storage nodes copying on one machine: the
  bulk of the gap, and the claim's sync off the path before the send is the
  owner's to decide (open problem 46).
- **Its place, Journey and Message: 0.28 to 0.40 ms**, one request; at
  09:45, read one by one, 0.24 to 0.31, 0.16 to 0.23 and 0.37 to 0.42 ms,
  0.77 to 0.96 ms together.
- **The send, the same Port each way: 10.10 ms taken from its queue
  against 9.46 ms handed in memory**, 0.64 ms apart: the Stream's chunks
  read over the wire where the receiving node held them, and the work that
  differs between documents. The send counts the far end's file made
  durable after the far end can see it, so it is 9.1 to 13.4 ms on every
  Port either way and no measure of the gap.
- **The wake 0.02 to 0.05 ms, a send thread 0.03 to 0.05 ms**, its
  sequences 0.18 to 0.28 ms, the same handed in memory (0.21 ms); what is
  due 0.25 to 0.30 ms only where a scan rather than a wake found the
  Message, none after a wake. The hand-on, 2.1 to 6.3 ms, comes after the
  far end has it.

The millisecond rule still fails across nodes, by the claim's sync above
all; what is left is open problem 46's.

Provenance: the task of 2026-11-12 to break the System Tests' gap down per
step inside the System Tests and to cut any round trip needing no decision of
the owner's; the runs, the reading and the steps' timing are the
assistant's, the same day.

## Amendment, 2026-11-12: the claim answered once readable, measured

ADR-0018's third amendment of this date answers a claim once readable and
lets the far end have the send once the claim is durable (open problem 46).
Measured with `Start-XmipTest -Suite Core.System -Cluster CT -Stress
Realistic -Rounds 12 -Hidden`, the assistant's own hidden test cluster on
the System Tests' cluster file, the audit to `.local-work/audit-agent`, each
Receive Location's median read with `Get-XmipTestResult`, the steps from the
snapshot. The roll of 18:54 ran with a quarter to two fifths of the machine
busy with other work by its own headroom (a web browser), so its delivery
times stand above the morning's on one node and across alike, and only what
does not depend on load is compared:

| | The roll of 10:31 | The roll of 18:54 |
| --- | --- | --- |
| The claim, per Send Port | 3.4 to 5.8 ms | 0.37 to 0.58 ms |
| Sales orders to ERP, from another node (Party-C on the receiving node) | 14.8 ms | 18.3 ms |
| Sales orders to ERP, received by the executing node itself (Party-A) | 10.9 ms | 17.1 ms |
| Like for like, across nodes behind one node | 3.9 ms | 1.2 ms |

On the sending node, the Port Sales orders to ERP, the median of each step
over its latest eleven sends each way: taken from its queue, the wake
0.04 ms, a send thread 0.05 ms, the claim 0.40 ms, its place, Journey and
Message 0.50 ms, its sequences 0.34 ms, durable in the Ledger 0.04 ms, the
send 11.04 ms; handed in memory, a send thread 0.14 ms, its sequences
0.43 ms, the send 9.68 ms. The sends differ by 1.36 ms, the Stream's chunks
read over the wire where another node received it: what is left of open
problem 46. A roll of 18:41 on cluster C1, the same code, with two fifths
to half of the machine busy, said 0.35 to 0.96 ms for the claim and 0.8 ms
like for like.

Provenance: the owner, 2026-11-12, *Do what you have to do*; the runs and
the reading are the assistant's, the same day. A roll on a quiet machine is
to replace the absolute times when one runs.

## Amendment, 2026-11-13: the rollup and `<node>/reached` moved to their homes

The third landing piece of the design the owner approved on 2026-11-12,
*the operation node, the standby's copying, and how the cluster's nodes are
related* (section 3.3 and section 3.4's served run without a monitoring
node). It moves two rules out of the rig, and what the System Tests show is
unchanged: a served run and a simulated run draw, roll up and say the same
words as before.

- **The cluster's rollup at `<cluster>/node`** is observe's one rule,
  `observe::rollup::nodes` (ADR-0052, amendment of this date). The cluster
  process calls it as each tick assembles its view (`src/cluster.rs`), and
  its own copy, `src/cluster/rollup.rs`, is deleted. Its cases moved to
  observe with it.
- **What the roll reads of every node it does not simulate is followed by
  the runtime's one gatherer**, `runtime::plane::gather`, over the run's
  roster as the cluster's membership, `xcluster::Membership` (`src/real.rs`,
  `real::gathered`): each node a real one or one started as `xmip-service`,
  running, followed through the surface it was found through (the roll's
  `Reach`), told as its publication advances and
  read then, never asked again and again. Each round the roll merges what
  was heard into its own snapshot at the round's time, with each node's
  `<node>/reached` stated by the gatherer's rule — *real, at* where it
  answered; *did not answer* and why, Exhausted (Done since 2026-12-03,
  ADR-0041's amendment of that day); *stopped in order*, Paused,
  which no roster says yet — and merges what each node drew of itself into
  its drawing of the cluster as before (`Gathered::merged`). The roll's own
  loop, `real::published_into` and `RealNode::published_into`, is deleted:
  one implementation, two callers, the roll now and a node declaring the
  monitoring role in the design's fifth piece. The gatherer hears every
  node once before the roll's first round, so that round is whole, as the
  synchronous read made it.
- **What the roll does not take of the gatherer**, so nothing changes: the
  view the gatherer assembles for itself — the rollup over the nodes it
  follows and its own drawing with its own window — is for the monitoring
  node; the roll keeps its rollup where it was, the cluster process's over
  the simulated nodes, and its drawing and window over the whole run.

Tested: the System Tests' library and spawned suites unchanged and passing;
the moved rules in their new homes, observe's (`rollup`) and the runtime's
(`plane::gather`'s tests and `tests/plane/gathered.rs`). Not run: a served
roll of the System Tests' cluster, which needs the machine alone.

Who decided what. The owner's: the design and its landing order. The
assistant's, while building, for the owner to change: the roll merging what
the gatherer heard at its own round's time rather than taking the
gatherer's assembled view, so the board and the Monitor read exactly as
before; the reach said *real, at* by the roster's members, and a node
stopped in order said Paused at the severity a pause publishes.

## Amendment, 2026-11-20: the System Tests build in the estate's one workspace, in `measured`

**Provenance.** The owner, 2026-11-20: *Go with recommendations*, among
them one Cargo workspace for the estate (ADR-0016, amendment 2026-11-20) and
two builds, an optimized one for what the millisecond rule measures and a
lighter one for the rest (ADR-0018, amendment 2026-11-20); then *I need the
faster compiles with Rust then!* That the roll, cluster, node and the
service a roll starts build in `measured`, and the first three in a build
directory of their own, was decided by the assistant while building, told
to the owner.

The amendments above build the System Tests and the service a roll starts
against the estate as it is on disk through a patch written for the build
(`New-XmipLocalPatch`, `Invoke-XmipPatchedBuild`), the service in a build
directory of its own. Since 2026-11-20 the estate is one workspace whose
committed `[patch]` does that for every build (ADR-0016, amendment
2026-11-20): the patch and its writer are gone, `Invoke-XmipCargoBuild` is
the plain build, and the service builds where every build does. The roll,
cluster and node and that service build in the `measured` profile, the
optimized build the millisecond rule is measured on (ADR-0018, amendment
2026-11-20), since the board's latency and the demo read them. The service
is found in the estate's build directory, `<build>/measured`
(`Get-XmipEstateLayout`'s `Build`), and copied for a roll as before. The
roll, cluster and node build in a build directory of their own,
`.local-work/system-test/target`, and are found in its `measured` folder
(`Get-XmipSystemTestLayout`'s `Target`): a running roll holds its binaries
open, its images being hard links to them, and on Windows a landing's
timing runs, which build in the estate's build directory, would fail on a
file held there.

## Amendment, 2026-11-21: the System Tests' sales orders pass a Work Process

**Provenance.** As ADR-0066's amendment of the same day.

Every sales order a Party sends is handed to the Work Process *Order
approval* and reaches the ERP's Send Port as the Message it publishes,
marked `Approval = 'approved'` (ADR-0066, amendment 2026-11-21; the cluster's
file says so beside the Subscriptions). What the rig does with it:

- **The judge follows the route through it.** `Documents::routed` reads a
  document's route as a node does, and where a Subscription hands it to a
  Work Process whose design the rig knows, the System Tests' own, it applies
  what the design assigns before it publishes (`assign::apply`, as the node
  applies it) and routes that Message again, as the node routes what a
  Work Process publishes; the chain is followed no deeper than a node's chain
  limit lets a Journey. A sales order is expected at *Sales orders to ERP*,
  as before; nothing else changes route.
- **The simulated node publishes what the Work Process would.** It runs no
  Work Process step of its own, so it publishes the document with the
  context the Work Process would give it (`Documents::processed`), and its
  Subscriptions route it on to the ERP. A served run runs the unit itself.
- **The unit is placed with its node.** The run copies the System Tests'
  example `order_approval` beside each served node that opens it, read as
  the node reads its slice (`runtime::start::read`, the execution tree's
  `modules_to_start`; `served::given`); a run whose unit was not built is
  refused, saying how to build it. The roll runs from its image, so the
  image carries every library built as an example in an `examples` folder
  beside the roll's (`New-XmipSystemTestImage`), where the roll finds what
  was built (`file::built`); none is named in the tooling.

## Amendment, 2026-11-21: the demo check proves what the Desktop opened

**Provenance.** The owner, 2026-11-21, on the finish list of rounds to the
demo: *Use pluto and get done.* Decided by the assistant while building.

The demo check's *desktop* part proved only that the app stayed up: the app
declared the scope tree's root as its location and recorded no surface it
opened, so whether it read the roll's snapshot was not seen from outside it.
Now:

- **One rule for what a host declares it reads.** `SurfaceChoice.Declared`
  in `Xmip.Surface`: each place `SurfaceChoice.Places` finds, joined; else
  the surface word; else the scope tree's root. The web host declared by a
  rule of its own, written twice in `Program.cs`, and now declares, and
  audits its start, by this one; the Desktop declares by it too, where it
  declared the root.
- **The check reads the declaration.** Once the app has stayed up its
  minute, `Get-XmipDemoDesktopRead` takes the location of the app's own
  process declaration (`Get-XmipProcess`, ADR-0053), and the part passes
  only where it is the roll's snapshot that the deployed `gui.toml` names;
  another is refused, naming both. With a path it cannot read the app still
  says so on its page and stays up, so the declaration says what it opened,
  not that every read of it succeeded.

## Amendment, 2026-11-22: the cluster is the node plan, and its far ends are three senders and three receivers, processes of their own

**Provenance.** The owner, 2026-11-22, settling the plan of the nodes Xmip
is tested on (ADR-0056, amendment of this date): *One node covering every
role works; RX, EX and TX nodes are optional, split as security, firewall
and load need*; then *Let's get it to work*. The plan runs one way in five,
and on one computer it gives the far ends as *the [System Tests'] far ends,
processes of their own*. Decided by the assistant while building, for the
owner to strike:

- which Locations the executing node takes;
- the far ends' file and their names' home;
- the senders' turn and the receivers' round robin;
- a receiver's own folder;
- the program's name.

- **The System Tests' cluster file is the plan.** It declares eleven nodes:
  RX1 to RX3 receiving, EX1 processing, EX2 executing, TX1 to TX3 sending,
  OP1 operational and monitoring, DS1 and DS2 storage. PX1 is gone: EX1
  processes. One file still serves every way (amendment 2026-10-21); which
  node runs on which machine is the environment's. Placement places as it
  did, and the Locations are listed so that every node takes work:
  - EX2 takes the remittance advices from Party-E and the inventory reports
    from Party-D and sends both on itself, each received and sent in one
    node.
  - The sales orders are received on RX1 and RX2, pass *Order approval*,
    and go out through TX1. Order approval runs on EX1 and, while a
    Work Process runs on every node serving its stage, on EX2 too (ADR-0056,
    amendment of this date).
  - Every other document goes from a receiving node to a sending one, and
    the ERP's invoices to Party-A go out through EX2.

  `served::given` holds the plan over the shipped files, every node found by
  what it declares.
- **Its far ends are three senders and three receivers.** They are named in
  `configuration/external.xmip` beside the cluster's file: the System Tests'
  own, outside the cluster, never Xmip's. On one computer each is a process
  of its own (clause 2): the program `xmip-system-test-external`, run from an
  image named `xmip-system-test-<cluster>-external-<name>`. The roll starts
  them beside the nodes it runs as `xmip-service` and uses each once it
  says it is ready. As the run ends, after every file has had its time to
  arrive, the roll ends them by ending their input, before the nodes stop.
  - **A sender** is handed each file and drops it into the Receive
    Location's folder, written beside it and renamed in, as the rig did.
    It says when it renamed the file in, and that is the drop's time: under
    load the roll can hear of a drop after the file has already arrived, and
    a first run that timed the drop by the roll's hearing gave a fastest
    delivery of 0 ns. Each round each Location's document goes through the
    next sender in turn, so every sender reaches every node that receives.
  - **A receiver** is delivered to by Send Ports, each Send Port to one,
    round robin in the order the Send Ports are placed, so each receiver is
    reached by EX2 and the sending nodes. It moves each file into a folder
    of its own and tells the roll the Send Port, the file and when, the
    arrival's time. Carried judges the file there, as before.
  - **Each says what it carried.** It audits its start, and its stop with
    how many files it sent or received (ADR-0062), and declares itself at
    `xmip:///<cluster>/external/<name>` (ADR-0053) in a folder of the run's,
    as the nodes the run starts as `xmip-service` do. `Stop-XmipTest` ends
    every process declared in the cluster's folder at once, which killed the
    far ends of the first run before they could say what they carried.
    Declared in the run's folder, they end with their input, as those nodes
    do, once the roll is gone. The roll's stop says
    each count after *carried*. A drop's recent item names its sender, and
    an arrival's its receiver.
  - **The tooling knows the program**: `Get-XmipSystemTestLayout`, the
    System Tests' build, its images, and `Get-XmipSystemTestProcess -Kind
    External`.
- **Nodes on machines of their own are driven as before**, through the
  Parties' far end the rig serves on the host (amendment 2026-10-22). The
  plan's six far-end machines are the Hyper-V way's.
- **The environments follow the names.** The Hyper-V example and the
  msdsc README map EX1 and EX2 where they mapped PX1 and EX1. Each mapped
  machine keeps the roles it ran: the processing node, then the executing
  one.

**Measured** with `Start-XmipTest -Suite Core.System -Cluster C1`, at
Brutal. The audit went to `.local-work/audit-agent`, and every node ran as a
process of `xmip-service` on one computer. The roll of 15:41 ran 101 rounds
and was stopped by `Stop-XmipTest`. Other work held up to 90 % of the
machine meanwhile, by the roll's own headroom.

Every Receive Location was Fine, its documents delivered whole where their
routes send them and none lost. Times are from drop to arrival:

| Receive Location | Node | Delivered | Fastest | Median |
| --- | --- | --- | --- | --- |
| Remittance advices from Party-E, in one node | EX2 | 104 | 11.1 ms | 16.6 ms |
| Inventory reports from Party-D, in one node | EX2 | 103 | 15.2 ms | 22.5 ms |
| Purchase order responses from Party-B | RX1 | 103 | 12.9 ms | 19.5 ms |
| Sales orders from Party-A, through Order approval | RX1 | 104 | 17.9 ms | 30.2 ms |
| Goods receipts from Party-C | RX2 | 103 | 11.4 ms | 20.9 ms |
| Sales orders from Party-C, through Order approval | RX2 | 104 | 19.1 ms | 30.0 ms |
| Order to cash documents from ERP | RX3 | 104 | 11.1 ms | 18.0 ms |
| Procure to pay documents from ERP | RX3 | 103 | 9.5 ms | 18.1 ms |

- **The receiving nodes:** RX1, RX2 and RX3 each took in 207 Streams.
- **EX2** took in 207 and sent 238: 102 remittance advices, 102 inventory
  reports and 34 invoices.
- **The sending nodes:** TX1 sent 340 (204 sales orders, 102 purchase order
  responses, 34 item masters), TX2 170, TX3 68.
- **Xmip Storage:** DS1, the primary, held 3,457 writes. DS2, its standby,
  was ready and none behind.
- **OP1** operated and monitored, and carried no Message, as its roles say.
- **EX1 carried nothing.** It neither wrote into Xmip Storage nor was handed
  anything. EX2 wrote 101 more than its Receive Locations took in, and was
  handed 101 more than its Send Ports sent. Under the rule of 2026-11-13, a
  Work Process on every node serving its stage, Order approval's work ran on
  EX2 (ADR-0056, amendment of this date).
- **The far ends:**
  - The senders dropped 299, 296 and 298 files, each into Locations on RX1,
    RX2, RX3 and EX2.
  - The receivers took 293, 331 and 256, each from Send Ports on EX2 and the
    sending nodes.
  - These figures are from their stop records and the run's recent items.

## Amendment, 2026-11-22: a drop is paired with its arrival by the stamp it carries

**Provenance.** The owner's node plan of 2026-11-22: *the external TX's
can shoot at any internal RX, so can the internal TX shoot at any external
RX*. On machines of their own the far ends push to a Receive Location
that listens, and no listening technology carries a file's name: an HTTP
or AS2 receive reads no Content-Disposition. Two ways were set side by
side: a key the document carries, or the file's name carried by HTTP and
AS2 as a property. The coordinator chose the first the same day, since it
keeps the owner's design and changes no runtime; carrying the name over
AS2 waits on the owner as a feature of its own.

- **Each drop is stamped.** The rig sets each document's interchange
  control reference, `UNB`'s fifth element and `UNZ`'s second, to the
  run's tag, four base-36 characters of its start, and the drop's number,
  ten digits: fourteen characters, as the reference holds (an..14). It is
  read and written by Xmip's own `edi` path language
  (`src/carried/stamp.rs`), never cut by hand. No Subscription reads the
  reference, and Order approval assigns to the Message's context alone, so
  a stamped document goes where it went and arrives with the bytes it was
  dropped with.
- **An arrival is paired by its stamp.** What a Send Port's spot tells of,
  a folder's watch, a far end's receiver or the Parties' far end on the
  host, is taken off the spot and kept by the stamp its bytes carry, then
  judged against the drop of that stamp: whole where its route sends it,
  elsewhere, or with other bytes, as before. A file with no stamp of this
  run's, one an earlier run left on its way among them, is let go of as it
  is seen. Its name no longer matters, so any transport may carry it.
- **The far ends are handed bytes.** A sender's order carries the stamped
  document, in Base64, where it named a shipped file to read, so a sender
  on a machine of its own needs no file of the host's; a document keeps no
  path.

Held by
`carried::tests::a_file_arriving_under_another_name_is_paired_with_its_drop_by_its_stamp`,
which failed before the change (its verdict not Fine, the arrival never
paired) and passes after, and by `stamp`'s tests: every shipped document
stamped reads its stamp back and is routed where its unstamped one was.

## Amendment, 2026-11-22: the far ends run on machines of their own, any sender to any receiving node

**Provenance.** The owner's node plan of 2026-11-22: *the external TX's can
shoot at any internal RX, so can the internal TX shoot at any external
RX*, and the far ends six machines of their own in Hyper-V. A Receive
Location bound to one sender's server, the turn given up, is not that (the
coordinator, the same day); a Receive Location that listens is built
(ADR-0018, amendment 2026-11-16), and with the stamp (the amendment before
this one) no transport need carry a name. Built by the assistant the same
day, for the owner to strike:

- **Named apart from the nodes.** The far ends are EXTTX1 to EXTTX3 and
  EXTRX1 to EXTRX3 in `configuration/external.xmip`, as their machines,
  XMIP-EXTTX01 to XMIP-EXTRX03: the plan's external TX1 to TX3 and RX1 to
  RX3. A far end is found by its own name, as a node is.
- **Where every far end's name resolves, the run uses them there**
  (`src/external/remote.rs`); where none does, the Parties' far end is
  served on this computer as before; some and not others is refused.
- **On its machine a far end is a service**, `xmip-<name>`, the program
  `xmip-system-test-external --serve`, registered by its own `--install`
  through the runtime's one registration of a service and run under the
  Windows Service Control Manager by the runtime's one dispatcher
  (`registration::apply` and `registration::control_manager`, moved there
  from `xmip-service`, which calls them). It serves the roll's sessions
  over Xmip's mutual TLS on port 7423, presenting the certificate the
  cluster's authority issued it and asking the roll for one of the same
  authority; the lines are the ones on one computer.
- **Any sender to any receiving node.** Each Receive Location listens over
  HTTP on its own node, a port of its own from 7480
  (`configure::placed::far_ends`, which `xmip-service --slice --bind
  --listen` binds by), and each round the sender whose turn it is pushes to
  it with Xmip's own send.
- **Any sending node to any receiver.** Each Send Port puts over SFTP on the
  receiver of its turn, round robin in the order placed
  (`far_ends::far_end_of`, the rule the local way's receivers follow too,
  moved there), a user of its own whose password the roll mints and sets on
  its node. The receiver serves its Send Ports with the server the far end on
  one computer serves by (`far_end::serving`) and tells each file put with
  its bytes, which the roll keeps where Carried judges it.

## Amendment, 2026-11-23: the System Tests and the demo run one fixed solution, the plan as processes on one computer; every node of the plan is optional

**Provenance.** The owner, 2026-11-23, of the six ways to run the node plan
(four ways since 2026-11-24: ADR-0015, amendment of that date):
*for basic tests and demo, the local process solution is the way to go*,
and, how a site runs a node being the end user's, *For estate tests and
demo, there has to be a fixed solution. [System Tests] and demo*; and of
the plan's deck: the nodes numbered 1 to 3 are optional, three of each
making a good estate test and demo, and *Xmip can run on one node with all
roles*.

- **The System Tests and the demo run one fixed solution: the plan as
  processes** on one computer, `Start-XmipTest -Suite Core.System` and
  `Core.Demo`. What an end user chooses for a site — a local process, a
  virtual machine or a container, wherever containers live (ADR-0015,
  amendment 2026-11-23) — never changes it. Hyper-V, KVM, VMware,
  containers and physical machines are the Systems Tests' (the amendment
  below): they prove the machines, systems and hosts the plan runs on,
  never the System Tests or the demo.
- **Every node of the plan is optional.** Three receiving, two executing and
  three sending nodes and two Storage nodes are what the tests and the demo
  run, not what Xmip needs: one node with all roles is the smallest Xmip.
  The Reference Environment deck,
  `asset/brand/presentation/Xmip-reference-environment.pptx`, says so to
  end users.

## Amendment, 2026-11-23: the System Tests, local, and the Systems Tests, on machines

**Provenance.** The owner, 2026-11-23, of the name this record carried from
2026-11-04 to this day, the Essentials: *Essentials is a problem, it
indicates that it tests the Essentials, not the whole Estate. It was good in
previous times, not now*; to the name proposed, *System Test*: *Go ahead*;
then *There has to be one System Test, we can't have Playground and
Essentials. Setting up the System Test environments is a prerequisite to do
the test. We can have internal tests and System Tests*; then *System Test
and Systems Test. System Test is local. Systems Test test systems
together*; and *You can make it plural, System Tests and Systems Tests*.
The mapping of the names and the split of the suite are the coordinator's
drafting, for the owner to strike.

Xmip's tests are of two kinds, the internal tests and the tests of the whole
estate, and the second runs two ways from one rig:

- **The internal tests** are the code's own: cargo's, Pester's and .NET's,
  which every landing runs. They prove a crate, a cmdlet or a project and
  never run a cluster.
- **The System Tests** are local: the cluster file's node plan, every node a
  process on one computer, every run the same, `Start-XmipTest -Suite
  Core.System`. No name is resolved; a node's name is the file's, never a
  machine's. The demo rolls them (`Core.Demo`).
- **The Systems Tests** test systems together, on machines:
  `Start-XmipTest -Suite Core.Systems` runs the same cluster file, the same
  scenarios and the same far ends against an environment's machines. Every
  node of the run — the nodes `-Nodes` names, or the file's where none is
  named — must answer over its operate listener as that node of the
  cluster, asked with the operator certificate `-Certificate` names; one
  whose name does not resolve, or that does not answer, is REFUSED by name
  before anything starts, and none is spawned in its place. Setting up the
  environment is the prerequisite: `Deploy-XmipEnvironment` and its
  templates, under Hyper-V, KVM, VMware, in containers or on physical
  machines (ADR-0015, amendments 2026-10-21 and 2026-11-23).
  `-Certificate` belongs to Core.Systems alone and is required there, and
  Core.Systems is started by its name alone (`ByName`), never by a pattern,
  since it needs an environment.

**Which one runs is the suite's, never a name's** (ADR-0053; the owner's
rule, capability not name). The suite declares it, `Machines` on
Core.Systems, and `Start-XmipTest` hands the roll
`XMIP_SYSTEM_TEST_MACHINES` (`environment::machines`, `real::sorted`).
Until this day the rig resolved every name typed, used a machine where one
answered and spawned a process where none did; that is gone, with
`XMIP_SYSTEM_TEST_NAMED`. This supersedes the amendment of 2026-09-19, *a
real node is used, a simulated one is the fallback*, and the bullets of
*a real node is used when its name resolves* in the amendment of
2026-10-21: a name is resolved by Core.Systems alone, and nothing falls
back.

**The names, everywhere, with no alias kept.** One rig serves both suites,
so the code's names are singular: the repository
`xmip-core-test-system-test` mounted at `test/core/system-test`, its crate
of that name, the binaries `xmip-system-test-roll`, `-cluster`, `-node`
and `-external`, a process `xmip-system-test-<cluster>-<what>` (ADR-0053),
the cmdlets `Start-XmipSystemTestRoll` and their kin, the variables
`XMIP_SYSTEM_TEST_*`, a run's output under `.local-work/system-test` and
the suites `Core.System` and `Core.Systems`. In prose the names are plural:
the System Tests, the Systems Tests. Inside a quoted ruling the old name is
given as the new one in brackets. The Playground — the name before the
Essentials, and from 2026-11-05 a word for where end users play with
configuration — is retired in both meanings, and the amendment of
2026-11-04 that named the Essentials is deleted with it.

Proved by `real.rs`'s tests (on machines a name that does not resolve is
refused; on one computer none is resolved, every node simulated),
`test/XmipTest.Test.ps1` (the suites, the certificate's refusals, the
variable) and `test/Terminology.Test.ps1` (neither old name in the records
but here).

## Amendment, 2026-11-23: the internal tests by hand, here or on a test computer

**Provenance.** The owner, 2026-11-23, of the recommendation to move the
Linux checks into the estate as a parameter of `Start-XmipTest`: *Do what
you recommend*. Until this day they ran on a second computer through two
bash scripts kept outside the estate, in a folder a restart clears. The
suite's name and the computer file's keys are the worker's drafting, for
the owner to strike.

- **Core.Internal is the internal tests of the modules `-Test` names**, as
  a landing verifies each (`Test-XmipChangeTree -Alone`): what their tests
  load, built first; each crate's format, its lints with every feature, its
  tests and lints with its default features and its tests with every
  feature; each module's .NET projects, extension shell and Event bindings.
  Not the root crate, the workspace's lints or the timing programs, which a
  landing adds for a change as a whole, and nothing of it is recorded as a
  landing's. A module is named by its folder, as a landing names it, `.`
  the root crate; its whole suite is every module, so it is started by its
  name alone (`ByName`). It runs as Core.Estate runs, detached, recorded
  under `.local-work/estate` as kind `internal`, and is read and stopped the
  same way.
- **A test computer runs the internal tests' suites, Core.Estate and
  Core.Internal, by `-ComputerName`** on `Start-XmipTest`,
  `Get-XmipTestStatus`, `Get-XmipTestResult` and `Stop-XmipTest`, never a
  cmdlet of its own (the owner: a new act on a known noun is a parameter).
  The computer is `.local-work/test-computer/<name>.toml`, this machine's
  and never in Git: `host`, `user` and `key`, and `folder` and `slots` where
  they differ from the defaults; a missing file or key is REFUSED, naming
  the file and the keys. The estate travels as a difference (the estate's
  one walk, build output known by its `CACHEDIR.TAG`), with OpenSSH's own
  `ssh`, `scp` and `tar`, into a mirror there, and is copied into a tree of
  its own that is one Git repository of what the estate holds; one run works
  in a copy at a time, and runs side by side take a computer file each, with
  a `folder` of its own. That
  computer's own `Start-XmipTest` starts the suite there in one of its build
  slots, a lock on `~/slot<n>.lock` its run holds until its last process
  ends. Where every slot is taken the start waits, as every builder there
  waits, saying once a minute who holds them; each of those lines is also
  how a wait whose console has gone ends, since it cannot be written, so
  nothing starts later on its own (the owner, 2026-09-12). What a cmdlet answers
  there crosses as PowerShell's own serialization; its words are shown
  prefixed with the computer's name. The System Tests, the Systems Tests
  and the demo are refused there by name: they are this computer's or an
  environment's.

Proved by `test/TestComputer.Test.ps1` (the file's refusals, the
difference, the parameters, what crosses and back, Core.Internal's
verification alone and its record) and by the estate's Pester suite run on
a Linux test computer through `Start-XmipTest -Suite Core.Estate
-ComputerName`.

## Amendment, 2026-11-24: the plan's file says what each node's environment gives it, and the work requires it

**Provenance.** The owner, 2026-11-23: *Configuration rules where payload is
executed, including promoted values*; 2026-11-24: *I do not want the end
user to write subscription filters based on node names*, *Node capabilities
is better* and *An obvious node capability is online, internet access*
(ADR-0056, amendment of this date). The words the plan's nodes declare are
the assistant's, the same day, for the owner to strike.

- **The plan says where its payload work runs, never by a node's name.**
  `configuration/Xmip-reference-environment.xmip` declares two nodes' Node capabilities:
  EX1 `order-approval-module`, Order approval's module installed there, and EX2
  `firewall-party-d`, `firewall-party-e` and `erp-direct`, Party-D's and
  Party-E's firewall openings and a direct link to the ERP. *Order
  approval* requires `order-approval-module`, so it runs on EX1 alone, where
  the amendment of 2026-11-22 found its work on EX2; the Receive Locations
  of the remittance advices and the inventory reports require their
  Party's opening, and the two Send Ports to the ERP that carry them require
  `erp-direct`, so both routes are received and sent on in EX2 by what the
  file declares, no longer by where they stand in its lists. Every other
  piece of work goes round the nodes serving its stage, in the file's order
  (ADR-0056, amendment of this date, open problem 104), and every node of
  the plan takes work. `served::given` holds it over the shipped files: the
  executing node runs no Work Process.
- **A run is started with Node capabilities as it is with roles.**
  `Start-XmipTest -NodeCapability @{ RX1 = 'online' }` writes each node's
  `capabilities` into the run's cluster file, and a node named with none
  takes what the System Tests' own file declares for it; `-OnlineNodes` and
  `XMIP_SYSTEM_TEST_ONLINE_NODES` are deleted. The roll reads each node's
  from the run's file, the cluster binary passes them on as
  `--capabilities`, each node process is told its own by `--capabilities`
  and publishes them with its roles, and the run's `[run]` lists them,
  `<node>=online`. `Get-XmipTestNode` says a node's as `Capability`, and
  `Get-XmipTestStatus` a run's as `NodeCapability`.
- **The simulated handoff declares every Node capability the file's work
  requires**, since it serves each stage on its roster's first nodes, which
  need not be the file's (`subscribing::configured`).

## Amendment, 2026-11-24: the test tooling sends what Git holds, names what failed, and runs cargo once for each mode

**Provenance.** The owner, 2026-11-24, of the review's findings on the test
computer tooling, Core.Internal, the rename and the Systems Tests: *Do as
you propose* (open problems 145 to 149). The choices below are the
worker's drafting, for the owner to strike.

- **A send is what Git would hold** (open problem 145): every file a
  repository of the estate tracks, `git ls-files --recurse-submodules`, and
  every untracked file no ignore file of its repository excludes, asked of
  each repository holding one with `git check-ignore`, never what this
  clone's own exclude or the account's ignore file names; and the
  workspace's `Cargo.lock`, which the root's `.gitignore` keeps out of Git
  until the first release, so the computer builds the versions this one
  resolved. Where the
  amendment of 2026-11-23 says the estate's one walk decides, the walk only
  finds the untracked files; build output still stays out by its
  `CACHEDIR.TAG`. A receive takes away what is gone and the folders it
  leaves empty before it unpacks what changed, so a path that turned from a
  file into a folder, or back, is taken; one that failed once it began
  makes the next send whole.
- **One run in a copy at a time, by the folder's lock**: `<folder>/tree.lock`,
  taken by a probe and a receive while they work and by a start for its
  run, whose processes hold it until the last of them ends, as they hold
  their build slot. A second start, or a send while a run works there, is
  refused at once, where a walk of every process's working folder once
  missed a start still copying.
- **The test computer is Linux**, and says so: its shell takes bash, GNU's
  `find` and `xargs`, util-linux's `flock` and `setsid`, `rsync`, `git` and
  `pwsh`, and its first probe refuses a computer lacking one, naming it.
  The computer file's `user` and `host` are refused unless an account's
  name and a host's name, an alias of ssh's configuration or an IPv4
  address, and ssh and scp take nothing after `--` as an option. Every line
  the computer writes is shown, and kept, with its control characters taken
  out.
- **Core.Internal runs cargo once for each mode over the crates named**
  (open problem 147), as a landing does: their format; their lints with
  every feature; their tests and lints with their default features; their
  tests with every feature, over those declaring one; then each crate built
  alone, `cargo check --all-targets -p <crate>`, since one command gives a
  dependency every feature the crates named ask of it, and a crate that
  compiles only through another's features is caught only alone. A crate
  with a `.cargo/config.toml` of its own, the System Tests' rig, is tested
  in its own folder, where cargo reads it. Core.Internal runs every step to
  its end, `--no-fail-fast` and `--keep-going`, and every part, where a
  landing stops at its first failure. On the Linux test computer the
  transports' 89 crates took 86 s warm before and 81 s after, 52 s of it
  the five commands and some 29 s the checks of each crate alone. A
  module's .NET projects are those of
  its own repository (`Find-XmipModuleProject`), never a nested module's,
  so the root, which holds none, no longer builds and tests every module's
  again in the whole suite.
- **A failure names the crate or project and the test** (open problem
  146): one reading of what cargo and dotnet say (`Get-XmipToolFailure`):
  a crate that did not compile or warned, with the first error and its
  place; each test that failed, with what it panicked at; a file the
  formatter would change; a project's error and each test that failed. The
  run's record holds one failure for each, its module, its test and those
  words, so `Get-XmipTestResult -Suite Core.Internal -ComputerName` brings
  them back from a test computer, where the part's log stays; the modules
  no failure names count as passed.
- **The retired names are looked for in every file the estate tracks**
  (open problem 148), its submodules' rustdoc, READMEs and fixtures among
  them, through `git grep --recurse-submodules`, where `test/Terminology.Test.ps1`
  read the root's `doc/` alone; the fixtures say `SYSTEM-TEST` and
  `"system-test"` as the rig's own do.
- **The Systems Tests refuse every node that does not resolve at once**
  (open problem 149), naming each and the `-Nodes` that run the ones that
  resolve, before any node is asked (`real::mapped`). The example
  environments keep the cluster file's OP1 without a machine: the owner's
  node plan gives the operator's machine no node (the Reference Environment
  deck, slide 3), and mapping one would change his plan, not the tooling; the
  amendment of 2026-11-23's *REFUSED by name before anything starts* is
  kept, and said of every such node in one sentence.

Proved by `test/TestComputer.Test.ps1` (what Git would hold sent, a failed
receive followed by a whole send, a path that turns from a file into a
folder and back and a run holding the copy, run on Linux by the computer's
own shell, the refused `user` and `host`, the control characters, the lock
and the probe, one cargo for each mode and each crate alone, every failure
named from cargo's and dotnet's words and recorded), `test/Publish-XmipChange.Test.ps1`
(the landing's Rust and .NET parts), `test/Terminology.Test.ps1` and
`real.rs`'s tests (every node that does not resolve named at once).

## Amendment, 2026-11-25: the hidden run is deleted

The owner, 2026-11-25, asking *Why do you need to roll your own cluster now
when we have established an estate for tests*, and then deciding: *So remove
your test cluster and the checkbox to show it or not.*

The amendment of 2026-09-30 let an assistant roll a cluster of its own on
the owner's computer, beside his, hidden from his operation views by what
the run declared. No assistant rolls one there any more: the Reference
Environment (the amendment of 2026-11-26) covers what it was for — the
System Tests on this computer and the Systems Tests on an environment's
machines — and so does the Linux test computer `-ComputerName` names.
Until the first release nothing is deprecated, so the hidden run is deleted
with every use of it, and nothing reads or writes `hidden`:

- **No declaration.** `Start-XmipTest` takes no `-Hidden`, for a roll or for
  Core.Demo, and `XMIP_SYSTEM_TEST_HIDDEN` is gone. A run record, a build
  record, a demo record, the snapshot's `[run]` (`observe::Run`), a process
  declaration and an audit record say no `hidden`; `ProgramAudit::hide` is
  gone, and so is the `hidden` column of Xmip Storage's `audit` table,
  schema version 1 changed in place and the scripts under `deploy/database`
  generated again.
- **No rule.** `observe::run::shown` is gone, with `xmip_run_shown_v1`
  (`xmip_operate.h` section 7), `XmipPublicationHead.hidden` (section 8;
  `has_topology` takes its byte back, and the head's size is unchanged), the
  audit query's `hidden` word, `XMIP_PHRASE_TEST_MARK`
  (`XMIP_PHRASE_NO_WORK_PROCESS` is 2), `RuntimeRules.Shown` and
  `English.Test`. The audit capability no longer depends on
  `xmip-core-observe`.
- **Every run is listed, stopped and followed alike.** `Get-XmipTestStatus`
  and `Stop-XmipTest` take no `-IncludeHidden`, `Get-XmipAudit` none either,
  and `xmip audit` no `--include-hidden`. `Xmip.TestStatus` has no `Hidden`,
  and its table names a cluster by its name alone. The prompt follows a roll
  whatever it was started with. The views are ADR-0052's amendment of this
  date.

`test/HiddenRun.Test.ps1` is deleted, and every test that passed or asserted
a hidden run no longer does.

Provenance: the decision is the owner's, quoted. Taking out with it the
audit's `hidden` word, the storage column and the phrase is the worker's
reading of *delete, never deprecate*, for the owner to strike.

## Amendment, 2026-11-25: three switches, `-Process`, `-VirtualMachine` and `-Container`, say where the System Tests, the Systems Tests and the demo run; containers are not built yet

**Provenance.** The owner, 2026-11-25: *running the tests, demo, regardless
which platform the user is on, there has to be a switch to run the tests,
demo, as local processes or VMs*; *I'd like it to be a switch to minimize
the number of files and duplication of configuration*; *I still don't get
why there is a need for two files?*; *Yes* to one file, the cluster file,
and one switch; of the switch's value, *The switch -As Machine should be
-As VM, it is not an actual Machine*, *Or better, -As VirtualMachine,
aliases as VM* and *`-As Process` should also have an alias, `-As Proc`*, then
*PowerShell has an Alias system, do not overthink*, and *We missed a switch
-As Container*, then *Aliased as C*; and of the two suites,
*The System Tests and Systems Tests are different, I hope you get that*,
and *System Tests tests the internals, Systems Tests tests how nodes
interact*. The coordinator settled the rest the same day, for the owner to
strike: OP1 on the plan's operator machine; and the far end the System
Tests served on this computer for nodes on machines deleted from the rig,
what still binds to it recorded as an open problem. Where the environment
is said, and how it is made, is ADR-0015's amendment of this date.
Written; not yet run on a machine.

- **Two suites, two purposes.** The System Tests, `Core.System`, test the
  internals; the Systems Tests, `Core.Systems`, test how nodes interact.
  Both run the same cluster file, its node plan and its far ends, and
  Core.Systems is still started by its name alone (`ByName`). In prose the
  names are plural, in code singular, as the second amendment of
  2026-11-23 has it.
- **Three switches.** `Start-XmipTest -Process`, alias `-Proc`, runs the
  cluster's nodes and far ends as processes on this computer, test level 1,
  and is what runs where no switch is given. `-VirtualMachine`, alias
  `-VM`, runs them on the virtual machines of an environment deployed
  beforehand, test level 2 (the amendment of 2026-10-21). `-Container`,
  alias `-C`, is to run them in containers. The aliases are PowerShell's
  own parameter aliases, and the three are one set: one is given at most.
  They apply to Core.System, Core.Systems and Core.Demo alike. Every record
  and surface says which, `Process`, `VirtualMachine` or `Container`: the
  run record's and the snapshot's `[run]` `runs_as`, and
  `Get-XmipTestStatus`'s `RunsAs`, shown as `As`.
- **`-Container` is not built.** It is refused before anything is built,
  naming the open problem *The tests and the demo run in containers: WSL
  containers or containerd on Windows, Podman on Linux, one container per
  node and far end, made from the same cluster file*, the containers being
  one of ADR-0015's four ways to run the node plan (amendment 2026-11-24).
- **`-VirtualMachine`** runs the file on the environment `Deploy-XmipEnvironment
  -Path <cluster file> -Cluster <name>` deployed from its `[environment]`
  table (ADR-0015, amendment of this date). It never makes or starts a
  virtual machine. The roll is handed every node's and far end's address
  and the operator certificate from the deployed state, the one the deploy
  issued for this account's person, whom every node lists among its
  `[operate] operators`, so it resolves no name and spawns nothing, and
  every node of the run is a real node: the Systems Tests' node list and
  operator certificate are the deployed environment's, where `-Nodes` and
  `-Certificate` gave them. `-Certificate` is deleted. Refused before
  anything starts:
  - on macOS;
  - with `-Nodes`, `-NodeRole` or `-NodeCapability`: the run is the plan
    deployed;
  - where no environment is deployed for `-Cluster` on this host, naming
    `Deploy-XmipEnvironment -Path <cluster file> -Cluster <name>`, run in an
    elevated Xmip PowerShell Console on Windows;
  - where the cluster file changed since it was deployed.
- **`-Process`** runs the cluster's nodes on this computer, for the Systems
  Tests as for the System Tests.
- **The demo too.** Core.Demo's *roll* part passes the switch on; its
  *web*, *desktop* and *extension* parts are unchanged.
- **The far ends, local or deployed.** The far ends are the cluster file's
  `[environment.far_ends]`, `senders` and `receivers`;
  `configuration/external.xmip` is deleted. With `-Process` each is a
  process of its own on this computer, as before. On virtual machines the
  far ends are always the deployed ones, each on a machine of its own, as
  the plan has it (the third amendment of 2026-11-22, *the far ends run on
  machines of their own*), reached at the address the deployed state gives
  it, never by its name. The Parties' far end the System Tests served on
  this computer for nodes on machines, SFTP on port 7422 (the second
  amendment of 2026-10-22), is deleted from the rig. What still binds to
  it, `configure::placed::FAR_END_PORT` and `xmip-service --slice --bind`
  to one far end, is reached by no run and is recorded as an open problem.
- **OP1 on the operator's machine.** The plan's operator machine runs OP1,
  so every node of the file has a machine of its own, and a run on virtual
  machines is the file's every node.

This supersedes, without editing them:

- the first amendment of 2026-11-23, *the System Tests and the demo run
  one fixed solution, the plan as processes on one computer*, where
  Hyper-V, KVM, VMware, containers and physical machines prove the machines
  and never the System Tests or the demo;
- of the second amendment of 2026-11-23, *the System Tests, local, and the
  Systems Tests, on machines*, the split by where each runs, the System
  Tests on one computer alone and the Systems Tests on machines alone,
  *Which one runs is the suite's*, its `Machines`, and `-Certificate`,
  Core.Systems' own and required there: where a suite runs is the switch's,
  and what it tests is its purpose. Its names and its two kinds of test
  stand;
- of the second amendment of 2026-11-24, *the test tooling sends what Git
  holds, names what failed, and runs cargo once for each mode*, the bullet
  of open problem 149, where the example environments keep OP1 without a
  machine, and its *The Systems Tests refuse every node that does not
  resolve at once*: no run resolves a name;
- the statements of the amendment of 2026-10-21 and of both amendments of
  2026-10-22 that a node on a machine of its own is driven through the
  Parties' far end the rig serves on the host, and of the third amendment of
  2026-11-22 that a far end is used where its name resolves and the far end
  on this computer is served where none does: on virtual machines every far
  end is a deployed one.

## Amendment, 2026-11-25: `-Container` runs the System Tests, the Systems Tests and the demo in containers the run makes

**Provenance.** Open problem 188, recorded with the switch the amendment
above added (the owner, 2026-11-25: *We missed a switch -As Container*,
then *Aliased as C*), and ADR-0015's amendment of 2026-11-23: *Local
processes, VM machines or containers. Containers, wherever they live*. How
the run makes its containers, the variable, the image and the Linux-only
containers are the worker's drafting, the same day, for the owner to
strike; ADR-0015's amendment of this date says what a container runs.

- **The same file, one container each.** `Start-XmipTest -Container`
  (`-C`) runs `Core.System`, `Core.Systems` and `Core.Demo`'s roll over the
  System Tests' one cluster file with every node and every far end of it in
  a Linux container of its own, on a network of the cluster's,
  `Xmip-<cluster>`, where each is found by its name, as the machines of an
  environment find each other by theirs; a container is
  `xmip-system-test-<cluster>-node-<node>` or
  `-external-<far end>`, as the processes are (ADR-0053). Every node is
  real, as on virtual machines: the roll asks each over its operate
  listener with an operator certificate and is driven through the far ends
  served in theirs (`external/remote.rs`); nothing runs as a process here
  but the roll. `[run] runs_as` and `Get-XmipTestStatus`'s `As` say
  `Container`.
- **The run makes them; nothing is deployed beforehand.** Unlike virtual
  machines, which take an administrator and an hour, containers take
  seconds and no administrator, so the detached build makes them once the
  roll is built (`Start-XmipSystemTestContainer`), and `Stop-XmipTest`
  takes them and their network away with the roll, or with the build that
  made them before its roll started; a build that fails once it made them
  takes them away itself. What an earlier run of
  the cluster left — a roll that ended on its own leaves its containers — is
  taken away before the next is made, by the record the run writes before
  it makes anything, `container/<cluster>/containers.toml` in the area. For
  each node and far end, as a deployment gives a Linux machine: its
  certificate (`Initialize-XmipDeployIdentity`) and, for a node, its slice,
  sliced by this host's `xmip-service` and signed (`Set-EnvironmentSlice`,
  the deployment's own), bound to the receivers and listening, Xmip Storage
  first; all of it issued under the System Tests' own authority, where the
  nodes a run starts are issued (the amendment of 2026-10-27). The
  configuration is copied into the container, and the programs mounted
  read-only from one copy of the Linux build the run takes, so a later
  build never changes what runs. Each node is waited for until it says it
  is ready (`xmip-service --readiness`), as a deployment waits.
- **What this computer reaches is published.** A container's own address
  is its network's, which the far ends and the other nodes reach and this
  computer does not: WSL containers run in a utility virtual machine and
  rootless Podman in a namespace of its own. Every port each node and far
  end says it listens on (`--listening`) is published on this computer's
  loopback, each at a free port of its own, and the roll is told both:
  `XMIP_SYSTEM_TEST_MACHINES`, each `name=address` on the network, which
  the far ends are told a node's listening Receive Locations at, and
  `XMIP_SYSTEM_TEST_PUBLISHED`, each listener's `name:port=address:port`,
  where the roll dials a node's operate listener and a far end's control
  port (`environment::Machines::reached`). Published listeners are what say
  the run is in containers; on virtual machines none is, and every dial is
  the machine's own address as before.
- **Refused before anything is built**, in this order: a host with no
  container tool, naming what installs it; `-Nodes`, `-NodeRole` or
  `-NodeCapability`, since the containers run the file's every node with
  what it declares; a file whose `[environment.container]` names no image;
  and no Linux build of this tree under `.local-work/package/<version>`,
  naming what builds it (`Resolve-XmipContainerRun`).

This supersedes, without editing it, the bullet *`-Container` is not built*
of the amendment above, and, for containers, the second amendment of
2026-11-23's *Setting up the environment is the prerequisite*: a run in
containers sets up its own.

Proved by `test/SystemTestContainer.Test.ps1` (the tool each host has, the
image, the build's refusals, the containers made with their names,
aliases, published ports and readiness in order, and taken away: what the
tool answers read for whether one is there, with a roll or a build
`Stop-XmipTest` stops and by a build that failed),
`test/XmipTest.Test.ps1` (the refusals in order before anything is built,
and the roll handed the machines, the published listeners and the operator
from the containers made once built), `test/Demo.Test.ps1` and the roll's
`environment.rs` tests (a published listener reached where it is
published, a malformed one refused in words); and by `Start-XmipTest
-Suite Core.System -Container` in WSL containers on a Windows 11 host the
same day: seventeen containers, the eleven nodes and the six far ends, the
roll reading every node as real where its operate port was published, 27
rounds, its worst fine when it was stopped, and all of it taken away by
`Stop-XmipTest`.

## Amendment, 2026-11-26: the Reference Environment, Xmip's one definition of an environment

**Provenance.** The owner, 2026-11-26, of a System Tests run the assistant
called its own: *I thought we should not have test clusters. We have
defined the Estate Cluster. Correct me if I'm wrong*; then *So what do you
recommend, We have one definition of an environment. We made a PowerPoint
on it. So what do we call it so we are in agreement*; and, to the name the
assistant proposed: *Yes, go with the reference environment*; and then
*System Tests and Systems Tests should stay, they use the Reference
Environment*.

- **The name.** The Reference Environment is Xmip's one definition of an
  environment: the cluster file the System Tests and the Systems Tests
  use, `test/core/system-test/configuration/Xmip-reference-environment.xmip`,
  with its nodes, their roles, its Parties and its Xmip Applications, and in its environment
  table the far ends, the machines and the network they run on (ADR-0015,
  amendment 2026-11-25). The Reference Environment deck,
  `asset/brand/presentation/Xmip-reference-environment.pptx`, draws it.
- **What runs it.** The System Tests and the Systems Tests, which keep
  their names, and the demo use it, by the three switches of the amendment
  of 2026-11-25: as processes on one
  computer, on the virtual machines an environment template deployed from
  it, or in containers the run makes. An end user's own environment, test
  level 3, is measured against it. Every node in it stays optional (the
  first amendment of 2026-11-23).
- **It names no cluster.** The file names none, as before: a run's
  `-Cluster` does, since a test never invents a cluster's name, and `CL1`
  or `CL2` is what a tester types for one run, never the environment's
  name.
- **Not the estate.** The estate is the repositories — what
  `Get-XmipStatus`, `Sync-XmipEstate` and `Core.Estate` work on — so no
  record calls the Reference Environment the *test estate* or an *Estate
  Cluster*; the owner's *an estate for tests* of 2026-11-25 is quoted,
  never used.

Proved by `test/Terminology.Test.ps1`: the Reference Environment is named in
`doc/terminology.md`, and *test estate* and *Estate Cluster* are kept out of
every file the estate tracks but this amendment.

## Amendment, 2026-11-27: a test computer is Linux or macOS, its side in PowerShell

**Provenance.** A macOS test computer was refused at its first probe:
*REFUSED. Darwin here lacks what a test computer needs: flock setsid /proc
GNU-xargs.* The owner, 2026-11-27, of doing the test computer's locking,
detaching and process checks in PowerShell 7.7, which every test computer
already runs, in one implementation for both systems, and of amending this
record to *Linux or macOS*: *Go ahead*. The design below is the worker's
drafting, for the owner to strike.

- **A test computer is Linux or macOS**, where the amendment of 2026-11-24
  said *The test computer is Linux*. The account's own shell, bash or zsh,
  only starts pwsh, and pwsh runs the computer's side,
  `Invoke-XmipTestComputerRemote` and the files beside it, sent in the ssh
  command each time, gzip-compressed, since ssh's command line crosses
  Windows, which takes none over 32767 characters. The probe refuses a
  computer lacking pwsh, rsync, tar or git, naming each; bash, GNU's `find`
  and `xargs`, util-linux's `flock` and `setsid` and `/proc` are asked for
  no more. `XDG_RUNTIME_DIR` is named for a run only where the system has
  `/run/user/<uid>`, which macOS has not.
- **The locks are the estate's one**, `Lock-XmipFile`: a file opened
  sharing nothing, an flock .NET takes on Linux and macOS and util-linux's
  own on Linux, so a run started by the tooling before this amendment and
  one after hold the same `~/slot<n>.lock` alike. `Lock-XmipDeployState`
  and the send's lock, which each opened theirs, take theirs through it.
- **A holder holds a run's locks.** .NET's lock is no handle a child
  inherits, and disposing it lets go for every process sharing it, so the
  run's processes cannot hold it as they held util-linux's. The start ssh
  runs starts the run's holder detached, a session of its own as `setsid`
  made one (.NET 11's `ProcessStartInfo.StartDetached`), shows what it says
  and ends with the start's exit code, which lets ssh go. The holder takes
  the copy's lock and a build slot, starts the command, and holds both until
  a pipe whose write end every process of the run inherits has no writer
  left: until the run's last process has ended, as before. It starts
  nothing later on its own (the owner, 2026-09-12).
- **A wait whose console has gone still starts nothing.** The holder goes
  on only once the start has shown the line saying a slot was taken, and
  the start writes through a stream that fails where nothing reads it, as
  the console's own writer does not.
- **Who holds a slot** is its holder's record beside it,
  `~/slot<n>.holder`: the process, since when and the copy it builds,
  checked against the processes running, where a walk of `/proc` found
  every holder. A slot held by anything else is said to be held.
- **A receive takes what is gone through .NET**, each file and then every
  folder left empty, where GNU's `xargs` and `find` took them; tar unpacks
  what changed, as before.
- **rsync stays.** macOS 15's `rsync` is openrsync; with the arguments the
  copy is made with, `-a --delete` and the six `P` filters, it kept and
  deleted the same paths as rsync 3.2.7 on Linux (tried 2026-11-27).

Proved by `test/TestComputer.Test.ps1` — a receive and its refusal while a
run holds the copy, run on every system; the probe's refusal naming each
tool missing; and, where rsync is, a start that holds its copy and slot
until the run's last process has ended and refuses a second, and a wait for
a slot that says who holds it and then starts — and by Core.Internal and
Core.Estate run through `-ComputerName` on pluto, Linux, and on a macOS 15
computer. On macOS, Core.Estate's failures are the estate's own there, not
the test computer's: open problems 215 (a copy fails the offline tests until
fetched), 220 (macOS's git is below the estate's floor) and 221 (the
deployment's tests reach the host's refusal first).

## Amendment, 2026-11-28: the Reference Environment's file and its short name

**Provenance.** The owner, 2026-11-28: *Lets keep the file name as
Xmip-reference-environment, add a short name to be shown, use CRE for the
short name*; then *The short name should be declared in the xmip file*; and
*Also all UI need to use tooltips for explanation and underlying
information.* What the short name may be and what its tooltip carries are
the worker's drafting, for the owner to strike.

- **The file.** The Reference Environment is
  `test/core/system-test/configuration/Xmip-reference-environment.xmip`,
  named as its deck is, `asset/brand/presentation/Xmip-reference-environment.pptx`;
  `cluster.xmip` stays what any cluster's file is called where nothing
  names it otherwise. Nothing finds the file by its name: the System Tests
  compile it in (`reference_environment`), the tooling and its tests read
  its path from `Get-XmipSystemTestLayout`, a cluster's file is told by the
  nodes it declares (`configure::document_kind`, `test/NodeName.Test.ps1`), and the
  VS Code designer is offered on any `.xmip` file.
- **The short name is declared in the file**, `[service] short_name`, in
  the table that describes the cluster, as CRE. It is no cluster name: the
  file still names none, and a run's `-Cluster` still does. It is one to
  twelve letters, digits or hyphens, the first a letter
  (`configure::ShortName`), and the reader refuses any other in words, as
  `[service]` now refuses a key it does not read. The slice gives it to
  every node, so a node's signed slice carries it.
- **Every surface shows it** where it shows the cluster's name, with a
  tooltip carrying the file's name, the short name, the name the run gives
  the cluster and the file, one rule for all, `operate::surface::cluster_named`,
  asked Rust to Rust and through `xmip_cluster_said_v1`. A publication says
  how its cluster is named under `[cluster]` (`observe::Naming`), which
  `xmip_operate.h` section 8's head carries as `short_name` and
  `cluster_file`: a node publishes the short name its slice gives, a
  monitoring node's gathered view the one its members give, and the System
  Tests' roll the short name and the file. A node does not know the file
  it was sliced from, so its tooltip says no file. Shown by `xmip health`,
  `Get-XmipHealth` and the prompt; the status bar, the cluster chooser and
  the drill's crumbs of the Web and the Desktop, the phone among them; the
  Desktop's Configure page; and the VS Code designer's title.
- **A document says the short name the file declares**, never the literal:
  the literal stands in the file alone, and a test reads it from the file.

Proved by `configure`'s `service` tests (the reader, the refusal, every
slice carrying it), `observe`'s publication test, `operate`'s
`cluster_named` and `ffi` tests and the designer's views test, the System
Tests' `reference_environment` test, `Xmip.Surface.Test`'s
`ClusterNamedTest`, and `test/NodeName.Test.ps1`, which finds the short
name the Reference Environment declares nowhere but in that file.

## Amendment, 2026-11-28: the cluster's file names the cluster, and the Reference Environment is every test's

**Provenance.** The owner, 2026-11-28, of a roll started
`Start-XmipTest -Suite Core.System -Cluster CT`, whose operator web view
showed CRE in the crumbs and the status bar and CT in the rolling run line,
the tooltips and the scope `xmip:///CT`: *Cluster name CT rolled by, that is
not what we want*; asked whether the file should name the cluster or CT
should stay internal: *CT should not exist*. Earlier the same day: *Lets keep
the file name as Xmip-reference-environment, add a short name to be shown,
use CRE for the short name*; *The short name should be declared in the xmip
file*. And while this was built: *CRE should evolve for all tests*. What
follows beyond those words is the worker's drafting, for the owner to
strike.

- **The file names the cluster.** A cluster's name is its file's
  `[service] cluster_name`, or, where it declares none, its `[service]
  short_name`: one rule, `configure::cluster::cluster_name`, which the
  slicing, the runtime's signing, the designer's views
  (`xmip_cluster_views_v1`'s `cluster`), PowerShell's `Get-XmipClusterName`
  and every language's test fixture ask. A slice for another name is
  refused, naming both (`configure::slice_named`), and `configure::slice`
  slices a file that names its cluster as that cluster. The Reference
  Environment declares its short name and no `cluster_name`, so its short
  name is the cluster's name everywhere: the scope root
  `xmip:///<cluster>`, the run's own file `<Path>/<cluster>.xmip`,
  `<cluster>-snapshot.xmip` with the history and the activity named the
  same way, every process `xmip-system-test-<cluster>-…`, every node's
  local endpoint `xmip-<cluster>-<node>`, the image and service folders,
  and on virtual machines `.local-work/deploy/<cluster>` and the network
  `Xmip-<cluster>`. This replaces the amendment above where it says the
  short name *is no cluster name* and a run's `-Cluster` still names the
  cluster.
- **The run names no cluster.** `-Cluster` is deleted, with every use,
  from `Start-XmipTest` (Core.System, Core.Systems, Core.Demo and a group
  started by `-Suite *`), `Stop-XmipTest`, `Get-XmipTestStatus` and
  `Deploy-XmipEnvironment`, and `Write-XmipTestCluster` writes the run's
  file under the Reference Environment's own `[service]`. Every clause of
  this record that has the run or `-Cluster` name the cluster — the
  amendments of 2026-09-30, 2026-10-21, 2026-11-10 and 2026-11-25 among
  them — reads as this one says, and so do ADR-0015's, ADR-0052's,
  ADR-0056's and ADR-0059's (each amended the same day). A run is picked
  by its suite, its tests or its pid; where a command would choose among
  clusters it chooses by the cluster file's path, never by a typed name.
- **A cluster rolls once on a computer.** A second roll, or demo readiness
  check, of a cluster already rolling or building on this computer is
  REFUSED in words, whatever area or tree started the other: its nodes'
  local endpoints would collide. The run records of the area are asked,
  and the process names of the cluster's roll and cluster process on the
  whole computer (`Get-XmipClusterRollingHere`).
- **Two clusters at once are two files.** A roll compiles the Reference
  Environment in, its Parties, Applications and far ends, so a second
  cluster file is not rolled beside it yet: open problem 249.
- **The Reference Environment is every test's cluster.** `test/cluster.xmip`
  and `test/other/cluster.xmip` are deleted with every use: Rust's
  `configure::fixture::test_cluster`, .NET's `TestCluster.Read` and
  PowerShell's `Get-XmipTestCluster` read the Reference Environment and
  name it by the one rule, and no fixture reads a variable:
  `XMIP_TEST_CLUSTER` is gone, the roll's own run file reaching it as
  `XMIP_SYSTEM_TEST_CLUSTER_FILE`. A test of two clusters takes the
  second's name from its fixture, derived from the first's, `<name>-other`
  (`TestCluster::other`, `TestCluster.ReadOther`), and no file is kept for
  it; the .NET snapshot fixtures carry the Reference Environment's names.
  What the two files held that a test needed the Reference Environment
  already holds — a node of every role, two Storage nodes in the order
  `[storage]` lists them — and it grows whenever a test needs what it
  lacks. Tests still find nodes by declared role or place and write no
  name (`test/NodeName.Test.ps1`). Its larger drawing showed a defect the
  smaller files hid: open problem 250.
- **The tooltip says the cluster once.** It names the short name only where
  it is not the cluster's name (`operate::surface::cluster_named`), so the
  Reference Environment's reads: its file's name, the cluster, the file.
- **Two shipped configurations follow its roll by name.** The command
  line's `cli.toml` and the PowerShell module's `powershell.toml` follow
  `<cluster>-snapshot.xmip` of the Reference Environment's roll, the only
  places outside that file the short name stands, each held to the file by
  `test/NodeName.Test.ps1`, as the snapshot fixtures are.
- **The CT convention is struck.** The amendment of 2026-09-30's last
  bullet, how the assistant's test cluster is started (`-Cluster CT …
  -Hidden`), no longer holds; `-Hidden` had already gone. Nothing names CT,
  and `test/NodeName.Test.ps1` treats it as a struck name.

Proved by `configure`'s `cluster`, `service` and `fixture` tests,
`operate`'s views and `cluster_named` tests, the System Tests'
`reference_environment` test, `test/XmipTest.Test.ps1` (the cluster named by
its file and by no typed name, the run's file under the Reference
Environment's `[service]`, a second roll refused), `test/Demo.Test.ps1`,
`test/DeployEnvironment.Test.ps1` and `test/NodeName.Test.ps1`.

## Amendment, 2026-12-05: a container's UDP port is published as UDP

**Provenance.** Open problem 173. Decided by the assistant while building,
to be told to the owner.

- **Published over its protocol.** *Every port each node and far end says
  it listens on (`--listening`) is published*, above, held for TCP alone:
  the reader kept only `/tcp` lines, and a UDP Receive Location's port went
  unpublished. `--listening` says `/udp` now (ADR-0015, amendment
  2026-12-05); `Get-XmipListeningPort` keeps each `<port>/tcp` and
  `<port>/udp`, once, and `New-XmipSystemTestContainer` publishes a UDP one
  as UDP, `-p 127.0.0.1:<free port>:<port>/udp`, beside a TCP listener on
  the same port.
- **The roll is told what it dials.** `XMIP_SYSTEM_TEST_PUBLISHED` holds
  the TCP listeners, `name:port=address:port`, as before: the roll dials a
  node's operate listener and a far end's control port, and sends nothing
  to a UDP listener from this computer.

Proved by `test/SystemTestContainer.Test.ps1`.

## Amendment, 2026-12-05: the demo's Desktop is started as an operator starts it, and acts over the roll; the extension part loads the language server's runtime library

**Provenance.** The coordinator's brief of 2026-12-04, from a reading of
the demo's run sheet against the code: the run sheet started the Desktop
over a snapshot through the module's private functions, since no exported
command did; the Desktop the check started opened with no role, an
Observer, where the first amendment of 2026-11-11 has the demo show Retry,
Dismiss, Replay and Pause from it; the extension part never built the
runtime library the language server loads; and the amendment of
2026-11-10 still started the check with switches since deleted. The
owner's standing rule applies: as few cmdlets as possible, a new act on a
known noun is a parameter (ADR-0014). What follows beyond the brief is the
worker's drafting, for the owner to strike.

- **One start for the Desktop, the operator's.** `Start-XmipOperationWeb
  -Desktop` builds the Desktop operations app, writes the `gui.toml`
  deployed beside its executable from the source the build deploys it
  from, starts it in its own folder, audited with its pid (ADR-0062), and
  with `-PassThru` returns an `Xmip.Desktop`. The deployed copy keeps every
  key of the source's and names in its `[Xmip]` table the clusters the call
  or the pipeline names, one surface each, as the web host is told them
  (`Get-XmipOperationCluster`, the one list both are told); over nothing it
  is the source's own. It takes the web host's `-Snapshot`, `-Local`, the
  pipeline (`Get-XmipTestStatus | Start-XmipOperationWeb -Desktop`) and
  `-PassThru`; `-Url`, `-Certificate`, `-PrivateKey`, `-TrustAnchor` and
  `-Tester` are the web host's alone and refused beside it. It is refused
  off Windows, the app being the Windows build alone (ADR-0014, amendment
  2026-11-02). A switch, not a cmdlet: the act is the web's, opening a
  surface over the clusters named, by another app. The check's *desktop*
  part calls it, so the run sheet and the check start the app one way;
  `Start-XmipDemoDesktop` and the check's own build and document writer are
  deleted with every use.
- **Over a roll, the tester directory.** Where a snapshot named is a System
  Tests roll's (`Test-XmipOperationRoll`, the one rule the web host is told
  `--Xmip:Directory=tester` by), the deployed `gui.toml` names `Directory =
  "tester"`, so the user the app runs as acts with every role, as ADR-0009
  has a host over a roll do (amendments 2026-09-14 and 2026-10-06). No new
  decision on who may act: the Desktop is told what the web host over the
  same roll is told, and anywhere else an unstated role still grants
  nothing. The *desktop* part reads the deployed copy and fails, naming
  what it found, where it names no tester directory, before its minute's
  wait.
- **The extension part loads the runtime library.** `xmip-lsp` loads
  `xmip-core-operate`'s library, `xmip_core_operate`, on its first
  validation, from `--runtime` or the extension's `xmip.runtime.library`
  setting, and the check built none, so a tree whose library would not
  build or load passed. Now the part builds it from this tree as the
  estate's tooling does (`Build-XmipRuntimeLibrary -Fresh`), starts
  `xmip-lsp` told its path (`Start-XmipLanguageServer -Argument`), and
  after `initialize` asks `xmip/validate` of the Reference Environment, the
  file the demo opens (`Test-XmipLanguageServer`). The part passes only
  where the server answers with that library, and says in words the
  library, how long it took and the runtime's verdict, valid or how many
  problems and the first; an error, `RUNTIME_UNAVAILABLE` among them, fails
  it with the server's message.
- **Corrections.** The amendment of 2026-11-10 started the check with
  `-Cluster C1` and listed `-Hidden` among its switches, and refused a
  start with no `-Cluster`: `-Hidden` was deleted on 2026-11-25 and
  `-Cluster` on 2026-11-28, so the check is started `Start-XmipTest -Suite
  Core.Demo -Stress Realistic -Tester <person>`, with at most one of
  `-Process`, `-VirtualMachine` and `-Container`. Its *extension* part named
  `Invoke-XmipPatchedBuild`, gone since the amendment of 2026-11-20, and its
  last bullet named the library `xmip_core_runtime`, which is
  `xmip_core_operate`. Each is corrected in place, pointing here.

Proved by `test/Demo.Test.ps1` (the deployed `gui.toml` over a roll, over
another snapshot and over nothing, from either shape PSToml returns, the
source never written; the *desktop* part through `Start-XmipOperationWeb
-Desktop`, refused where the app would open as an Observer; the language
server's answers to `xmip/validate`; the *extension* part building the
library and handing its path to the server), and
`test/SystemTestAuthority.Test.ps1` (`-Desktop` told the roll's snapshot
and the tester directory, no web host started, a snapshot that is no
roll's told none, the web host's switches refused beside it, and the start
refused off Windows). The check itself was not run with this amendment.
