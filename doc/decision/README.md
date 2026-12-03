# What Xmip has decided

Seventy-six decisions, read as one document.

**Generated from the records by `New-XmipDecisionIndex`.** Every summary
below is the `## In brief` section of the record it links to, so the two
cannot disagree. Edit a record and regenerate; an edit made here is lost.
`test/Decision.Test.ps1` regenerates and fails when this file differs.

Every decision has a number. The number is an identifier for machines, for
citations in code comments, and for filenames — it is not how anyone
understands anything, so it does not appear in this document until the last
section, which exists only to turn a citation back into a subject.

Read this front to back to know what Xmip has decided. Use the
[concept index](#concept-index) when you have a word and want the decision
that governs it.

Each entry states the decision, not the reasoning behind it — the reasoning
is in the record, one link away.

**Where the rest lives.** These are decisions. The five architecture
documents in [`../architecture/`](../architecture) describe the system as it
currently stands, and [`../terminology.md`](../terminology.md) defines every
Xmip word. A decision says *what was chosen and why*; an architecture
document says *what is true now*.

---

## 1. What Xmip is at runtime

### Runtime flow

Xmip's flow is stream-first, security-aware, transformable, promotable,
auditable and interchange-tracked. Transformation and promotion happen *before*
subscription or orchestration decisions when the incoming Stream requires it,
because orchestration and subscription need metadata and promoted properties to
know what to do.

→ [Runtime flow, in full](ADR-0003-runtime-flow.md)

### Message disposition and the Journey

A Journey is a line, not a tree: a Publication produces one Journey per matched
Subscription, and zero matches means no Journey at all. A Journey exists only
after Validation. Every point of refusal has a defined disposition, so nothing
accepted disappears silently.

Terminal states are `Completed`, `Failed` and `Dismissed` — the last added
2026-08-26 so that an operator's deliberate stop is distinguishable from a
fault.

An operator pauses and resumes a Subscription, and never removes one: a
paused Subscription holds what it matches in the Ledger, and a resume picks
it up oldest first; a Subscription is added and removed in the TOML
configuration (amendments 2026-09-30 and 2026-10-01). An accepted Message no
Subscription matched is Dead Message Queue state in the Ledger, replayed by
an Operator, and the sender is acknowledged after the whole receive cycle
(amendment 2026-10-01).

A Subscription matches a Message by its context values, and the Message
travels with a Journey as its metadata. A Message rushes through, unless it
encounters a Work Process (amendment 2026-10-29).

→ [The Journey model, in full](ADR-0013-journey-model.md) — **still Proposed**

### Everything that communicates is an Actor

A recursive Communication Domain model. An Actor is any entity that can
communicate; a Domain is an Actor that contains other Actors; every Domain
follows the same communication rules. The recursion is the point — a Node, a
Receive Port and a Receive Location obey one set of rules, not three.

→ [The Communication Domain model, in full](ADR-0007-communication-domain-model.md)

### Existing entities gained Actor semantics

Xmip's entities became Actors when they communicate, publish, subscribe, own
work, report status or transfer responsibility. Nothing was renamed or removed
to make this true. A Receive Location is an Actor that receives external input
and reports to its parent Receive Port.

→ [Entities as Actors, in full](ADR-0008-xmip-entities-as-actors.md)

### One Service per node, and it stays out of the message path

answered before its sync; Host Service; Service, the Xmip Service

The Xmip Service is the master and the only thing the operating system starts.
It reads the node configuration, builds and validates the execution tree, then
supervises the Xmip Host Services. **No Stream, Message or Journey passes
through it.** It loads no Modules and executes no Extensions.

→ [The Service and the Host Services, in full](ADR-0018-service-and-host.md)

### Exclusiveness, which is not locking

A lock protects a critical section and callers block on it. Runtime
exclusiveness decides *which running instance owns a unit of work* — nobody
blocks, a node that doesn't get it goes and finds other work, and it is held by
renewal, so a runtime that stops being live stops being the owner.

Receive Locations, Processes and Send Locations are treated alike. **The
transport declares whether it is exclusive by default, and the default follows
the resource:** a discrete claimable artifact is, a query or queue or connection
is not. Leases live in `xmip-core-persist`, which Xmip already requires — no
Consul, etcd, Redis or ZooKeeper.

→ [Exclusiveness, in full](ADR-0017-exclusiveness.md) — **superseded by [ADR-0024](ADR-0024-resource-claim-replaces-exclusiveness.md)**

### A claim at the endpoint, not a lease inside Xmip

artifact; Exclusiveness, leases, renewal (retired); Journey claim

`xmip-core-exclusiveness` is retired — the module, the repository, the four
scopes, the lease and its renewal. `ResourceClaim` in `xmip-core-transport`
replaces it, and it answers a question the lease could not: **a lease knew what
Xmip was doing; a claim knows what everyone is doing.** A file another process
holds open includes a producer still writing it, and no amount of Xmip-internal
bookkeeping sees that.

A Receive Location claims the individual artifact, never the location it polls.
Every Receive Location, whatever its protocol, has exactly one winner per
artifact: a listener because a sender reaches one node, a broker by its own
one-consumer delivery, the file family — file, FTP, FTPS, SFTP — by taking
the file's turn and renaming it, object stores and databases by their own
exclusive step, and a protocol with none, such as IMAP, through Xmip Storage
as a Message is claimed. Several nodes may poll one directory; the stability
check stays where the system cannot say whether a writer holds a file. A
drop directory tells the Location of a file as it lands, and its poll is a
recovery sweep (amendment 2026-10-20).

→ [A claim at the endpoint, in full](ADR-0024-resource-claim-replaces-exclusiveness.md)

### Nothing bounded a publication chain, and now something does

A Process may publish back into Xmip and a Subscription may start a Process, so
a Process that publishes a Message matching a Subscription that starts the same
Process is a loop. Neither half is wrong on its own, which is why nothing
catches it.

Every Journey carries a **depth**: zero when it arrived from outside Xmip, one
more than its predecessor when a Publication caused it. A **ceiling** is
configured per node, and `Journey::following` — **the only way a chain grows** —
refuses the link that would pass it. A runtime cannot get round the bound by
taking another path, because there is no other path.

The refusal names the **Subscription and the Xmip Process** that would have
formed the next link, because an operator at three in the morning needs the pair
that made the loop and not a number. It is a value, not a panic: declining to
start the next Journey does not lose the Message, and what happens to it is a
disposition like any other.

This is a depth limit and **not cycle detection**. It cannot tell a loop from a
long legitimate chain. Cycle detection over artifact identities is the better
answer and it needs the chain persisted and cheap to walk, which is a
`xmip-core-persist` question nobody has answered.

→ [Bounding a publication chain, in full](ADR-0026-bounding-a-publication-chain.md)

### Retention ends at archiving; deleting data is not Xmip's responsibility

**Xmip gets data, transforms it, waits for business decisions, and sends one or
more outputs. For the data it holds, it does exactly two things over time: it
**retains** it while it is live, and **archives** it when its retention window
passes. It never deletes. Once archived, what becomes of the archive is the
archive owner's decision, not Xmip's.**

→ [Xmip retains and archives, it does not delete, in full](ADR-0040-xmip-retains-and-archives-it-does-not-delete.md)

### Health names a mood, not a color, and the worst does not roll up

Holding the rollup; a leaf's mood does not propagate

**Health is a mood, not a color — it names what a human gets out of a thread,
process, node or cluster (the resource under load, not the machine) and what to
do when results stop. A surface paints it. The leaf moods, worsening: `Fine`
(results flowing), `Paused` (a deliberate hold — an operator is working on it),
`Working` (handling the load), `Stressed` (strained — change the load),
`Exhausted` (spent — replace the hardware), `Done` (blocked or failed — the pain:
a cert, a password, a folder). And a leaf's mood does not propagate:
in a perfect world everything is `Fine`, and the moment anything below is not,
the parent is displeased and reports `Holding` — drill in. A parent is only ever
`Fine` or `Holding`; `Fine` up the tree still means every leaf beneath is
`Fine`.**

→ [Health is a mood and does not propagate, in full](ADR-0041-health-is-a-mood-and-does-not-propagate.md)

### What a node says it can do, in the terms work is matched against

authentication capability; runtime capability; placement criteria;
  requirement; placement; Rotation;
  Storage role, Xmip Storage; primary and standby Storage nodes, epoch

**A node declares its capabilities, and work is placed on a node whose
capabilities satisfy what the work requires. There are four kinds: online,
feature, authentication and runtime. They are the criteria placement works
with, and a requirement no node satisfies is refused with both sides
named, never placed somewhere that cannot serve it.**

→ [A node declares what it can do, in full](ADR-0056-a-node-declares-what-it-can-do.md)

### Which Xmip programs audit, through what, and where a record goes

when audit itself fails

**Every Xmip program records what it does and every failure through
`xmip-core-audit` — the runtime and its node, the web and desktop monitors,
the command line, both PowerShell modules, the System Tests' roll, cluster and
node processes, the language server and the estate's own tooling — not the
runtime alone. The record is written once, in the audit capability; a .NET
program and PowerShell reach it through the runtime's library, as they reach
every other rule (ADR-0052, ADR-0027). When audit cannot persist a record,
the record goes to the operating system's log instead: the Windows Event
Log, the systemd journal or syslog on Linux, the unified log on macOS.
Nothing an Xmip program does fails silently.**

→ [Every Xmip tool audits, in full](ADR-0062-every-xmip-tool-audits.md)

### How a program in another language learns what Xmip did

**One Event model and one subscription rule, in Rust, in `xmip-core-event`.
A program subscribes two ways, both through that one rule: in process,
through a subscribe call in the runtime's C library — C and C++ through the
header, .NET through `Xmip.Abi`, Java through its foreign-function API,
Python through ctypes, and any language that can call C — by code in a
node's own process, as the Party the account it runs as proves to be; or
over the wire, in the Event wire form delivered through Xmip's own
transports, which any language's ordinary client receives. Every
subscriber is a Party it proved to be, never one it names (amendment
2026-11-11), authorized for what it may see, and every delivery is
audited.**

→ [Events are subscribed from any language, in full](ADR-0065-events-are-subscribed-from-any-language.md)

### When each kind of design becomes something that runs, and the one

expression language they share

**A route is configuration: its filter is text in the Xmip Application's
TOML, compiled once when a node starts and evaluated from the compiled form.
A transform and an Xmip Process are code: what a developer
designs is compiled at design time into an artifact a node loads, so a
mistake in one is found when it is built, not when a Message arrives. Both
use one expression language, Xmip's own and deliberately small, owned by one
crate.**

→ [Routes are configured; transforms and processes are compiled, in full](ADR-0066-routes-are-configured-transforms-and-processes-are-compiled.md)

### How many network addresses a node needs, and which

**A node needs one IP address, and by default it is the host's own. Its
planes — operate (the operator surfaces), sync (node to node: claims, state,
Events) and alive (the heartbeat) — are separate listeners on that address,
each its own port and socket, so none waits behind another. An operator may
give Xmip a dedicated address, or any listener its own, and may add a second
link for the heartbeat; nothing requires either. There is no floating cluster
address: the cluster is reached through a name that lists its nodes, and any
node answers.**

→ [A node has one address, in full](ADR-0067-a-node-has-one-address.md)

### What a Replay or a Retry does when what the Journey ran under has

changed

**Xmip does not replay or retry a Journey whose circumstances have changed.
Where a Work Process, or the Pub/Sub configuration, changed between when the
Journey stopped and its Replay or Retry, its Message is a Dead Message.**

→ [A Journey whose circumstances changed is a Dead Message, in full](ADR-0069-a-journey-whose-circumstances-changed-is-dead.md)

---

## 2. Identity and security

### Identity, Parties and the two directions

A Receive Location declares a **closed set** of identities and mechanisms it
accepts; anything else is refused at authentication and is not attempted
against the others. Authentication precedes authorization. A Send Location
presents its configured identity outward. A Party holds identities in both
directions.

Where transport identity and message identity disagree, the model is DMARC's:
**alignment, not precedence**.

→ [Identity, Parties and direction, in full](ADR-0019-identity-parties-and-direction.md)

### Send-side identity is resolved independently

What Xmip presents outward is resolved without reference to what it
authenticated inbound. A Send Location may carry its own identity; where it has
none, it inherits from its parent Send Port.

→ [Send-side identity inheritance, in full](ADR-0006-send-side-identity-inheritance.md)

### Identity classes, and who may run beside whom

Four classes — `highAssurance`, `federated`, `sharedSecret`, `anonymous` —
derived from *how an identity is proven*, never configured. **Different identity
contexts must not share a host process.** Constrained and unconstrained Kerberos
delegation are distinct contexts even for the same principal. The `regulated`
profile isolates `highAssurance` at the node. A violation blocks startup.

*Identity, Parties and the two directions* settles which identity wins. This
settles which identities may co-reside, which is a different question with a
worse failure mode.

→ [Identity classes and runtime isolation, in full](ADR-0022-identity-classes-and-runtime-isolation.md)

### Security roles are not Actor capabilities

Two separate concepts that look alike and are constantly conflated. A security
role is what a human or Service Identity is permitted to do. An Actor capability
is what a runtime entity is able to do. Neither implies the other.

→ [Security roles versus Actor capabilities, in full](ADR-0009-security-roles-vs-actor-capabilities.md)

### Certificate identity is the first mechanism built, provisioned by ACME

**Certificate identity is the first authentication mechanism Xmip implements,
on both directions: a Receive Location verifies the certificate a caller
presents, and a Send Location presents one. And provisioning those certificates
prioritizes ACME — Let's Encrypt — among the identity protocols.** Twenty-eight
mechanisms are declared and none is built (the survey, 2026-09-05); this picks
the order, starting with certificates.

→ [Certificates on Receive and Send, in full](ADR-0033-certificates-on-receive-and-send.md)

### Where a certificate comes from is a separate, per-deployment question

**Using a certificate and obtaining one are two different concerns. Usage —
mutual-TLS on Receive and Send — is uniform everywhere. Provisioning — how the
certificate arrives — is plural, and the source is chosen per deployment.**
Let's Encrypt is one provisioning source, for the public edge; it is not usage,
not the pipeline, and not universal.

→ [Certificate provisioning versus usage, in full](ADR-0034-certificate-provisioning-versus-usage.md)

### What the fifty-one technologies under `identify`, `authenticate`

and `authorize` are, and which trait each implements
  mechanism; gate

**ADR-0019 orders three gates — who is claimed, is the claim true, may this
true identity do this — and the capabilities behind them already carry one
trait each. An identity technology is one mechanism at one of those gates and
nothing at the others. An identify technology reads one mechanism's claim out
of an arrival or a Message and proves nothing. An authenticate technology
verifies one mechanism's presented claim, and only a proven or vouched
identity is resolved to a Party (ADR-0019, amendment 2026-11-11, and the
amendment of that day below). An authorize technology is one policy that
decides an attempt at one layer. Nineteen, eighteen and fourteen of them,
each its own repository.**

→ [An identity technology is one mechanism at one gate, in full](ADR-0050-an-identity-technology-is-one-mechanism-at-one-gate.md)

### How a user principal name and a service principal name are read,

written and compared, whichever mechanism carried them

**Identification and authentication by user principal name and by service
principal name are supported wherever a mechanism can carry one. The two
names are types in the identify capability, written in one canonical form,
and a technology that reads one puts it on the claim under one of two
evidence names, `principal.user` and `principal.service`. A Party is
resolved by a principal name whatever mechanism carried it.**

→ [A principal name is read one way, in full](ADR-0054-a-principal-name-is-read-one-way.md)

### What of Xmip's own traffic and storage is encrypted, and where

**Every connection between Xmip's own parts — node to node, a surface to a
node or to a web host, a tool to the runtime over a network — is mutual TLS
through `xmip-core-library-tls`, with its hybrid key exchange. Everything
Xmip stores of its own — the runtime store, the management store, what it
archives — is encrypted by one layer in `xmip-core-persist`, authenticated
encryption per record, whatever engine holds the bytes. A database that
belongs to someone else, which a transport only reads or writes, is
encrypted or not as its owner configures. The keys come from one key home: a
new `secret` capability, the operating system's key store by default, and
PKCS#11 and vaults as further technologies of it.**

→ [Xmip encrypts its own traffic and its own storage, in full](ADR-0063-xmip-encrypts-its-traffic-and-its-storage.md)

---

## 3. Modules and the boundary

### The module boundary is a C ABI, not a Rust crate

The normative boundary is a written specification and a C header. Rust bindings
are a convenience and a module author is never obliged to use them —
conformance is judged against the specification. The interface is a `repr(C)`
table of `extern "C"` function pointers. **`dyn Trait` never crosses the
boundary**, because Rust trait objects have no stable layout and passing one
across a toolchain change is undefined behavior. Ownership, lifetime and error
representation are specified, not left to convention.

→ [The module boundary, in full](ADR-0012-module-boundary.md)

### Contract, transport and representation stay separate

`receive` and `send` own orchestration. A separate `transport` capability owns
direction-neutral transport contracts, and each transport implementation
declares whether it supports receive, send or both. Content representation is
its own family. **Handler is a runtime module role and never a repository-name
prefix.**

— written before the `xmip-core-*` rename, so read the names as
`xmip-core-receive` and so on.

→ [Contract and transport boundaries, in full](ADR-0010-contract-transport-repository-boundaries.md)

### When a Module loads, and what decides it

Load timing is configuration, per Module. The default comes from
`architecturalDomain`, which every repository already declares in
`architecture.toml`: Foundation, Capabilities and Platform load **eager**
because they are on the path a Message travels, and Operations load **delayed**
because they observe the path rather than carry it. Nothing new to declare.

**Load timing is not placement.** ADR-0022 decides which host process a Module
is loaded into; this decides when. Neither constrains the other.

→ [When a Module loads, in full](ADR-0025-when-a-module-loads.md)

### Hosting a Module written in a managed language may require loading its

runtime, and that is accepted

**The module boundary is a C ABI, so a Module may be written in any language that
can produce or call a stable C entry point — Rust, C, C++, and equally .NET, Java
or Python (module-model.md). A Module written in a managed language needs its
language runtime present to run. Xmip accepts loading that runtime, and the
runtime is versioned: the Module declares which runtime and which version it
needs, and the node provides it. A native Module brings no runtime; a managed one
brings the runtime as a dependency. In an Xmip process, .NET is invited unless
excluded and any other runtime only when configuration invites it (amendment
2026-10-05).**

→ [A Module may bring a versioned runtime, in full](ADR-0039-a-module-may-bring-a-versioned-runtime.md)

### What a contract technology claims, where its versions live, and

who may author one
  contract languages

**Every contract technology makes two claims. Well-formedness is a given: a
Stream that reaches the contract is checked for being what it says it is — JSON
that parses, XML that is well-formed, a sound EDIFACT interchange, text — every
time, with no configuration. Conformance is also a given once the contract is
named: a Receive or Send Location that refers to a contract with a schema,
pattern, layout, rules or message type bound has every Stream validated against
it, and each departure is reported with where it happened and what refused it.
Versions of a contract language live together in that technology's repository.
A contract is authored in Rust or .NET; no other runtime is hosted in an Xmip
process unless configuration invites it (amendment 2026-10-05).**

→ [A contract holds well-formedness always and conformance when named, in full](ADR-0042-a-contract-holds-well-formedness-always-and-conformance-when-named.md)

### What the Logic capability is, in one sentence, and why it is not

process

**A Logic technology turns a Stream that arrived on a transport into a named
operation with typed arguments, and an operation's result back into a Stream,
using a contract to type both. SOAP does it with a WSDL, the HTTP API with an
OpenAPI document, gRPC with a protobuf service. Transport moves the bytes,
process orders the work, contract types the content; Logic owns the method —
which operation a Stream asks for, what its arguments are, and how an answer
or a fault travels back on the same reply channel.**

→ [Logic is the method, in full](ADR-0043-logic-is-the-method.md)

### What the eight route technologies are, and the trait they implement

**A Subscription's filter names properties. Each property is read from one
source, and a route technology is one source: `context` reads a context value,
`content` follows a path into the content, `contract` names the contract the
content is bound to and the type it announces, `expression` evaluates a
predicate over other properties, `header` reads what the transport delivered
beside the bytes, `metadata` reads what the Message knows about itself,
`party` reads who sent or will receive it, and `regex` extracts a capture from
any text value. The prefix on a property names its source; no prefix is
context, which is what routing has always read. The capability owns the split
and the gathering; a technology owns one reading.**

*Amended 2026-09-26: seven. `expression` is retired, because a filter is
itself one line of Xmip's expression language (ADR-0066).*

→ [A route technology is a source the filter reads, in full](ADR-0046-a-route-technology-is-a-source-the-filter-reads.md)

### What the message technologies are, why TOML and YAML are not

among them, and the trait they implement
  format

**A transport delivers bytes. Before any contract validates them or any path
selects inside them, a shape says what they are: one JSON document, a
multipart body of parts, an EDI interchange of segments, a CSV of rows, or
bytes that are only bytes. A message technology is one shape. It turns a
Stream into the parts that become a Message's Sections and names the message
type the content announces, when it announces one. TOML and YAML are not
messages: they are configuration formats, and what the estate needs of them
is a contract, so they leave `message` and join `contract`.**

→ [A message technology is the shape of content, in full](ADR-0047-a-message-technology-is-the-shape-of-content.md)

### What the six resilience technologies are, and the trait they

implement

**An operation is attempted. A guard is asked before each attempt whether it
may go, must wait, is refused, or is answered by the fallback instead; and
after each attempt whether the outcome stands, the attempt is repeated, or
the operation is given up. Retry, timeout, circuit breaker, rate limit,
bulkhead and fallback are six guards with those two questions each. The
platform runs the loop and asks the guards in order; a guard never runs the
operation and never sees its value, only whether it failed and how long it
took.**

→ [A resilience technology is a guard on the attempt, in full](ADR-0048-a-resilience-technology-is-a-guard-on-the-attempt.md)

### What a trait table buys, and what only a loader buys

**A trait table buys a versioned, language-neutral promise, and buys nothing
back from the build. The day's lost work goes only when a technology stops
being a Cargo dependency and becomes an artifact the host opens at run
time — and the estate has no loader at all. Buy the table first, because
sixteen traits have none and a loader cannot load what has no table; buy the
loader second, because that is where the saving is. `authenticate` is wave
two, at trait version 1.0, and nothing follows it until a loader has loaded
one.**

→ [A vtable is a promise; only a loader is a saving, in full](ADR-0057-a-vtable-is-a-promise-only-a-loader-is-a-saving.md)

### What a provider other than core builds against, where its license

ends, where it declares what it ships, and what the SDK is

**A provider builds against the capability its module belongs to — a
contract against `xmip-core-contract`, a transport against
`xmip-core-transport` — as core's own technologies do: every trait and
interface lives in the repository it belongs to. A Rust contract becomes a
library a node loads through the C ABI by one line, the contract capability's
`export_contract!`. A module loaded through the ABI is a separate work under
any license; a module linked into Xmip is AGPL-3.0-or-later. A provider
declares its modules in core's `architecture.toml`. The SDK, `xmip-core-sdk`
at the estate root, `sdk/`, holds only what a module is tested on:
simulators, emulators and, for now, the local ACME server.**

*As first decided the same day, the SDK held the traits and the export; the
owner then ruled that it holds simulators only. Decisions 1, 2, 4, 8 and 10
below record the first ruling and are superseded by the amendment at the
end; 3, 6, 7 and 9 stand.*

→ [A provider builds against the capabilities; the SDK simulates, in full](ADR-0061-a-provider-builds-against-the-sdk.md)

### What an external developer installs to extend Xmip, test with it and reach it, and from where

**Four NuGet packages, in this order: `Xmip.Module`, with which a developer
writes every kind of extension Xmip has a seam for, and `Xmip.Templates`,
`dotnet new xmip-module`, first; `Xmip.Testing` second; `Xmip.Client`
third. Beside them the PowerShell Gallery's `Xmip` module, the VS Code
extension on both extension registries, `xmip-module` on crates.io for Rust
module authors, and the C header and libraries as release downloads. Code on
the installation's machine may use the C ABI; code on any other machine
reaches Xmip only over its operator API on HTTP/2. What a developer's code
links or compiles into itself is Apache-2.0, so a module stays its author's;
the rest of Xmip stays AGPL-3.0-or-later. Every name is reserved before
anything is published. Module and Templates are built; nothing is
published.**

→ [Packages for developers, in full](ADR-0075-packages-for-developers.md)

---

## 4. The shape of the estate

### One naming rule for the whole namespace

```text
xmip-<provider>-<module>-<standard>
```

Shortest singular form, a verb where the module does something, the recognized
standard name for a technology. In `architecture.toml` the TOML tree path **is**
the name — dots become hyphens and nothing else happens.

→ [Module and repository naming, in full](ADR-0011-module-naming.md)

### Submodule composition mirrors ownership

Two levels, each owned by the repository that pins it. `Xmip` pins
`module/core/capability/transport`; `xmip-core-transport` pins `kafka`. A parent pins
commits, and reconciliation never uses `git submodule update --remote`.

→ [Submodule composition, in full](ADR-0016-submodule-composition.md)

### Repository naming, first attempt

Names are derived from rules rather than chosen. The original scheme was
`xmip-handler-<technology-or-family>`.

**Superseded by *One naming rule for the whole namespace***, which retired
`handler` as a name segment. Kept because the rule it states — a name is
derived, never chosen — survived the scheme that expressed it, and ADR-0011
is that same rule with the segment removed.

→ [The original naming rules, in full](ADR-0001-repository-naming-rules.md) — **superseded by [ADR-0011](ADR-0011-module-naming.md)**

### The handler universe

Organized handler support by technology, protocol and industry space, across
integration, business, cloud, healthcare, industrial, energy, finance,
logistics, government, database, file, network, messaging and device.

**Superseded by *Contract, transport and representation stay separate*.** Kept
because its reasoning produced the technology lists `architecture.toml` now
carries. Nothing in it is current — do not implement from it.

→ [The handler universe, in full](ADR-0004-handler-universe.md) — **superseded by [ADR-0010](ADR-0010-contract-transport-repository-boundaries.md)**

### The `xmip` prefix belongs where a name meets the outside world

**A name carries the `xmip`/`Xmip` prefix when, and only when, it is external —
when it lives in a namespace shared with the world and could collide there.
Internal names drop it: inside the estate it is known to be Xmip, so the prefix
is noise.** ADR-0011 fixed this for repositories and crates; this record states
the principle behind it and extends it to everything else that gets named.

→ [Prefix external names, not internal ones, in full](ADR-0030-prefix-external-names.md)

### What Xmip configures itself in, and what it moves data in

**Xmip configures itself in TOML and never in JSON. JSON is for transport —
content in memory or on the wire — and never for configuration.** The estate's
own files on disk are TOML; JSON that appears does so as data being carried or
validated, not as a file Xmip reads its settings from.

→ [Configuration is TOML; JSON is transport, in full](ADR-0031-configuration-is-toml-json-is-transport.md)

### A word that means several things is qualified, never rewritten

**A word that collides — with the world and inside Xmip — is not remedied by
inventing a new one. It is remedied by three things already the estate's habit:
always use the qualified form, let `doc/terminology.md` arbitrate which sense is
meant, and gate new unqualified uses with a ratchet test.** "Process" is the
first word this governs; the same three moves handle the next.

→ [Overloaded words stay qualified, in full](ADR-0035-overloaded-words-stay-qualified.md)

### A repository may declare its mount and mark itself optional

**The System Tests are a repository of their own (`xmip-test-system-test`), and they are
not a capability the runtime loads — they are what exercises Xmip. So they mount at the
estate root as `test/system-test`, not under `module/`, and they are declared
optional: the estate builds and runs without them.** Two new manifest keys carry
this: `mount` overrides the computed path, `optional` marks a repository the core
gate does not require.

→ [The System Tests are optional scaffolding, in full](ADR-0036-system-test-is-optional-scaffolding.md)

### A message-carrying error type is declared once, not per crate

**Thirteen crates hand-rolled the identical error boilerplate — a
`{ message: String }` struct, a `Display` that writes the message, an empty
`Error` impl. That is now one macro in `xmip-core`: `declare_error!`, and
`declare_retryable_error!` for the two that also carry a `retryable` flag.** The
estate already centralizes shared types in `foundation/core` (`Severity`,
`Mechanism`, the id types); these errors were the anomaly.

→ [One error declaration, in full](ADR-0037-one-error-declaration.md)

### Xmip has no product i18n; globalization lives only where it parses data

**Xmip is an integration platform, not an end-user application, so it carries no
product internationalization — no translated UI, no localized messages. English
throughout code, logs, health, documentation and scope URIs. Globalization
matters only at the data boundary, where Xmip parses or formats a Party's data,
and there the locale is the Party's declared convention, never the server's.**

→ [Locale-neutral internally, in full](ADR-0038-locale-neutral-internally.md)

### Where code two technologies both need lives, and where it never

does

**Code that two technologies both need lives in the crate both already
depend on: their parent capability, or the technology they both ride on. A
technology never copies a sibling's file. The System Tests' adapters follow
the same rule through the System Tests' own shared modules.**

→ [A technology shares through its capability, in full](ADR-0044-a-technology-shares-through-its-capability.md)

### Where a Capability crate's own source lives once its directory

also holds the Technology repositories mounted under it

**A directory that holds more than one kind of thing does not put its own
source in `src`. `module/capability/transport` is eighty-four transport
repositories and, beside them, the crate that defines what a transport is.
The crate's source steps aside as `.src`, so the listing reads as the
technologies it mounts and the one directory that is not a technology says
so by its name. A crate that hosts nothing keeps `src`.**

→ [A crate that hosts technologies keeps its source in `.src`, in full](ADR-0049-a-crate-that-hosts-technologies-keeps-its-source-in-dot-src.md)

### What separates a Foundation repository from a Platform one

**Foundation is what Xmip is: a definition, with no verb of its own, true of
the traffic whether or not anything is running. Platform is what a running
node needs to keep those definitions alive: it acts — it reads a document,
opens a store, spawns a host, fires a timer — and the subject of that verb is
the node itself. A Foundation crate depends only on Foundation. Platform is
not the default: a crate that answers to the message-path test or the
observation test is placed there first, and only what is left is Platform.**

→ [Foundation is a noun; Platform is a lifecycle, in full](ADR-0058-foundation-is-a-noun-platform-is-a-lifecycle.md)

### How a reader sees the whole estate, and why it is not drawn by hand

**The whole estate is one generated document. `New-XmipEstateMap` reads
`architecture.toml` and the `.gitmodules` files and writes
`doc/architecture/estate-map.md`, which names every declared repository, the
domain and parent it sits under, its declared maturity, and whether it is
composed in this working tree. `test/EstateMap.Test.ps1` regenerates it and
fails when the committed file differs, so it cannot be edited by hand and
cannot rot. The hand-drawn tree in `repository-model.md` section 7 stays: it
says where modules mount, which is a different question.**

→ [The estate map is generated, in full](ADR-0060-the-estate-map-is-generated.md)

### How one part of Xmip reaches another

**Every dependency between parts of Xmip goes through a trait in Rust or an
interface in .NET, and the implementation is handed to the part that uses
it — never constructed, looked up by name or found by path inside it. A part
depends on a capability's trait, not on the technologies that implement it,
and a provider's implementation enters through the same trait as Xmip's
own.**

→ [Every dependency is a trait, handed in, in full](ADR-0068-every-dependency-is-a-trait-handed-in.md)

### Whether Xmip's runtime moves from Rust to .NET to save build and landing time

**The runtime, the command line and every rule the surfaces share stay in
Rust. .NET keeps what it has: the PowerShell module, the GUI and the
management tooling. Build time and landing time are won in how the work is
done, never by changing the runtime's language.**

→ [The runtime stays in Rust, in full](ADR-0074-the-runtime-stays-in-rust.md)

---

## 5. Operating Xmip

### The operator surfaces and their language

Rust is the language of the runtime; everything in the message path is Rust.
Across a language boundary everything goes through the C ABI; Rust to Rust,
through traits (amendment 2026-10-12). The command line, `xmip`, is Rust
on the runtime's traits, so it runs where .NET does not; the PowerShell module
and the GUIs, a MAUI desktop and a Blazor web, are .NET 11 through the C ABI
(`Xmip.Abi`). The four stay, each for its purpose; the desktop runs on Windows
and macOS, and on Linux only through Microsoft's experimental GTK4 backend
(amendment 2026-10-13).

**No surface goes through another surface to reach Xmip.** `xmip-core-abi` is the interface *into* Xmip —
configuration, runtime, observing, eventing, auditing — and not only the
boundary loadable Modules plug into. The amendment of 2026-08-26 put it there,
superseding the original clauses that made every surface a client of the `xmip`
executable: that made the CLI a chokepoint, where a capability had to be a
command before it could be a screen, and left the PowerShell module scraping
JSON out of a subprocess.

The guarantee that mattered survives and is stronger. One definition of what an
operator can do, so surfaces cannot drift the way the BizTalk console and its
PowerShell provider did — now held by a normative versioned contract with a
written specification rather than by a Rust library inside one executable.

Observation never sits in the message path and is lossy by design; `report` and
`audit` are the durable records. A command is run on another machine through
existing shell remoting — PowerShell Remoting over WinRM or SSH, and the CLI
over SSH; a surface operates a node over gRPC to its operate listener — on
TCP inside mutual TLS from another machine, at its local endpoint, a named
pipe or a Unix domain socket, from its own — and calls the C ABI directly
only for what has no node behind it (ADR-0052, amendment 2026-10-05;
amendment 2026-10-13), and SignalR is only between the web host and a GUI
client.

**An operator's act goes through Xmip Storage.** The node a surface reaches
is the act's door: it admits the caller by the caller's own role and writes
the act to Xmip Storage, with who and when, asked of the node that owns
what it acts on; that node's act watch judges the caller again by its own
lists, takes it and decides it once, and the door answers *taken*,
*refused* or *asked*, an act that waits, never expiring, for a node not
running. Only a door declaring the operational role carries an act to
another node, and a snapshot is never acted on (amendment 2026-11-13).

→ [The operator surfaces, in full](ADR-0014-operator-surfaces.md)

### Packaging and distribution

Packaging covers the node; Modules are out of scope. MSI via WiX, published
through winget, on Windows. `.deb` and `.rpm` on Linux. An OCI image every
release. A portable archive for people who want no installer at all. x86-64 and
arm64 on both — **arm64 is not optional**, because the edge target, an IoT
gateway or a Raspberry Pi, requires it. What a package is built with is its
site's: a target, node roles and the technologies its end user chose,
turned into a build by `Build-XmipService` (amendments 2026-10-01 and
2026-10-19), every built technology built and tested, archive targets
among them: the site chooses them (amendment 2026-10-20). macOS gets a `.pkg` with a
launchd daemon, and every package installs by running
`xmip-service --install`; the Windows packages are built on Windows and the
`.rpm` on Linux, the macOS `.pkg` not yet (amendments 2026-10-13 and
2026-11-11). Every package carries `xmip`, the command line, and puts it
on `PATH` where it has an installer (amendment 2026-11-19). Every database records its schema version, and a
release's upgrade scripts only add (amendment 2026-10-20). One environment
file names the technology, Microsoft DSC v3 or Ansible, that makes an
environment's machines and its nodes, in one command, and the environment
keeps it: the other one is refused there (amendment 2026-11-11).

→ [Packaging and distribution, in full](ADR-0015-packaging.md)

### Current platforms only

Xmip tracks the newest release of every platform it depends on and carries
no compatibility with superseded ones. PowerShell 7.7.0 Core, .NET 11, latest
stable Rust, Pester 6 (the amendments of 2026-10-19 and 2026-11-02 have every
version).

**The version numbers are not the decision** — they will be history soon enough.
The decision is the rule that produced them, which is why `prerequisite.toml`
and `rust-toolchain.toml` express channels rather than pins. A floor states what
would break; it does not freeze anything.

**And the rule itself has an end.** Latest anywhere and everywhere is a
design-phase policy, right because nothing depends on Xmip yet. It expires at
the first Linear release — the same trigger `release-model.md` uses to end its
own design-phase exception, for the same reason. See the amendment of
2026-09-03.

→ [Current platforms only, in full](ADR-0021-current-platforms-only.md)

### The operator boundary, and what a measurement is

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

→ [The operator boundary, in full](ADR-0027-the-operator-boundary.md)

### The System Tests exercise everything, all the time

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

→ [The Xmip System Tests and Systems Tests, in full](ADR-0028-the-xmip-system-test.md)

### The operator boundary reads observation over time, not only its latest

**An operator reads history, not only the present.** ADR-0027's boundary reads
the latest snapshot; this record adds a **bounded series over time** beside it,
so every surface — the ABI, the CLI, the web UI and the desktop GUI — can show
how a scope's health and throughput moved, not just where they are now. It is
**monitoring history**, distinct from message retention (ADR-0013,
observability-model.md): retention holds the actual Message for replay; this
holds numbers and states for watching.

→ [Observation has history, in full](ADR-0029-observation-has-history.md)

### An operator drills past the counts to the individual items

**Beside health and throughput, the operator boundary publishes a bounded list
of the recent individual items — the Streams that arrived, the Messages that
were sent, the Journeys that ran.** Drilling down reaches not just a redder
number but the actual items behind it. It is **recent activity**, not retention:
a short, published, bounded list for watching, never the full Message for replay
(that stays `xmip-core-retain`'s).

→ [Recent activity, in full](ADR-0032-recent-activity.md)

### Where the dance that makes a transport its own counterparty is

written, and who drives it

**A transport that can be both ends of one exchange on this machine says so
in its own crate, by implementing the capability's `Loopback` trait: stand
up the far end, say where it listens, send from a fresh near end, take the
one arrival, and declare the ceiling and the refusals that are facts about
the protocol. The System Tests drive every transport through one adapter over
that trait and write no dance of their own. A new transport is a `loopback()`
constructor in its crate and one line in the System Tests' list.**

→ [A transport brings its own far end, in full](ADR-0051-a-transport-brings-its-own-far-end.md)

### What the `xmip` executable, the two GUIs, the PowerShell module

and the VS Code extension have in common, and where that lives
  chosen, never guessed; runtime discovery

**Every operator surface reads the same operator boundary and shows the same
tree of scopes, moods and evidence. What they share — the surface over the
ABI, the snapshot surface, the scope tree and its rollup, how the runtime
library is found, how a status is said in English, how a TOML document is
read — is one .NET library, `Xmip.Surface`, beside the binding in
`xmip-core-abi`, and every .NET surface is a thin face over it. A scope that
is Holding says why on the spot: the worst leaf beneath it and that leaf's
evidence, at the banner, at the tile, at the row. The web GUI offers what
the desktop offers, by role (amendment 2026-09-14). Paused is a mood. The surface a host reads is chosen in
its configuration, never guessed from a file in a temp directory.**

→ [The operator surfaces share one model, in full](ADR-0052-the-operator-surfaces-share-one-model.md)

### How an MCP client reaches a running Xmip

**`xmip mcp` is a Model Context Protocol server: a mode of the command
line, not a new program, and the fifth way into the operator boundary. Its
tools are the command line's read commands and nothing else; its resources
are the scopes, each an Xmip URI, read as an operator drills. It reads only,
and every answer is audited as the command it is.**

→ [Xmip is reached over MCP through the command line, in full](ADR-0071-xmip-is-reached-over-mcp-through-the-command-line.md)

### What Xmip may assume about the internet, and how a test says it

**Installation, operation and the runtime work with no internet at all.
Packaging may happen online — a package is built where the world is
reachable — and what it produces installs and runs where it is not. Every
cluster and every node carries one switch, `online`, false unless the operator
says otherwise, and a test that needs the internet reads that switch and stays
silent without it: the estate's tests work offline, and only the ones that
need the internet run online.**

→ [Offline is the default, in full](ADR-0045-offline-is-the-default.md)

### What a System Process Xmip owns is called, and what it says of

itself

**Every System Process and every service Xmip owns is named `xmip-<what>`,
and declares three things about itself: its name, its location and its
purpose, which is Test or Runtime. One line finds them all, and one line
stops them all: `Get-Process xmip-* | Stop-Process -Force`.**

→ [Every System Process Xmip owns says whose it is, in full](ADR-0053-every-system-process-xmip-owns-says-whose-it-is.md)

### When an operator surface checks what it was given, and what it

says when the answer is no

**Every operator surface — the PowerShell module, the CLI and the web GUI
— checks what it was given at the earliest point it can, and refuses in
words that name what was wrong and what would be right. Better than
refusing is not letting it be said: where the set of right answers is
known, the surface offers that set and takes nothing else.**

→ [Bad input is refused at the door, in full](ADR-0055-bad-input-is-refused-at-the-door.md)

### What a test suite is called, who may add one, what it means to

run one without naming tests, and how a filter selects among them
  wildcard on a filter

**A test suite is named `<Provider>.<Name>`, the same rule that names every
module (ADR-0011): `Core.System` is the name, and it is what the estate
prints, records and documents. `core` is Xmip itself, so a bare `System`
is accepted as its shorthand and canonicalized; a third party names itself
and adds a suite by declaring it rather than by editing Xmip. Naming no test
runs the whole suite, for every suite and every provider.**

→ [A test suite carries its provider, in full](ADR-0059-a-test-suite-carries-its-provider.md)

### How a developer designs routes, transforms and processes, and where the

design lives

**A developer designs graphically in VS Code, as in BizTalk: routes first,
then transforms, then processes. What they draw belongs to an Xmip
Application — drawn once and deployed to whichever nodes run it — and a
node's configuration binds it: which Application, on which node, with which
addresses. Every design is a text document in the repository; the designer
is a view of that text, its rules are Xmip's own in the Rust language server,
and only the drawing is in the extension. The integration — one forward path
from a Receive Location to a Send Location, which replay re-enters forward —
is to replace the Xmip Application group (amendment 2026-11-11; decided, not
built).**

→ [Developers design in VS Code, in full](ADR-0064-developers-design-in-vs-code.md)

### What an audit record shows of the Message and Stream it audits

**An audit record spells out the Message it audits, in full, as it was at
the audited event, and its Stream's bytes with their digest, so the copy is
verified when it is read (amendment 2026-10-09). Each audit record carries
the digest of the one before it, so a deleted, changed or reordered record
is found.**

→ [An audit record holds what it audits, in full](ADR-0070-an-audit-record-holds-what-it-audits.md)

### What a Quest is, and how the Regulation Report presents what the Regulation Quest finds: a regulation's evidence and gaps

**A Quest probes an installation handed to it and returns what it found,
the data a Report presents; it changes nothing it probes. The first is the
Regulation Quest: one Quest, the regulation its parameter, the set of
regulations open to any module. For each of a regulation's requirements,
citing its article, it shows evidence, a gap or not applicable, what is
behind it, and the actions that close a gap, which the operator applies. It
reads at three levels — the regulation with its tally, a row per
requirement, one requirement in full — and never judges whether an
installation meets the regulation. GDPR is the first regulation. The
Dependency Quest shows how things are connected within Xmip, at three
levels too: only integrations work or not, never the installation, and
every gap is reported with the action that closes it (amendment 2026-11-11;
decided, not built).**

→ [A Quest probes, and the regulation is a parameter, in full](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md)

### Whether Xmip speaks languages other than American English, and what it would take

**Xmip speaks American English on every surface, and nothing else is
planned for now. Supporting other languages — Chinese, the European
languages and the rest — is recorded as an opportunity, with what it would
take, so it can be taken up when a customer asks for it. Nothing is decided
or built.**

→ [Languages beyond American English are an opportunity, in full](ADR-0073-languages-beyond-american-english-are-an-opportunity.md) — **still Proposed**

### What Xmip does when a node runs short of what its load needs

**A node measures the pressure on each resource it bounds, and Stressed and
Exhausted are said from that pressure sustained over a window, never from
a queue's depth alone. For every Stressed or Exhausted leaf, diagnosis
explains the bottleneck with its evidence, what would relieve it — node
roles and capabilities in placement's terms, or more of a resource on a
named node — the benefit to expect and the placement constraints, and
first whether capacity helps at all: a far end retried, a dependency
Done, a step over its millisecond or work held in sequence is said as
that, never answered with more nodes. The advice is shown on every
surface. Where the organization has subscribed an authorized Party to
capacity Events, the advice is also sent as a capacity request; Xmip
never adds a node, a machine or a resource itself.**

→ [Capacity is explained and requested, never taken, in full](ADR-0076-capacity-is-explained-and-requested-never-taken.md) — **still Proposed**

---

## 6. How the work is done

### One document per subject, no versions in filenames

A subject has exactly one document. If two describe the same subject, one is
wrong and you cannot tell which by looking. Versions belong in git history, not
in filenames. Architecture is six documents.

→ [The documentation structure, in full](ADR-0020-documentation-structure.md)

### Pre-alpha refactor discipline

Code may be moved, split, renamed and reshaped aggressively where that improves
correctness, modularity or alignment with the specification. **When the
implementation conflicts with the specification, the implementation is wrong.**
And where the assistant is unsure, disagrees, drifts from the specification or
suspects it is hallucinating, it must say so before continuing.

→ [Pre-alpha refactor discipline, in full](ADR-0005-pre-alpha-refactor-discipline.md)

### AGPL-3.0-or-later, and no second license

One license, and no commercial one. A platform that cannot be relicensed cannot
be closed, and holding the right to grant a second license is the same right
that makes closing it possible. Mirth Connect went commercial-only in March
2025; Xmip gives up the ability to do that.

No contributor license agreement is needed, because there is no second license
to grant. Some buyers will refuse Xmip on license grounds alone, knowingly.

→ [AGPL-3.0-or-later, in full](ADR-0023-licensing-model.md)

### Memory lives in the repository

Xmip's project memory is stored in the repository, never in conversation
history. Every significant decision becomes an artifact. This document exists
because of that rule.

→ [Saved state and way forward, in full](ADR-0002-saved-state-and-way-forward.md)

---

## Concept index

You have a word. This gives you the decision that governs it.

| Concept | Decided by |
| --- | --- |
| .NET | [The runtime stays in Rust](ADR-0074-the-runtime-stays-in-rust.md) |
| `.src` | [A crate that hosts technologies keeps its source in `.src`](ADR-0049-a-crate-that-hosts-technologies-keeps-its-source-in-dot-src.md) |
| `xmip mcp` | [Xmip is reached over MCP through the command line](ADR-0071-xmip-is-reached-over-mcp-through-the-command-line.md) |
| a bound schema | [A contract holds well-formedness always and conformance when named](ADR-0042-a-contract-holds-well-formedness-always-and-conformance-when-named.md) |
| a contract version | [A contract holds well-formedness always and conformance when named](ADR-0042-a-contract-holds-well-formedness-always-and-conformance-when-named.md) |
| a definition has no verb | [Foundation is a noun; Platform is a lifecycle](ADR-0058-foundation-is-a-noun-platform-is-a-lifecycle.md) |
| ABI-friendly trait | [A vtable is a promise; only a loader is a saving](ADR-0057-a-vtable-is-a-promise-only-a-loader-is-a-saving.md) |
| ABI, C header, `xmip_module.h` | [The module boundary](ADR-0012-module-boundary.md) |
| ABI, the interface into Xmip | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| ACME, Let's Encrypt | [Certificates on Receive and Send](ADR-0033-certificates-on-receive-and-send.md) |
| act, an operator's: taken, refused or asked | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| Activity, recent items | [Recent activity](ADR-0032-recent-activity.md) |
| Actor | [The Communication Domain model](ADR-0007-communication-domain-model.md), [Entities as Actors](ADR-0008-xmip-entities-as-actors.md) |
| Alignment, misalignment | [Identity, Parties and direction](ADR-0019-identity-parties-and-direction.md) |
| alive | [A node has one address](ADR-0067-a-node-has-one-address.md) |
| American English | [Languages beyond American English are an opportunity](ADR-0073-languages-beyond-american-english-are-an-opportunity.md) |
| Anonymous, federated, highAssurance, sharedSecret | [Identity classes and runtime isolation](ADR-0022-identity-classes-and-runtime-isolation.md) |
| Apache-2.0 | [Packages for developers](ADR-0075-packages-for-developers.md) |
| archive target | [Packaging and distribution](ADR-0015-packaging.md) |
| archiving | [Xmip retains and archives, it does not delete](ADR-0040-xmip-retains-and-archives-it-does-not-delete.md) |
| arm64, embedded, IoT | [Packaging and distribution](ADR-0015-packaging.md) |
| attempt | [A resilience technology is a guard on the attempt](ADR-0048-a-resilience-technology-is-a-guard-on-the-attempt.md) |
| Audit | [Every Xmip tool audits](ADR-0062-every-xmip-tool-audits.md), [An audit record holds what it audits](ADR-0070-an-audit-record-holds-what-it-audits.md) |
| audit database | [An audit record holds what it audits](ADR-0070-an-audit-record-holds-what-it-audits.md) |
| audit sink | [Every Xmip tool audits](ADR-0062-every-xmip-tool-audits.md) |
| Audit, the durable record | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| Authentication, authorization, and their order | [Identity, Parties and direction](ADR-0019-identity-parties-and-direction.md) |
| authenticator | [An identity technology is one mechanism at one gate](ADR-0050-an-identity-technology-is-one-mechanism-at-one-gate.md) |
| authorizer | [An identity technology is one mechanism at one gate](ADR-0050-an-identity-technology-is-one-mechanism-at-one-gate.md) |
| binding | [Developers design in VS Code](ADR-0064-developers-design-in-vs-code.md) |
| Blazor, .NET, the GUI | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| Budget, what a node holds beside its pools | [The Service and the Host Services](ADR-0018-service-and-host.md) |
| build time | [The runtime stays in Rust](ADR-0074-the-runtime-stays-in-rust.md) |
| capacity | [Capacity is explained and requested, never taken](ADR-0076-capacity-is-explained-and-requested-never-taken.md) |
| capacity advice | [Capacity is explained and requested, never taken](ADR-0076-capacity-is-explained-and-requested-never-taken.md) |
| capacity request | [Capacity is explained and requested, never taken](ADR-0076-capacity-is-explained-and-requested-never-taken.md) |
| Ceiling, one Message held whole | [The Service and the Host Services](ADR-0018-service-and-host.md) |
| Certificates, mutual-TLS | [Certificates on Receive and Send](ADR-0033-certificates-on-receive-and-send.md) |
| Change notification, a drop directory told | [A claim at the endpoint](ADR-0024-resource-claim-replaces-exclusiveness.md) |
| Claim, claimable | [A claim at the endpoint](ADR-0024-resource-claim-replaces-exclusiveness.md) |
| CLI, `xmip`, Rust | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| Cluster's name, declared by its file, the test cluster | [The Xmip System Tests and Systems Tests](ADR-0028-the-xmip-system-test.md) |
| Communication Domain | [The Communication Domain model](ADR-0007-communication-domain-model.md) |
| compiled at design time | [Routes are configured; transforms and processes are compiled](ADR-0066-routes-are-configured-transforms-and-processes-are-compiled.md) |
| compiled at start | [Routes are configured; transforms and processes are compiled](ADR-0066-routes-are-configured-transforms-and-processes-are-compiled.md) |
| compiled unit | [Routes are configured; transforms and processes are compiled](ADR-0066-routes-are-configured-transforms-and-processes-are-compiled.md) |
| configuration | [A message technology is the shape of content](ADR-0047-a-message-technology-is-the-shape-of-content.md) |
| configuration change | [A Journey whose circumstances changed is a Dead Message](ADR-0069-a-journey-whose-circumstances-changed-is-dead.md) |
| Configuration, TOML | [Configuration is TOML; JSON is transport](ADR-0031-configuration-is-toml-json-is-transport.md) |
| conformance | [A contract holds well-formedness always and conformance when named](ADR-0042-a-contract-holds-well-formedness-always-and-conformance-when-named.md) |
| consolidation | [One error declaration](ADR-0037-one-error-declaration.md) |
| copied files | [A technology shares through its capability](ADR-0044-a-technology-shares-through-its-capability.md) |
| Core.Internal, test computer | [The Xmip System Tests and Systems Tests](ADR-0028-the-xmip-system-test.md) |
| Dead Message | [A Journey whose circumstances changed is a Dead Message](ADR-0069-a-journey-whose-circumstances-changed-is-dead.md) |
| Dead Message Queue | [The Journey model](ADR-0013-journey-model.md) |
| decision | [A resilience technology is a guard on the attempt](ADR-0048-a-resilience-technology-is-a-guard-on-the-attempt.md) |
| declared maturity | [The estate map is generated](ADR-0060-the-estate-map-is-generated.md) |
| declared repository | [The estate map is generated](ADR-0060-the-estate-map-is-generated.md) |
| Deduplication, duplicates | [The Journey model](ADR-0013-journey-model.md) |
| Delay-load, eager and delayed Modules | [When a Module loads](ADR-0025-when-a-module-loads.md) |
| Delegation, constrained and unconstrained | [Identity classes and runtime isolation](ADR-0022-identity-classes-and-runtime-isolation.md) |
| demo readiness check, Core.Demo | [The Xmip System Tests and Systems Tests](ADR-0028-the-xmip-system-test.md) |
| dependency injection | [Every dependency is a trait, handed in](ADR-0068-every-dependency-is-a-trait-handed-in.md) |
| designer | [Developers design in VS Code](ADR-0064-developers-design-in-vs-code.md) |
| Development node | [The Xmip System Tests and Systems Tests](ADR-0028-the-xmip-system-test.md) |
| directory of many usages | [A crate that hosts technologies keeps its source in `.src`](ADR-0049-a-crate-that-hosts-technologies-keeps-its-source-in-dot-src.md) |
| Dismiss, Dismissed | [The Journey model](ADR-0013-journey-model.md) |
| Disposition | [The Journey model](ADR-0013-journey-model.md) |
| Documentation, one document per subject | [The documentation structure](ADR-0020-documentation-structure.md) |
| door, an operator's act's | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| dotnet new template | [Packages for developers](ADR-0075-packages-for-developers.md) |
| Durable, a Publication | [The Service and the Host Services](ADR-0018-service-and-host.md) |
| encryption at rest | [Xmip encrypts its own traffic and its own storage](ADR-0063-xmip-encrypts-its-traffic-and-its-storage.md) |
| encryption in transit | [Xmip encrypts its own traffic and its own storage](ADR-0063-xmip-encrypts-its-traffic-and-its-storage.md) |
| environment template, environment table | [Packaging and distribution](ADR-0015-packaging.md) |
| erasure, of the identity | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| Error types | [One error declaration](ADR-0037-one-error-declaration.md) |
| Estate crates depend by path | [Pre-alpha refactor discipline](ADR-0005-pre-alpha-refactor-discipline.md) |
| estate map | [The estate map is generated](ADR-0060-the-estate-map-is-generated.md) |
| Event | [Events are subscribed from any language](ADR-0065-events-are-subscribed-from-any-language.md) |
| Event subscription | [Events are subscribed from any language](ADR-0065-events-are-subscribed-from-any-language.md) |
| every Report in one list | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| evidence | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| expression | [Routes are configured; transforms and processes are compiled](ADR-0066-routes-are-configured-transforms-and-processes-are-compiled.md) |
| fallback | [A resilience technology is a guard on the attempt](ADR-0048-a-resilience-technology-is-a-guard-on-the-attempt.md) |
| far end | [A transport brings its own far end](ADR-0051-a-transport-brings-its-own-far-end.md) |
| feature capability | [A node declares what it can do](ADR-0056-a-node-declares-what-it-can-do.md) |
| Fine, Paused, Working, Stressed, Exhausted, Done | [Health is a mood and does not propagate](ADR-0041-health-is-a-mood-and-does-not-propagate.md) |
| gap | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| garbage collection | [The runtime stays in Rust](ADR-0074-the-runtime-stays-in-rust.md) |
| GDPR | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| globalization | [Languages beyond American English are an opportunity](ADR-0073-languages-beyond-american-english-are-an-opportunity.md) |
| Globalization, scope | [Locale-neutral internally](ADR-0038-locale-neutral-internally.md) |
| Guard | [A resilience technology is a guard on the attempt](ADR-0048-a-resilience-technology-is-a-guard-on-the-attempt.md) |
| Handler, a runtime role and not a name | [Contract and transport boundaries](ADR-0010-contract-transport-repository-boundaries.md), [Module and repository naming](ADR-0011-module-naming.md) |
| Health as a mood | [Health is a mood and does not propagate](ADR-0041-health-is-a-mood-and-does-not-propagate.md) |
| Health, worst active state | [The operator boundary](ADR-0027-the-operator-boundary.md) |
| History, an observation series | [Observation has history](ADR-0029-observation-has-history.md) |
| Holding says why | [The operator surfaces share one model](ADR-0052-the-operator-surfaces-share-one-model.md) |
| Host crate | [A crate that hosts technologies keeps its source in `.src`](ADR-0049-a-crate-that-hosts-technologies-keeps-its-source-in-dot-src.md) |
| identifier | [An identity technology is one mechanism at one gate](ADR-0050-an-identity-technology-is-one-mechanism-at-one-gate.md) |
| Identity context, co-residency | [Identity classes and runtime isolation](ADR-0022-identity-classes-and-runtime-isolation.md) |
| Identity technology | [An identity technology is one mechanism at one gate](ADR-0050-an-identity-technology-is-one-mechanism-at-one-gate.md) |
| installing offline | [Offline is the default](ADR-0045-offline-is-the-default.md) |
| Integration | [Developers design in VS Code](ADR-0064-developers-design-in-vs-code.md) |
| interface | [Every dependency is a trait, handed in](ADR-0068-every-dependency-is-a-trait-handed-in.md) |
| invocation | [Logic is the method](ADR-0043-logic-is-the-method.md) |
| Journey, Journey states | [The Journey model](ADR-0013-journey-model.md) |
| Kerberos | [Identity, Parties and direction](ADR-0019-identity-parties-and-direction.md), [Identity classes and runtime isolation](ADR-0022-identity-classes-and-runtime-isolation.md) |
| landing time | [The runtime stays in Rust](ADR-0074-the-runtime-stays-in-rust.md) |
| language | [Languages beyond American English are an opportunity](ADR-0073-languages-beyond-american-english-are-an-opportunity.md) |
| language binding | [Events are subscribed from any language](ADR-0065-events-are-subscribed-from-any-language.md) |
| Language runtime | [A Module may bring a versioned runtime](ADR-0039-a-module-may-bring-a-versioned-runtime.md) |
| late failure | [Bad input is refused at the door](ADR-0055-bad-input-is-refused-at-the-door.md) |
| license boundary | [A provider builds against the capabilities; the SDK simulates](ADR-0061-a-provider-builds-against-the-sdk.md) |
| License, AGPL, dual licensing, CLA | [AGPL-3.0-or-later](ADR-0023-licensing-model.md) |
| listener | [A node has one address](ADR-0067-a-node-has-one-address.md) |
| locale-neutral | [Locale-neutral internally](ADR-0038-locale-neutral-internally.md) |
| localization | [Languages beyond American English are an opportunity](ADR-0073-languages-beyond-american-english-are-an-opportunity.md) |
| Logic | [Logic is the method](ADR-0043-logic-is-the-method.md) |
| Loop, cycle, runaway publication | [Bounding a publication chain](ADR-0026-bounding-a-publication-chain.md) |
| Loopback | [A transport brings its own far end](ADR-0051-a-transport-brings-its-own-far-end.md) |
| managed Module | [A Module may bring a versioned runtime](ADR-0039-a-module-may-bring-a-versioned-runtime.md) |
| MariaDB | [An audit record holds what it audits](ADR-0070-an-audit-record-holds-what-it-audits.md) |
| MCP, the Model Context Protocol | [Xmip is reached over MCP through the command line](ADR-0071-xmip-is-reached-over-mcp-through-the-command-line.md) |
| message catalog | [Languages beyond American English are an opportunity](ADR-0073-languages-beyond-american-english-are-an-opportunity.md) |
| message technology | [A message technology is the shape of content](ADR-0047-a-message-technology-is-the-shape-of-content.md) |
| message type | [A message technology is the shape of content](ADR-0047-a-message-technology-is-the-shape-of-content.md) |
| millisecond rule | [The runtime stays in Rust](ADR-0074-the-runtime-stays-in-rust.md) |
| Mount, declared versus computed | [The System Tests are optional scaffolding](ADR-0036-system-test-is-optional-scaffolding.md) |
| mounted repository | [The estate map is generated](ADR-0060-the-estate-map-is-generated.md) |
| MSI, winget, deb, rpm, OCI, pkg, launchd | [Packaging and distribution](ADR-0015-packaging.md) |
| Naming, external versus internal | [Prefix external names, not internal ones](ADR-0030-prefix-external-names.md) |
| Naming, modules and repositories | [Module and repository naming](ADR-0011-module-naming.md) |
| Naming, overloaded words | [Overloaded words stay qualified](ADR-0035-overloaded-words-stay-qualified.md) |
| native Module | [A Module may bring a versioned runtime](ADR-0039-a-module-may-bring-a-versioned-runtime.md) |
| NativeAOT | [Packages for developers](ADR-0075-packages-for-developers.md) |
| near end | [A transport brings its own far end](ADR-0051-a-transport-brings-its-own-far-end.md) |
| no deletion | [Xmip retains and archives, it does not delete](ADR-0040-xmip-retains-and-archives-it-does-not-delete.md) |
| Node address | [A node has one address](ADR-0067-a-node-has-one-address.md) |
| node capability | [A node declares what it can do](ADR-0056-a-node-declares-what-it-can-do.md) |
| node role | [A node declares what it can do](ADR-0056-a-node-declares-what-it-can-do.md) |
| NuGet | [Packages for developers](ADR-0075-packages-for-developers.md) |
| Observation point | [Observation has history](ADR-0029-observation-has-history.md) |
| Observation, and why it is lossy | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| Observer, a read-only role | [Security roles versus Actor capabilities](ADR-0009-security-roles-vs-actor-capabilities.md) |
| offered choice | [Bad input is refused at the door](ADR-0055-bad-input-is-refused-at-the-door.md) |
| Offline | [Offline is the default](ADR-0045-offline-is-the-default.md) |
| online capability | [A node declares what it can do](ADR-0056-a-node-declares-what-it-can-do.md) |
| online, the switch | [Offline is the default](ADR-0045-offline-is-the-default.md) |
| operate | [A node has one address](ADR-0067-a-node-has-one-address.md) |
| operation | [Logic is the method](ADR-0043-logic-is-the-method.md) |
| operator API | [Packages for developers](ADR-0075-packages-for-developers.md) |
| Operator boundary, `xmip_operate.h` | [The operator boundary](ADR-0027-the-operator-boundary.md) |
| optional repository | [The System Tests are optional scaffolding](ADR-0036-system-test-is-optional-scaffolding.md) |
| outcome | [Logic is the method](ADR-0043-logic-is-the-method.md) |
| package | [Packages for developers](ADR-0075-packages-for-developers.md) |
| packaging online | [Offline is the default](ADR-0045-offline-is-the-default.md) |
| part | [A message technology is the shape of content](ADR-0047-a-message-technology-is-the-shape-of-content.md) |
| Parties' far end, placing Locations on nodes | [The Xmip System Tests and Systems Tests](ADR-0028-the-xmip-system-test.md) |
| Party | [Identity, Parties and direction](ADR-0019-identity-parties-and-direction.md) |
| Pester, PowerShell, .NET, Rust versions | [Current platforms only](ADR-0021-current-platforms-only.md) |
| Phone app, APK | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| plane | [A node has one address](ADR-0067-a-node-has-one-address.md) |
| Platform is not the default | [Foundation is a noun; Platform is a lifecycle](ADR-0058-foundation-is-a-noun-platform-is-a-lifecycle.md) |
| prefix external, not internal | [Prefix external names, not internal ones](ADR-0030-prefix-external-names.md) |
| pressure | [Capacity is explained and requested, never taken](ADR-0076-capacity-is-explained-and-requested-never-taken.md) |
| Previous journey | [The Journey model](ADR-0013-journey-model.md) |
| principal evidence | [A principal name is read one way](ADR-0054-a-principal-name-is-read-one-way.md) |
| process declaration | [Every System Process Xmip owns says whose it is](ADR-0053-every-system-process-xmip-owns-says-whose-it-is.md) |
| promoted property | [A route technology is a source the filter reads](ADR-0046-a-route-technology-is-a-source-the-filter-reads.md) |
| Promotion, promoted properties | [Runtime flow](ADR-0003-runtime-flow.md) |
| provider | [A provider builds against the capabilities; the SDK simulates](ADR-0061-a-provider-builds-against-the-sdk.md), [Every dependency is a trait, handed in](ADR-0068-every-dependency-is-a-trait-handed-in.md) |
| Provider before purpose | [Submodule composition](ADR-0016-submodule-composition.md) |
| Provisioning, usage | [Certificate provisioning versus usage](ADR-0034-certificate-provisioning-versus-usage.md) |
| Publication chain, depth, ceiling | [Bounding a publication chain](ADR-0026-bounding-a-publication-chain.md) |
| Publication, Subscription matching | [The Journey model](ADR-0013-journey-model.md) |
| purpose, test, runtime | [Every System Process Xmip owns says whose it is](ADR-0053-every-system-process-xmip-owns-says-whose-it-is.md) |
| qualification | [Overloaded words stay qualified](ADR-0035-overloaded-words-stay-qualified.md) |
| qualified suite name | [A test suite carries its provider](ADR-0059-a-test-suite-carries-its-provider.md) |
| Quest | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| read only, the Observer's reach | [Xmip is reached over MCP through the command line](ADR-0071-xmip-is-reached-over-mcp-through-the-command-line.md) |
| Receive Location, Receive Port | [Entities as Actors](ADR-0008-xmip-entities-as-actors.md), [Identity, Parties and direction](ADR-0019-identity-parties-and-direction.md) |
| Refactoring freely, pre-alpha | [Pre-alpha refactor discipline](ADR-0005-pre-alpha-refactor-discipline.md) |
| refusal at the door | [Bad input is refused at the door](ADR-0055-bad-input-is-refused-at-the-door.md) |
| registry | [Packages for developers](ADR-0075-packages-for-developers.md) |
| Regulated, enterprise, standard profiles | [Identity classes and runtime isolation](ADR-0022-identity-classes-and-runtime-isolation.md) |
| regulation | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| Remote operation, WinRM, SSH | [The operator surfaces](ADR-0014-operator-surfaces.md) |
| Replay | [A Journey whose circumstances changed is a Dead Message](ADR-0069-a-journey-whose-circumstances-changed-is-dead.md) |
| requirement | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| resilience technology | [A resilience technology is a guard on the attempt](ADR-0048-a-resilience-technology-is-a-guard-on-the-attempt.md) |
| Retention | [Xmip retains and archives, it does not delete](ADR-0040-xmip-retains-and-archives-it-does-not-delete.md) |
| retention hold | [An audit record holds what it audits](ADR-0070-an-audit-record-holds-what-it-audits.md) |
| Retention window | [Observation has history](ADR-0029-observation-has-history.md) |
| Retry | [A Journey whose circumstances changed is a Dead Message](ADR-0069-a-journey-whose-circumstances-changed-is-dead.md) |
| route technology | [A route technology is a source the filter reads](ADR-0046-a-route-technology-is-a-source-the-filter-reads.md) |
| runtime version | [A Module may bring a versioned runtime](ADR-0039-a-module-may-bring-a-versioned-runtime.md) |
| Rust | [The runtime stays in Rust](ADR-0074-the-runtime-stays-in-rust.md) |
| schema version, upgrade | [Packaging and distribution](ADR-0015-packaging.md) |
| SDK | [A provider builds against the capabilities; the SDK simulates](ADR-0061-a-provider-builds-against-the-sdk.md) |
| second link | [A node has one address](ADR-0067-a-node-has-one-address.md) |
| secure scheme on a receive riding on HTTP | [Certificates on Receive and Send](ADR-0033-certificates-on-receive-and-send.md) |
| Security roles | [Security roles versus Actor capabilities](ADR-0009-security-roles-vs-actor-capabilities.md) |
| Send Location target, destination::OWN | [Developers design in VS Code](ADR-0064-developers-design-in-vs-code.md) |
| Send Location, Send Port | [Send-side identity inheritance](ADR-0006-send-side-identity-inheritance.md) |
| service principal name, SPN | [A principal name is read one way](ADR-0054-a-principal-name-is-read-one-way.md) |
| Shape | [A message technology is the shape of content](ADR-0047-a-message-technology-is-the-shape-of-content.md) |
| Shared code | [A technology shares through its capability](ADR-0044-a-technology-shares-through-its-capability.md) |
| shared declaration | [One error declaration](ADR-0037-one-error-declaration.md) |
| simulated node, real node, test level | [The Xmip System Tests and Systems Tests](ADR-0028-the-xmip-system-test.md) |
| simulator | [A provider builds against the capabilities; the SDK simulates](ADR-0061-a-provider-builds-against-the-sdk.md) |
| Source | [A route technology is a source the filter reads](ADR-0046-a-route-technology-is-a-source-the-filter-reads.md) |
| source, deployment | [Certificate provisioning versus usage](ADR-0034-certificate-provisioning-versus-usage.md) |
| Stream digest | [An audit record holds what it audits](ADR-0070-an-audit-record-holds-what-it-audits.md) |
| Stream-first | [Runtime flow](ADR-0003-runtime-flow.md) |
| Stream, Message, Journey | [Recent activity](ADR-0032-recent-activity.md) |
| Submodules | [Submodule composition](ADR-0016-submodule-composition.md) |
| subscription | [Events are subscribed from any language](ADR-0065-events-are-subscribed-from-any-language.md) |
| Subscription, paused and resumed | [The Journey model](ADR-0013-journey-model.md) |
| suite declaration | [A test suite carries its provider](ADR-0059-a-test-suite-carries-its-provider.md) |
| sustained pressure | [Capacity is explained and requested, never taken](ADR-0076-capacity-is-explained-and-requested-never-taken.md) |
| sync | [A node has one address](ADR-0067-a-node-has-one-address.md) |
| System Process names | [Every System Process Xmip owns says whose it is](ADR-0053-every-system-process-xmip-owns-says-whose-it-is.md) |
| System Tests, Systems Tests, internal tests, exercise, verdict | [The Xmip System Tests and Systems Tests](ADR-0028-the-xmip-system-test.md) |
| tamper evidence | [An audit record holds what it audits](ADR-0070-an-audit-record-holds-what-it-audits.md) |
| target, site | [Packaging and distribution](ADR-0015-packaging.md) |
| test scaffolding | [The System Tests are optional scaffolding](ADR-0036-system-test-is-optional-scaffolding.md) |
| the archive owner | [Xmip retains and archives, it does not delete](ADR-0040-xmip-retains-and-archives-it-does-not-delete.md) |
| the capability crate | [A technology shares through its capability](ADR-0044-a-technology-shares-through-its-capability.md) |
| the carrier technology | [A technology shares through its capability](ADR-0044-a-technology-shares-through-its-capability.md) |
| the data boundary | [Locale-neutral internally](ADR-0038-locale-neutral-internally.md) |
| the Dependency Quest | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| the Event wire form | [Events are subscribed from any language](ADR-0065-events-are-subscribed-from-any-language.md) |
| the Foundation-Platform test | [Foundation is a noun; Platform is a lifecycle](ADR-0058-foundation-is-a-noun-platform-is-a-lifecycle.md) |
| the glossary as arbiter | [Overloaded words stay qualified](ADR-0035-overloaded-words-stay-qualified.md) |
| the key home | [Xmip encrypts its own traffic and its own storage](ADR-0063-xmip-encrypts-its-traffic-and-its-storage.md) |
| the loader | [A vtable is a promise; only a loader is a saving](ADR-0057-a-vtable-is-a-promise-only-a-loader-is-a-saving.md) |
| the method axis | [Logic is the method](ADR-0043-logic-is-the-method.md) |
| the one adapter | [A transport brings its own far end](ADR-0051-a-transport-brings-its-own-far-end.md) |
| the operating system's log | [Every Xmip tool audits](ADR-0062-every-xmip-tool-audits.md) |
| the prefix | [A route technology is a source the filter reads](ADR-0046-a-route-technology-is-a-source-the-filter-reads.md) |
| the Regulation Quest | [A Quest probes, and the regulation is a parameter](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) |
| the scope tree | [The operator surfaces share one model](ADR-0052-the-operator-surfaces-share-one-model.md) |
| the surface is | [The operator surfaces share one model](ADR-0052-the-operator-surfaces-share-one-model.md) |
| the vendor crate | [A technology shares through its capability](ADR-0044-a-technology-shares-through-its-capability.md) |
| the whole suite | [A test suite carries its provider](ADR-0059-a-test-suite-carries-its-provider.md) |
| third-party backend, its one crate | [A technology shares through its capability](ADR-0044-a-technology-shares-through-its-capability.md) |
| Throughput, measurement, window | [The operator boundary](ADR-0027-the-operator-boundary.md) |
| TLS session resumption | [Certificates on Receive and Send](ADR-0033-certificates-on-receive-and-send.md) |
| Trait | [Every dependency is a trait, handed in](ADR-0068-every-dependency-is-a-trait-handed-in.md) |
| trait table | [A vtable is a promise; only a loader is a saving](ADR-0057-a-vtable-is-a-promise-only-a-loader-is-a-saving.md) |
| translation | [Languages beyond American English are an opportunity](ADR-0073-languages-beyond-american-english-are-an-opportunity.md) |
| Transport, direction-neutral | [Contract and transport boundaries](ADR-0010-contract-transport-repository-boundaries.md) |
| Transport, JSON | [Configuration is TOML; JSON is transport](ADR-0031-configuration-is-toml-json-is-transport.md) |
| turned away, a caller | [The Service and the Host Services](ADR-0018-service-and-host.md) |
| User principal name, UPN | [A principal name is read one way](ADR-0054-a-principal-name-is-read-one-way.md) |
| Version floors, channels | [Current platforms only](ADR-0021-current-platforms-only.md) |
| vtable shim | [A vtable is a promise; only a loader is a saving](ADR-0057-a-vtable-is-a-promise-only-a-loader-is-a-saving.md) |
| Wave two | [A vtable is a promise; only a loader is a saving](ADR-0057-a-vtable-is-a-promise-only-a-loader-is-a-saving.md) |
| Well-formedness | [A contract holds well-formedness always and conformance when named](ADR-0042-a-contract-holds-well-formedness-always-and-conformance-when-named.md) |
| whether capacity helps | [Capacity is explained and requested, never taken](ADR-0076-capacity-is-explained-and-requested-never-taken.md) |
| Xmip Application | [Developers design in VS Code](ADR-0064-developers-design-in-vs-code.md) |
| Xmip tool | [Every Xmip tool audits](ADR-0062-every-xmip-tool-audits.md) |
| Xmip URI as a resource | [Xmip is reached over MCP through the command line](ADR-0071-xmip-is-reached-over-mcp-through-the-command-line.md) |
| Xmip URI, scope | [The operator boundary](ADR-0027-the-operator-boundary.md) |
| xmip- | [Every System Process Xmip owns says whose it is](ADR-0053-every-system-process-xmip-owns-says-whose-it-is.md) |
| Xmip.Module | [Packages for developers](ADR-0075-packages-for-developers.md) |
| Xmip.Surface | [The operator surfaces share one model](ADR-0052-the-operator-surfaces-share-one-model.md) |
| Xmip.Templates | [Packages for developers](ADR-0075-packages-for-developers.md) |
| XML reader, the one | [A technology shares through its capability](ADR-0044-a-technology-shares-through-its-capability.md) |

Concepts with **no decision recorded yet**, and where they live instead:
Event and Schedule
([`runtime-model.md`](../architecture/runtime-model.md) section 17),
delivery semantics
([`runtime-model.md`](../architecture/runtime-model.md) section 15), and the
node configuration format
([`open-problems.md`](../planning/open-problems.md) problem 14).

The Xmip URI left this list on 2026-09-03: ADR-0027 clause 3 makes it the
addressing form of the operator boundary, which is the record it never had.

---

## Resolving a citation

Code comments, commit messages and the records themselves cite each other by
number. This turns one back into a subject. It is the only place in this
document where a number is the thing you look at, and it is here so that it
is nowhere else.

| | Subject | |
| --- | --- | --- |
| [0001](ADR-0001-repository-naming-rules.md) | The original naming rules | superseded by 0011 |
| [0002](ADR-0002-saved-state-and-way-forward.md) | Saved state and way forward | |
| [0003](ADR-0003-runtime-flow.md) | Runtime flow | |
| [0004](ADR-0004-handler-universe.md) | The handler universe | superseded by 0010 |
| [0005](ADR-0005-pre-alpha-refactor-discipline.md) | Pre-alpha refactor discipline | |
| [0006](ADR-0006-send-side-identity-inheritance.md) | Send-side identity inheritance | |
| [0007](ADR-0007-communication-domain-model.md) | The Communication Domain model | |
| [0008](ADR-0008-xmip-entities-as-actors.md) | Entities as Actors | |
| [0009](ADR-0009-security-roles-vs-actor-capabilities.md) | Security roles versus Actor capabilities | |
| [0010](ADR-0010-contract-transport-repository-boundaries.md) | Contract and transport boundaries | |
| [0011](ADR-0011-module-naming.md) | Module and repository naming | |
| [0012](ADR-0012-module-boundary.md) | The module boundary | |
| [0013](ADR-0013-journey-model.md) | The Journey model | **Proposed** |
| [0014](ADR-0014-operator-surfaces.md) | The operator surfaces | |
| [0015](ADR-0015-packaging.md) | Packaging and distribution | |
| [0016](ADR-0016-submodule-composition.md) | Submodule composition | |
| [0017](ADR-0017-exclusiveness.md) | Exclusiveness | superseded by 0024 |
| [0018](ADR-0018-service-and-host.md) | The Service and the Host Services | |
| [0019](ADR-0019-identity-parties-and-direction.md) | Identity, Parties and direction | |
| [0020](ADR-0020-documentation-structure.md) | The documentation structure | |
| [0021](ADR-0021-current-platforms-only.md) | Current platforms only | |
| [0022](ADR-0022-identity-classes-and-runtime-isolation.md) | Identity classes and runtime isolation | |
| [0023](ADR-0023-licensing-model.md) | AGPL-3.0-or-later | |
| [0024](ADR-0024-resource-claim-replaces-exclusiveness.md) | A claim at the endpoint | supersedes ADR-0017 |
| [0025](ADR-0025-when-a-module-loads.md) | When a Module loads | refines ADR-0018 phase 6 |
| [0026](ADR-0026-bounding-a-publication-chain.md) | Bounding a publication chain | |
| [0027](ADR-0027-the-operator-boundary.md) | The operator boundary | |
| [0028](ADR-0028-the-xmip-system-test.md) | The Xmip System Tests and Systems Tests | |
| [0029](ADR-0029-observation-has-history.md) | Observation has history | |
| [0030](ADR-0030-prefix-external-names.md) | Prefix external names, not internal ones | |
| [0031](ADR-0031-configuration-is-toml-json-is-transport.md) | Configuration is TOML; JSON is transport | |
| [0032](ADR-0032-recent-activity.md) | Recent activity | |
| [0033](ADR-0033-certificates-on-receive-and-send.md) | Certificates on Receive and Send | |
| [0034](ADR-0034-certificate-provisioning-versus-usage.md) | Certificate provisioning versus usage | |
| [0035](ADR-0035-overloaded-words-stay-qualified.md) | Overloaded words stay qualified | |
| [0036](ADR-0036-system-test-is-optional-scaffolding.md) | The System Tests are optional scaffolding | |
| [0037](ADR-0037-one-error-declaration.md) | One error declaration | |
| [0038](ADR-0038-locale-neutral-internally.md) | Locale-neutral internally | |
| [0039](ADR-0039-a-module-may-bring-a-versioned-runtime.md) | A Module may bring a versioned runtime | |
| [0040](ADR-0040-xmip-retains-and-archives-it-does-not-delete.md) | Xmip retains and archives, it does not delete | |
| [0041](ADR-0041-health-is-a-mood-and-does-not-propagate.md) | Health is a mood and does not propagate | |
| [0042](ADR-0042-a-contract-holds-well-formedness-always-and-conformance-when-named.md) | A contract holds well-formedness always and conformance when named | |
| [0043](ADR-0043-logic-is-the-method.md) | Logic is the method | |
| [0044](ADR-0044-a-technology-shares-through-its-capability.md) | A technology shares through its capability | |
| [0045](ADR-0045-offline-is-the-default.md) | Offline is the default | |
| [0046](ADR-0046-a-route-technology-is-a-source-the-filter-reads.md) | A route technology is a source the filter reads | |
| [0047](ADR-0047-a-message-technology-is-the-shape-of-content.md) | A message technology is the shape of content | |
| [0048](ADR-0048-a-resilience-technology-is-a-guard-on-the-attempt.md) | A resilience technology is a guard on the attempt | |
| [0049](ADR-0049-a-crate-that-hosts-technologies-keeps-its-source-in-dot-src.md) | A crate that hosts technologies keeps its source in `.src` | |
| [0050](ADR-0050-an-identity-technology-is-one-mechanism-at-one-gate.md) | An identity technology is one mechanism at one gate | |
| [0051](ADR-0051-a-transport-brings-its-own-far-end.md) | A transport brings its own far end | |
| [0052](ADR-0052-the-operator-surfaces-share-one-model.md) | The operator surfaces share one model | |
| [0053](ADR-0053-every-system-process-xmip-owns-says-whose-it-is.md) | Every System Process Xmip owns says whose it is | |
| [0054](ADR-0054-a-principal-name-is-read-one-way.md) | A principal name is read one way | |
| [0055](ADR-0055-bad-input-is-refused-at-the-door.md) | Bad input is refused at the door | |
| [0056](ADR-0056-a-node-declares-what-it-can-do.md) | A node declares what it can do | |
| [0057](ADR-0057-a-vtable-is-a-promise-only-a-loader-is-a-saving.md) | A vtable is a promise; only a loader is a saving | |
| [0058](ADR-0058-foundation-is-a-noun-platform-is-a-lifecycle.md) | Foundation is a noun; Platform is a lifecycle | |
| [0059](ADR-0059-a-test-suite-carries-its-provider.md) | A test suite carries its provider | |
| [0060](ADR-0060-the-estate-map-is-generated.md) | The estate map is generated | |
| [0061](ADR-0061-a-provider-builds-against-the-sdk.md) | A provider builds against the capabilities; the SDK simulates | |
| [0062](ADR-0062-every-xmip-tool-audits.md) | Every Xmip tool audits | |
| [0063](ADR-0063-xmip-encrypts-its-traffic-and-its-storage.md) | Xmip encrypts its own traffic and its own storage | |
| [0064](ADR-0064-developers-design-in-vs-code.md) | Developers design in VS Code | |
| [0065](ADR-0065-events-are-subscribed-from-any-language.md) | Events are subscribed from any language | |
| [0066](ADR-0066-routes-are-configured-transforms-and-processes-are-compiled.md) | Routes are configured; transforms and processes are compiled | |
| [0067](ADR-0067-a-node-has-one-address.md) | A node has one address | |
| [0068](ADR-0068-every-dependency-is-a-trait-handed-in.md) | Every dependency is a trait, handed in | |
| [0069](ADR-0069-a-journey-whose-circumstances-changed-is-dead.md) | A Journey whose circumstances changed is a Dead Message | |
| [0070](ADR-0070-an-audit-record-holds-what-it-audits.md) | An audit record holds what it audits | |
| [0071](ADR-0071-xmip-is-reached-over-mcp-through-the-command-line.md) | Xmip is reached over MCP through the command line | |
| [0072](ADR-0072-a-quest-probes-and-the-regulation-is-a-parameter.md) | A Quest probes, and the regulation is a parameter | |
| [0073](ADR-0073-languages-beyond-american-english-are-an-opportunity.md) | Languages beyond American English are an opportunity | **Proposed** |
| [0074](ADR-0074-the-runtime-stays-in-rust.md) | The runtime stays in Rust | |
| [0075](ADR-0075-packages-for-developers.md) | Packages for developers | |
| [0076](ADR-0076-capacity-is-explained-and-requested-never-taken.md) | Capacity is explained and requested, never taken | **Proposed** |
