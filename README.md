# Xmip

![Xmip](asset/brand/xmip-logo.png)

**Accountable messaging and integration, under your control.**

> **Release status.** `main` is Xmip Continuum, the continuously evolving
> project stream. There is no Xmip Linear release yet.
> [release-model.md](doc/governance/release-model.md) defines both.

Xmip is an on-premises-first, cloud-installable messaging and integration
platform for organizations that must connect systems reliably without making
a cloud provider their control plane.

Xmip accepts data, validates what it has accepted, records responsibility for
it, processes it, and attempts every configured delivery. A Message does not
disappear when something goes wrong: its Journey, evidence and outcome remain
available so an operator can see what happened and decide what happens next.

Written in Rust and licensed AGPL-3.0-or-later, Xmip runs on Windows, Linux
and macOS — from one server or edge device to an on-premises cluster or nodes
in a cloud of your choice. It operates without internet access.

## Why Xmip

| Need | Xmip's answer |
| --- | --- |
| Keep data and operations under organizational control | On-premises first, air-gap capable and cloud-installable, with no hosted control plane. |
| Know what happened to every accepted Message | Durable Messages, checkpointed Journeys, explicit outcomes and a persistent Audit. |
| Find integration failures without archaeology | One operational model: the worst scope, its Status and its evidence, on every surface. |
| Connect old, current and specialist systems | Contracts, transports and processing capabilities are independent Modules behind a stable C ABI. |
| Change the platform without replacing it | Small capability boundaries, explicit dependencies and one repository per Module. |
| Avoid another opaque integration black box | Source-available implementation, recorded architectural decisions and machine-checked rules. |

Xmip deliberately carries forward the integration-server concepts that worked
— Receive Locations, Work Processes and Send Locations — while correcting the
failure modes its decision record names.

This repository is the root of the Xmip estate: the manifest that names every
Xmip repository, the architecture models, the decision records, the
governance, and the PowerShell module that maintains them. Module
repositories are mounted under `module/` as git submodules.

| Reader | Start here |
| --- | --- |
| Trying Xmip on your own computer | [Getting started](doc/getting-started.md): clone, build, configure, carry a file in to a file out, watch it |
| Viewing the project overview | [Presentation and video](asset/brand/presentation/README.md) |
| New to Xmip | [Beginner](#beginner) |
| Responsible for the engineering | [Chief Engineering Officer](#chief-engineering-officer) |
| Evaluating Xmip for an organization | [Chief Information Officer](#chief-information-officer) |
| Running Xmip | [Operator](#operator) |
| Building Xmip or a Module | [Developer](#developer) |

---

## Beginner

Xmip accepts Streams from applications, files, queues, databases, mailboxes and
devices. It decides whether each arrival is acceptable, turns accepted content
into a Message, and the Message travels through Xmip, processed and delivered
to each destination, every way it travels recorded as a Journey. If a delivery cannot
complete, Xmip keeps the state and reports the reason instead of treating a
transport acknowledgement as a successful application delivery.

### The terms to begin with

A Stream arrives, and its arrival is audited before anything else. It is
deserialized and validated against a Contract
([decided, not built](doc/architecture/estate-map.md#arrival-validation)); if that fails, the refusal
is reported, the Stream is disregarded, and the failure is audited. If it
holds, the content is published into Xmip as a
Message, and where a Subscription picks the Message up it travels on, its
Journey recorded, to a Work Process, a Send Port or a Send Port Group. The terms, in that order:

- **Stream.** What arrives at a Receive Location: bytes from a file, a
  socket, a queue, a mailbox, the rows a SQL statement returns, a device on
  a bus. A Stream belongs to the sender until Xmip accepts it. Receiving
  one through a node's gates is
  [built, in the assembled service](doc/architecture/estate-map.md#arrival): `xmip-service`
  identifies each Stream by what its transport carries — the certificate a
  TLS handshake verified, its peer, a bearer token, an API key, a Basic
  user — receives one over a tcp Receive Location that terminates TLS from a
  Party its `accept` names, and refuses any other at authentication,
  auditing the attempt with its claim. A file dropped in a file Receive
  Location that accepts `circumstance` — the drop folder's implied identity
  — is received, routed by a Subscription and written in the directory a
  file Send Location's address names, under the name it was dropped under:
  one node on one computer, file in and file out. A Location is entered by
  its address alone, the scheme choosing the transport — a path,
  `ftp://` or `ftps://`, `sftp://party-x@host/in`, `http://` or `https://`
  — and an SFTP server's host key is pinned on first contact (ADR-0064 and
  ADR-0019, amendments 2026-10-28).
- **Auditing.** The first thing that happens to an arrival, and the last
  to every outcome: the durable record of what Xmip did and how it came
  out. Every step below carries a note of what it audits. Entry, refusal,
  leaving, assignment, transformation, passing on, pickup, sending and
  every failure are always audited; policy may add to that list and never
  take from it. A failure is kept in its failure-time state, with the
  Message, the place and the reason, so it can be inspected, explained,
  retried or replayed. The record is what settles a dispute between two
  parties about what was sent and what was received.
- **Contract.** The rules for acceptance. A Stream is deserialized and must
  be well-formed and, where a Contract is named, conform to it. A Stream
  that fails is refused: the refusal says where and why, and the Stream
  stays the sender's responsibility. Holding a Stream to a named Contract
  is [decided, not built](doc/architecture/estate-map.md#arrival-validation): until it is, a node
  refuses to start a Location that names one.
  *Audited: the validation, and the refusal with its place and reason.*
- **Message.** Validated content, published into Xmip. A Message's content
  is immutable, written to disk before anything acts on it, and never lost;
  what Xmip learns about it at arrival is added to its context under the
  same identifier. Assignment and transformation do not change it; each
  writes a new generation of it, and every generation is kept
  ([decided, not built](doc/architecture/estate-map.md#artifact-steps)).
  *Audited: entry into Xmip, once per Message.*
- **Subscription.** What picks a published Message up: a Work Process, a
  Send Port or a Send Port Group declares the Messages it wants. A Message
  is published once and every Subscription that matches it opens one
  Journey; publishing creates no new Message. A Message no Subscription
  picks up goes to the Dead Message Queue, which is not a dead letter
  queue: nothing failed, nothing wanted it, and it is republished once the
  Subscription is corrected. A Subscription is configuration, added and
  removed in the Xmip Application that draws it, a section of the
  cluster's one `cluster.xmip`; an operator
  pauses one — what it matches is held in the node's runtime store, nothing
  lost, surviving a restart — and resumes it, and what it held is picked up
  oldest first
  ([ADR-0013](doc/decision/ADR-0013-journey-model.md), amendment 2026-09-30).
  *Audited: each pickup, by which Subscription, and a Message nothing
  picked up.*
- **Journey.** Metadata on a Message: the record of its travel to one
  Subscription, begun where that Subscription matches it and ended when the
  Message is sent out as a Stream or the Work Process answers. It is
  checkpointed and survives a restart, and it ends Completed, Failed, or
  Dismissed when an operator stops the Message on purpose.
  *Audited: its beginning, each passing on, and how it ended.*
- **Processing.** What a Work Process does when a Subscription starts one:
  a definition running step by step and answering with a Message, no
  Message, or waiting for something named; a Message it answers with is
  published into Xmip like any other. It is not an operating system
  process, it receives no Streams and delivers nothing outside, and its
  state belongs to the cluster, never to a thread or a node. A Message bound for a
  Send Port has no Processing. A node declares and plans its Work Processes
  ([built, in the assembled service](doc/architecture/estate-map.md#process-declaration)); compiling
  one at design time and running it are
  [built, in the assembled service](doc/architecture/estate-map.md#process-execution): a BPMN 2.0
  design compiles to a Work Process unit a node loads through the C ABI, and
  the node's Work Process step takes a turn of each Instance from the Ledger,
  holding no thread while it waits (ADR-0066, amendments 2026-10-22 and
  2026-11-24). An Instance keeps values of its own across every Message it
  takes — its design's data objects — and its history of Messages, and
  every surface lists each Work Process's Instances; a Message that failed
  at one takes Retry and Dismiss (ADR-0066, amendment 2026-11-25).
  *Audited: the start, each step's outcome, and the answer.*
- **Assignment.** Setting values in a Message's context, from a literal or
  from another value, in order. It belongs to a Work Process alone and
  creates a new Message generation, as transformation does; publishing does
  not.
  *Audited: every assignment and every transformation, with the generation
  it wrote.*
- **Send.** A Send Port delivers a Message through its Send Locations; a
  Send Port Group is several Send Ports subscribed as one, so one Message
  goes to each. A transport acknowledgement is not an application delivery,
  and every surface names the exact Location.
  *Audited: every sending, and the Message leaving Xmip.*
- **Resilience.** Every delivery and every call out is an attempt, and a
  guard is asked before each attempt whether it may go, must wait, is refused
  or is answered by a fallback, and after it whether the outcome stands, the
  attempt is repeated, or the work is given up. Retry, timeout, circuit
  breaker, rate limit, bulkhead and fallback are the six guards
  ([ADR-0048](doc/decision/ADR-0048-a-resilience-technology-is-a-guard-on-the-attempt.md)).
  A guard judges; it never runs the operation. The six exist as guards
  ([built, not in the assembled service](doc/architecture/estate-map.md#resilience-guards)); a Send
  Port's retry is the retry guard, which judges each try that did not send
  ([built, in the assembled service](doc/architecture/estate-map.md#send-port-retry)); the guards
  configured on a Send Port Group, Send Port and Send Location, and a
  timeout that interrupts an attempt, are
  [decided, not built](doc/architecture/estate-map.md#send-resilience). Retrying and Failed are
  counted at every scope and shown on every surface.
  *Audited: every failed attempt, and the giving up, with the Message in
  its failure-time state.*
- **Retention.** For the data it holds Xmip does two things over time: it
  retains a Message while it is live and archives it when its retention
  window passes. It never deletes. What becomes of an archive is the archive
  owner's decision, not Xmip's
  ([ADR-0040](doc/decision/ADR-0040-xmip-retains-and-archives-it-does-not-delete.md);
  archiving by retention window is
  [built, not in the assembled service](doc/architecture/estate-map.md#retention-archiving): the
  System Tests run it, a node does not).
- **Status.** Every leaf has a mood: Fine, Paused, Working, Stressed,
  Exhausted or Done. A scope above a leaf is Holding when a leaf beneath it
  needs attention, and it carries that leaf and its evidence, so the worst
  Status beneath a scope says where to look. Receive, Process and Send are
  the three stages every surface counts and colors.

The full vocabulary is in [`doc/terminology.md`](doc/terminology.md).

### Install

Xmip installs as one node on one machine, started by the operating system
with the machine and operated from it at once
([ADR-0015, amendment 2026-10-13](doc/decision/ADR-0015-packaging.md);
[`deploy/package`](deploy/package/README.md)). Nothing is published yet:
build the package from the estate ([Getting started](doc/getting-started.md), then
`Build-XmipService -Site personal-computer -CargoArgument '--release' -Package msi, archive`).

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Installer | MSI, x64 and arm64, and a winget manifest | `.rpm`, built and installed on AlmaLinux; `.deb`, built by the same definition, installed nowhere yet | `.pkg` (written, not built yet) |
| Install | `msiexec /i xmip-<version>-<site>-x64.msi`, elevated | `apt install ./xmip-<version>-<site>-linux-x64.deb` or `dnf install ./xmip-<version>-<site>-linux-x64.rpm` | open the `.pkg` |
| Programs: `xmip-service`, the runtime library, `xmip` | `Program Files\Xmip\bin` | `/opt/xmip/bin` | `/opt/xmip/bin` |
| `xmip`, the command line, on `PATH` | `Program Files\Xmip\bin`, on the machine's `PATH` | `/usr/bin/xmip` | `/usr/local/bin/xmip` |
| Configuration, data, audit, logs | `ProgramData\Xmip` | `/opt/xmip` | `/opt/xmip` |
| The service | Windows service `xmip-<node>` | systemd unit `xmip-<node>` | launchd daemon `xmip-<node>` |

The installer writes a starter configuration, `config/cluster.xmip` — one node
named after the machine, offline, operated on this machine through its
local endpoint `xmip-<node>` by the account that installed it, its one
operator — unless one is there already, and starts the
service; beside the programs it writes `bin/cli.toml`, unless one is there, so `xmip` follows that node. Give the MSI `XMIP_NODE=<node> XMIP_CLUSTER=<cluster>` to name them
yourself. Removing Xmip stops and removes the service and keeps your
configuration, data, audit and logs. The portable archive is for no
installer at all: its [README](deploy/package/archive/README.md) says how to
register the service yourself, or run the node in a terminal.

Builds are Windows-only for now: the zip is built and run; the MSI is
written and not yet built, because WiX Toolset 7, which builds it, needs
its Open Source Maintenance Fee EULA accepted on the building machine first,
and that decision is the owner's; the Linux `.rpm` is built on Linux and
installed on AlmaLinux by both environment templates (ADR-0015, amendment
2026-11-11); the `.deb` is built on Linux by the same definition and
installed nowhere yet; the macOS `.pkg` is written and not yet built.
A one-machine node needs the `storage` role in its
site to start on its own, as the example site `personal-computer` has; the
starter configuration `--install` writes declares it for its one node.

### First run

[Getting started](doc/getting-started.md) is the first run, step by step,
and its one home: what a machine needs, the clone and the estate's
PowerShell module, building the Xmip Service, and a node of your own that
carries a file in to a file out, watched in the web view. The System Tests,
Xmip's own integration rehearsal, are *Rehearsal*, under Operator.

Nothing in Xmip starts on its own. You name a cluster and its nodes, you
start them when you want to, and you stop them. Every command that changes
state accepts `-WhatIf`. `Get-Help Start-XmipTest -Full` documents every
parameter.

---

## Chief Engineering Officer

Xmip is engineered around one promise: after it accepts responsibility for a
Message, the system can say where that Message went, what acted on it,
whether delivery completed, and why work stopped when it did not.

### Architectural choices that serve that promise

| Engineering concern | Xmip's choice | Consequence |
| --- | --- | --- |
| Correctness under failure | Persist before execution; checkpoint each Journey ([runtime-model.md](doc/architecture/runtime-model.md)). | A restart resumes durable work instead of reconstructing intent from logs. |
| Throughput and predictable resource use | Rust throughout the message path. | Memory safety without a garbage-collected hot path. |
| Extensibility | A versioned C ABI, one trait table per capability, and a host that opens a Module at run time ([ADR-0012](doc/decision/ADR-0012-module-boundary.md), [ADR-0057](doc/decision/ADR-0057-a-vtable-is-a-promise-only-a-loader-is-a-saving.md)). | A Module is written in Rust, or in .NET unless excluded, and in another language only when configuration invites its runtime ([ADR-0018](doc/decision/ADR-0018-service-and-host.md)); it is kept in its own repository, and opened as a shared library the host holds to the trait version the loading capability asked for ([built, in the assembled service](doc/architecture/estate-map.md#module-loading): `xmip-service` opens the libraries a node's configuration names as it starts, a Work Process unit's table the one the message path calls, and every other technology is linked, so adding one means rebuilding the service with `Build-XmipService`). A .NET Module on threads in the Xmip Host Service, and another runtime's in a process of its own unless configuration invites it in, are [decided, not built](doc/architecture/estate-map.md#other-runtime-module). |
| Acceptance | A Stream is accepted only when well-formed and, where a Contract is named, conformant ([ADR-0042](doc/decision/ADR-0042-a-contract-holds-well-formedness-always-and-conformance-when-named.md); [decided, not built](doc/architecture/estate-map.md#arrival-validation)). | Responsibility transfers to Xmip at one explicit point, and durability follows it. |
| Operational consistency | The `xmip` command line, PowerShell and both GUIs read one shared operator model ([ADR-0014](doc/decision/ADR-0014-operator-surfaces.md), [ADR-0052](doc/decision/ADR-0052-the-operator-surfaces-share-one-model.md)). | A scope, a Status and its evidence mean the same thing on every surface. |
| Safe observation | The runtime publishes snapshots asynchronously; observation never queries the message path ([ADR-0027](doc/decision/ADR-0027-the-operator-boundary.md)). | Monitoring cannot slow or stop what it watches. |
| Deployment flexibility | The same node model on Windows, Linux and macOS; current platforms only ([ADR-0021](doc/decision/ADR-0021-current-platforms-only.md)). | Device, edge, computer, server and hosted nodes, and the clusters made of them, are one product. |
| Architectural memory | Accepted decision records and executable governance tests. | Tradeoffs survive staff and assistant turnover. |

### Message ownership and failure boundaries

A Stream is not a Message merely because bytes arrived. Xmip accepts only
well-formed content and, where configured, content conforming to its Contract
([decided, not built](doc/architecture/estate-map.md#arrival-validation)).
Acceptance transfers responsibility to Xmip; durability therefore precedes
execution. Routing creates Journeys; assignment and transformation create new
immutable Message generations.

A failure is persisted with the Message state, the Journey position, its
classification, its evidence and the identities involved. An accepted Message
that no Subscription matched goes to the Dead Message Queue; a failed Message
stays a failed Message. The two are not collapsed into one dead-letter queue,
because their recovery actions differ.

### Boundaries and scale

The architecture manifest, [`architecture.toml`](architecture.toml), is the
estate's dependency graph and the only place its repositories are counted.
Foundation defines what Xmip is; Capabilities define what it does; Technology
repositories implement those capabilities; Operations run and govern the
system; Platform repositories provide runtime-wide services. One repository
per module and per technology: what starts a node is mounted at
`module/foundation/<leaf>` or `module/platform/<leaf>`, every other module at
`module/<provider>/<domain>/<leaf>`, and a technology inside its capability. Dependency
rules are stated in the manifest, and `test/Layer.Test.ps1` holds the
direction: the graph is acyclic, a library depends only on libraries,
foundation only on foundation and libraries, a capability never on its own
technologies and a platform repository on no technology but a library's,
the breaches found the day it was written listed by name and only ever
fewer. A technology may depend on its capability, and operations consume
public contracts only
([repository-model.md](doc/architecture/repository-model.md); ADR-0058,
amendment 2026-11-13).

Receive and Send own orchestration, ports and locations. Direction-neutral
Transport Modules move Streams. Message Modules own representation. Contract
Modules own acceptance rules. Logic Modules own method and operation
semantics. A Handler is a runtime role, not a competing repository family.

### Governance and verification

The decision records, indexed by subject, are the memory of the estate. A
change that contradicts one is a new record or an amendment. Rust and
PowerShell style rules are gates in the test suite; length limits are
recommendations whose breach requires prior agreement and a recorded reason.
One command lands a change across every affected repository in dependency
order and refuses when a gate fails.

The System Tests ([ADR-0028](doc/decision/ADR-0028-the-xmip-system-test.md)) are
an integration test over time: every transport by every contract, round after
round, with injected faults, at four stress levels, with a cluster's nodes as
processes contending over real files and handing work receive to process to
send, publishing the snapshots the monitors read: they test the internals,
and the Systems Tests how nodes interact. A switch runs either, from the
same cluster file, on the virtual machines an environment's templates set
up first. The estate's suite holds a test for every defect that has reached an
operator's console.

The design record starts at:

- [`doc/architecture/runtime-model.md`](doc/architecture/runtime-model.md)
- [`doc/architecture/module-model.md`](doc/architecture/module-model.md)
- [`doc/architecture/repository-model.md`](doc/architecture/repository-model.md)
- [`doc/architecture/estate-map.md`](doc/architecture/estate-map.md)
- [`doc/architecture/deployment-model.md`](doc/architecture/deployment-model.md)
- [`doc/architecture/observability-model.md`](doc/architecture/observability-model.md)
- [`doc/decision/README.md`](doc/decision/README.md)

### Current maturity

The release status at the top of this page says which release this is. The
runtime, the operator surfaces and the System Tests are operational, and since
2026-09-19 the runtime opens a Module for real: it loads the shared library,
resolves `xmip_create_module_v1`, refuses a descriptor the loading capability's trait
version does not admit, and configures, starts and stops the contract
table through it, and turns a Work Process unit's — the same code for a C
Module and a Rust one
([built, in the assembled service](doc/architecture/estate-map.md#module-loading)); no Location
calls a loaded contract yet. Technologies are still linked rather
than loaded, and most technology
repositories are scaffolded and not yet written. The manifest records that
distinction for every repository, and it belongs in every technical
evaluation. [`doc/planning/open-problems.md`](doc/planning/open-problems.md)
lists what is undecided, in order, with options and a recommendation for
each. Routes are drawn in VS Code's designer and held in an Xmip Application,
a section of the cluster's one `cluster.xmip` (ADR-0064); Events are subscribed from any language (ADR-0065) and exported
over OTLP and Prometheus. The Monitor view is the first operator screen, with
the Configuration tree and the Topology beside it.

*Note.* The designs Xmip departs from are named in the decision records where
the departure was decided.
[`doc/planning/market-position.md`](doc/planning/market-position.md) holds
the comparison.

---

## Chief Information Officer

Xmip is for organizations whose integration problem is not simply moving
data, but keeping control and accountability while systems, Parties,
regulations and deployment models change.

### The organizational case

- **Control.** Xmip runs on infrastructure you choose. It has no hosted
  control plane and operates in an air-gapped environment. A node reaches out
  only where its configuration permits, and the software reports nothing to
  anyone.
- **Sovereignty.** Data, configuration, audit and operational evidence stay
  within the boundary your organization controls.
- **Continuity.** Accepted Messages are durable and Journeys survive
  restarts. The platform is designed around recovery, not optimistic
  delivery.
- **Accountability.** Audit records responsibility and outcomes; monitoring
  shows the current state. They are separate, so a live dashboard is never
  mistaken for the historical record.
- **Portability.** Windows, Linux and macOS are equal platforms. A hosted node
  is an option, not a dependency.
- **Inspectable architecture.** Source and decisions are available for
  security, procurement and engineering review.

### Where Xmip fits

Xmip targets estates that would otherwise evaluate an integration server, an
enterprise service bus or a hosted integration platform, and need an
on-premises or sovereign deployment choice. Existing integration knowledge
stays useful because familiar responsibilities survive, while Xmip removes
the shared-database bottleneck and separates transport, content, contracts
and operation semantics.

### Security and assurance

Three security profiles, `standard`, `enterprise` and `regulated`, set
identity isolation and whether the runtime stops rather than operate
unobserved ([deployment-model.md](doc/architecture/deployment-model.md),
section 4; [decided, not built](doc/architecture/estate-map.md#security-profile): no
configuration names a profile yet, and nothing enforces one). Identity is verified per protocol against the published
standards; authorization follows it; Receive and Send identities are
configured independently, because Xmip is the server on receive and the
client on send. Certificates are the first mechanism built: Xmip's own TLS
presents and verifies the certificate files an operator gives it, and the
web host serves with them; a node presents its `[provision.receive]`
certificate where a tcp Receive Location terminates TLS and verifies a
Party's against the anchors given there, and a Send Location presents none
yet ([built, in the assembled service](doc/architecture/estate-map.md#certificate-usage)). Provisioning
them — over ACME from any authority a node names, Let's Encrypt one option
for what Parties reach, the cluster's own authority between nodes, or
self-signed on a lone offline node — is
[built, not in the assembled service](doc/architecture/estate-map.md#certificate-provisioning);
`xmip-service` serves the cluster's authority as the premises' own ACME
service. Xmip is developed in Sweden and is source-available, which is
relevant where data sovereignty is regulated. Its AS4 and Peppol transports
are protocol software for the operator of a certified access point, which is
what European e-invoicing runs on; certification itself belongs to the
operator. The assembled service runs both, sending over HTTPS in Xmip's
own TLS where a Location's address asks for it, and 84 transports more: 86
of the 88 declared, among
them MLLP for HL7, SMTP, WebSocket, Kafka, MQTT, AMQP, IBM MQ, OPC UA,
Modbus, BACnet, CoAP, a serial line, M-Bus, wireless M-Bus through a USB
receiver stick, HART, IO-Link, CAN, CANopen,
J1939, raw Ethernet, EtherCAT, PROFINET, the SQL databases, the
vendors' S3, SQS, SNS, Kinesis, Azure Blob, Event Grid, Event Hubs,
Service Bus, Google Cloud Storage and Pub/Sub, which present the secret
their Location names, LoRaWAN, a node the network server a gateway's
packet forwarder points at, Bluetooth through the kernel's L2CAP sockets,
and Thread, Zigbee and WirelessHART on an IEEE 802.15.4 interface of the
kernel's, each proven carrying a file through a node to its own far end,
the CAN, Ethernet, Bluetooth and 802.15.4 ones on Linux
([built, in the assembled service](doc/architecture/estate-map.md#linked-transports),
which names every one and why each other is not).

### Licensing

Xmip is AGPL-3.0-or-later. There is no commercial license, no dual license
and no contributor agreement that could enable one
([ADR-0023](doc/decision/ADR-0023-licensing-model.md)). The platform cannot
be relicensed or withdrawn. Modules written against the C ABI are your own
work under your own terms: what a module links or compiles into itself — the
C headers, the bindings, `Xmip.Module` and the `dotnet new` templates — is
Apache-2.0 ([ADR-0075](doc/decision/ADR-0075-packages-for-developers.md),
clause 6), and so is each example a developer copies from
([ADR-0023](doc/decision/ADR-0023-licensing-model.md), amendment
2026-11-28). Organizations whose policy excludes AGPL will find that policy
engaged for the platform itself; the record acknowledges this.

### A responsible adoption path

1. **Prove the operational model.** Run the System Tests and inspect failure,
   recovery and monitoring behavior.
2. **Select one bounded integration.** Prefer a flow with a known Contract,
   clear ownership and a measurable delivery outcome.
3. **Run beside the incumbent.** Compare acceptance, throughput, evidence and
   recovery without making the pilot a migration event.
4. **Review the security profile.** Involve security, operations and data
   owners before moving responsibility for production Messages.
5. **Adopt a Linear release when one exists.** Until then, treat the
   Continuum as an engineering evaluation, not a supported product.

*Note.* Xmip is designed to succeed the previous generation of integration
servers, whose vendors now offer hosted services only. Its operator
vocabulary is deliberately theirs.
[`doc/planning/market-position.md`](doc/planning/market-position.md) holds
the comparison, including their lifecycles, sovereignty pressure, e-invoicing
and healthcare integration; it is planning evidence, not due diligence.

---

## Operator

Xmip gives an operator one job: keep accepted Messages moving, and know why
they are not moving when work stops. The operating model answers three
questions quickly: what is affected, what is Xmip doing about it, and what
evidence explains the current condition.

### One operational model

Every leaf has a mood: Fine, Paused, Working, Stressed, Exhausted or Done
([ADR-0041](doc/decision/ADR-0041-health-is-a-mood-and-does-not-propagate.md)).
A scope above a leaf is Holding when a leaf beneath it needs attention, and
Holding is never shown alone; it carries the worst affected leaf and that
leaf's evidence. An operator drills from the cluster into nodes, stages,
services and locations without asking the message path to count itself.

Four surfaces read one operator boundary
([ADR-0014](doc/decision/ADR-0014-operator-surfaces.md),
[ADR-0027](doc/decision/ADR-0027-the-operator-boundary.md)) through one
shared library, so they cannot disagree. An MCP client comes in the fifth
way, through the command line's own: `xmip mcp`, a Model Context
Protocol server whose tools are the read commands and whose resources are
the scopes, each an Xmip URI
([ADR-0071](doc/decision/ADR-0071-xmip-is-reached-over-mcp-through-the-command-line.md)).

| Surface | Best use |
| --- | --- |
| `xmip` | Text for a person; `--json` for one document; `--follow` for JSON Lines as things change, over SSH or a pipe. |
| `xmip mcp` | An MCP client's way in: MCP over standard input and output, read only, here or over SSH. |
| PowerShell module | The same answers as objects on the pipeline, composing with filtering, remoting and existing administration practice. |
| Web GUI | Serves many operators from one host, each by the role at the keyboard, with drill-down to the leaf. |
| Desktop | The same on one machine. Windows, macOS and Linux: .NET MAUI is cross-platform, Linux through Avalonia's backend for it ([preview](https://avaloniaui.net/blog/maui-avalonia-preview-1)). The same host on Android and iOS is the phone app: an Observer of nodes followed remotely, cluster health first (ADR-0014, amendment 2026-10-14). |

Every one of them operates a node — its health, figures and scopes, its
Journeys, Dead Messages and Subscriptions, the acts on them and the follow —
over gRPC to the node's operate listener, on this machine and another alike
([ADR-0014](doc/decision/ADR-0014-operator-surfaces.md), amendment
2026-10-13): on its own machine at the node's local endpoint (`--local`,
`-Local`, `Surface = "local"`), which every node serves, `xmip-<node>`
unless its `[operate] local` names another — a named pipe on Windows, a
socket in its node's folder elsewhere, named as the endpoint is,
`/run/xmip/<name>/<name>.sock` on Linux and `/var/run/xmip/<name>/<name>.sock`
on macOS, or in the folder `XMIP_RUNTIME_DIRECTORY` names for a node no
service manager started (ADR-0014, amendment 2026-11-15) —
the caller the user the operating system proves, a call waiting at most
`[tuning] local_timeout`, two seconds by default; from
another at its operate address (`--remote`, `-Remote`, `Surface = "remote"`)
inside Xmip's mutual TLS, the caller its certificate's subject. What has no
node behind it — validating, editing and slicing configuration, the
language server's design exports, module probing, the audit file and
Modules — is called across the C ABI directly.

Both GUIs show nine views: Monitor, the default, the board that follows
receive, process and send as the cluster moves; Configuration, the classic
tree of the whole cluster, held still; Topology, the cluster's own
communication, with the Parties that send into it on the left and those it
delivers to on the right; and Audit, what every Xmip program recorded, drilled
cluster → node → program → record, sorted by any column and filtered by scope
pattern, severity, action and time, all in the address
([ADR-0062](doc/decision/ADR-0062-every-xmip-tool-audits.md), amendment
2026-09-29); Subscriptions, every Subscription the cluster's nodes route by —
its name, the cluster and node, what it subscribes to, where it leads, active
or paused, what it picked up and what it holds — drilled cluster → node →
Subscription, which opens to its configuration as the TOML says and the file
it comes from, where an Operator pauses and resumes one and nobody removes one:
that is the TOML configuration's
([ADR-0013](doc/decision/ADR-0013-journey-model.md), amendment 2026-09-30);
and Event subscriptions, every Event subscription the cluster's nodes hold —
the subscriber, a Party; the cluster and the node that holds it; the action it
subscribes to; its state and what its queue did — drilled cluster → node →
Event subscription, where an Operator pauses, resumes and removes one
([ADR-0065](doc/decision/ADR-0065-events-are-subscribed-from-any-language.md),
amendments 2026-09-29 and 2026-09-30); Dead Message Queue, the accepted
Messages no Subscription matched, each with every Subscription's decline,
where an Operator replays one
([ADR-0052](doc/decision/ADR-0052-the-operator-surfaces-share-one-model.md),
amendment 2026-10-01); Secrets, what each Location presents to the party it
connects to, named and never shown
([ADR-0014](doc/decision/ADR-0014-operator-surfaces.md), amendment
2026-10-30); and Reports, every Report in one list, each with a plain icon
beside its words — a bolt for *Quick*, a Report that presents data that
already exists, such as the Audit, and an hourglass for *Takes longer*, a
Report that presents what a Quest probes first, such as the Regulation
Report, with how long its last probe took — and those not yet available
listed and said so
([ADR-0072](doc/decision/ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md),
amendment 2026-11-10). From any row the drill-down goes through the configuration
that declared the scope and ends at that configuration
([ADR-0052](doc/decision/ADR-0052-the-operator-surfaces-share-one-model.md),
amendment 2026-09-14).

A role comes from a directory, never from Xmip: the group membership a
remoting session proved, or the account behind an SSH key. An Observer
watches; an Operator also pauses, resumes and configures; a Developer also
opens the specific point's configuration from its scope
([ADR-0009](doc/decision/ADR-0009-security-roles-vs-actor-capabilities.md)).
The role is the caller's: each browser, the desktop's user and each remote
surface is the caller its connection proved — the subject of a client
certificate the host or the node checked, or on a node's local endpoint the
account the operating system names; the desktop's, the user running it — and
one nothing proved watches and acts on nothing. Loopback proves where a
caller is, not who: a tcp connection over it presents a certificate like any
other (open problem 35). Both GUIs grant a caller a role by one rule: a role the run states
(`Role` in `gui.toml`, else `XMIP_ROLE`) is every proven caller's; else
the directory the host is told (`Directory`) answers; else Observer. A node's
operate listener grants each caller it proved — by certificate, or on its
local endpoint by the operating system, which lets open it only the node's
account, the machine's administrators and whom `[operate] admit` names —
the role its own name is listed with in `[operate] observers`, `operators`
or `developers`, and a caller no list names nothing (ADR-0014, amendments
2026-10-12, 2026-10-13 and 2026-10-21; ADR-0009, amendment 2026-11-07). The
System Tests' directory is a fake one that allows the tester, and
`Start-XmipOperationWeb` names it for a host over a roll. Every act passes one
gate as its caller, never under a name the caller gives, refused in words
where the caller's role may not act and audited as that caller either way
(ADR-0009, amendments 2026-10-03 and 2026-10-06).
Observation reads snapshots the runtime publishes and never enters the
message path. Audit is the durable record of actions and outcomes; a live
monitor is not a replacement for it.

Every Xmip program audits, not only the runtime
([ADR-0062](doc/decision/ADR-0062-every-xmip-tool-audits.md)): the monitors,
`xmip`, both PowerShell modules, the System Tests and the language server
record what they start and stop, every act taken through them and every
failure, through `xmip-core-audit`. A program's records go to `audit.toml` in
the directory its configuration names as `AuditDirectory`, else the one
`XMIP_AUDIT_DIRECTORY` names, appended before the act that recorded them
goes on ([built, in the assembled service](doc/architecture/estate-map.md#program-audit)); writing
them through Xmip Storage instead is
[decided, not built](doc/architecture/estate-map.md#audit-through-storage); the estate's tooling uses
`.local-work/audit`. When audit cannot persist a record, the operating
system's log holds it: the Windows Event Log under the source `Xmip`, the
journal or syslog on Linux (`journalctl -t xmip`), the unified log on macOS.

### Platforms and installation

Xmip supports current platforms only
([ADR-0021](doc/decision/ADR-0021-current-platforms-only.md)). Linux,
Windows and macOS are equal: the runtime, the `xmip` command line, the
PowerShell module and the web GUI run on all three. The desktop GUI is .NET
MAUI, cross-platform: Windows and macOS, and Linux through Avalonia's backend
for .NET MAUI, a preview ([ADR-0014](doc/decision/ADR-0014-operator-surfaces.md),
amendment 2026-10-19).

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| PowerShell 7.7.0 or later, Core edition | `winget` | `snap`, `apt`, `dnf`, `zypper`, `pacman` | `brew` |
| Prerequisites | `Install-XmipPrerequisite` reads [`prerequisite.toml`](prerequisite.toml), one package per operating system and package manager | | |
| Desired state | The cluster file's `[environment]` table and `Deploy-XmipEnvironment` (`deploy/dsc`): Microsoft DSC v3 (`msdsc`, where `-Technology` is left out) makes the machines on Hyper-V (`hyperv`, the host's kind) and what runs inside them (`environment`), or `-Technology ansible` names Ansible, whose controller is a Linux machine | the machines on KVM through libvirt (`libvirt`, the host's kind) and the nodes, by the same command in either technology | refused in words: a macOS host is not written yet |
| Remote operation | PowerShell Remoting over WinRM or SSH | SSH | SSH |

The environment templates put a cluster's nodes on machines of their own,
Windows and AlmaLinux alike, in either technology — both cover both
systems, and Ansible is kept for familiarity and the project's support (the
owner, 2026-10-21): the names of the cluster and its nodes, and on each node
machine its account, `cluster.xmip`, its certificate from the
cluster's own authority (`xmip certificate --node`), the package, its
slice with every Receive Location and Send Port placed over the
environment's nodes and bound to the far ends, each on a virtual machine of
its own (ADR-0028, amendments 2026-11-22 and 2026-11-25), the firewall openings its configuration
listens on, and its service
(ADR-0015, amendment 2026-10-21). Every rule about the node is
`xmip-service`'s — `--slice --cluster --bind --nodes`, `--listening`, `--install
--account`, `--activation`, whether the node runs the slice it was shipped
(ADR-0031, amendment 2026-11-12), and `--readiness --within`, whether a node
the deploy restarted is ready by what it published since its start now,
told as it publishes, so the next is restarted only once it is: a
Storage node the primary, or a standby ready and following that its
primary's stop in order hands over to at once; each node restarted once and
asked once, after the last step that changes what it runs (ADR-0056,
amendments 2026-11-23 and 2026-11-24) — and `cargo test --test deploy` reads the Reference
Environment, whose `[environment]` table is the environment, as `xmip-service` reads it for
every node it declares. That file is the same on one computer and on the
virtual machines, and slicing gives no node its `[environment]` (ADR-0028
and ADR-0031, amendments 2026-11-25).

A site, `deploy/site/<name>.xmip`, says what one deployment's program is
built with: one **target** it runs on (`device`, `edge`, `computer`,
`server` or `hosted`), the node **roles** it serves (`receiving`,
`processing`, `sending`, `executing`, `operational`, `monitoring`,
`development`, `storage`) and the **technologies** its user chose, by
repository name: which ones is every end user's own choice, and every built
technology is built and tested. The profiles under `deploy/profile` say
what a target and a role bring, and `Build-XmipService -Site <name>` builds
`xmip-service` with exactly that
([ADR-0015, amendments 2026-10-01 and 2026-10-19](doc/decision/ADR-0015-packaging.md)).
The site chooses its archive targets among its technologies; the roles that
archive, sending and operational, bring only the `archive` feature
(amendment 2026-10-20). Only a node with the `storage` role keeps Xmip
Storage itself; a one-machine node carries it. The target vetoes: a role or a
technology needing what the target cannot have is refused in words, and a device, which cannot run `xmip-service`, is told
that what builds for it is `xmip-core` alone. The build sets what is
possible; the node's TOML picks from it when the node starts.

```powershell
Build-XmipService -Site hospital-interface -WhatIf   # the plan and the cargo command
Build-XmipService -Site factory-gateway -CargoArgument '--release'
```

`Install-XmipPrerequisite -Role operator` reports what a machine lacks;
`-Install` installs it. The command never elevates: where a package requires
administrative rights it prints the command and stops. On Windows it also
registers the `Xmip` event source the audit fallback writes under, when run
elevated with `-Install`. A prerequisite below
its floor fails the command.

A node runs as `xmip-service`, the Xmip Service, the one program the
operating system starts
([ADR-0018](doc/decision/ADR-0018-service-and-host.md)):
`xmip-service --configuration <path>` under the operating system's service
manager, or with `--console` in a terminal. It runs as a Windows service on
Windows, a systemd unit on Linux and a launchd daemon on macOS. Every stop
drains the node the same way and exits 0. On Windows the stop is the Service
Control Manager's Stop. On Linux and macOS it is SIGTERM. In a console it is
Ctrl+C. A node it cannot start is refused in words with exit code 2, and no
service manager restarts that. `xmip-service --configuration <path>
--definition` prints what this platform's service manager is told about the
node's service: the systemd unit, the launchd property list, or the
`sc.exe create` arguments. `xmip-service --configuration <cluster cluster.xmip>
--node <node> --cluster <cluster> --install` registers that service and
starts it, after laying the node out from a starter configuration where
there is none, and writes `cli.toml`, stating that node for `xmip`, beside the programs where there is none; `--uninstall` removes the service; every package runs them
([Install](#install)). The build links the transports its site
names, by feature; a Location naming another transport is refused
when the node starts. It links the route technologies its site names the
same way: `route-content` with `path-edi` lets a Subscription route by what
an EDIFACT or X12 document says, `"content:edi:UNH/2/1" = 'ORDERS'`, and a
filter naming a source or a path language the build left out is refused as
the node starts (ADR-0046, amendment 2026-11-11). A node declaring the `storage` role — its cluster's
`[nodes.<node>] roles`, which the slice gives it — is its own embedded
Storage node, under its
data directory — `data/storage`, RocksDB for the runtime database and
SQLite for the administration and the audit databases, each where its table
`[runtime]`, `[administration]` or `[audit]` says — its `storage` and its
`connection` — and under `data/storage` where it is left out, sealed under the key store
`[store]` names, the platform's by default
([built, in the assembled service](doc/architecture/estate-map.md#embedded-storage)) — and a
store naming a key store the build left out, or one that does not open, is
refused the same way. Each database records its schema version, is brought
to the build's as it opens and published at `<node>/storage/<domain>`, and
one newer than the build is refused in words. Xmip Storage on nodes of its own — the nodes
declaring the `storage` role, each serving it at `[storage] listen`, which
every other node reaches from its `[storage] nodes` over Xmip's own mutual
TLS, presenting the certificate `[storage]` names — is in `xmip-service`
([built, in the assembled service](doc/architecture/estate-map.md#storage-nodes)),
and several such nodes are a primary and its standbys, each standby copying
the primary's writes, and a primary that is gone waited for, never
replaced, until there is a witness
([built, in the assembled service](doc/architecture/estate-map.md#storage-standby);
ADR-0056, amendments 2026-10-22, drafted, and 2026-11-08); every node publishes at
`<node>/storage` which Storage it uses and whether it answers. Every node
is a member of its cluster through Xmip Storage: it writes its row of the
`membership` table as it starts and again as it stops in order, follows the
other members' rows as they are written, and says at `<node>/membership`
whether the save it runs is its peers' (ADR-0056 and ADR-0031, amendments
2026-11-13). A
node declaring neither the `storage` role nor `[storage] nodes` is refused
as it starts, in words naming both. The
database servers it is to be put in front of are set up by IT from
[`deploy/database/postgresql`](deploy/database/postgresql/README.md) and
[`deploy/database/mssql`](deploy/database/mssql/README.md), and a release's
upgrade, which only adds, by `xmip database <server> --from <version>`
and the PowerShell module's database script cmdlet (ADR-0015, amendment 2026-10-20); a
Storage node reads `[storage.database]` and connects to neither yet
([decided, not built](doc/architecture/estate-map.md#database-server)). A
pause or resume of a Subscription reaches it at the door of whichever node
an operator's surface reaches: that node admits the operator by the
operator's own role and writes the act to Xmip Storage, asked of the node
it concerns, whose act watch is told at once — it never looks, and idle it
waits using no processor between its publications — takes it, and the
pause survives its restart
([ADR-0018, amendment 2026-09-30](doc/decision/ADR-0018-service-and-host.md);
[built, in the assembled service](doc/architecture/estate-map.md#subscription-pause));
an act asked of a node that is not running is answered *asked* and taken
as it starts
([ADR-0014, amendment 2026-11-13](doc/decision/ADR-0014-operator-surfaces.md);
[built, in the assembled service](doc/architecture/estate-map.md#operator-acts-through-storage)).
It publishes what the node says of itself — its health and figures, its
topology with the Parties on each side and its Subscriptions — to
`data/snapshot.xmip`, every quarter of a second and at once after an act
was taken, and declares the file, so the operation surfaces open over it:

```powershell
Get-XmipProcess -Name 'xmip-service*' | Start-XmipOperationWeb
Start-XmipOperationWeb -Snapshot /opt/xmip/data/snapshot.xmip
xmip subscriptions --local xmip-TX1 --location xmip:///CL1/node/TX1 --name onward --pause
```

When the node stops, the file says it stopped.

### Configuration and control

Configuration is TOML on disk; JSON is used only on the wire
([ADR-0031](doc/decision/ADR-0031-configuration-is-toml-json-is-transport.md)).
`xmip validate <file>` checks a node configuration without starting anything.

A node is offline unless its cluster's file declares the Node capability
`online` for it, `capabilities = ["online"]`
([ADR-0045](doc/decision/ADR-0045-offline-is-the-default.md); ADR-0056,
amendment 2026-11-24). An online node may reach the internet for duties that
require it, such as certificate provisioning at a public edge
([built, not in the assembled service](doc/architecture/estate-map.md#certificate-provisioning)). Online access is a declared choice, never a
side effect of deployment.

A node's roles are Xmip's; its **Node capabilities** name what its
environment gives it — a firewall opening, software installed, `online` —
and a Receive Location, Work Process or Send Port that `requires` one is
placed only on a node declaring it. Subscriptions filter on what a Message
holds, never on a node.

The `xmip` command line answers `xmip health <scope>`, `measure`,
`list` and `show` over a scope, `xmip validate <file>`, `xmip
audit`, what every Xmip program recorded, filtered by the Audit view's words,
`xmip subscriptions`, the Subscriptions the nodes route by, with
`--pause` or `--resume` on one, and `xmip event-subscriptions`, the Event
subscriptions the nodes hold, with `--pause`, `--resume` or `--remove` on
one, and `xmip dead-messages`, what each node's Dead Message Queue keeps,
with `--message` to open one and `--replay` on it, and `xmip message`,
the Messages that failed at each Send Port, a page at a time, with
`--retry` or `--dismiss` on one, at a Send Port or a Work Process, and
`xmip instances`, the Instances of each Work Process with `--instance` to
open one, and `xmip report`, every Report in one
list, each quick or taking longer, with `--configuration` opening one whose
Quest probes a node's configuration; the PowerShell module answers the same
as objects, the audit, the Subscriptions, the Event subscriptions, the Dead
Message Queues, the failed Messages, the Work Processes' Instances and the
Reports included, every Report
through its one report cmdlet, and takes listing, Retry and Dismiss of
failed Messages as parameters of its scope cmdlet. A person's
certificate for reaching a node's operate listener, the phone first —
client authentication alone, its subject the person — is made and signed by
`xmip certificate --operator <person>` and `xmip certificate
<request> --sign <file>`, and by the PowerShell module's certificate cmdlet
with the same two parameter sets: the surface makes its own key
and request, and the cluster's authority, named by `[provision.operator]` in
the node's signed slice, signs it after an approval out of band
([ADR-0034](doc/decision/ADR-0034-certificate-provisioning-versus-usage.md),
amendment 2026-10-15). On the phone and the desktop the key is made in the
platform's keeper and never leaves it — the Android Keystore, the iOS
keychain's Secure Enclave, Windows CNG and the TPM — and the host's
Certificate page makes the request over it, shares it, and keeps the chain
the authority signs; every handshake is signed by the keeper.
The cluster's authority is the premises' own ACME service, offline: a node
serves it where its `[provision.node]` says, with renewal information and
revocation for any standard client, and `xmip certificate`,
the PowerShell module's certificate cmdlets and the desktop's Authority
page set it up, inspect it, revoke from it, hand its anchor out and back it
up; a node no network reaches it from carries its request to it in a file
and imports the chain back, each step checked and audited
([ADR-0034](doc/decision/ADR-0034-certificate-provisioning-versus-usage.md),
amendment 2026-10-22). Pause and resume are the two acts the
operator boundary carries, and the only two: the thing that watches must not
be able to stop the thing it watches
([ADR-0027](doc/decision/ADR-0027-the-operator-boundary.md)). They are built
on both — `xmip pause`, `xmip resume`, `Suspend-XmipScope` and
`Resume-XmipScope` with `-WhatIf` — and what stays queued is the role gate in
front of them (ADR-0009). Start, stop and restart of a scope were declined.

A security profile, `standard`, `enterprise` or `regulated`, sets identity
isolation and whether the runtime fails closed
([deployment-model.md](doc/architecture/deployment-model.md), section 4;
[decided, not built](doc/architecture/estate-map.md#security-profile)).

### Working an incident

1. Start at the cluster Status and read its evidence.
2. Drill into the worst node, stage and leaf scope.
3. Tell a refused Stream, an unmatched Message and a failed Message apart;
   each has a different owner and a different recovery path.
4. Read the Audit and the persisted failure state before changing
   configuration. A monitor that showed *an unhandled error* has its record
   there too — or in the operating system's log, when audit was down.
5. Pause or resume through the operator boundary, then confirm the new
   published state.

An accepted Message that no Subscription matched is in the Dead Message
Queue and can be replayed once the Subscription is corrected: the Dead
Message Queue view, `xmip dead-messages` and the PowerShell module list
it per cluster and node, open one with its promoted properties and every
Subscription's decline, and offer Replay to an Operator. A failed
Message keeps its Journey's position and resumes from its checkpoint; one whose every
Send Location failed its tries waits in its Send Port's queue, listed at the
Port's scope with why — every one, also those that failed before a restart
or on another node — for an Operator to Retry or Dismiss: on the Monitor's
drill at that scope, with `xmip message` or with the PowerShell module's
scope cmdlet. A refused Stream
never became a Message and remains the sender's responsibility.

### Rehearsal

The System Tests run Xmip's own tests continuously, at a chosen stress level,
over as many node processes as you name.

```powershell
Start-XmipTest -Suite Core.System -Test HeavyLoad, LowLatency `
    -Stress Harsh -Nodes RX1, RX2, PX1, TX1 -NodeCapability @{ RX1 = 'online' } `
    -NodeRole @{ RX1 = 'receiving'; RX2 = 'receiving'; PX1 = 'processing'; TX1 = 'sending' }
Get-XmipTestStatus
Get-XmipTestResult -Test HeavyLoad -Worst
Stop-XmipTest -Test HeavyLoad, LowLatency
```

`Start-XmipTest` returns at once: the build runs detached before the roll,
and `Get-XmipTestStatus` says `building`, with the crates compiled, until the
nodes start — or `FAILED` with cargo's first error. `Stop-XmipTest` stops a
build as it stops a roll.

`Stop-XmipTest` takes the run by `-Suite` and `-Test`, as `Start-XmipTest`
was told them, by `-Id` or from the pipeline, or every run with none. A run
is one process, so a test is stopped by stopping the run that drives it; a
run that also drives a test you did not name is refused, saying what else
it runs, and nothing is stopped. A stopped roll leaves nothing of its
cluster running: after its nodes and its cluster process, every process
that declared a location in the cluster (ADR-0053) is ended too, whatever
the process tree said at that moment, and `Get-XmipTestStatus` counts a node
as its roll's by the same declaration.

A cluster's file names its cluster: its `[service] cluster_name`, or, where
it declares none, its `[service] short_name`. The Reference Environment
declares its short name alone, so that short name is the cluster's name
everywhere: the scope root `xmip:///<cluster>`, the run's own cluster file
`<Path>/<cluster>.xmip`, the snapshot `<cluster>-snapshot.xmip`, each node's
local endpoint `xmip-<cluster>-<node>`. You name the nodes with `-Nodes`, and
Xmip reads nothing in the names you choose. One cluster rolls once on a
computer: a second roll of a cluster already rolling or building here is
REFUSED, since its nodes' local endpoints would collide. Two clusters at once
are two files, and a roll rolls the Reference Environment alone, so a second
cluster file cannot be rolled beside it yet (open problem 249).

Every tier is a process of its own: the test spawns the cluster, the cluster
spawns its nodes, and each declares itself, so `Get-XmipProcess` shows all
three. Omit both switches and `-Stress` is `Brutal`, the most the rig can
give, and the nodes are the Reference Environment's,
`test/core/system-test/configuration/Xmip-reference-environment.xmip`, each
declaring the roles that file gives it, so the message path runs between the
node processes. Every surface shows the cluster by the short name that file
declares, `[service] short_name`, with a tooltip (`doc/governance/ui-style.md`,
section 1; ADR-0028, amendment 2026-11-28).
Named, `-Nodes` and `-NodeRole` are written into the run's own cluster file,
a node `-NodeRole` says nothing of taking the roles the System Tests' file
declares. A node is configuration and there is no count (ADR-0056, amendment
2026-10-03); in a real environment an orchestrator spawns nodes, never Xmip.

The same file runs on virtual machines with `-VirtualMachine` (`-VM`),
where `-Process` (`-Proc`), what runs where no switch is given, is everything
above (ADR-0028, amendment 2026-11-25). The machines are made beforehand
from the file's `[environment]` table by `Deploy-XmipEnvironment`, in an
elevated Xmip PowerShell Console on Windows (`deploy/dsc/README.md`); the
run never makes or starts one:

```powershell
Deploy-XmipEnvironment -Path ./test/core/system-test/configuration/Xmip-reference-environment.xmip
Start-XmipTest -Suite Core.System -VirtualMachine
Start-XmipTest -Suite Core.Systems -VirtualMachine
```

The System Tests test the internals, and the Systems Tests, `Core.Systems`,
started by its name alone, test how nodes interact; either runs with any
switch. On virtual machines the run
is handed every node's and far end's address and the operator certificate
the deploy issued for your account, the Systems Tests' node list among it,
resolves no name and spawns nothing: every node is a real node, which
answers over its operate listener as that node or the run is REFUSED, and
`Get-XmipTestStatus` shows them as `Real` and says where the run runs as
`As`, `Process`, `VirtualMachine` or `Container`. Each far end runs on a
virtual machine of its own. The run is refused before it starts on macOS,
with `-Nodes`, `-NodeRole` or `-NodeCapability`, where no environment is
deployed for the cluster on this computer, naming the command that deploys
it, and where the cluster file changed since it was deployed. The demo
readiness check takes the same switches.

The third switch, `-Container` (`-C`), runs the same file in containers,
one Linux container for every node and far end, on a network of the
cluster's where each is found by its name: WSL containers, `wslc`, on
Windows, which WSL 3.0.1 and later bring (`wsl --update`), and rootless
Podman on Linux (ADR-0015 and ADR-0028, amendments 2026-11-25). A machine's
`os` in the file is its virtual machine's alone: every container is Linux,
wherever it lives. Nothing is deployed beforehand and no administrator is
needed: once the roll is built, the
run makes the containers from the image the file's `[environment.container]`
names, gives each what an AlmaLinux machine is given — the Linux build under
`.local-work/package/<version>`, the `.rpm`'s staged programs and the far
ends' program built for Linux, its slice signed and its certificate
issued under the System Tests' own authority — publishes every port each
listens on at this computer's loopback, waits for each node to be ready,
and reads them as it reads virtual machines; `Stop-XmipTest` takes them
away. It is refused before anything is built where the host has no
container tool, naming what installs it, with `-Nodes`, `-NodeRole` or
`-NodeCapability`, and where the file names no image or the Linux build is
not there, naming what builds it:

```powershell
Start-XmipTest -Suite Core.System -Container
```

Use the System Tests to practice diagnosis and recovery, to verify an
operational change, and to show the monitor before Xmip carries
organizational data.

---

## Developer

Xmip is an estate of deliberately small Modules around a stable boundary.
The fastest way to contribute is to learn the nouns first, find the accepted
decision that owns the subject, and change the smallest responsible
repository.

### Setup

Complete the [first run](doc/getting-started.md), then give the clone its
submodule settings as [CONTRIBUTING.md](CONTRIBUTING.md), *Getting a
working estate*, says. A submodule is a commit, not a branch. CONTRIBUTING.md
explains how a Module change lands before the superproject updates its pin.

`Install-XmipPrerequisite -Role developer -IncludeOptional` takes the
optional toolchains too: the event bindings' Java and Python, and
TypeScript's native compiler for the VS Code extension, fetched and checked
by its digest under `.local-work/tool`. An absent one is said `SKIPPED
OPTIONAL` and an old one `OUTDATED OPTIONAL`, and neither fails anything:
every language but Rust is optional, a machine without them builds and runs
a node all the same, and Node.js is needed nowhere.

A console of its own, in Windows Terminal, is a profile whose starting
directory is the clone and whose command line is

```text
pwsh -NoExit -Command "Import-Module -Name <clone>/Xmip/Xmip.psd1"
```

without `-NoProfile`: posh-git is imported by a PowerShell profile, and
`-NoProfile` skips every one, so the prompt shows no repository state.
Import the operator module in the session that wants it, never in that
command line: a console holding it holds its assemblies, and a build into
them fails until the console is closed.
`git status` at the root ignores dirt inside the submodules
(`ignore = dirty` in `.gitmodules`): walking them took thirty seconds, and a
prompt provider such as posh-git runs that status on every prompt. A moved
pin still shows. `Get-XmipStatus` looks inside every module.

### Build, test, land

The runtime and modules are Rust on the stable channel. The PowerShell module
and the GUIs are .NET 11, which `pwsh` 7.7 hosts, and so is `xmip` until its Rust replacement, on the
runtime's traits, lands (ADR-0014, amendment 2026-10-12). Spelling, in
American English, is checked by whoever writes; no tool checks it.

```powershell
Publish-XmipChange -Message 'short precise message'   # alias xgit: each module's own tests, then land
Start-XmipTest -Suite Core.Estate                     # every test/*.Test.ps1, detached
Start-XmipTest -Suite Core.Estate -Test Rust.Style    # test/Rust.Style.Test.ps1 alone
Get-XmipTestStatus                                    # building, running, OK or FAILED
Get-XmipTestResult -Suite Core.Estate                 # one object per failed test
Start-XmipTest -Suite Core.Internal -Test module/foundation/core  # as a landing verifies it
Start-XmipTest -Suite Core.Estate -ComputerName build1  # on the computer build1.toml names
Get-XmipTestStatus -ComputerName build1               # running, OK or FAILED there
Start-XmipTest -Suite Core.System -Test RoundTrip     # omit -Nodes: dealt
Start-XmipTest -Suite Core.System -VirtualMachine     # on the deployed environment
Start-XmipTest -Suite Core.Systems -VirtualMachine    # how its nodes interact there
Start-XmipTest -Suite Core.System -Container          # a Linux container per node, far end
Start-XmipTest -Suite *                               # Core.System and Core.Estate; the rest by name
Start-XmipTest -Suite Core.Demo -Stress Realistic -Tester alice@example.org
```

Two kinds of test (ADR-0028, amendment 2026-11-23): the internal tests, the
code's own, which `Publish-XmipChange` runs where a change touched them, and
the tests of the whole estate, which it never runs: the System Tests, of
the internals, and the Systems Tests, of how nodes interact, each run as
processes on this computer, `-Process`, on virtual machines,
`-VirtualMachine`, or in containers, `-Container`; the demo readiness check
rolls the System Tests any of the three ways (ADR-0028, amendments
2026-11-25):

| Kind | Suite | Runs | Command |
| --- | --- | --- | --- |
| Internal | A module's own | its crate or project | `cargo test` in the module; `dotnet test <path to the *.Test.csproj>`; `Invoke-Pester module/core/operation/powershell/tests`; or, as a landing verifies it, its format, lints and tests and its .NET projects, detached, every crate or project and test that failed named in the run's record: `Start-XmipTest -Suite Core.Internal -Test <module>`, then `Get-XmipTestStatus`, `Get-XmipTestResult -Suite Core.Internal`, `Stop-XmipTest -Suite Core.Internal` |
| Internal | The System Tests' own | `test/core/system-test` | `cargo test` in `test/core/system-test` |
| Internal | The estate's | the style rules, the manifest, the record, the estate module, one Pester file each under `test/` | `Start-XmipTest -Suite Core.Estate`, then `Get-XmipTestStatus`, `Get-XmipTestResult -Suite Core.Estate`, `Stop-XmipTest -Suite Core.Estate` |
| The whole estate | The System Tests | Xmip's internals end to end, every transport by every contract, as the cluster the Reference Environment declares: every node a process on this computer, `-Process`, or, `-VirtualMachine`, every node and far end on a virtual machine of the environment `Deploy-XmipEnvironment` made beforehand from the cluster file's `[environment]` table, every node one that answers there, or, `-Container`, every node and far end in a Linux container of its own the run makes | `Start-XmipTest -Suite Core.System`, with `-VirtualMachine` on the virtual machines or `-Container` in containers, then `Get-XmipTestStatus`, `Get-XmipTestResult -Worst`, `Stop-XmipTest` |
| The whole estate | The Systems Tests | how nodes interact, the same cluster file and far ends, as processes on this computer or, `-VirtualMachine`, on the deployed environment, which gives the run its node list and its operator certificate, or, `-Container`, in containers the run makes; started by its name alone | `Start-XmipTest -Suite Core.Systems`, with `-VirtualMachine` on the virtual machines or `-Container` in containers, then as above |
| The whole estate | The demo readiness check | what the owner's demo runs: a roll of the Reference Environment, as processes, `-VirtualMachine` or `-Container`, the web operations tool over it, the Desktop operations app over the same snapshot, the VS Code extension and its language server | `Start-XmipTest -Suite Core.Demo -Stress Realistic -Tester <person>`, then `Get-XmipTestStatus`, `Get-XmipTestResult -Suite Core.Demo`, `Stop-XmipTest -Suite Core.Demo` |

The internal tests, `Core.Estate` and `Core.Internal`, run on a Linux or
macOS computer too, beside this one, with `-ComputerName <name>`
on `Start-XmipTest`, `Get-XmipTestStatus`, `Get-XmipTestResult` and
`Stop-XmipTest`. The computer is `.local-work/test-computer/<name>.toml`,
this machine's and never in Git: `host`, `user` and `key`, the address ssh
connects to (a host's name, an alias of ssh's configuration or an IPv4
address), the account and the private key's path, and where they differ
from the defaults, `folder`, where the estate is copied under that account's
home (`xmip-test`), and `slots`, how many builds run there at once (2, each
holding a lock on `~/slot<n>.lock`; where every slot is taken the start
waits, saying once a minute who holds them, and a wait whose console has
gone starts nothing). OpenSSH's `ssh` and `scp` and `tar` carry
it from here; there the account's shell, bash or zsh, starts `pwsh`, which
does the rest the same on Linux and macOS with `rsync`, `tar` and `git`,
and its first probe refuses a computer lacking one, naming it; a holder
there holds a run's copy and slot until its last process ends (ADR-0028,
amendment 2026-11-27). The estate is sent as a difference of
what Git would hold, tracked files, the workspace's `Cargo.lock` among them,
so it builds what this computer resolved, and untracked ones no ignore file
excludes, into a mirror there, copied into a tree of its own that is one Git
repository of what the estate holds, and that computer's own
`Start-XmipTest` runs the suite detached in it; what it says is shown here
with every control character taken out. One run works in a copy at a time,
by the folder's lock, which the run holds: a start or a send while it runs
is refused at once; runs side by side take a computer file each, the same
`host` and a `folder` of its own. A failed run of `Core.Internal` names
every crate or project and test that failed, with the words that say why,
in its record, so `Get-XmipTestResult -ComputerName` brings them back.

What it runs before anything is pushed, in the estate's one Cargo workspace,
where every estate crate depends on another by path, its working tree
(ADR-0016, amendment 2026-11-20; ADR-0005, amendment 2026-11-28), the
first failure stopping the run with nothing pushed. It builds what its parts load first — the runtime's library,
its remote build where `module/core/operation/operate` lands and its Android
one where `module/core/operation/gui` does, which `Xmip.Operations` packages
(`Build-XmipService -Remote Desktop` and `-Remote Android` build the same by
hand; where the Android NDK is absent, the gui module is skipped, in one
line), each also for a module that holds that one as its own, as the root
of a test computer's copy does, which holds no submodule's `.git` (there
`Xmip.Operations`' Android target is skipped in one line without the NDK),
the test module's library where the runtime lands —
then runs three parts side by side, each in a pwsh of its own with its share
of the twelve threads it may take (Rust 8, .NET 2, Pester 2; a part alone
all twelve), the first to fail ending the others:

- **Rust:** the changed crates' `cargo fmt --check`; every member linted
  against the change at once, `cargo clippy --workspace --all-targets
  --all-features` (a warning fails every cargo build under the estate root:
  `[build] warnings = "deny"` in `.cargo/config.toml`), and every timing
  program's lint, `cargo clippy --workspace --all-features --test measured`;
  then the changed crates and the root crate whenever a module lands, one
  cargo command for each mode over them all: `cargo test` and `cargo clippy
  --all-targets` with their default features, then `cargo test
  --all-features` over those declaring a feature; then each built alone,
  `cargo check --all-targets -p <crate>`, which catches a crate that compiles
  only through another's features (ADR-0028, amendment 2026-11-24). A crate
  with a `.cargo/config.toml` of its own is tested and linted in its own
  folder, where cargo reads it. A change that is only comments, Markdown or
  `doc/` lints the changed crates alone: it cannot change what a consumer
  does.
- **.NET:** every changed or consuming module's projects, `dotnet build` of
  each and `dotnet test` of every `*.Test.csproj`, and its Pester tests,
  against a copy of the runtime library; a changed crate's TypeScript shell;
  and the Event bindings in other languages, where a changed module carries
  `verify-event-bindings.ps1` (`module/foundation/abi`): C and C++ through
  the compiler Rust requires (`cl.exe` on Windows, `cc` and `c++`
  elsewhere), Java and Python. Every language but Rust is optional (the
  owner, 2026-10-20), so a binding whose tool is absent, or older than its
  floor, is said in words — `SKIPPED: Java not installed; the Java Event
  binding is not verified` — and fails nothing; one whose tool is here and
  fails stops the run.
- **Pester:** the root's `test/`, when the root itself changed.

Then each changed crate's timing program, `measured`, and the root's, alone,
nothing else running: `cargo test --profile measured --all-features --test
measured` with one test thread, in the optimized build the millisecond rule
is measured on (`doc/governance/rust-style.md` sections 5b and 5c).
- **A new module:** a crate where `architecture.toml` mounts a repository
  that is not a submodule yet. `Get-XmipStatus` lists it by its own path,
  `(new)`, and not among the files of the module around it; it is verified
  as a changed module, and then the run is REFUSED with nothing landed,
  because it has no repository to commit to. Create and compose it
  (`Sync-XmipEstate`), then land.

Before any of it, `Publish-XmipChange` regenerates the estate map and the
decision index from the working tree (`New-XmipEstateMap -Save`,
`New-XmipDecisionIndex -Save`), so `test/` holds them against the tree being
landed and the pin commits them with it. Where it verifies, it moves the
workspace's `Cargo.lock` to the latest release of every dependency
(`cargo update`) first too, so every check builds the lock the pin commits
with the root, and the latest release stays the floor; `-Pin` and
`-NoVerify` leave the lock as it is, since each would commit one nothing
built. The root's workflow builds that lock with `--locked` (ADR-0016,
amendment 2026-12-02). A module keeps no lock: it builds only in the
workspace. Before its parts it says how long
the last landing's parts and timing programs took, such as `Rust, .NET,
Pester side by side, then the timing programs alone; about 14 minutes left,
as the last landing took`, and while they run, each minute, which are still
running. The durations are kept in `.local-work/verify-time.json`.

Then, before anything is verified or committed, a landing that would commit
build output in any repository, the platform repository's own included, is
REFUSED, naming each repository and its first five such files; `-Pin` is
refused the same way. Build output is `target/`, `bin/`, `.vs/`, `Cargo.lock`
or `packages.lock.json` at a repository's root, but the workspace's own
`Cargo.lock`, at the root of the repository whose `Cargo.toml` declares the
`[workspace]`, which Git holds; anywhere, an `obj` folder, a
`bin` folder holding `Debug/` or `Release/`, a `target` folder holding the
`CACHEDIR.TAG` cargo writes, and a file ending `.dll`, `.exe`, `.pdb`, `.so`,
`.dylib`, `.rlib` or `.nupkg`. A deletion lands: that is how such a file
leaves. `Get-XmipStatus` says the same, in `Suspicious` and `BuildOutput`
(ADR-0060, amendment 2026-11-19).

Run `Start-XmipTest -Suite Core.Estate` and a System Tests roll yourself before
landing anything non-trivial; `-NoVerify` skips every step above. Until the
first Linear release, work commits directly to `main`
([release-model.md](doc/governance/release-model.md)).

A suite is named `<Provider>.<Name>`, like every other name in the estate
(ADR-0011, ADR-0059), and `core` is the reserved provider that means Xmip
itself — so Xmip's own are `Core.System`, `Core.Systems`, `Core.Estate`, `Core.Internal` and `Core.Demo`,
and that is what every record, refusal and surface spells. A bare `System` is
accepted and resolves to `Core.System`, so nothing you have typed stops
working. A provider's suite carries its own name: `<Provider>.<Name>`.
A provider adds a suite by dropping a declaration in `test/suite` —
`provider`, `name` and the `command` that starts it — with no edit to Xmip's
own source.
Omit `-Test` and the whole suite runs, for every suite and every provider.

Xmip's suites start detached and give the prompt back at once. The
estate's runs Pester in a `pwsh` of its own, with no window, and writes its
record and log under `.local-work/estate`: `Get-XmipTestStatus` lists it beside
the rolls as running, OK or FAILED with its counts, `Get-XmipTestResult -Suite
Core.Estate` returns what failed, path and message, and `Stop-XmipTest -Suite
Core.Estate` ends it (ADR-0059, amendment 2026-09-25). Nothing starts itself:
Start starts, Status observes, Stop stops.

`Core.Demo` proves a tree ready for the owner's demo (ADR-0028, amendment
2026-11-10), in a `pwsh` of its own the same way, its record and log under
`.local-work/demo`. It rolls the Reference Environment from this tree at
`-Stress` (`Realistic` where it is not given), and refuses where its cluster
already rolls or builds rather than follow it; starts the web operations
tool over its snapshot with `-Tester` and checks the address answers https
under the System Tests' authority; starts the Desktop operations app over
the same snapshot as an operator starts it, `Start-XmipOperationWeb
-Desktop`, told the System Tests' tester directory so it acts as the web
tool does, and checks it stays up for a minute and declares that snapshot
(amendment 2026-12-05); builds the VS Code extension, `xmip-lsp` and the
runtime library the server loads, and asks the server to initialize and to
validate the Reference Environment through that library; then stops
everything it started. Each
part is said OK, FAILED or SKIPPED in words with the reason:
`Get-XmipTestStatus` says the part it is on, `Get-XmipTestResult -Suite
Core.Demo` each part, and `Stop-XmipTest` stops what it started and then the
run. It takes `-Stress`, `-Tester`, `-Process`, `-VirtualMachine` and
`-Container` and refuses every other switch, and a second run while one
runs; `-Tester` is refused on the other suites. It is started by its name
alone: no pattern selects it.

`-Test` takes wildcards, as every filter parameter in the module does:
`-Test Round*` is RoundTrip, `-Test *` is every test and says the same as
omitting it, and a pattern that matches nothing is refused by name before
anything starts. Wildcards and not regular expressions, so the dot in
`Rust.Style` is the dot you typed. `Stop-XmipTest -Suite 'Core.Sys*'`,
`Stop-XmipTest -Test 'Heavy*'`, `Get-XmipTestResult -Node 'R*'` and
`Get-XmipProcess -Name 'xmip-system-test-*'` match the same way. `-Suite`
filters too (the owner, 2026-09-19): `-Suite *` runs every suite this estate
knows, one after another, and says in words which are about to run and which
did not start. A parameter that names what to start — `-Nodes` on
`Start-XmipTest` — is exact.

### Layout

```text
architecture.toml     the estate: every repository, named by its position in the tree
prerequisite.toml     what a machine needs, per role and operating system
rust-toolchain.toml   channel = stable
Xmip/                 the estate's PowerShell module
.src/                 the assembly crate xmip, and xmip-service, the Xmip Service
module/               the modules: foundation/ and platform/ start a node, the rest
                      at module/<provider>/<domain>/<leaf>
test/                 the estate's Pester suite; test/core/system-test is the System Tests
deploy/               the sites and profiles a build is made from (site/, profile/),
                      and desired state per technology under dsc/: msdsc/
                      (Microsoft DSC v3: hyperv/ and libvirt/, the machines,
                      and environment/, what runs inside them), ansible/, and
                      machine/, what a machine is for both
template/             the Rust and .NET repository templates
example/              contracts in C and C++, Go, Java and Python: what shows a
                      module built on Xmip, no part of it (ADR-0016, amendment
                      2026-11-28)
doc/                  the record
```

### The record

The estate is governed by its own documents. Do not contradict an accepted
record; propose a new one or an amendment.

| Document | Content |
| --- | --- |
| [`doc/terminology.md`](doc/terminology.md) | the vocabulary |
| [`architecture/runtime-model.md`](doc/architecture/runtime-model.md) | what Xmip does at runtime |
| [`architecture/repository-model.md`](doc/architecture/repository-model.md) | why the estate is shaped as it is |
| [`architecture/estate-map.md`](doc/architecture/estate-map.md) | what of each capability is built, every declared repository, and whether it is mounted — generated |
| [`architecture/module-model.md`](doc/architecture/module-model.md) | the module boundary, loading and isolation |
| [`architecture/deployment-model.md`](doc/architecture/deployment-model.md) | nodes, profiles, roles, installation, recovery |
| [`architecture/observability-model.md`](doc/architecture/observability-model.md) | audit, logs, traces, retention, observation |
| [`doc/decision/`](doc/decision) | the decision records, indexed by subject |
| [`governance/rust-style.md`](doc/governance/rust-style.md), [`governance/powershell-style.md`](doc/governance/powershell-style.md) | style rules, enforced by the suite |
| [`governance/ui-style.md`](doc/governance/ui-style.md) | what every surface with a user interface follows |
| [`development/creating-transports-contracts-and-processes.md`](doc/development/creating-transports-contracts-and-processes.md) | adding a transport, a contract or a process |
| [`doc/planning/open-problems.md`](doc/planning/open-problems.md) | open questions, in order |

A document whose subject is one module lives with that module
([ADR-0020](doc/decision/ADR-0020-documentation-structure.md), clause 3), in
its `doc/` folder: the ABI specification and writing a Module in .NET
(`module/foundation/abi`), identity
per technology (`module/core/capability/authenticate`), adding a transport
(`module/core/capability/transport`), adding a contract
(`module/core/capability/contract`), the node configuration document
(`module/platform/configure`), Work Process instances
(`module/core/capability/process`), the content selector
(`module/core/capability/promote`), the audit record (`module/core/operation/audit`),
the reports (`module/core/operation/report`) and record identifiers
(`module/platform/persist`). `doc/planning/` is working notes and not
authoritative.

### Adding or changing a capability

1. Search [`doc/decision/README.md`](doc/decision/README.md) for the subject.
2. Read the architecture model that owns it and
   [`doc/planning/open-problems.md`](doc/planning/open-problems.md).
3. Do not contradict an accepted decision; propose an amendment or a new
   record.
4. Put shared behavior in the capability that owns it, never in each
   technology ([ADR-0044](doc/decision/ADR-0044-a-technology-shares-through-its-capability.md)).
5. Keep dependencies explicit and within the direction rules of
   `architecture.toml`.
6. Add the test for the behavior or the defect before landing the change.

### Packages for developers

What a developer outside the estate installs is
[ADR-0075](doc/decision/ADR-0075-packages-for-developers.md): on NuGet
`Xmip.Module` and `Xmip.Templates` first, `Xmip.Testing` second,
`Xmip.Client` third; the PowerShell Gallery's `Xmip`, the VS Code extension
on both extension registries, `xmip-module` on crates.io, and the C header
and libraries as release downloads. `dotnet new xmip-module` gives a Module
whose units are C#, published with NativeAOT as a library a node opens
through the C ABI as it opens a Rust one
(`module/foundation/abi/doc/writing-a-module-in-dotnet.md`). Code on the
installation's machine may use the C ABI; code on another machine reaches
Xmip over its operator API on HTTP/2. Built: `Xmip.Module` and
`Xmip.Templates`, packed locally; nothing is published, and the names are
reserved first.

### The estate module

Every command that changes state accepts `-WhatIf`. Reporting is the default.

| Command | Purpose |
| --- | --- |
| `Install-XmipModule` | Link the module onto `PSModulePath`. |
| `Install-XmipPrerequisite` | Report and install what a machine needs, per role. |
| `Sync-XmipEstate` | Reconcile the estate with `architecture.toml`: create and configure on GitHub, compose the submodule tree, write the dependency revs, carry the brand to every surface, write each module's workflow from its template. |
| `Sync-XmipRepository` | Local working copies: clone, pull, status, branch, push, distribute. |
| `Build-XmipService` | Build `xmip-service` for a site under `deploy/site`: its target's, roles' and chosen technologies' features, archive targets among its technologies, refused in words where the target cannot have one; `-WhatIf` says the plan and the cargo command; `-Package msi, archive` builds the runtime library and `xmip`, the command line, beside `xmip-service` and makes the MSI, its winget manifest and the zip under `.local-work/package`, each carrying the three programs, and `-Package rpm` or `deb` the Linux package on Linux (each refused in words on another system, `pkg` everywhere); `-Remote Desktop, Android, iOS` builds the operate library's remote build instead, this machine's into `.ai-interaction/target-remote`, the Android phone's, ARM64 and x86_64, into `.ai-interaction/target-android`, and the iPhone's, a device's and the simulator's static library joined into `xmip_core_operate.xcframework` under `.ai-interaction/target-ios`, only on macOS and refused in words elsewhere (built by hand on macOS alone, `Build-XmipService -Remote iOS` there, and `Xmip.Operations` for the iOS simulator after it: not signed, not run); `-Remote Android -Package apk -Address <host:port>` then makes the phone app itself, following that node, `.local-work/package/<version>/xmip-operations-<version>-android.apk`, signed with the Android SDK's debug key, to side-load. |
| `Get-XmipManifest`, `Test-XmipManifest` | Read and validate `architecture.toml`. |
| `Get-XmipEstateRepository`, `New-XmipEstateMap` | Every declared repository with where it sits and whether it is composed, and the generated [`estate-map.md`](doc/architecture/estate-map.md) over them — a tree of the whole estate with the lines each repository holds; `-Format Html` builds the same map as a page with the dependency graph the build draws. `Uses` and `Declared` on each repository say what its build uses and what the manifest says it uses; `Standard` the standard a technology declares, by which a contract technology may depend on the shape of its own (ADR-0044, amendment 2026-11-15). |
| `Get-XmipSourceFile` | Every source file the estate holds, with production and test lines counted apart. What the map weighs its tree with and what `test/Rust.Style.Test.ps1` gates file length with, so the two cannot disagree. |
| `Get-XmipStatus` | The whole estate at once: dirty, ahead, behind, new modules, and the build output a landing refuses. |
| `Publish-XmipChange` | Test and land a change, dependency order, modules first. Aliased `xgit` and `xmip-git`. |
| `Publish-XmipPin` | Move the superproject's gitlinks to where the modules now are: how a land ends, and how one that stopped halfway is finished. |
| `Start-XmipTest`, `Get-XmipTestStatus`, `Stop-XmipTest` | A suite of Xmip's tests: `Core.System`, `Core.Systems`, `Core.Estate`, `Core.Internal`, `Core.Demo` — a bare name is accepted and resolves to those — or a provider's `<Provider>.<Name>`. `-Suite` takes wildcards. Xmip's own start detached and are observed and stopped from outside; `-Process` (`-Proc`), what runs where no switch is given, `-VirtualMachine` (`-VM`) or `-Container` (`-C`) is the System Tests', the Systems Tests' and the demo readiness check's, as processes on this computer, on the virtual machines `Deploy-XmipEnvironment` made, or in a Linux container for every node and far end the run makes and `Stop-XmipTest` takes away, which `Get-XmipTestStatus` says as `As`, `-Tester` is the demo readiness check's alone, and `-ComputerName` the internal tests', `Core.Estate` and `Core.Internal`, run on the test computer `.local-work/test-computer/<name>.toml` names. |
| `Start-XmipTestNode`, `Get-XmipTestNode`, `Stop-XmipTestNode` | Simulated node processes, by name. |
| `Deploy-XmipEnvironment` | Make an environment from a cluster file's `[environment]` table, `-Path`, named for the cluster that file declares, with Microsoft DSC v3 or, `-Technology ansible`, Ansible: the network, each machine installed from its image one at a time, on the host's Hyper-V or libvirt, then each far end and the Xmip node on each machine, each machine's description saying its role and its operating system (`deploy/dsc/README.md`); every certificate and the environment's authority made in its private state where none is; the host's facts are defaults, and one it cannot choose is given once as a parameter and kept — `-ImageFolder`, `-DiskFolder`, `-Uplink`, `-WindowsHost`, `-Operator`; what it made written to `deployed.toml` in its private state, which `Start-XmipTest -VirtualMachine` reads; the environment keeps the technology that made it and refuses the other; `-WhatIf` tests, a host where nothing is made yet too. |
| `Get-XmipTestResult`, `Get-XmipHistory` | What a run reports, now and over time. `Get-XmipTestResult -Suite Core.Estate` reads the estate run's record and returns its failures, `-Suite Core.Internal` likewise the module where its verification stopped, and `-Suite Core.Demo` every part of the latest demo readiness check, OK, FAILED or SKIPPED with its reason; with `-ComputerName`, the test computer's. `Get-XmipTestResult` reads the snapshot through the operator module's `Xmip.Surface` and ranks by the runtime's order, as every surface does, and `Get-XmipHistory` reads the history through the runtime's reader (`observe::Curve`) the same way; the module is built once per change of its sources into `.local-work/operator` and loaded from there on first use, and the runtime (`cargo build` in `module/platform/runtime`) must be built. |
| `Start-XmipOperationWeb`, `Get-XmipOperationWeb`, `Stop-XmipOperationWeb` | The web GUI, detached; it opens no browser. One host holds one cluster per `-Snapshot`. `-Desktop` starts the Desktop operations app, the Windows build, over the same clusters instead, through the `gui.toml` deployed beside it, and over a System Tests roll tells it the tester directory the web host is told: `Get-XmipTestStatus \| Start-XmipOperationWeb -Desktop`. |
| `Get-XmipDecisionRecord`, `New-XmipDecisionIndex` | The decision record and its index. |
| `Get-XmipRepositoryRoot`, `Expand-XmipEstate` | The module's own footing: find the estate from any working directory, and flatten `architecture.toml`'s nesting into repositories. |

```powershell
Sync-XmipEstate                                       # report drift
Sync-XmipEstate -Create -WhatIf                       # what would be created on GitHub
Sync-XmipEstate -Compose                              # wire the submodule tree locally
Sync-XmipEstate -Cargo                                # the one workspace: members, estate dependencies by path
Sync-XmipEstate -Brand                                # the mark to every surface (asset/brand)
Sync-XmipEstate -Workflow                             # each module's verify.yml from its template
Build-XmipService -Site hospital-interface -WhatIf    # what a site builds, without building
Sync-XmipRepository -Status                           # dirty, ahead, behind
Get-XmipStatus
```

`-Create` and `-Configure` require a GitHub token with `repo` scope, from
`-GitHubToken` or `$env:GITHUB_TOKEN`. Nothing deletes a repository.

The module audits its own acts through the audit capability, reached through
the operator module (ADR-0062): every start and stop of a test or a web
monitor, every refusal and failure of those commands, and a landing that
stopped or finished, into `.local-work/audit/audit.toml` — the directory it
sets `XMIP_AUDIT_DIRECTORY` to for the session when nothing else did, so
everything it starts records there too. On Linux and macOS it sets
`XMIP_RUNTIME_DIRECTORY` the same way, to `xmip` under `$XDG_RUNTIME_DIR` or
`$TMPDIR`, before it starts a process or runs cargo or dotnet, so the nodes
it starts, which no service manager started, and the surfaces beside them
find one another's local endpoints (ADR-0014, amendment 2026-11-15).
`Start-XmipOperationWeb` keeps the
host's console in `.local-work/web`, as a roll's is kept beside the roll.
It binds plain http on loopback only, and says so in the host's log and
audit; any other address is `https://` with `-Certificate` and `-PrivateKey`,
and a browser presenting a certificate is checked against `-TrustAnchor`
(ADR-0063 clause 1). A surface follows a node, not a web host: over gRPC to
the node's operate listener (`[operate]`; ADR-0014, amendments 2026-10-12
and 2026-10-13), at its local endpoint on the same machine and its operate
address from another.

### Contributing

Feel free to [file an issue](https://github.com/xmip-io/Xmip/issues) or
contribute. Read [CONTRIBUTING.md](CONTRIBUTING.md) and [GOVERNANCE.md](GOVERNANCE.md).
Established architectural decisions require explicit permission before they
change
([architectural-change-permission.md](doc/governance/architectural-change-permission.md)).
A module is a crate against a C ABI
([ADR-0012](doc/decision/ADR-0012-module-boundary.md)), written in Rust or .NET;
another runtime runs in a process of its own beside Xmip, and inside it
only when configuration invites it
([ADR-0018](doc/decision/ADR-0018-service-and-host.md), amendment
2026-10-05; [decided, not built](doc/architecture/estate-map.md#other-runtime-module)).

---

Licensed [AGPL-3.0-or-later](LICENSE).
