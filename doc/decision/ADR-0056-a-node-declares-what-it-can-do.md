# ADR-0056: A node declares what it can do

- Status: Accepted
- Accepted: 2026-09-20, the owner, on being shown what each record named
  as his to strike. Nothing was struck.
- Date: 2026-09-19
- Related: ADR-0022 (identity classes and runtime isolation; the placement
  solver), ADR-0045 (offline is the default), ADR-0050 (an identity
  technology is one mechanism at one gate), ADR-0025 (module loading),
  ADR-0052 (a node carries the roles suitable for its purpose; amendments
  2026-09-24, the surfaces call the node crate's parse, and the node's
  evidence and run entry), ADR-0009 (configuration), ADR-0018 (clause 10a;
  amendment 2026-10-01, executing is the low-latency role), ADR-0015
  (amendment 2026-10-01, a role picks what a build carries), ADR-0027
  (amendment 2026-10-01, the role exports), ADR-0024 (amendment 2026-10-01,
  a Journey claimed through Xmip Storage)

## In brief

- Theme: What Xmip is at runtime
- Subject: What a node says it can do, in the terms work is matched against
- Name: A node declares what it can do
- Order: 13
- Concepts: node capability; node role; online capability; feature capability;
  authentication capability; runtime capability; placement criteria;
  requirement; placement; Rotation;
  Storage role, Xmip Storage; primary and standby Storage nodes, epoch

**A node declares its capabilities, and work is placed on a node whose
capabilities satisfy what the work requires. There are four kinds: online,
feature, authentication and runtime. They are the criteria placement works
with, and a requirement no node satisfies is refused with both sides
named, never placed somewhere that cannot serve it.**

## Context

The owner, 2026-09-19, having just ruled that a node carries the roles
suitable for its purpose: *a node may have online capability, some feature
capability, authentication or runtime capability. Those are criteria to
work with.*

The estate had anticipated this and never said what a capability is.

- ADR-0022's consequences: *Placement becomes a solver. The runtime must
  satisfy node capability, identity context separation and configuration
  requirements together. Today's placement is simpler than that, and this
  is the clause that will force it to grow.*
- `deployment-model.md`: *Any capable node may resume work if it can
  satisfy the required capabilities* — and, further down, that a profile
  says *which cluster capabilities exist*.
- `runtime-model.md` and open problem 17: a Message in node A's store is
  node A's work, and nothing moves it (answered by the amendment of
  2026-10-01, the Storage role). Placement is the other half of that
  question — before work can reach another node, something must say which
  node is fit to take it.

Three records point at a thing none of them defines. This one defines it.

## Decision

1. **A node declares its capabilities; nothing is inferred.** A node's
   capabilities come from its configuration and from the Modules it
   loaded (ADR-0025), and it publishes them the way it publishes health.
   No capability is guessed from a socket, a probe or a successful call,
   for the same reason ADR-0052 draws only what is configured or observed
   and infers nothing between them.

2. **Four kinds, and they are the criteria.**
   - **Online capability** — whether a route off this machine may be
     assumed. ADR-0045 makes offline the default, so this is the one
     capability whose absence is the normal case. Work that must reach
     ACME, an OCSP responder or a Party endpoint requires it.
   - **Feature capability** — what the node can actually do with a
     Stream: the transports, contracts, paths, archives and logic its
     Modules registered. A Journey that decodes EDIFACT requires a node
     that has the EDIFACT contract.
   - **Authentication capability** — which mechanisms the node can verify,
     in ADR-0050's terms: one mechanism at one gate. A Receive Location
     that accepts Kerberos requires a node holding the keytab; one that
     accepts mutual TLS requires a node holding the chain. This is the
     capability most often missing in a cluster that looks uniform.
   - **Runtime capability** — what the node can host: the runtime library
     it loaded, the identity contexts it may isolate (ADR-0022), the
     resources it was given. A node that cannot open an eighth host
     process cannot serve an eighth identity context.

3. **Work states requirements in the same four terms.** A requirement is
   written where the work is configured, not deduced at placement time,
   so an operator can read what a Journey needs without running it.

4. **Placement is a match, and a failed match is refused.** Placement
   chooses among the nodes that satisfy every requirement. Where none
   does, the estate refuses and names both sides: the requirement that
   went unmet and the nodes that were considered (ADR-0055; ADR-0022
   already rules that a failure naming neither sends someone reading
   configuration files for an afternoon).

5. **Capability is not permission.** A node that can verify Kerberos is
   not thereby allowed the work; Acceptance and the authorization gate
   still decide. Capability answers *could this node serve it*, never
   *may it*.

## Consequences

- ADR-0022's solver clause has its input defined. The solver still has to
  be built; what it reads is now on the record.
- Open problem 17 keeps its question — how work *moves* — and loses the
  prior one: which node could take it is answerable before any protocol
  exists to carry it there.
- **The System Tests model two of the four, and say which two.** Online
  capability was already there — `-OnlineNodes`, the `--online` flag and
  the `switch` record, published per node since ADR-0045 — and feature
  capability landed with this record, as the stages of the message path a
  node can serve: `--can receive`, `--can process,send`, one or more per
  node. Both live in one value (`test/system-test/src/capability.rs`), so
  the rig has one notion of what a node can do and not two. A node is
  started with its capability, publishes it at
  `xmip:///<cluster>/node/<name>/capability`, and the topology takes a
  node's stages from that record; `[run]` says what each node was started
  with. **Authentication and runtime capability are not modeled**: the
  System Tests verify no credential and isolate no identity context, so
  either would be a word with nothing behind it. The node's own capability
  record says so in as many words, rather than leaving a reader to guess
  which of the four a silent rig means.
- The rig had briefly done the opposite — a node's stage read out of the
  first letter of its name — and the owner refused it the same day: *I
  know, so why do you break it!* A name is not a criterion. One place kept
  a letter for a day — `Start-XmipTest -Nodes R1, P1, S1` expanded it into a
  capability at the operator's door — and the owner struck that too on
  2026-09-20 (amendment below): `-NodeCapability` states it outright, and
  nothing anywhere reads a node's name.
- A profile's *cluster capabilities* in `deployment-model.md` should be
  read as the union of its nodes' capabilities; that document's wording was
  reconciled with the four kinds on 2026-09-20 and now says so.
- **2026-09-19, the surfaces: all four show it, and none parses the file.**
  ADR-0014's amendment of the same day — *a change reaches every surface, or
  says which it did not* — was owed for this record, whose capabilities
  reached the snapshot and stopped there. The model went into
  `Xmip.Surface` first: `NodeCapability` is what one node declares, read
  either from the record the node published at `<node>/capability` or from
  `[run].capabilities`, which `RunHeader` no longer ignores.
  `ScopeIndex.Capability(node)` answers from the published record in the one
  pass the index already makes, and a surface prefers it over `[run]`,
  because clause 1 says a node declares its own capabilities and `[run]` says
  only what it was *started* with; `NodeCapability.Origin` says which of the
  two a reader is looking at. The three faces render that and parse nothing.
  - **GUI** — the run line on every view names each node with what it
    declared (`nodes alpha=receive beta=process+send gamma=send`), which is one list
    where two would have crowded it; the topology's inspector says a node's
    capability when the operator has drilled to that node, with the
    publisher's whole sentence on the row; the configuration tree carries
    the capability as a row of its own beneath the node, named `capability`
    rather than filed under *technology*.
  - **CLI** — owed nothing for the capability itself and was shown to owe
    nothing by running it: a capability is a scope, so `xmip list
    <node>` already listed it and `xmip show <node>/capability` already
    printed the node's own words. What it did owe was the run, which it had
    never shown at all: `xmip health` now prints the same line the GUI
    does, and `--json` carries it as `run`.
  - **PowerShell** — `Get-XmipTestNode` carries `Capability` beside
    `Online`, read from the `--can` flag the cluster starts each node with.
    A parameter on a known noun, not a cmdlet.
  - **What still owes nothing.** Authentication and runtime capability reach
    no surface because nothing publishes them; the rig says so in its own
    evidence rather than being silent. The prompt segment is unchanged.

- **Not decided here.** How a capability is written in configuration, how
  a requirement is written beside a Journey or a Receive Location, and
  whether the four kinds are a closed set. Named so the gaps are on the
  record rather than in someone's memory.

## Alternatives considered

**Infer capability from what a node has done.** It is cheap and it is a
guess: a node that has never verified Kerberos may be perfectly able to,
and a node that did so last week may have lost its keytab since. The
estate does not infer between configured and observed.

**One flat list of capability strings.** Simpler to match, and it loses
the question each kind answers. An operator diagnosing a refusal wants to
know whether the node lacked a contract, a credential, a route or room to
host — four different mornings' work.

**Leave it to configuration alone.** Configuration says what a node *is
to do*; capability says what it *could do*. A cluster where every node is
configured identically has no placement problem and also no reason for
more than one node.

## Provenance

The four kinds are the owner's, 2026-09-19, quoted in the Context. The
five clauses, the consequences and the reconciliation with ADR-0022 and
problem 17 are the assistant's drafting of them, and the record is
Proposed rather than Accepted until the owner says so.

## Amendment, 2026-09-20: the last letter that meant something is gone

The owner: *Rn, Pn and Sn are arbitrary node names.* He had said the same of
clusters an hour earlier: *C1 and C2 are not roles, they are arbitrary cluster
names, there may be one or more clusters.*

The Consequences above record one surviving exception to clause 1 — that
`Start-XmipTest -Nodes R1, P1, S1` read the first letter as a capability at
the operator's door, and that nothing downstream did. That exception is
struck. `Get-XmipNodeCapability` returns what `-NodeCapability` states for a
node and nothing otherwise; no letter of any name means anything anywhere in
Xmip.

What an operator gets instead, and how it is said:

- **`-NodeCapability` states it**, one entry per node:
  `-Nodes alpha, beta, gamma -NodeCapability @{ alpha = 'receive';
  beta = 'process'; gamma = 'send' }`. This is now the only way a named node carries a stage.
- **Omitting `-Nodes` deals them.** The level's full complement (ADR-0059,
  amendment 2026-09-19) names its own nodes and deals receive, process and
  send round the list by position, which reads no name either.
- **A node given none declares none**, runs the shared-directory tests whole,
  and the roll runs `RoundTrip` itself. That is a real answer and is not
  refused. It is also not what an operator naming three nodes is likely to
  have meant, so `Start-XmipTest` **says so in words before anything spawns**
  (ADR-0055 clause 5), naming `-NodeCapability` and the complement as the two
  ways to split the message path.
- **The `RoundTrip` refusal** — a roster that declares some stages but not all
  three — now ends by naming both of those ways rather than only the
  capability nobody declared. With the shorthand gone it is the signpost an
  operator meets most often.

The compromise this strikes was the assistant's, made on 2026-09-19 and
flagged at the time as the one place a name still carried meaning. It carried
for a day.

**2026-09-25: the names themselves go.** Nothing read the letter any more,
but the estate's tests, fixtures and examples still named their nodes that
way, and the owner: *Why does the test code include R1, P1 and S1, those are
parameters to tests!* Every such node in code, tests, fixtures and help is now
named for nothing — alpha, beta, gamma, delta, epsilon, zeta — with what it
does stated in its capability declaration, and `test/NodeName.Test.ps1` fails
the day a node named a stage letter and digits appears where a node's name
stands (a scope, a process name, a declaration, a `-NodeCapability` entry, a
flag naming nodes, or a quoted name). The records keep the names where they
tell what happened.

**2026-09-25, later the same day: the help shows the tester's names.** The
owner names clusters Cn and nodes Rn, Pn and Sn when he runs tests — *That is
why I use Cn, Rn, Pn, Sn. No confusion*; he could not read `north`, which is a
direction — and ruled that help examples and the README show `C1`, `R1`,
`P1`, `S1` as parameter values, with `-NodeCapability @{ R1 = 'receive';
P1 = 'process'; S1 = 'send' }` still saying what each node does and a
sentence saying the names mean nothing to Xmip. Code, tests and fixtures keep
names that carry no meaning; the ruling above stands for them.
`test/NodeName.Test.ps1` allows such a name in a README.md, in the .EXAMPLE
and .PARAMETER sections of a script's help, and in a binary's usage text, and
nowhere else. Provenance: the owner's ruling, 2026-09-25; the placement of
the allowance is the assistant's drafting of it.

## Amendment, 2026-09-24: the node crate reads the words, lowercase exactly

Open problem 25, row i: a declared capability was read three ways. The
System Tests and PowerShell refused an unknown word and ignored case;
`Xmip.Surface` dropped an unknown word without a word and matched case
exactly. The decision above is unchanged; how and where the words are read
is now one rule.

- **The words are exact lowercase only.** The owner, 2026-09-24: `receive`,
  `process` and `send` are the words, and `RECEIVE` or `Send` is an unknown
  word, refused with the same sentence as any other. No record had ruled on
  case before; this is his ruling, not a reconciliation of the copies.
- **`node::Stage` is the stage, and `Stage::declared` the one parse**
  (`module/foundation/node/src/stage.rs`). Words are separated by commas or
  `+`, blanks ignored, returned in path order, and any word that is not one
  of the three is REFUSED, naming every such word and the words there are
  (ADR-0055).
- **The System Tests read through it**: `--can`, `--nodes` and a published
  capability record alike. Its own `Stage` copy is gone; every verdict, hop
  and scope uses the node's.
- **PowerShell and `Xmip.Surface` keep a copy**, because neither reaches
  Rust for this: the script module calls no native library, and a surface
  reads a snapshot with no runtime loaded while `xmip_operate.h` carries no
  such call. Both copies follow the same rule, and a refused declaration
  reaches the surfaces as its refusal (`NodeCapability.Refusal`, said by
  `Line()`). `test/XmipTest.Test.ps1` holds the three word lists and the
  refusal sentence equal.

  **Corrected the same day, 2026-09-24.** The owner: *Code shall be uniquely
  placed, used by others, who in turn have unique code used by others. It is
  common sense.* Neither keeps a copy. The runtime's library exports the
  words and the parse (`xmip_stage_words_v1`, `xmip_stage_declared_v1`,
  `xmip_operate.h` section 7, forwarding to `node::Stage`);
  `NodeCapability.Ordered` and `ScopeTree.Stages` call them, and the script
  module's `ConvertTo-XmipNodeCapability` calls `NodeCapability.Ordered`
  through the operator module it now loads. `test/XmipTest.Test.ps1` holds
  that no word list is written outside the node crate (ADR-0052, amendment
  "one implementation, and the surfaces call the runtime's exports").

- **The two forms a declaration is said in are the node crate's too**, the
  same day. What a node publishes of itself — `declares receive,send;
  online; …` — and the entry a run lists it by — `edge-01=receive+send` —
  were written by the System Tests and read again by `Xmip.Surface`. Both are
  `node::Capability` now (`evidence`, `from_evidence`, `entry`,
  `from_entry`), moved from the System Tests, which keep only the flags they
  starts a node process with; where the record sits, `<node>/capability`, is
  `observe::capability`'s. The surfaces call both through
  `xmip_capability_published_v1` and `xmip_capability_entry_v1` (ADR-0052,
  amendment "the last cross-language copies, and a publication read once").
  A refused published declaration no longer reports the node online: it is
  refused whole (ADR-0055).

Provenance: the case rule is the owner's, 2026-09-24. The rest is the
assistant's drafting of problem 25's row.


## Amendment, 2026-10-01: a node declares its roles, and the stages are theirs

The owner, 2026-10-01, on the node roles: *That's it and I want to add
Receiving, Processing and Sending. Leave Executing as a sum of Receiving,
Processing and Sending. Executing would be used for Low Latency.* And on the
profiles the same roles now pick a build by: *We can try that and add runtime
role perspective and target node type* (ADR-0015, amendment of the same day).

`NodeRole` had four roles — Operational, Monitoring, Executing, Development —
and the rig declared, beside them and under another name, the stages a node
serves: `--can receive`, `-NodeCapability @{ alpha = 'receive' }`, the
`[run].capabilities` entries, the `declares receive,send` evidence. They were
the same thing: what a node is for on the message path. One thing has one
name, and the name is the role.

- **Seven roles** (`node::NodeRole`, `module/foundation/node/src/role.rs`):
  operational, monitoring, receiving, processing, sending, executing,
  development. Receiving, processing and sending each serve one stage of the
  message path; **executing is their sum** — all three in one process, the
  low-latency choice, a Journey with no process hop (ADR-0018 clause 10a,
  amended the same day). Operational, monitoring and development serve no
  stage. `NodeRole::stages` is the one rule from a role to its stages, and
  `NodeRole::said` the one way a set of roles is said: each once, in the
  order above, and receiving, processing and sending together said as
  executing, so the sum has one spelling.
- **The declaration is the roles.** `NodeRole::declared` is the one parse —
  words by comma or `+`, exact lowercase (the owner's rule of 2026-09-24
  carried over), any other word REFUSED by name (ADR-0055). `node::Capability`
  stays ADR-0056's node capability — the roles and the online capability, the
  record at `<node>/capability` — and reads which stages a node serves from
  its roles alone. `Stage` stays the stage of the message path and the scope
  words, and declares nothing.
- **Deleted, with every use:** `Stage::declared`; `xmip_stage_declared_v1`;
  the System Tests' `--can` flag; `Start-XmipTest -NodeCapability` and the
  script module's `ConvertTo-XmipNodeCapability`, `Get-XmipNodeCapability`,
  `Get-XmipNodeCapabilityText`, `Assert-XmipNodeCapability`,
  `Get-XmipNodeCapabilityRefusal` and `Get-XmipNodeCapabilityWarning`;
  `XMIP_SYSTEM_TEST_NODE_CAPABILITIES`; `[run].capabilities` and
  `XMIP_RUN_CAPABILITIES`; the `capability` key of a System Tests node's
  declaration and `Get-XmipTestNode`'s `Capability`.
- **In their place:** `-NodeRole @{ R1 = 'receiving'; P1 = 'processing';
  S1 = 'sending' }` (or `@{ E1 = 'executing' }`), `--role`,
  `XMIP_SYSTEM_TEST_NODE_ROLES`, `[run].roles` and `XMIP_RUN_ROLES`, the
  declaration's `role` key and `Get-XmipTestNode`'s `Role`, all in role words;
  the evidence reads `declares receiving,sending; online; …`, or `declares no
  role`. `xmip_operate.h` section 7 gains `xmip_role_words_v1`,
  `xmip_role_declared_v1` and `xmip_role_stages_v1`, forwarding
  `NodeRole::WORDS`, `declared` and `stages`; `xmip_capability_published_v1`
  and `xmip_capability_entry_v1` fill roles where they filled stages
  (ADR-0027, amendment of the same day). `Xmip.Surface`'s `NodeCapability`
  carries `Roles`, and `Stages` read through the runtime; `RuntimeRules`
  binds `RoleWords` and `RoleStages`; the script module's
  `Get-XmipNodeRole.ps1` holds the role functions, `Get-XmipNodeRoleWord`
  among them, and keeps no word list.
- **Executing keeps its Journey.** In the System Tests a node declaring
  executing hands each pair it received on to itself at process and at send
  (`Roster::target`), so the whole path runs in its one process while the
  other nodes hand on between processes — ADR-0018 clause 10a rehearsed in
  the rig. A running `xmip-service` node says its roles from its
  configuration (`Capability::serving`): receiving where a Receive Location
  starts, processing where a Subscription routes, sending where a Send Port
  starts, executing where all three do.
- **One vocabulary for deployment too.** `deployment-model.md` section 3 named
  three runtime roles — Executor, Reader, Writer — for the same subject. They
  are the node roles now: Executor is receiving, processing, sending or
  executing; Reader is monitoring; Writer is operational; development is the
  System Tests' (ADR-0028). The section's rule *do not create a role per
  capability* named receive, process and send hosts among the capabilities it
  kept out of the role model; the owner ruled them in, and the section says
  so. A deployment's roles also pick what its program is built with
  (`deploy/profile/role/<role>.toml`, one per role; ADR-0015, amendment
  2026-10-01).

**Not decided here.** How a node's TOML configuration states its roles —
`xmip-service` derives them from its Locations today; the storage role is
read from its `roles` since the amendment of 2026-10-20 — and whether placement
(ADR-0022's solver) matches work against roles or against the stages they
serve. Named so the gaps are on the record. *Placement is answered by the
amendment of 2026-11-13: against the stages.*

Provenance: the seven roles, the three new ones and Executing as their sum
for low latency are the owner's, 2026-10-01, quoted above, as is the
direction to consolidate the declaration into the role. The mapping from
Executor, Reader and Writer, the collapsing of the three into executing, and
the System Tests' executing node keeping its pairs are the assistant's
drafting of them.

## Amendment, 2026-10-01: the Storage role

**Provenance.** The owner, 2026-10-01, validated part by part with the
assistant, and re-decided later the same day: *to have one or more Xmip Nodes
with role Storage would be a safety… Xmip could just do a round robin over
Xmip Nodes roled Storage*; *The storage node may or may not carry the SQL
storage, it is an IT-infrastructure question… How IT-infrastructure designs
their Database servers is their concern*; and, on a shared database server
IT runs, option A, *Go ahead*. Also *There is nothing local about
either RocksDB or SQLite, they are cluster services running on one or more
nodes*.

- **An eighth role, Storage.** A node declaring it is **Xmip Storage**, the
  doorway to all storage: it serves the storage operations — write a Stream
  chunk, write a Message, claim a Message, hand it on, write an audit record
  — and every other node calls them, never a database directly. Configuration
  is not among them: each node reads its own TOML into memory (ADR-0031,
  amendment 2026-10-01). It serves no stage of the message path.
- **Round robin, and more than one is the safety.** A node reaches the
  Storage nodes round robin; a Storage node that stops is passed over.
- **What is behind them is IT's.** A database server IT runs on the internal
  network (option A), or, for a single machine or an edge site, the Storage
  node is embedded and keeps RocksDB and SQLite itself, with no failover
  (`deployment-model.md` section 7). A one-node deployment is its own
  Storage node.
- **The executing role is unchanged** (the amendment above): receiving,
  processing and sending in one Host Service, for low latency. Its hand-ons
  still go through the Ledger (`runtime-model.md` section 3).
- **The open question this record named from the Context** — a Message in
  node A's store is node A's work, and nothing moves it — is answered: the
  store is the cluster's, and work moves by a claim through Xmip Storage
  (ADR-0024, amendment of this date). Which node may take the work is still
  this record's placement.

Built 2026-10-01: `node::NodeRole::Storage`, the eighth word, `storage`,
serving no stage; the surfaces read it through `xmip_role_words_v1` as they
read the others, and `deploy/profile/role/storage.toml` is what a Storage
node's program is built with. Xmip Storage itself — its operations, the
embedded Storage node, the wire over Xmip's TLS and the round robin — is
`xmip-core-persist`'s `storage`. How a node's configuration declares the
Storage role, and so when `xmip-service` serves Xmip Storage, is this
record's open question on declaring roles in the TOML, named above;
*answered for Storage by the amendment of 2026-10-20.*

## Amendment, 2026-10-03: one statement, one Storage node

The round robin is per statement, not per operation (the owner: *When
accessing storage, it should be the same storage node throughout a
statement, even if it is repetitive. Writing chunk 1 to n should be regarded
as one statement, one call against StorageN*; the Publication and its
Journeys are the same statement). A receive cycle's chunks, its Publication
and its Journeys are asked of one Storage node, chosen round robin as the
statement begins; one that stops answering mid-statement fails the
statement, never moves it to another, and the sender, never acknowledged,
sends again. So the Publication's one sync covers the chunks before it
whatever is behind the Storage nodes (`runtime-model.md` section 3).

Built 2026-10-03: `xmip-core-persist`'s `storage::statement` and
`XmipStorage::pinned`, which `StorageClient` answers with itself bound to
one node; the runtime's `message_path::carry` takes one statement for the
whole receive cycle.

## Amendment, 2026-10-03: names are parameters and configuration

The amendment of 2026-09-25 misread the owner. *Those are parameters to
tests!* meant that a test takes its cluster and node names as parameters; it
was carried out as a rename, and every node in code, tests, fixtures and help
was given an invented name — alpha, beta, gamma, delta, epsilon, zeta — which
the owner could no more read than `north`. The owner, 2026-10-03: *You
invented alpha and beta some time ago*; *Parameters and configuration is the
way to go, Xmip.toml.*

- **No cluster or node name is written in code or tests.** The invented names
  are struck everywhere outside these records, as the stage letters were.
- **A test's names come from configuration**: the test cluster's `cluster.xmip`
  (`test/cluster.xmip`, ADR-0031 amendment of this date), or the one a run names
  — `Start-XmipTest` passes `-Cluster` and `-Nodes` and the cluster file it
  writes. One fixture per language reads it; a test finds a node by what it
  declares or by position, never by a literal name.
- **Where a name may stand**: in an `cluster.xmip`, in a README, in the help
  examples of a command, and in a binary's usage text — C1, R1, P1, S1 as the
  owner types them. `test/NodeName.Test.ps1` refuses any other.

Built 2026-10-03: one fixture per language — `configure::fixture`
(`test_cluster`, `other_cluster`), .NET's `TestCluster` (`Read`,
`ReadOther`) and PowerShell's `Get-XmipTestCluster` — reading
`test/cluster.xmip` and the second test cluster's `test/other/cluster.xmip`, each
node's roles through `configure::cluster::roles`; every literal cluster and
node name in code and tests moved onto them, and the snapshot fixtures a
.NET test holds to a test cluster are allowed by `test/NodeName.Test.ps1`'s
`$script:Held`, which also catches the `Nn` shape. A System Tests roll's nodes
are its cluster file's `[nodes]` (`Roster::of_cluster`), named by
`XMIP_TEST_CLUSTER`: `Start-XmipTest -Cluster -Nodes -NodeRole` writes the
run's own (`Write-XmipTestCluster`), and an omitted `-Nodes` takes the test
cluster's as it is. The node count is deleted — `-Nodes <count>`,
`XMIP_SYSTEM_TEST_NODES`, `XMIP_SYSTEM_TEST_NODE_NAMES`,
`XMIP_SYSTEM_TEST_NODE_ROLES`, `roll --roster <level>`,
`Get-XmipNodeComplement`, `complement.rs` and `Stress::nodes`.

## Amendment, 2026-10-12: a node's letter, and the test clusters' nodes

The owner, 2026-10-12: *Rn, Pn, Sn are as the prefix says, Receiving,
Processing & Sending. We are missing Ln nodes, Low latency nodes. We are also
missing Operation nodes*; and for Storage nodes, S being Sending's: *Dn for
Data will be the name for Storage Nodes*.

- **The letter is the owner's convention for reading a name, never what a
  node does.** Rn receiving, Pn processing, Sn sending, Ln low latency (the
  `executing` role, ADR-0018's amendment of 2026-10-01), On operation (the
  `operational` and `monitoring` roles together, the owner the same day:
  *Yes*, to one node rather than a node per role), Dn
  Storage (the `storage` role, which holds the data domains' databases); Cn
  stays a cluster. A node still does what its `roles` declare, and nothing
  reads its letter (clause 1; the 2026-09-20 amendment).
- **No node for Observer or Event.** Observer is a person's role
  (ADR-0009). Every node is the cluster's door for Events (ADR-0065,
  amendment 2026-10-02: *they should be able to hook up to any node and
  expect events from the complete cluster*), so a node only for them would
  contradict it.
- **The test clusters carry one of each kind.** C1 (`test/cluster.xmip`): R1,
  R2, P1, S1, S2, L1, O1, D1 and D2; C2 (`test/other/cluster.xmip`): R1, S1 and
  L1. `test/NodeName.Test.ps1` knows the Ln, On and Dn shapes. R2 joined C1
  the same day, the owner: *We need an R2, to stress the obvious, concurrency
  of resources like FILE and (S)FTP(s)* — and *only one Rn should win*: two
  receiving nodes on one shared drop, each file taken by exactly one.

*The letters became two on 2026-11-12: CLn, RXn, PXn, TXn, EXn, OPn and
DSn (the amendment of that date).*

## Amendment, 2026-10-20: only a node with the Storage role stores

**Provenance.** The owner, 2026-10-20: only a node with the Storage role
stores; every other node calls a Storage node through `[storage] nodes`; a
one-machine node carries Storage, and so does `development`.

- **Storage is declared, never assumed.** Until this day `xmip-service`
  made every node its own embedded Storage node whatever it declared. Now a
  node keeps Xmip Storage itself only where its roles declare `storage`; a
  node that declares it and lists no Storage node in `[storage] nodes` is
  its own embedded Storage node (`deployment-model.md` sections 3 and 7).
- **Every other node reaches a Storage node through `[storage] nodes`**,
  round robin over Xmip's TLS (the amendment of 2026-10-01); *the client
  is in the assembled service since the amendment of 2026-10-22*, with the
  identity `[storage]` names
  ([built, in the assembled service](../architecture/estate-map.md#storage-nodes)).
- **A node declaring neither is refused at start**, at phase 3, in words
  naming both: the storage role, and `[storage] nodes`. A role word that is
  no role is refused there too, in `NodeRole::declared`'s words.
- **A one-machine node carries Storage**, and so does the `development`
  role (`deploy/profile/role/development.toml`; ADR-0015, amendment
  2026-10-20). The starter `xmip-service --install` writes and the Ansible
  role's starter declare `storage` for their one node, and the example site
  `personal-computer` declares it.

**Where a node's configuration says its roles.** This answers the storage
half of what this record left *not decided* on 2026-10-01 — how a node's
TOML states its roles. `cluster.xmip` already declared them per
node, `[nodes.<name>] roles` (the amendment of 2026-10-03); the slice gives
them to the node's own configuration as its top-level `roles`, and
`xmip-core-configure` now reads them there (the document's `roles`), the
words parsed by `NodeRole::declared`. That a running node reads
its storage role from that key is the assistant's drafting, the owner's to
strike. The stages a running node says it serves are still derived from
its Locations (`Capability::serving`), and placement against roles stays
open. *Closed by the amendment of 2026-11-13: placement matches the stages
a node's roles serve.*

Built 2026-10-20: `xmip-core-runtime`'s `storage::plan` refuses a node
without the storage role and without `[storage] nodes`; the root crate's
service tests, its starter and its deploy test declare it.

*Later the same day, the owner: a one-machine node carries the Storage
role.* Every example site of one machine declares `storage`:
`factory-gateway`, `hospital-interface` and `b2b-exchange` — the site the
Ansible role builds by default — beside `personal-computer`. `field-sensor`
does not: its target, a device, refuses `persist` and builds no
`xmip-service` (ADR-0015).

## Amendment, 2026-10-20: the getting-started guide is help

`doc/getting-started.md`, the first run the root `README.md` links first,
takes a new user from a fresh clone to a node of their own and the
System Tests, so it names a cluster and its nodes as a README does: `learning`
and `first` for the node it configures, C1, R1, P1 and S1 for the roll.
`test/NodeName.Test.ps1` allows it beside a README.md and refuses every
other document still. That the guide counts as help was the assistant's
drafting; **decided by the owner, 2026-10-21:** the getting-started guide
counts as help for node names.

## Amendment, 2026-10-22: Xmip Storage over the wire, and Storage nodes as a primary and its standbys

**Provenance.** The task given 2026-10-22: a node without the Storage role
reaches Storage over the wire in the assembled `xmip-service`, failing over
to the next listed node *by the runtime model's rules for primary and
standbys*, and refusing in words when none answers. The owner's design of
2026-10-01 (*one primary Storage node takes every write; standby Storage
nodes copy asynchronously behind*, the last writes not yet copied lost if
the primary dies; Xmip does a promote, a health answer and epoch fencing)
was recorded as option C, *later, only if option A's latency is too slow*
(`deployment-model.md` section 7). **Drafted, for the owner:** option A — a
database server behind the Storage nodes — is not built, and embedded
Storage nodes round robin alone each keep a Ledger of their own, so the
System Tests' D1 and D2 shared nothing; option C is brought forward for
embedded Storage nodes, as below, and A stays the choice for a database
server.

**The amendment of 2026-10-20 is answered: a node lists its Storage nodes
and is not refused.** A node without the Storage role whose `[storage]
nodes` lists Storage nodes reaches them over Xmip's mutual TLS with what
`[storage]` presents — `certificate`, `key` and `anchors`, the node's own
from the cluster's authority, shaped as `[operate]` is (ADR-0067, amendment
of this date) — and is refused at phase 3 in words where it names nothing
to present. A node with the Storage role serves Xmip Storage where
`[storage] listen` names an address, and one that lists Storage nodes and
names no `listen` is refused at phase 3, in words. `xmip-service
--listening` says the Storage port of a node with the role.

**Storage nodes of embedded databases are a primary and its standbys**
(`xmip-core-persist`'s `storage::standby`):

- **They settle it among themselves**, from the same `[storage] nodes`
  list every node of the cluster reaches them through, the first listed
  the first primary. Each asks every one listed what it is now (wire
  operation 29, its standing); it finds itself among them by the process it
  answers as, never by a name. A primary that answers is followed. One is
  promoted only where every one listed answered and none of them is a
  primary: the one holding most of the latest epoch, the first listed of
  equals, none copying or catching up (amendment 2026-11-12). A primary
  that is gone is waited for, never replaced (amendment 2026-11-08).
- **A standby copies the primary's engine writes, in order,
  asynchronously** (wire operation 30): each write as the primary's engine
  took it, numbered in that order under the write's own lock, so claims are
  decided once, by the primary, and a standby holds what its primary held.
  One that cannot take the writes on from where it is is copied whole
  first; it keeps its primary's data keys, handed inside the mutual TLS and
  wrapped under its own key-encryption key (ADR-0063, amendment of this
  date). A whole copy is marked under way in the standby's runtime
  database before anything is wiped, and the standby is ready only once
  it has replayed the writes its primary took while the copy was read
  (amendment 2026-11-12); until then, its copy cut short even across a
  restart, it says so in its standing and is never promoted, so part of a
  Ledger never becomes the Ledger (amendment 2026-11-04). The primary keeps `[tuning]
  storage_kept` bytes of each database's writes (64 MiB) for a standby
  behind it, and beats every `[tuning] storage_beat` (100 ms) while it has
  nothing to hand on.
- **Each promotion raises the epoch.** A primary that meets a primary of a
  later epoch steps down; a node keeps the latest epoch it met and does not
  ask a primary of an earlier one. A standby serves no operation: it answers
  that it is one, naming its primary, and a node asks the next.
- **A primary stopped in order hands on everything it wrote** — it serves
  no operation more, waits for each one under way, and ends each standby's
  connection only once it has had every write. One killed loses the writes
  it had not handed on, as the owner accepted on 2026-10-01: once it is
  back, a standby holding more is promoted, the former primary follows it,
  copied whole, and what it held alone is gone.
- **What is not built**: a witness — and with none, no automatic failover
  (amendment 2026-11-08) — and copying a standby whole without reading
  every record once (open problem 45).

**Every surface shows which Storage a node uses and whether it is
reached**: at `<node>/storage`, Fine, or Done where every Storage node
listed failed the last request asked of it (*Storage is not here is a
flat-out error*, the owner, 2026-10-06), its evidence each Storage node and
what it last came to — answered, a standby, or why not; on a Storage node,
whether it is the primary, its epoch, each standby following it and how far
behind. Each surface shows it as it shows every record.

Built 2026-10-22: `persist::storage::standby` (`StorageNode`, `Copies`,
`Copied`, wire operations 29 and 30, answers 21 and 22),
`StorageClient::reached` and its standby and epoch checks,
`StorageServer::several`, `PersistError::Standby`; `configure`'s
`[storage] listen`, `certificate`, `key` and `anchors`
(`StorageConfiguration::presented`); the runtime's `storage::plan` and
`Planned::open` (`Kept`, `Reaching`, `Serving`; `runtime::presented`, the
one reading of a plane's identity, which `[operate]` reads through too);
`[tuning] storage_beat`, `storage_silence` and `storage_kept`. Held by the
root's `failover` test (every file dropped arrives once across the
primary's stop and return, since amendment 2026-11-08) and `wire` test (a call over the wire within a millisecond
of the same in process), the runtime's and persist's tests, and the
System Tests at level 1, every node a process (ADR-0028, amendment of this
date).

## Amendment, 2026-11-05: the web GUI runs on a node with the Monitoring role

The owner, 2026-10-02: *It should be run on a node with the appropriate
role*; and 2026-11-05, naming it: *With the monitoring role, the operator is
another role, using the web as a tool. The operator has its CLI and
PowerShell on its computer.*

- The web GUI, `xmip-gui-web`, is hosted on a node that declares the
  Monitoring role, as that role's surface for inspecting runtime state.
- The operator is a security role of its own (ADR-0009), not a node role: a
  person who uses the web as a tool, and whose command line and PowerShell
  run on the operator's own computer, reaching the cluster from outside.
- Not built: today the web host is started on the operator's computer by
  `Start-XmipOperationWeb`. Hosting it on a Monitoring node follows.

## Amendment, 2026-11-08: no automatic promotion until there is a witness

The owner, 2026-11-08, accepting the recommendation that automatic standby
promotion is off until there is a witness: *Do what you recommend.* As built on 2026-10-22, a standby promoted itself once it had
heard no primary for `[tuning] storage_silence`, and the first listed
promoted itself at once where every one listed before it answered — true
of the first listed with nothing before it. A primary cut off from the
others serves on, so either made two primaries.

- **A Storage node is promoted only where every one listed answered and
  none of them is a primary.** Among them the one holding most of the
  latest epoch is promoted, the first listed of equals, and never one
  that is not ready: copying, or catching up (amendment 2026-11-12).
- **A primary that is gone is not replaced.** Stopped, killed or cut off,
  it is waited for: the cluster settles once it is back and every one
  listed answers again. Until then the nodes that cannot reach it store
  nothing, and say so at `<node>/storage`. Automatic failover returns with
  a witness (open problem 45).
- **The silence-based promotion is deleted**, not switched off: no flag
  and no configuration key keeps it. `[tuning] storage_silence` stays for
  what it still bounds: how long a Storage node waits for another's
  standing, a standby's wait for its primary's next write or beat, and how
  often a primary asks the others whether one is the primary of a later
  epoch.

Built 2026-11-08: `persist::storage::standby` (`StorageNode`'s
promotion, its doc and `storage_silence`'s meaning), held by persist's
standby tests (the first listed alone is not promoted; a standby is not
promoted while its primary is gone, and one is once every one answers),
the runtime's storage test, and the root's `failover` test, every file
dropped arriving once across the primary's stop and return.

## Amendment, 2026-11-11: an environment runs every Storage node, started together

On machines of their own, the amendment of 2026-11-08 has two
consequences an environment template follows (ADR-0015, amendment of this
date). Every Storage node the cluster's file lists runs on a machine of its
own: the example environments map D2 beside D1, where until today D2 was
passed over (the amendment of 2026-10-22), since D1 alone is never
promoted and refuses to accept work, `xmip-service` exiting with status 2,
which its unit does not restart. And no node of such a cluster starts
alone, one machine after another: a Storage node waits `storage_silence`
for the others and stops, so the environment starts its nodes together,
and again every five seconds each one that stopped, until every one runs.
Whether a lone Storage node should stop rather than wait is the owner's
to say; nothing here changes it.

## Amendment, 2026-11-11: a node declares processing where it routes

The amendment of 2026-10-01 gives the process stage to routing: a node
processes where a Subscription routes. Every slice carries every
Subscription of the cluster, so until this day every node declared
processing and drew a Work Process stage, the Storage nodes, the
operational node and the sending nodes among them. Since the same day the
code meets that amendment: a node declares processing where a Receive
Location starts — routing runs in its receive cycle — or a Work Process
runs, and only there are its Subscriptions taken up, published and
acted on (`Pickup::routing_none`; ADR-0018, amendment 2026-11-11).

Provenance: the judged design of 2026-11-11 found the deviation; the build
is the assistant's, the same day.

## Amendment, 2026-11-12: a standby copied whole is copying, catching up, then ready

**Provenance.** The owner, 2026-11-12, opened a review of the estate with
*Here are some thoughts*; one finding, verified the same day, was this
defect, and the order he gave for it is what follows: a standby's
bootstrap is copying, then catching up, then ready, and it is ineligible
until its replay has reached a completion position, recorded and kept,
that covers the copy. Until this day a standby copied whole was unmarked
the moment the copy's last page was in (amendment 2026-10-22). The
primary reads each database page by page while it goes on writing,
recording where the standby's copies follow from before it reads and
handing on the writes after it; the sync before each database's end makes
what the primary wrote durable, and does not make pages read one after
another one state. A write landing between two pages — a batch whose keys
fall on both — was held on the standby in part, the older value on the
page read before it and the newer on the page read after, until it was
replayed. Where the connection ended between the copy's end and that
replay, the standby was unmarked and held more than a primary that had
given up its positions, so started again it could be promoted, and the
write in part became the Ledger.

What it relies on, as the records said it: the runtime model's *a standby
is handed a write only once its primary has synced it, and each epoch is
written, durable, before a role is taken in it*, and `xmip-core-persist`'s
README, *What a failover loses*: *a standby whose whole copy was cut short
is never promoted: it says so in its standing until a whole copy is in* —
true of a copy cut short between its pages, and not of one cut short
after its last.

- **A standby's bootstrap is copying, then catching up, then ready**
  (`persist::storage::standby::Bootstrap`). Copying from the copy's start
  to its last page; catching up until it has replayed, and synced, every
  write numbered before where the primary's read of each database ended,
  which the primary sends with each database's end (`Shipped::Copied`:
  the write its copies follow from, and the write the copy is whole
  through) — every write a page can reflect is numbered before it, since a
  write is numbered under the lock it is written under; ready from then. A
  copy during which the primary took no write is ready at its end.
- **Only a ready Storage node is promoted.** One copying or catching up is
  passed over in choosing who is promoted, refuses a promotion in words
  (*what it holds is not yet one state of its primary's*), and says its
  state in its standing.
- **The state is kept, durable, in the standby's runtime database**,
  written before what it stands for: copying before the wipe; catching up
  in one write with the runtime database's position once every page is in;
  ready only once every database is synced as far as its copies go. A
  standby started again is in the state it stopped in. Started again
  catching up, it goes on from where its copies follow, but only from a
  primary of the epoch it was copied in: a primary promoted since numbers
  its writes from there on its own, which need not be those the pages
  reflect, so it is copied whole again. A record it cannot read is taken
  for copying, never for ready.
- **A whole copy's wipe keeps the node's own standing**: its bootstrap and
  the latest epoch it met. Until this day the wipe removed the epoch too,
  so a standby copied whole and started again held epoch 0, against the
  rule that each epoch is kept before a role is taken in it.
- **Every surface shows the state where it shows the Storage record.** The
  Storage node's own words, which a node publishes at `<node>/storage`
  (`StorageNode::said`, `Reached::published`), say `copying`,
  `catching up, N writes to go` or `ready` while it is not the primary —
  each not ready followed by `not promoted until ready` — and a node
  reaching a standby over the wire says the same of it
  (`StorageClient::reached`). The ABI, the command line, PowerShell and
  both GUIs read the snapshot, so none keeps words of its own to change.

Built 2026-11-12, the assistant's. Held by persist's standby tests:
`tests/interrupted.rs`, the acceptance test — a write let in between the
whole copy's first two pages (`fixture::Hooks::between_pages`), the
standby's disk refusing that write's replay (`Hooks::refuse_deferred`), so
replication is cut after the last page and before the catch-up, and both
Storage nodes started again: the standby, holding the write in part and
more than the former primary, is not promoted, the former primary is, and
the standby, copied whole again and ready, holds the primary's one state;
with catching up taken for ready, as before this day, the standby is
promoted instead and the test fails. `tests/bootstrap.rs` holds each
transition frame by frame, a restart in each state, and the catch-up going
on only under its copy's epoch; `tests/refused.rs`, a node started again
copying or catching up refusing a promotion in words.

## Amendment, 2026-11-12: a Storage node's stop ends a connection its node keeps asking on

**Provenance.** The root's `failover` test failed in two landings on
2026-11-12, at 15:32 and 20:58, and passed alone: the primary Storage
node, stopped mid-run, never said it stopped within the test's ten
seconds. Found and built the same day, the assistant's.

What it relies on, as the records say it: the runtime model's *a primary
stopped in order hands on everything it wrote*, which needs the stop to
end; `StorageServer::stop`'s own words, *no connection accepted after,
every one served ended, every thread it started finished*; and the
millisecond rule, under which a stop that lasts as long as another node
asks is a defect, never a bound to raise.

- **The cause.** A connection's thread looked whether its server was
  stopping only once a read had waited 50 ms with nothing come
  (`WATCH`: *this bounds only how long a stop waits for an idle
  connection*). A node never idle that long on its kept connection kept it
  served, and the stop's join of that thread waited for as long as the
  node asked. A primary stopping refuses every operation, and a node
  refused by every Storage node listed asks again on its next scan, wait
  and renewal, on the one connection it keeps. The landings' folders say
  so: nine seconds after the stop the receiving node was refused a
  connection to the primary's port, whose listener the stop closes just
  before it joins its connections, while the sending node was still
  answered there, refused as by a primary stopping; the primary wrote no
  stop record and was killed at the test's bound. The `taskkill` that
  found no process was the sending node's: the failed test, letting go of
  it, ended its input, and its audit says *stopped by its input ending*,
  drained in 18 ms. No node exited on its own.
- **A connection looks whether its server is stopping before every
  read**, and every `WATCH` while it waits: it ends at its next question,
  the one in hand answered, a claim asked ahead's second frame included.
  The node asking finds it ended and asks the next Storage node, as of
  one stopped. A server's stop so takes about a millisecond over loopback
  where it took as long as a node asked.

Built 2026-11-12: `persist::storage::server`'s `Watched`. Held by
`storage/server/tests.rs`: a node asking on its one kept connection as
soon as it is answered, and its server stopped; before this day the stop
waited out the test's five-second bound, and now it returns at once. The
root's `failover` test, its carrying nodes scanning every millisecond
rather than every 50, failed one run in five before, as the landings had,
and none in fifteen after.

## Amendment, 2026-11-12: the designations, two letters

**Provenance.** The owner, 2026-11-12: *I think we should name C CL, R RX,
P PX, O OP, S TX, D DT*. The executing node, Ln until then, was missing
from the list; put to him as EX: *Let's go with it, EX*. And of Storage:
*DT, if that's what for storage, it would be better as DS instead of DT*.

- **The owner's node and cluster designations are two letters**, in place
  of the one letter of the amendment of 2026-10-12:

  | Was | Now | What it reminds a person of |
  | --- | --- | --- |
  | Cn | CLn | a cluster |
  | Rn | RXn | a node that declares `receiving` |
  | Pn | PXn | a node that declares `processing` |
  | Sn | TXn | a node that declares `sending` |
  | Ln | EXn | a node that declares `executing`, the low-latency one |
  | On | OPn | a node that declares `operational` and `monitoring` |
  | Dn | DSn | a node that declares `storage`, Xmip Storage |

  CT, the assistant's own hidden test cluster, is unchanged.
- **They are still parameters and configuration** (the amendment of
  2026-10-03; the owner, 2026-10-03: *Parameters and configuration is the
  way to go*). The letters remind a person; nothing reads them, and a node
  does what its `roles` declare (clause 1). They change where they are
  values: the test clusters, `test/cluster.xmip` (CL1: RX1, RX2, PX1, TX1,
  TX2, EX1, OP1, DS1 and DS2) and `test/other/cluster.xmip` (CL2: RX1, TX1
  and EX1); the Reference Environment; the snapshot fixtures the
  .NET tests hold to them, the second test cluster's renamed
  `cluster-cl2.xmip`; the snapshot the surfaces ship following,
  `CL1-snapshot.xmip`; the example environments under `deploy/dsc`; and
  every README, help example and usage text that shows them.
- **What was measured or said under a one-letter name keeps it**: this
  record's earlier amendments, ADR-0028's rolls on C1, the open problems'
  measurements and the commit history are history. A present-tense
  description says the two letters.
- **`test/NodeName.Test.ps1` knows both shapes.** Either, written in code
  or a test, is a name and refused. Where a name may stand — a README, the
  getting-started guide, a `cluster.xmip`, a help example, a usage text,
  and now also the estate's `README.md` and `deploy/`'s READMEs and example
  environment files — a one-letter designation is refused, naming the two
  letters that replaced it.

Built 2026-11-13, the assistant's. Four tests that wrote a cluster's name
where `test/NodeName.Test.ps1` does not look now take it from configuration:
a snapshot's file name and a roll's process name from the test cluster
(`test/XmipTest.Test.ps1`, `test/XmipProcess.Test.ps1`), a web address from
.NET's `TestCluster` (`BarOrderTest`), and the snapshot an operator module
follows from the shipped `powershell.toml` (`test/OperatorModule.Test.ps1`).

## Amendment, 2026-11-13: a primary knows each standby by its node, and counts what it copies

**Provenance.** The owner approved, 2026-11-12, the design *the operation
node, the standby's copying, and how the cluster's nodes are related*, all
thirteen of its recommendations; its first landing piece is the standby's
copying counted and drawn (ADR-0052, amendment 2026-11-13). Until this day
a primary kept each standby following it by the socket address it
connected from, a new one with each connection, and counted nothing of
what it handed it: its standing said only `standbys <address> N writes
behind`.

- **A standby is known by the node its certificate names**: the Storage
  server reads the common name of the certificate the standby proved, once
  per connection, through the reading the traffic counts already use
  (`server/admitted.rs`, `node`; `tls::Name::common_name`), and hands it
  with the address to the primary's shipping. The address is evidence
  only. A standby whose certificate names no node is known by its address,
  for that connection alone.
- **The primary counts what it hands each standby**
  (`storage/standby/followers.rs`): each write, each entry of a whole
  copy's pages, and the bytes of the frames that carried them, added
  atomically as each frame is sent (`wire::sent`), so nothing on the path
  waits for a count. What a standby was handed is kept across its
  connections while the primary runs. `StorageNode::followers` lists each
  standby a connection of its is handed writes on now, with its node, its
  latest address, its counts and how many writes it is behind; it lists
  none while the node is not the primary. The standing says the same list:
  `standbys <node> from <address> N writes behind`.
- **A standby not ready stands Working.** A node publishes its own Storage
  node's record at `<node>/storage` Fine, Done while it finds its primary,
  and since this day Working while it is a standby copied whole and not
  ready — copying, or catching up — with the words the amendment of
  2026-11-12 gave it, at the severity of a start under way (20, below a
  deliberate hold's). Its node is drawn in that mood, so a standby not yet
  ready shows so on every surface; the copy link its primary draws says
  only what the primary measured.

Built 2026-11-13, the assistant's. Held by persist (`standby::followers`,
`standby/tests/handed.rs`) and the runtime (`storage`, `storage::reached`,
`running::publication::drawn`), as ADR-0052's amendment of the same day
lists.

## Amendment, 2026-11-13: a node's roles relate it, stand it and say what it is for

The owner, 2026-11-12: *Related by its role in the cluster, not by name*;
*It has to focus on roles*; *There has to be a tooltip, regardless of Web
or MAUI. what are nodes purpose*. The design he approved that day, its
second landing piece (ADR-0052, amendment of the same date, says the whole
of it), makes a node's declared roles — and, for a Storage node, its place
in `[storage] nodes` — what everything a surface draws of the cluster is
decided by:

- **Related by them** (`observe::topology::relate`): a node not declaring
  storage writes into the first-listed Storage node, which hands work to
  every node whose roles serve process or send and copies to each
  later-listed one; a node declaring operational or monitoring operates or
  monitors every other. The listed order is the configured one: the first
  listed is the first primary (amendment 2026-10-22), and the configured
  lines stay with it through a promotion.
- **Stood by them** (`observe::topology::layout`): storage, then the stage
  roles, then the rest — a Storage node in the Storage column, the first
  listed on the path; receiving or sending alone on the path; processing
  alone over Storage; executing, or two stage roles, in a lane of its own;
  operational, monitoring, development or none in the operation band on
  top.
- **Said by them** (`node::NodeRole::meaning`, worded from
  `deployment-model.md` section 3's *May* column, and `NodeRole::purpose`,
  each role as one declaration says it with its meaning; *declares no
  role* for none): a node's purpose, shown on hover and in a node's row on
  every surface (`xmip_role_purpose_v1`).
- **Carried by them.** A drawn node says the roles it declares
  (`node::Capability::words`) and its place in `[storage] nodes`: the roll
  from the cluster's file (`configure::cluster::storage_places`, an entry's
  host the node's name as every name resolves), a running node its own
  roles from its configuration, `[nodes.<name>] roles`.

Nothing reads a name or its letters: the tests rename every node — the
receiving nodes given the Storage nodes' names — and read the same
relations and the same bands and columns back through the renaming, and
two nodes swapping roles swap relations and places. Built 2026-11-13, the
assistant's.

## Amendment, 2026-11-13: a node is a member through Xmip Storage

**Provenance.** The cluster consolidation the owner agreed on 2026-11-07:
*each node registers at start in the administration database (sync
address, Capability evidence, signed save it runs); runtime implements
cluster::Membership over it; a differing save is flagged*; and the design
he approved on 2026-11-12, section 3.2, its fourth landing piece. The two
differ in one point: the agreement of 2026-11-07 named a kind of the shared
`administration` table, `AdministrationKind::Membership`; the design gives
membership a table of its own, as every type of data has (the owner,
2026-10-10: *every type of data goes into dedicated tables, dedicated
columns*). The table is built; the kind, which nothing wrote, is deleted
and the kinds after it numbered on with no gap, since nothing is kept for
compatibility before the first release; the values the agreement named
are columns of the table.

- **Each node writes its row** of the administration database's
  `membership` table once it reaches Xmip Storage, tried again each
  `[tuning] storage_pass_over` until it does, and again as it stops in
  order, before its own Storage node stops (`runtime::membership`, begun as
  the node is activated). The stop is written only where the node's Storage
  client already knows Storage answers (`storage::Reached::answers`, the
  rule `<node>/storage` stands by), one round trip; where it does not, the
  stop is not written, nothing waits on Storage, and the node's stop record
  says why its row still says it runs, so a stop never waits out a Storage
  node's timeout (the millisecond rule; the runtime's timing program holds
  a stop with Storage gone under a millisecond). Its columns: `node`, its
  scope; `roles`, the
  roles `[nodes.<name>] roles` declares as one declaration says them, and
  `evidence`, that declaration's evidence with the node's online
  capability (`node::Capability::evidence`); `operate`, where its operate
  listener answers on the network, as bound, or none; `sync`, where its sync
  listener answers, none while no node starts one (ADR-0065); for a Storage
  node of several, `storage_place`, its place in `[storage] nodes`, which it
  finds by the process it answers as and never by a name
  (`StorageNode::place`); `save` and `serial`, the signed slice it runs
  (ADR-0031, amendment 2026-11-06, point 3); `process`, drawn new at each
  start, the row's key; and Xmip Storage's own: `started_at`, `stopped_at`
  (empty while it runs), `written`, the table's write count at the row's
  last write, and `latest`, whether it is its node's latest row. Rows are
  kept, never deleted (ADR-0040, amendment 2026-11-13). A Storage node of
  several writes through the Xmip Storage it holds for its own work. A
  person's connection writes no row: the Storage plane admits nodes alone.
- **Followed, never asked again.** The wait on queues (wire operation 37)
  names the table too (`Watched::Membership`), counted by its latest write,
  so a node is told as a row is written. Each node follows the members
  once its row is written (`runtime::membership::Followed`), which
  implements `xcluster::Membership`: each node's latest row, running or
  stopped in order, as an `xcluster::Member` — its node, sync and operate
  addresses, capability, place among the Storage nodes and when it stopped
  — the one seam every follower of the members takes (ADR-0058, amendment
  2026-11-13).
- **A save not its peers' is flagged.** A node says its membership at
  `<node>/membership`: Working until its row is in Xmip Storage, saying
  why; Fine with when it became a member, its process, where it answers and
  the save it runs; and Stressed where that save is not its peers' — the
  save most of the running members run, alone at the most
  (`runtime::membership::peers_save`); where two saves are run by as many
  members each, no save is the peers' and every running member is flagged.
  Every surface reads the record from the snapshot, so none keeps words of
  its own.

Not built: a sync listener, so every row's sync address is none; anything
that says a node left the cluster; the monitoring node's gathering over
the members (the design's next piece).

## Amendment, 2026-11-13: placement reads stages, and one Rotation turns

**Provenance.** The owner agreed on 2026-11-07, the cluster's
consolidation put to him: *placement reads stages: Receive Location →
receive, Send Port → send, executing serves all, plus online where needed.
node gains `Requirement` and `Capability::satisfies`. The ADR-0056 open
question is closed.* Decided by the assistant the same day and told to
him: *one `cluster::Rotation` serves Storage's round robin and placement*,
amending the amendment of 2026-10-01 and `deployment-model.md` section 3;
*unplaced work is refused per clause 4*; *configure::cluster::roles uses
NodeRole::declared*; and *Node.capabilities, supports and
select_capable_node, the string capabilities, are deleted*.

- **The open question of 2026-10-01 is closed.** Placement matches work
  against the stages a node's roles serve, never against the role words:
  a Receive Location requires the receive stage served, a Send Port the
  send stage, and the executing role serves every stage, so it satisfies
  both. Work that must reach off the machine requires the online
  capability too (clause 2).
- **Work states its requirement in a node's own terms** (clause 3):
  `node::Requirement` — the stage the work needs served, if any, and
  whether it needs the online capability — said in words for a refusal
  (`Requirement::said`: *serving Receive*, *serving Send, online*). The
  one match is `node::Capability::satisfies`: one of the node's roles
  serves the stage, and it is online where the work needs it to be.
  Authentication and runtime capability stay unmodeled, as no node
  declares them.
- **Placement is `xmip-core-cluster`'s `place`** (ADR-0058, amendment of
  this date): among the candidates satisfying the requirement, in the order
  given, the one the rotation's next turn starts at. A candidate is any
  node named with what it declares (`cluster::Candidate`): a member, or a
  node of a cluster's file. Nothing reads a name; a node is named only to
  say which it was.
- **Work no node satisfies is refused** (clause 4), never left silently
  unplaced: `cluster::Unplaced` names the requirement and every node
  considered with what it declares — *REFUSED: no node satisfies work
  requiring serving Send, online; considered `<node>` (receiving; offline),
  …*, or *considered none*.
- **One rotation for every round robin** (amends the amendment of
  2026-10-01, *a node reaches the Storage nodes round robin*):
  `cluster::Rotation` is where the next turn starts, one atomic step a
  turn, each turn asking every place once from one further than the turn
  before. Xmip Storage's round robin over the Storage nodes, one turn a
  statement (the amendment of 2026-10-03), and placement's over the nodes
  that can take a piece of work, take their turns from it. What a caller
  passes over — a Storage node that did not answer lately, a standby — and
  in what order it asks the rest stays the caller's.
- **The string capabilities are gone.** `node::Node` lost `capabilities`
  and `supports`, and the cluster crate's `Cluster` model — an identifier,
  a name and its `Node`s, which nothing built or read — went with its
  `select_capable_node`: a node matched by a string such as
  `transport:http`, which no node declared and nothing placed by, beside
  the four kinds of clause 2. The name `Cluster` is left to the running
  sync plane that moves in (ADR-0065, amendment 2026-11-13).

Built 2026-11-13, the assistant's: `node::Requirement` and
`Capability::satisfies` (`module/foundation/node/src/requirement.rs`);
`cluster::place`, `Candidate`, `Unplaced` and `Rotation`
(`module/platform/cluster/src/placement.rs`, `rotation.rs`); the deletions.
Held by node's and cluster's tests: a node chosen by what it declares, the
same after every node is renamed; work going round the nodes that satisfy
it and never elsewhere; online work only to an online node; the refusal's
words; every turn asking every place once, wrapping included, and four
threads sharing one rotation spread evenly. **Built the same day:**
`xmip-core-persist`'s Storage client takes its turns from `Rotation` —
its own counter is deleted, every clone and every statement's client
sharing one rotation, the ranking after it (a Storage node that did not
answer lately last, a standby after those that are not) unchanged and the
client's (`persist::storage::client`), held by persist's round robin and
standby tests. **Decided, not built:** `xmip-core-configure` placing a
cluster's Receive Locations and Send Ports through `place`, reading each
node's roles by `NodeRole::declared` (`configure::cluster::roles`), and
refusing what it cannot place where it now leaves it unplaced — which
changes `xmip-service --slice --bind` and the System Tests, which place by
it. *Built the same day, with a Work Process placed by its stage: the
amendment below, a cluster's file places its work through `place`.*

## Amendment, 2026-11-13: the monitoring role gathers the cluster

The amendment of 2026-11-05 put the web GUI on a node declaring the
monitoring role, as that role's surface for inspecting runtime state, and
assumed such a node sees its cluster. Now it does: the owner agreed on
2026-11-12 that a monitoring node may gather (ADR-0027, amendment
2026-11-13).

- **What the role does, read from the role.** `node::Capability::gathers`
  — the declared roles contain monitoring — is the one rule. A node it
  holds for hands its operate listeners the cluster's publication as they
  start, so `Cluster` answers at once (revision 0 until the first view),
  and once activated follows its membership through Xmip Storage
  (amendment 2026-11-13, *a node is a member through Xmip Storage*),
  gathering every member as an Observer (`running::gathering`,
  `plane::monitoring`). A node it does not hold for refuses `Cluster` in
  words naming the role. The rule reads roles, never a name: the
  configure tests give the test cluster's names other roles and swap them,
  and what gathers follows the roles.
- **It stays a monitoring node.** It reads and acts on nothing through
  these connections; every member lists it as an Observer, by role, when
  the environment is written (ADR-0009, amendment 2026-11-13). Several
  nodes may declare the role, each one more follower on every member.
- **Its vantage point is said** in the gathered publication's source,
  *CL1, gathered by OP1: 9 of 9 nodes reached*.

Built 2026-11-13, the assistant's: `Capability::gathers`
(`module/foundation/node/src/capability.rs`) and the runtime's gathering.
**Decided, not built:** the web host started on the monitoring node itself
(the amendment of 2026-11-05); today `Start-XmipOperationWeb` starts it on
the operator's computer.

## Amendment, 2026-11-13: a cluster's file places its work through `place`, a Work Process by its stage

**Provenance.** The half of the amendment *placement reads stages, and one
Rotation turns* that it left decided and not built, on the owner's
agreement of 2026-11-07; and the first landing piece of the design he
approved on 2026-11-12, *[The System Tests] exercise every role*: *a
Work Process is placed and bound by its stage, and its library is found
from its configuration*. The design's choice for a Work Process — every node serving
its stage, not round robin like a Location, its alternative — was kept the
same day.

- **`configure::placed` places through `xcluster`.** Each piece of work a
  cluster's file designs states its requirement by its stage
  (`Placed::requirement`, a `node::Requirement`): a Receive Location
  serving Receive, a Send Port serving Send, a Work Process serving
  Work Process. What each node present declares is read from the file
  (`configure::cluster::capabilities`): its roles, which
  `configure::cluster::roles` reads through `node::NodeRole::declared` — a
  word that is no role REFUSED, naming the node — and its online
  capability, `[service] online` as its slice reads it. A Receive Location
  or Send Port goes to the one node `xcluster::place` gives it, a rotation
  for each of the two, in the file's order — the round robin of before,
  matched against capability where it matched role words. The by-word
  path is deleted. No design says its work reaches off the machine, so
  none requires the online capability yet.
- **A Work Process runs on every node serving its stage**
  (`xcluster::every`, beside `place`, refusing in the same words): the
  processing and executing nodes, whose turns of it Xmip Storage already
  shares — two first arrivals of one key, on one node or several, start
  one Instance (ADR-0066). Its binding is `[[applications.work_processes]]`,
  its name and one node, written once for each node; `configure::bind`
  gives a node each it runs as a `WorkProcessConfiguration` built from the
  design's `module`, `unit` and settings, started
  (`Bound::work_processes`). One the Application does not declare, one
  bound twice to one node and one named as the node's own
  `[[work_processes]]` too are refused in words.
- **Unplaced work is refused** (clause 4), one sentence for each
  requirement unmet, naming the work: *REFUSED: no node satisfies work
  requiring serving Send; considered `<node>` (receiving; offline),
  `<another>` (storage; offline). Not placed: the Send Port 'To A' of
  'Orders', the Send Port 'To B' of 'Orders'.* `xmip-service --slice
  --bind --nodes` refuses so where it printed slices missing the work, and
  the System Tests' run, which places by the same `placements`, where it
  started nodes without it.
- **The node starts what is bound.** The execution tree chains a node's
  bound Work Processes after its own, as it chains its Locations, so a node
  running one declares processing (the amendment of 2026-11-11). A module
  holding only Work Process units is opened where a Work Process the node
  starts names it and nowhere else (`runtime::library::to_open`), so a
  unit's module given to the whole cluster is opened by the nodes that run
  its flow; and a module's `library_path` is read against the folder of
  the node's configuration, as every other path it names is, never the
  service's working directory (`runtime::library::located`, which the
  capability registry records too).

Built 2026-11-13, the assistant's: `cluster::every`; `configure::placed`,
`cluster::capabilities` and `cluster::roles`, the binding's
`BoundWorkProcess`; the runtime's `library::located`, `to_open` and
`holds_only_work_processes`, and the execution tree's bound
Work Processes. Held by tests: work going round the nodes serving its stage and
a Work Process to each; placement following roles through a renaming;
the refusal's words, `--slice --bind` refusing the same; the far end
binding exactly what the placement places; a bound Work Process carrying
its design and refused where undeclared or bound twice; the tree starting
it where bound with only the module it names; and a unit generated from a
design (`examples/approval_unit.bpmn`, generated by `process::generate`
into the runtime's example `approval_unit`, held equal to what the design
generates now) opened through the C ABI from beside a node's configuration
and turned — the first test of `xmip_module.h` section 13 over a library a
node opens. **Not built:** the System Tests' own Work Processes, their units
and their libraries' paths per environment (the design's next pieces).

## Amendment, 2026-11-15: a standby waiting for its first whole copy is copying

**Provenance.** Found 2026-11-15 by the assistant, reading why a runtime
test failed once under load
(`storage::tests::a_primary_hands_its_node_each_standby_it_copies_to_by_name_with_what_it_copied`);
the build is the assistant's, the same day. Until this day a standby kept
no bootstrap record until its primary's whole copy began, and a node that
keeps none is ready, so a standby holding no history's writes — started
empty, or a former primary, which gave up its positions when promoted —
was ready from the moment it stood by a primary, and of that primary's
epoch, which it keeps before it takes a role in it. Promotion ranks the
ready by epoch, then by what each holds of its history, and a former
primary started again says it holds nothing of one. Where the primary
stopped, or was killed, after a standby stood by it and before the copy
began, and both were started again, the two stood equal and the first
listed was promoted: a standby listed first, holding none of the Ledger,
was promoted, and the primary holding it followed it, copied whole — the
Ledger wiped.

- **A standby holding no history's writes is copying from when it stands
  by a primary** (`StorageNode::stand_by`), written, durable, before it
  keeps that primary's epoch: it is never ready, never promoted and never
  ranked as holding the epoch's Ledger until its first whole copy is in —
  copying, catching up, then ready, as the amendment of 2026-11-12 says.
  One holding a history's writes stands by as before: whatever its
  primary copies it, it holds one state of that history.
- **Ready means it holds one state of its primary's Ledger, or it never
  stood by a primary**: a new cluster's Storage nodes, started empty, are
  ready, and the first listed is promoted.
- **Every surface shows it**: such a standby says `copying, not promoted
  until ready` in its standing and stands Working at `<node>/storage` until
  its first whole copy is in, as one copying always did, so a standby Fine
  holds its primary's Ledger.
- **What it costs**: a former primary waiting for its whole copy is not
  promoted while copying, so where its primary is then lost for good, what
  the former primary held is not taken for the Ledger: as with a copy cut
  short, only a ready Storage node is.

Held by persist's `standby/tests/uncopied.rs`, the acceptance test: an
empty Storage node listed first stands by the second, of a later epoch and
holding the Ledger, which stops before the whole copy begins; both started
again, the second is promoted and the first copied whole from it, every
Journey read back. With ready as before this day, the first is promoted,
the second copied whole from it, and a Journey reads as none.
`standby/tests/handed.rs` holds the Journeys written before a copy is read
counted among its entries, never as writes; the runtime's `storage` test,
a Journey written once the standby is ready counted as a write.

## Amendment, 2026-11-19: a start registers once, then writes its own row alone

**Provenance.** An outside review, confirmed against the source by the
coordinator on 2026-11-19; the design is the planner's, the build the
assistant's, the same day. Until this day `write_member` made every row it
wrote its node's latest, and the node's latest before it no longer so.
Where a node was started again while its earlier start still ran, the
earlier start's stop in order wrote its own row, saying it stopped, as the
node's latest once more, and its successor's row, still running, stopped
being the latest: the members said the node had stopped while it ran.

What stands now:

1. **A process's first write registers it; every write after it is to its
   own row alone.** Xmip Storage reads the process's row first, one point
   read under the administration database's one lock. None: the start
   registers, its row written as its node's latest and the row it replaces
   as the latest no longer so, in one write, as before. One: the write
   updates that row alone, whether it is its node's latest kept and no
   other row touched, so an earlier start's stop is written to its own row
   and its successor stays the member. Every waiter on the table is told
   of either.
2. **A row names one node.** A process writing its row as another node is
   refused, `PersistError::Failed` naming both, and nothing is written.
3. **One rule, in the embedded Storage node** (`member_written`): the
   client over the wire, the server's answer, a standby's delegation to its
   primary and the runtime's test wrappers all reach it. The wire is
   unchanged.

What it costs: one point read under the lock the write holds. Persist's
timing program, run before and after this change in turn on 2026-11-19 on
Windows (`cargo test -j 2 --config .local-work/landing/patch.toml --test
measured --features test-support -- --test-threads=1 --show-output
membership::` in `module/platform/persist`, the second and third of three
rounds each), held a row's write beyond Xmip Storage's own as before:

```text
before: a node's row over 1000 starts of each of 9 nodes kept: 94.7µs, Storage's own write 23.8µs, beyond it 70.9µs, the fastest of five each
after:  a node's row over 1000 starts of each of 9 nodes kept: 95.4µs, Storage's own write 25.3µs, beyond it 70.1µs, the fastest of five each
before: a node's row over 1000 starts of each of 9 nodes kept: 100.1µs, Storage's own write 28.7µs, beyond it 71.4µs, the fastest of five each
after:  a node's row over 1000 starts of each of 9 nodes kept: 93.9µs, Storage's own write 26.3µs, beyond it 67.6µs, the fastest of five each
```

**Not closed** (open problem 73): a start whose first write lands only
after its successor's registration — its earlier tries unanswered, or
their answer lost — registers then and takes its node from its successor.
*Closed by the amendment of 2026-11-20: a node numbers its starts, and
Xmip Storage registers only a later one.*

Shown by tests written first and run against the code before this change
on 2026-11-19 on Windows. Persist's (`cargo test -j 2 --config
.local-work/landing/patch.toml --features test-support --lib --
--test-threads 2 embedded::membership` in `module/platform/persist`):

```text
test storage::embedded::membership::tests::a_process_rewriting_its_row_as_another_node_is_refused ... FAILED
test storage::embedded::membership::tests::register_A_register_B_stop_A_leaves_B_the_member ... FAILED
refused, not Ok(())
assertion `left == right` failed: B is the member
  left: [1]
 right: [2]
test result: FAILED. 3 passed; 2 failed; 0 ignored; 0 measured; 208 filtered out; finished in 0.80s
```

The runtime's, over persist as it was (`cargo test -j 2 --config <the
local patch> --lib -- --test-threads 2 membership::` in
`module/platform/runtime`):

```text
test membership::tests::an_earlier_process_s_stop_leaves_its_successor_the_member ... FAILED
assertion `left == right` failed: its successor is the member
  left: [1]
 right: [2]
test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 311 filtered out; finished in 0.09s
```

After it, the three pass among each module's whole suite, run the same
day on Windows (`cargo test -j 2 --config <the local patch>
--all-features -- --test-threads 2`, persist then the runtime):

```text
test storage::embedded::membership::tests::a_process_rewriting_its_row_as_another_node_is_refused ... ok
test storage::embedded::membership::tests::register_A_register_B_stop_A_leaves_B_the_member ... ok
test result: ok. 213 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.05s
test membership::tests::an_earlier_process_s_stop_leaves_its_successor_the_member ... ok
test result: ok. 331 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.50s
test result: ok. 100 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.71s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.62s
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.56s
```

and in the AlmaLinux 10 guest (`cargo test -j 2 --config <the local
patch> --all-features -- --test-threads 2` for persist, `cargo test -j 2
--config <the local patch> --no-fail-fast -- --test-threads 2` for the
runtime, `XMIP_RUNTIME_DIRECTORY` under the user's runtime directory):

```text
test result: ok. 213 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.72s
test membership::tests::an_earlier_process_s_stop_leaves_its_successor_the_member ... ok
test result: ok. 321 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.09s
test result: ok. 100 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.24s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.07s
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.19s
```

## Amendment, 2026-11-20: a node numbers its starts, and Xmip Storage registers only a later one

**Provenance.** Open problem 73, which the amendment of 2026-11-19 left
open; the design is the assistant's, accepted by the coordinator on
2026-11-20 with the one choice it marked for the owner decided as drafted
(point 5); the build is the assistant's, the same day. Until this day a
start whose first write reached Xmip Storage only after its successor's
registration — its earlier tries unanswered, or their answers lost —
registered then: its row became its node's latest, and once it stopped the
members said the node had stopped while its successor ran. Xmip Storage
cannot tell such a write from a new start's, since any order it hands out
is the order writes arrive in; only the node's own machine sees its starts
in the order they happened.

1. **A node numbers each start itself.** As its process is drawn
   (`Running::join`), a start takes `xcore::clock::serial(last, now)`: the
   node's Clock in nanoseconds, or one above the number its start file
   keeps where the clock is not above it. It is the rule a slice's serial
   (ADR-0031, amendment 2026-11-07: *the signer's clock in nanoseconds, one
   above the last it gave where the clock has not moved*) and a revocation
   list's number each kept a copy of until this day; it is placed once in
   `xcore::clock` now, and `runtime::signed` and `provision::register`
   call it. The number is kept in `<stem>.start.toml`, beside the pin in
   the default data directory and found from the configuration's place
   alone (`configure::start`: `start_at`, `Start`; `configure::service`'s
   `kept_at`, which places the pin and the active configuration too) — a
   record, so `.toml`, as the pin is (ADR-0031, amendment 2026-11-10) — a
   private file written beside, synced, renamed and its directory synced
   (`runtime::kept`, which keeps the pin and the active configuration too),
   before the start's row is first tried (`runtime::membership::numbering`),
   as *each epoch is written, durable, before a role is taken in it*
   (`runtime-model.md`). A start that cannot be numbered writes no row,
   said as the node's failure, and is never numbered later, which could
   rank it above a start after it.
   - *Note, 2026-11-22 (ADR-0024, amendment 2026-11-22):* the process is
     drawn in `Running::start` now, before startup builds the Locations,
     whose claims carry it; the start is still numbered and kept in
     `Running::join`.
   - **Across a crash** the number kept survives, so the next start is
     above it even where the clock was set back since; a start that crashed
     before keeping its number sent nothing under it.
   - **A store lost or restored from a backup** keeps an older number or
     none: the clock puts the next start above every start before it while
     the clock is right. A file that does not read is taken as lost.
   - **The clock behind too**: the start is numbered below its node's
     latest and refused (point 2), and floors its start file at the later
     start's number, so the node's next start registers whatever its clock
     says; that start comes after the refusal, which came after the start it
     is above. A refused start never registers itself again: asked again,
     it would be the late write this refuses. It is the trade ADR-0031,
     amendment 2026-11-07, made for a signer whose clock is set back.
2. **Xmip Storage registers a start only above its node's latest**, in
   `member_written`, the one rule the client over the wire, the server's
   answer, a standby's delegation to its primary and the runtime's test
   wrappers reach. At registration the node's latest row is read already,
   to replace it; where its start is not below the writer's, the write is
   refused, `PersistError::Superseded` carrying the latest's number (answer
   32 over the wire), in words naming both starts, the later start's
   process and when it registered; nothing is written and no waiter told.
   Only a start above the latest registers, so the latest row holds the
   highest start ever registered for its node, and one row decides. A row's
   start never changes: a process writing its row under another start is
   refused, `Failed`, naming both, as one writing it as another node is.
   Every write after a registration is to its own row alone, as since
   2026-11-19, so an earlier start's stop is still written.
3. **A start refused so tries nothing more.** It floors its node's start
   file (`numbering::floored`), follows nothing, writes no stop, and says
   Done at `<node>/membership` in Xmip Storage's words, what its node's
   start file came to with them. A start registered before a successor
   that runs beside it says Done too, naming that start, read from the
   members it follows.
4. **The table.** `membership` gains `start`, a number every row holds:
   `MemberRecord::start`, its form on the wire, its column, the schema's
   `MEMBERSHIP` and the three `03-administration-schema.sql`. No table and
   no index more: the check reads the row `membership_latest` finds
   already.
5. **A start refused, or one whose successor registered, keeps serving and
   says Done** (the coordinator, 2026-11-20, deciding as drafted the choice
   the design marked for the owner). With one data directory the node's
   store keeps a second process off it, so a live refused start means two
   data directories, the two-machines-one-node case this does not close;
   stepping down would add a stop for a case that barely exists, and would
   leave a node restored with its clock behind running nothing.

**Every surface** reads the words from `<node>/membership` in the snapshot,
none keeping words of its own, and the ABI is unchanged; the command line's
usage for `xmip health ".../membership"`, the PowerShell module's README and
the GUI's README say Done where a later start of the node is its member.

**What it costs.** A membership write reads nothing more — registration
reads the node's latest row to replace it, a later write its own row — and
compares one number, eight bytes more in the row and on the wire. A start
keeps one small private file, synced, as the pin does when it rises, after
the node began serving and before its membership's thread starts, so no
Message waits on it. Persist's timing program
(`tests/measured/membership.rs`), run alone through
`Test-XmipMeasuredProgram` with the machine's load under 40 percent, before
the change — the module as committed — and after it in turn on 2026-11-20
on Windows, three rounds each, held a row's write within the millisecond
beyond Xmip Storage's own as before:

```text
before: a node's row over 1000 starts of each of 9 nodes kept: 84.3µs, Storage's own write 21.2µs, beyond it 63.1µs, the fastest of five each
after:  a node's row over 1000 starts of each of 9 nodes kept: 60.3µs, Storage's own write 13.5µs, beyond it 46.8µs, the fastest of five each
before: a node's row over 1000 starts of each of 9 nodes kept: 33.7µs, Storage's own write 8.7µs, beyond it 25µs, the fastest of five each
after:  a node's row over 1000 starts of each of 9 nodes kept: 48.7µs, Storage's own write 12.6µs, beyond it 36.1µs, the fastest of five each
before: a node's row over 1000 starts of each of 9 nodes kept: 34µs, Storage's own write 9µs, beyond it 25µs, the fastest of five each
after:  a node's row over 1000 starts of each of 9 nodes kept: 39.8µs, Storage's own write 10.4µs, beyond it 29.4µs, the fastest of five each
```

The after rounds ran over the working tree, where another change to Xmip
Storage's writer was under way beside this one. The runtime's timing
program after it, the same way, every one of its tests passing:

```text
test membership::a_stop_with_its_storage_gone_adds_no_more_than_a_millisecond ... a node's membership stopped with its Storage gone: the fastest of five 6.7µs; median 9.9µs, p99 118.4µs, worst 150.1µs over 20
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.25s
```

**A test that read its node's membership once waits for it.** The
runtime's stop test, `a_node_stops_cleanly_and_lets_its_listener_go`, read
its node's membership once, just after the node's first delivery, and
asked for Fine. Since point 1 a node serves before its start is a member,
the start's number kept and its row written after serving begins, so under
load the test found the start still Working: in round 18's first landing on
Windows, 2026-11-20 at about 16:58 (`cargo test --test running` in
`module/platform/runtime`):

```text
a_node_stops_cleanly_and_lets_its_listener_go ... FAILED
panicked at tests\running\main.rs:126:5
[HealthRecord { scope: "xmip:///CL1/node/DS1/membership", health: Working, severity: 20, evidence: "not a member yet: its row is not in Xmip Storage: writing it", ... }]
test result: FAILED. 17 passed; 1 failed
```

The test now reads the membership until it says Fine, for at most five
seconds, where it read once: a check that the start becomes a member, an
upper bound of a second or more, so no timing test, and it stays among the
running tests (rust-style.md section 5c). Decided by the assistant on
2026-11-20 at about 17:00, while landing, told to the owner. How long a
start takes to become a member is not measured, and nothing holds that
delay to the millisecond rule: open problem 83. After it, on Windows,
`cargo test -j 12 --all-features --test running` in `module/platform/runtime`,
then five runs of the test alone, `--test running a_node_stops_cleanly`,
each saying the second line (all before the round's later edit to that
file's imports):

```text
test result: ok. 18 passed; 0 failed
test result: ok. 1 passed; 0 failed; 17 filtered out
```

The test now prints how long it waited, held to nothing (open problem 83).
After the imports' edit, on the Linux build machine, with the `node`
feature and no dynamic loading (`cargo test -p xmip-core-runtime --features
node --test running -- --nocapture a_node_stops_cleanly`), and on Windows,
the line the test printed:

```text
the membership read Fine after 225.694µs
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out
the membership read Fine after 2.9951ms
```

the first two lines on Linux, the third on Windows.

**Not closed.** Two machines running one node at once, each with a data
directory of its own: their clocks decide which start is the member, and
nothing refuses the second process. A registration lost with a killed
primary's writes not yet handed on, or with Xmip Storage restored from a
backup (open problem 45): that start is a member again only at its next
write. A start refused for a clock behind runs unlisted until its node's
next start. A database server behind the Storage nodes (option A) is not
built; its transaction takes the same check when it is. A killed start's
row still says it runs (ADR-0040).

Shown by tests written first and run against the code before the rule on
2026-11-20 on Windows: the field, its form, its column and the refusal's
answer in place, Xmip Storage registering every first write as before, and
a start numbered by its clock alone, kept nowhere. Persist's (`cargo test
-j 4 --config <the local patch> --features test-support --lib --
--test-threads 4 membership` in `module/platform/persist`):

```text
test storage::embedded::membership::tests::a_process_rewriting_its_row_under_another_start_is_refused ... FAILED
test storage::embedded::membership::tests::a_start_equal_to_its_node_s_latest_is_refused ... FAILED
test storage::embedded::membership::tests::register_B_then_A_s_late_first_write_is_refused_and_B_stays_the_member ... FAILED
test storage::embedded::membership::tests::a_late_first_write_is_refused_over_the_wire_as_superseded ... FAILED
test storage::standby::tests::membership::a_standby_hands_back_its_primary_s_refusal_of_a_late_start ... FAILED
superseded, not Ok(())
superseded over the wire, not Ok(())
test result: FAILED. 8 passed; 5 failed; 0 ignored; 0 measured; 206 filtered out; finished in 0.20s
```

The runtime's (`cargo test -j 4 --config <the local patch> --lib --
--test-threads 4 membership::` in `module/platform/runtime`; the first
test named so then, renamed after the runs below to keep its line within
100 columns,
`a_first_write_landing_after_its_successor_s_registration_leaves_its_successor_the_member`):

```text
test membership::numbering::tests::a_start_after_its_store_is_restored_or_lost_is_numbered_above_every_start_before ... FAILED
test membership::numbering::tests::a_start_is_numbered_above_the_last_kept_whatever_the_clock_says ... FAILED
test membership::tests::a_start_whose_first_write_lands_after_its_successor_s_registration_leaves_its_successor_the_member ... FAILED
test membership::tests::an_earlier_start_still_running_says_it_is_not_its_node_s_member ... FAILED
assertion `left == right` failed: above the last kept, the clock set back
  left: Ok(10)
 right: Ok(1001)
  left: Fine
 right: Done
test result: FAILED. 5 passed; 4 failed; 0 ignored; 0 measured; 317 filtered out; finished in 0.06s
```

After the rule, the same runs:

```text
test storage::embedded::membership::tests::register_B_then_A_s_late_first_write_is_refused_and_B_stays_the_member ... ok
test storage::embedded::membership::tests::a_late_first_write_is_refused_over_the_wire_as_superseded ... ok
test storage::standby::tests::membership::a_standby_hands_back_its_primary_s_refusal_of_a_late_start ... ok
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 206 filtered out; finished in 0.35s
test membership::tests::a_start_whose_first_write_lands_after_its_successor_s_registration_leaves_its_successor_the_member ... ok
test membership::tests::an_earlier_start_still_running_says_it_is_not_its_node_s_member ... ok
test membership::numbering::tests::a_start_is_numbered_above_the_last_kept_whatever_the_clock_says ... ok
test membership::numbering::tests::a_start_after_its_store_is_restored_or_lost_is_numbered_above_every_start_before ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 317 filtered out; finished in 0.16s
```

Every suite of the crates this touches, the same day on Windows (`cargo
test -j 4 --config <the local patch> --all-features -- --test-threads 4` in
`module/foundation/core`, `module/platform/configure`,
`module/core/capability/provision`, `module/platform/persist`,
`module/platform/runtime` and `module/core/operation/cli`, each beside
`cargo clippy --all-targets --all-features`, which found nothing):

```text
test clock::tests::a_serial_is_the_clock_above_the_last_and_one_above_it_otherwise ... ok
test result: ok. 73 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test start::tests::a_start_comes_back_from_its_text_and_is_kept_beside_the_pin ... ok
test result: ok. 116 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.39s
test result: ok. 221 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.97s
test membership::tests::a_first_write_landing_after_its_successor_s_registration_leaves_its_successor_the_member ... ok
test result: ok. 341 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.72s
test result: ok. 100 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.70s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.16s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.57s
```

The command line's 27 test programs passed 130, none failing. On the Linux
build machine (`cargo test -j 8 --config <the local patch> --all-features
-- --test-threads 8` in the first five, and the root's `cargo test --test
database --features persist`, the scripts held to the schema):

```text
test result: ok. 72 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 116 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s
test result: ok. 219 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.70s
test result: ok. 346 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.70s
test result: ok. 100 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.96s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.98s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.92s
test the_scripts_are_what_the_schema_writes ... ok
```

## Amendment, 2026-11-22: a Storage node keeps the epoch it is promoted in, then asks again

**Provenance.** Open problem 92, found 2026-11-21 on the Hyper-V
environment: its two Storage nodes, restarted one after the other by the
deploy, ended with neither the primary, and every write failed. The owner
ordered it fixed with the problems a review recorded, 2026-11-22: *Do them
all*. The design and the build are the assistant's, the same day.

**What a rolling restart comes to by the rules as built.** Each Storage node
restarted in turn ends with one primary, writes accepted, and every write
answered read back. That covers either order, a node writing all along,
and the second restart meeting the first in any of three states:

- still being copied whole, the copy ended by the stop in order;
- still being copied whole, the copy ended by a page that does not read,
  as a kill ends it;
- following, ready.

`standby/tests/rolling.rs` holds the six cases, and they passed before this
change: 23 rounds of the six on the Linux build machine. The rules make it
so:

- Only a ready Storage node is promoted.
- A node turns copying only by standing by a primary that answered. That
  primary is ready, and it stays ready across its own restart.
- So one listed node is always ready. Once every one listed answers and
  none is a primary, the best of the ready is promoted.

The two states the problem quotes were never current together. The first
node, at epoch 4, had not met the epoch 5 in which the second stood by it.
What a node showed of a Storage node was what it last came to with it (open
problem 95), until the next amendment, *every node shows a standby from its
primary's list of who follows it*. What held the cluster without a primary
lies outside the election and is still open (open problem 92).

**What the rolling restart meets in the election: two primaries in one
epoch.** As the primary restarted second comes back, the other may turn
ready, its catch-up done:

1. The one back asks while the other is not ready yet, so it is the one
   promoted as it sees it.
2. The other, now ready and holding more, asks before the one back has kept
   its new epoch, so it too is the one promoted as it sees it.

Both were promoted in the same epoch. A primary steps down only for a later
epoch (amendment 2026-10-22), so both served on.

- **A Storage node to be promoted keeps the epoch first, durable, then asks
  every one listed again** (`standby::finding`: `StorageNode::promoting` and
  `unrivalled`). It is promoted only where every one answers, none is a
  primary, and none other holds that epoch or a later one.
  - Of two that the same round made the one to promote, the one asking
    second finds the other's epoch already kept. So at most one is
    promoted in an epoch.
  - One not promoted says why, *could not be promoted: … holds epoch N
    already*, and rests a beat, so two that each found the other's epoch do
    not ask on together.
- **Nothing else changes.** Every one listed still answers before one is
  promoted, a primary that is gone is still waited for (amendment
  2026-11-08), and there is still no witness. `StorageNode::promote` is as
  it was; only the loop's step around it is new.
- **What it costs.** One more request to each Storage node listed per
  promotion, which no Message waits on. One not promoted keeps the epoch it
  asked in, as one whose databases did not open always did. It was the best
  of those ready when it asked.

Held by `standby/tests/rolling.rs`,
`one_turning_ready_as_its_peer_is_promoted_leaves_one_primary_of_the_epoch`,
which takes the two Storage nodes' turns in the race's order. It was run on
the Linux build machine (`cargo test -p xmip-core-persist --features
test-support --lib -- standby::tests::rolling`), first with the loop's step
moved unchanged into `promoting`:

```text
test storage::standby::tests::rolling::one_turning_ready_as_its_peer_is_promoted_leaves_one_primary_of_the_epoch ... FAILED
assertion `left == right` failed: the primary Storage node, epoch 1, no standby following, 3 writes held / the primary Storage node, epoch 1, no standby following, 42 writes held
  left: 2
 right: 1
test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 224 filtered out; finished in 7.73s
```

After the change, the same run over every standby test (`-- standby::`):

```text
test storage::standby::tests::rolling::one_turning_ready_as_its_peer_is_promoted_leaves_one_primary_of_the_epoch ... ok
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 195 filtered out; finished in 12.50s
```

## Amendment, 2026-11-22: every node shows a standby from its primary's list of who follows it

**Provenance.** Open problem 95, found 2026-11-22 on the Hyper-V
environment: a standby Storage node stopped for a minute, and a node
reaching the Storage nodes said of it the whole minute *a standby Storage
node, epoch 6, ready*. What a node showed of each Storage node was what it
last came to with it (`client::Reached`), and it asks a standby nothing
once it knows it is one, so a standby that stopped stayed as it was last
seen. The record left open how often a node should ask a standby what it
is, or whether the primary's own count of its standbys is what every node
shows. The owner, 2026-11-22, *Do them all*, chose the second: every node
shows a standby's standing from the primary's list of who follows it right
now, `standby::followers` — one source, no new polling — and a standby that
stopped following is shown as not following as soon as the primary knows.
The design and the build are the assistant's, the same day.

- **A standby says its place as it asks to follow.** `Follow` carries its
  place among the Storage nodes listed, found by the process it answers as
  (`StorageNode::place`), and the primary's list keeps it for each standby
  (`Follower::place`). Every node lists the Storage nodes in the same
  order, so a node matches the list to its own `[storage] nodes` by place,
  never by a name and never by the address a standby connected from.
- **The primary tells who follows it as it changes.** Its count of the
  changes, its epoch above it, is a watched kind of its own,
  `Watched::Standbys` (`embedded/watched.rs`): no write moves it; a
  standby beginning or ending following tells it to every wait on the
  primary (`standby/ship.rs`). The epoch above keeps another primary's
  count from being taken for this one's.
- **A node is told through the waits it already asks.** A Storage client
  names that count beside whatever its caller waits on in every wait it
  asks (`client/waiting.rs`, `client/standbys.rs`). Every node has a wait
  under way all the time, its membership's at the least (amendment
  2026-11-13, *a node is a member through Xmip Storage*), so no request is
  added that asks again and again. Where the count moved, the client reads
  the list once of the Storage node that told it (wire operation 47,
  `Request::Standbys`, its server's to answer from the node it serves).
  Where nothing its caller waits on moved, it waits again for what is left
  of the bound, so no caller is woken for it.
- **What a node says.** `StorageClient::following` says, of each Storage
  node listed, whether the primary's list holds it. `<node>/storage` of a
  node reaching the Storage nodes says the primary *answered*, and of each
  other *a standby following the primary* or *not following the primary*,
  with why its last ask failed where that was not a standby's word
  (`storage/reached.rs`, `standing`). What a standby said of itself is
  never shown once a primary said its list. Where none said, or the one
  that said did not answer its last ask, each is said as before: what its
  last ask came to. How far behind each standby is stays in the primary's
  own record and its *copies to* link: the list is read only as who
  follows changes, so a count read with it would be stale.
- **What it costs.** One position more on each wait, a read of an atomic
  where the wait begins, and one request per change of who follows, none of
  them on a Message's path.

**Not closed.** A primary knows a standby went when its next frame to it
fails: within a beat or two of a stop, which now shuts the socket the
standby follows on (open problem 94); for a standby gone without a word,
a machine lost, only once the write fails, the server's write bound of
30 s. A Storage node's own record is unchanged: a standby says itself, the
primary lists its standbys.

Held by persist (`standby/tests/following.rs`: a node's client with a
wait under way is told the standby at place 1 follows, and, once it
stops, that none does; `standby::followers`, the place and the list's
form; `watch`, the kind's form) and the runtime (`storage::reached`,
`standing`, and `storage`'s
`a_node_reaching_storage_says_a_standby_stopped_is_not_following`). The
runtime's test, run on the Linux build machine (`cargo test -p
xmip-core-runtime --lib -- storage`) with the primary's list left out of
what the node says, as it was:

```text
test storage::tests::a_node_reaching_storage_says_a_standby_stopped_is_not_following ... FAILED
the Storage nodes <first>, <second> over Xmip's mutual TLS: <first> answered; <second> a standby Storage node, epoch 1, ready, Streams in chunks of 62 KiB
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 338 filtered out; finished in 5.10s
```

And with it:

```text
test storage::tests::a_node_reaching_storage_says_a_standby_stopped_is_not_following ... ok
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 317 filtered out; finished in 1.26s
```

## Amendment, 2026-11-22: one node covering every role works, and receiving, executing and sending nodes are split as need says

**Provenance.** The owner, 2026-11-22, settling the plan of the nodes Xmip
is tested on: *One node covering every role works; RX, EX and TX nodes are
optional, split as security, firewall and load need*; then *Let's get it to
work* and *I've said enough, just go to work*. The plan he settled keeps the
line *The Work Process Order approval stays on EX1*. The build is the
assistant's, the same day, for the owner to strike.

- **One node covering every role works.** A node declaring executing serves
  every stage (clause 3), so beside the Storage nodes it takes every Receive
  Location, Send Port and Work Process a cluster's file designs, and a
  cluster of it and its Storage nodes runs every flow. Receiving, executing
  and sending nodes are optional. A cluster splits its work over them as its
  needs say:
  - security: a receiving node alone where the outside reaches in;
  - firewall: which node opens which port;
  - load: more of a kind as the load grows.

  What decides is what each node declares (clause 1), never how many there
  are or what they are called.
- **The System Tests' cluster is the plan** (ADR-0028, amendment of this date):
  - RX1 to RX3 declare receiving;
  - EX1 declares processing and works between the receiving and sending
    nodes, the Work Process *Order approval* on it;
  - EX2 declares executing, for low latency;
  - TX1 to TX3 declare sending;
  - OP1 declares operational and monitoring;
  - DS1 and DS2 declare storage.

  The plan names the processing node EX1, where the designations of
  2026-11-12 give such a node PXn. The letters only remind, and nothing reads
  them (that amendment). The plan is the owner's later word, so EX1 declares
  processing in the System Tests' file and PX1 is no node of it. The estate's
  test cluster, `test/cluster.xmip`, keeps PX1.
- **Order approval and the executing node.** The plan keeps *Order
  approval* on EX1. A Work Process still runs on every node serving its
  stage (the amendment of 2026-11-13, *a cluster's file places its work
  through `place`*), so the executing EX2 takes its turns too. A rule keeping
  a Work Process on the processing nodes while one is present is drafted and
  waits for the owner's answer, since it changes his choice of that day.
  Receive Locations and Send Ports are placed as before: round robin over
  every node serving their stage, the executing ones included.
- **Found, not built: placement goes round the nodes in their names' order,
  not the file's.** Configure reads `[nodes]` into a table sorted by name,
  where placement says it goes in the file's order. A node renamed can take
  other work. It is recorded in `doc/planning/open-problems.md`.

Held by the System Tests' test of the plan over its own files
(`served::given`).

## Amendment, 2026-11-23: a primary stopped in order hands over, and the deploy restarts the next Storage node only once the one before is ready

**Provenance.** Open problem 92: the Hyper-V environment's rolling restart
of 2026-11-22 ended with one primary, but writes failed for 2.5 s and 5.2 s
while each primary restarted, since its standby waited for it to return
(amendment 2026-11-08), and each primary was copied whole on its return. The
problem left the owner the choice: a switchover on a stop in order, which
reverses the amendment of 2026-11-08 for that stop, the deploy waiting for
each Storage node to be ready before it restarts the next, or both. The
owner, 2026-11-23, chose both: *That has to be sorted, nothing can be
left.* The design and the build are the assistant's, the same day.

**What is reversed, and what is not.** The amendment of 2026-11-08 waits
for a primary that is gone, since with no witness a standby cannot tell one
gone from one cut off and serving on. A primary stopped in order is neither:
it says so itself, and serves nothing more. So it hands over. A primary that
vanishes — killed, its machine lost, cut off — says nothing, and is still
waited for, never replaced. Only a ready Storage node is promoted (amendment
2026-11-12), and at most one in an epoch (amendment 2026-11-22).

- **The primary stops, then says so.** Its stop serves nothing more, waits
  for every operation lent, and syncs what its standbys could not be handed
  yet. Each connection it hands writes on hands the last of them, then says
  it stopped (`Shipped::Stopped`): its epoch, the next write of each
  database, and its successor. The successor is the first standby handed
  every write, named by its place among the Storage nodes listed.
- **The successor keeps the next epoch first.** Named, it syncs what it
  took, and checks three things: it is ready, it holds every write its
  primary said, and it is of its primary's epoch. Then it keeps the next
  epoch, durable, and answers so (`Succeeding::Kept`), or answers why not.
- **The successor is promoted at once.** It is promoted where every other
  Storage node listed answers, none is a primary, and none other holds that
  epoch or a later one (`StorageNode::succeed`, `unrivalled`). The primary
  that handed over is not asked: its hand-over is its answer. With two
  Storage nodes, nobody is asked.
- **The stopped primary cannot be promoted beside it.** The primary's stop
  waits for its successor's answer before it ends, within the silence. So
  the successor has kept its epoch before the primary can start again, and
  started again, the primary finds that epoch kept and is never the one to
  promote.
- **A standby told another succeeds rests a beat** before it asks the
  others what they are, so it finds the successor the primary and follows
  it, and never vies with it. One that cannot succeed says why; the cluster
  then waits for its primary to return, as before.
- **The former primary keeps its positions.** Its stop, every write synced,
  writes its positions again, so once back it follows its successor on from
  where it stopped, never copied whole. Until this day a primary stopped in
  order came back holding no history's writes. A primary stopped while its
  standby was down could so be passed over for that standby, holding fewer,
  and the writes it took alone were lost. One killed keeps no positions and
  is copied whole, as before.
- **A standby is following only once its primary hands it a frame** on its
  connection (`StorageNode::is_following`). One that stood by and was
  handed nothing yet stands Working at `<node>/storage`, and says *handed
  nothing yet*. Until this day it stood Fine as soon as it stood by, before
  its primary served its connection, and a primary stopped in that moment
  had no standby to hand over to.

**The deploy restarts the next Storage node only once the one before is
ready.** Ready is the node's own word, never a sleep:

- **The rule is the runtime's** (`running::activation::readiness`). The
  node's last publication says it runs the slice it holds — the activation
  rule — and its Xmip Storage stands Fine at `<node>/storage`. For a
  Storage node of several that is the primary, or a standby ready and
  following. A stopped node's publication says its Storage Done, so a node
  that has not published since it started again is never ready by what it
  said before.
- **`xmip-service --readiness [--within <seconds>]` asks it.** It asks
  again each time the node publishes, every 250 ms, until the node is ready
  or the bound is spent, and is refused then, in the node's words, with
  exit code 2.
- **Both deploy technologies ask it after a restart.**
  - Ansible deploys the hosts one at a time, each host's handlers before
    the next. A handler asks after any restart of a node that ran before
    the run: its slice or certificate changed, or an `.rpm` of another
    build installed over it. The bound is `xmip_ready_window`, 180 s.
  - Microsoft DSC's `Xmip.Node/Slice` asks after it restarts a running
    node, and `Xmip.Node/Package` after it installs over a node that ran
    (`Wait-NodeReadiness`). The bound is the node document's `ready`, 180 s.

**Defects found on the way, by the millisecond rule, and fixed.**

- **A lost wake.** The primary's shipping read whether its node stopped
  before it read what it waits on, so a stop between the two was waited out
  a whole beat, 100 ms by default. It reads what it waits on first now.
- **A write per frame.** Each write handed on was written and flushed
  alone, some 60 µs each on Windows. A primary stopping in order handed a
  standby 180 writes behind for 11 ms before it could say who succeeds it.
  A turn's writes now go out in one write, a frame each (`wire::appended`).
- **A new handshake at the switchover.** A node's client dropped a
  connection whose Storage node said it is a standby, so it reached the
  successor on a new connection. Its handshake costs some 1.8 ms on Linux
  and 4 to 8 ms on Windows. Now a standby's connection is kept and asked
  what it is again before it is used, so a promoted standby is still held
  to its epoch (`client::node`, `Node::held`). A node told who follows the primary,
  through the wait it always has under way, keeps a live connection to each
  standby (`client::waiting`, `reach`), opened there and never on a
  Message's path.

**Measured** in the optimized build, the fastest of five over 25 stops in
order of a rolling restart, each stop's standby following ready:

| | Windows | Linux |
| --- | --- | --- |
| the standby serving as the primary, from the stop's start, no node asking meanwhile | 0.49 ms, median 0.59 ms | 0.20 ms, median 0.22 ms |
| the same with a node writing all along | 1.68 ms, median 2.32 ms | 4.69 ms, median 5.69 ms |
| that node's longest wait across the stop | 4.17 ms, median 5.97 ms | 4.76 ms, median 5.80 ms |
| one of its writes | 0.27 ms | 0.045 ms |

**Not closed.** These are recorded in `doc/planning/open-problems.md`:

- A node writing all along still waits some 5 ms across the stop. Its second
  thread asking at once opens a new connection, and Xmip's TLS resumes no
  session, so its handshake is a full one.
- While a new connection to the successor is opened, the successor reads
  its primary's last frame up to some 3 ms late. Without that connection the
  switchover takes 0.2 ms.
- On Windows the timing program's *a primary handing on a whole copy*
  measures 1.75 to 2.40 ms, over its bound, with or without this change; it
  passes on Linux.
- With three Storage nodes or more, a standby not named can vie with the
  one named in a rare race. Both keep the epoch before they ask again, so
  neither is promoted then, and the cluster waits for the former primary to
  return.

Held by persist:

- `standby/tests/succession.rs`: a rolling restart of two Storage nodes,
  each primary stopped in order in turn while a node writes all along —
  writes go on through the successor, every write is read back, and each
  former primary follows on, handed no whole copy; and of three, the
  standby not named follows the one that is.
- `standby/tests.rs` and `uncopied.rs`, with a primary killed: one that
  vanishes is still waited for.
- `rolling.rs`: either order of a rolling restart still ends with one
  primary.
- `shipped.rs`: the new frames' forms.
- The timing program, `tests/measured/succession.rs`.

Held by the runtime, `storage::reached`'s *handed nothing yet* stands
Working. Held by the service:

- `.src/test/service/activation.rs`: `--readiness` says a node ready while
  it runs its slice and its Storage stands Fine, and not before it published
  nor once it stopped.
- `.src/test/service/failover.rs`: every file dropped across a primary's
  stop in order arrives through its successor, and once more after the
  former primary is back.

Held by the deploy's Pester tests (`test/MsdscEnvironment.Test.ps1`).

## Amendment, 2026-11-24: a node declares its Node capabilities, and work requires them; online is one

**Provenance.** The owner, 2026-11-23, of where payload work runs:
*Configuration rules where payload is executed, including promoted values.
Any payload work is shared depending on how the configuration is*; and *Any
node which has the receive role can carry receive functionality and do
promotion. Where the created message goes from there is up to routing
(configuration filtered by properties + promotion, like BizTalk)*. The
owner, 2026-11-24, choosing how the configuration says it: *I think we need
some kind of sub role that is user specified. For instance I have a RX, EX
or TX node that has their roles. But any of them might have environmental
possibilities like firewall openings or software installed that makes or
breaks a journey ... I do not want the end user to write subscription
filters based on node names*; of the word, *I don't like the wording User
capabilities, Node capabilities is better*; and *An obvious node capability
is online, internet access*. The build and the details below are the
assistant's, the same day.

It settles what the amendment of 2026-11-22 left drafted, a rule keeping a
Work Process on the processing nodes while one is present: that rule is not
taken, and the configuration says where its work runs instead. It amends the
amendment of 2026-11-13, *a cluster's file places its work through `place`*,
under which a cluster's file said nothing of where its work runs and the
System Tests' file said so, *placed, never written here*: the file now says
what each node's environment gives it and what each piece of work requires
of it, and never which node.

- **A node declares its Node capabilities.** Beside its roles, which are
  Xmip's, `[nodes.<name>] capabilities = ["firewall-party-e", "online"]`
  names what its environment gives it: a firewall opening, software
  installed, a system it reaches. Each is a word of lowercase letters,
  digits and hyphens, opening and closing with a letter or a digit, none
  twice, refused in words otherwise (`node::Capability::node_capabilities`,
  the one rule). Xmip reads no meaning from one and only matches it. The
  slice gives a node its own as its top-level `capabilities`; a cluster's
  shared top declares none, as it declares no roles.
- **Work requires them.** A Receive Location, Work Process or Send Port may
  name in `requires` the Node capabilities a node must declare to take it
  (`configure::port::REQUIRES`). Its requirement is its stage served and
  every one of those words declared (`node::Requirement::requiring`,
  `Capability::satisfies`). A Receive Location or Send Port goes round the
  nodes satisfying it, one turn each; a Work Process runs on every node
  satisfying it, its turns shared through Xmip Storage. Where `requires` is
  absent, work is placed as before. Promotion and the other steps stay with
  the Location or Port they are attached to, and where a Message goes is
  routing's: a Subscription filters on what a Message holds, never on a
  node.
- **One rotation for each requirement.** Placement keeps a rotation for
  each distinct requirement, so work requiring more never moves the turn of
  work requiring less (`configure::placed::placements`). With one rotation
  for each kind, the System Tests' two Receive Locations bound to the
  executing node would have taken two of the plan's receiving node's turns,
  and RX1 would have received nothing.
- **Placement goes round the nodes in the file's order** (open problem 104).
  A TOML table keeps its keys in its names' order, so `configure::cluster`
  reads the order of `[nodes]` from the document itself
  (`configure::document::keys`, `toml_edit`), and `placements` goes round
  the nodes in the file's order whatever order it is handed them in. The
  workspace's `toml` keeps no order still: `preserve_order` would differ by
  which crates a build holds, since Cargo unifies a feature only across the
  crates built together.
- **A refusal names what each node declares.** Work no node satisfies is
  refused as before, and where it requires Node capabilities each node
  considered says what it declares: *REFUSED: no node satisfies work
  requiring serving Work Process, order-approval-module; considered EX2
  (executing; declares firewall-party-d, firewall-party-e, erp-direct). Not
  placed: the Work Process 'Order approval' of 'Order to cash'.* A word that
  is no Node capability in a `requires` is a problem of the Application
  (`XmipApplication::problems`) and refused where the work is placed.

**Online is a Node capability.** The owner's word of 2026-11-24 ends
clause 2's online capability as a kind of its own:

- **Declared as any other.** A node with internet access declares
  `capabilities = ["online"]`; one that declares nothing is offline, so
  offline stays the default (ADR-0045). `[service] online`, the online field
  of `node::Capability` and of `node::Requirement`, `with_online` and
  `is_online` are deleted, with every use.
- **The one Xmip asks after itself.** Every other Node capability is named
  by whoever runs the node; `online` (`node::ONLINE`) is the one
  Xmip's own code requires, through the same match
  (`Requirement::online()`). Work that reaches off the machine says
  `requires = ["online"]`.
- **Published with the roles.** A node's capability record says its Node
  capabilities, *declares receiving; Node capabilities online,
  erp-direct; …*, or *no Node capability*, so a member read back from its
  row carries them, and a surface shows them where it showed online or
  offline. `xmip_capability_published_v1` hands a surface the words,
  borrowed from the evidence, where it handed one byte, and the JSON forms
  say `capabilities` where they said `online` (`xmip_operate.h` sections 7
  and 10). A run's `[run]` lists each node's, `<node>=online+erp-direct`,
  where it listed the online nodes (`XMIP_RUN_CAPABILITIES`).
- **The System Tests take them as configuration.** `Start-XmipTest
  -NodeCapability @{ RX1 = 'online' }`, shaped as `-NodeRole`, writes each
  node's `capabilities` into the run's cluster file, and a node named with
  none takes what the System Tests' own file declares for it.
  `-OnlineNodes`, `XMIP_SYSTEM_TEST_ONLINE_NODES`, the cluster's `--online`
  and the node's `--online` are deleted; a node process is told its own by
  `--capabilities`. `XMIP_ONLINE` stays: it is the test process's switch for
  a test that needs the internet, never a node's.

The precedent: Azure Pipelines' agents declare capabilities and a job's
demands are matched against them; Kubernetes places a workload by the
labels its nodes carry; BizTalk binds a handler or an orchestration to a
Host, a group of servers. None names a server in a filter.

**The System Tests' plan says it** (ADR-0028, amendment of this date): EX1
declares `order-approval-module`, and *Order approval* requires it, so it
runs on EX1 alone; EX2 declares `firewall-party-d`, `firewall-party-e` and
`erp-direct`, and the two routes it takes in one node require them.

Held by tests:

- node: the word rule; `satisfies` with Node capabilities and `online`;
  the evidence reading its Node capabilities back; a run's entry of them.
- cluster: work requiring Node capabilities only on a node declaring them,
  and the refusal's words.
- configure: the nodes in the file's order, which failed before the fix
  with the nodes in their names' order, and in placement; `capabilities`
  read and refused; `requires` placed, its own rotation, and refused.
- operate: the export's Node capabilities and the run's line, through the
  ABI and in `Xmip.Operate`, `Xmip.Surface` and `Xmip.Gui`.
- System Tests: the plan over its own files (`served::given`), the
  executing node running no Work Process; the roster carrying Node
  capabilities across `--nodes` and `--capabilities`.
- Pester: `-NodeCapability` written into the run's cluster file, and refused
  for a node not named.

## Amendment, 2026-11-24: a hand-over is acknowledged, only a Storage node listed follows, and a deploy restarts each node once

**Provenance.** The review of 2026-11-24 of the switchover (the amendment of
2026-11-23) found it could leave two primaries in one epoch, let any node's
certificate follow a primary and name itself the successor, hand over where
a stop had not drained, and call a node ready by what an earlier process of
it said; that the Microsoft DSC deploy asked a node whether it was ready
before installing the program that knows the question, restarting a node
twice; and that a stop refused every operation through its drain, the
successor synced and wrote more than it needed, a node opened new
connections as the successor took over, readiness was asked again and
again, and the figures were of Storage in memory (open problems 134 to 143).
The assistant proposed a fix for each; the owner, 2026-11-24: *Do as you
propose*. The build is the assistant's, the same day.

**At most one primary in an epoch, whatever a disk does** (open problem
134). The amendment of 2026-11-23 excused the stopping primary from the
successor's question on the grounds that its stop waited for the successor
to keep its epoch; that wait is bounded by the silence, and a successor
slower than it — a disk stalled, a machine paused — left the former primary
free to come back, find the epoch not kept yet, and be promoted in it, the
successor promoted in it after.

- **The former primary acknowledges the epoch kept.** Having read the
  successor's `Succeeding::Kept`, the stopping primary answers it on the
  same connection, `Shipped::Acknowledged(epoch)`: a third frame. Once it
  has read that epoch kept, it can never be promoted in it: started again
  it finds it kept.
- **The successor excuses it only once it read that.** Without it — the
  primary's stop ended past the silence, the connection gone — the
  successor asks it as it asks every other Storage node listed, and is
  promoted only where none is a primary and none other holds that epoch.

**Only a Storage node listed follows, by the certificate it proves** (open
problem 135). A Storage node presents its node's one certificate both as a
server, at the address listed, and as a client. Each keeps the leaf every
one listed presented as it asked it its standing, its host checked against
the address listed by the TLS client (`standby::proven`). The Storage plane
admits `follow` to a standing of its own, a Storage node's, only where the
caller's leaf is one of those, asking each listed again once where none
matches, as one renews its certificate; the place is that one's, worked
out by the primary. `Follow` carries no place any more. A node of another
role — a certificate of the same authority, for the same host even — is
refused in words, and is handed no write, no whole copy and no data key.

**A stop names a successor only where it drained** (open problem 136). An
operation lent past the stop's bound may still write: its databases take no
write more from then (`Copies::close`), so nothing it writes after is
acknowledged that the standbys were not handed, and the stop names no
successor (`Shipped::Stopped` with none): the cluster settles as ever.

**Ready by its start now** (open problem 137). A publication whose records
were observed before the start its node's start file keeps — the node's
Clock in nanoseconds when it numbered that start, above the one kept before
(amendment 2026-11-20) — is an earlier process's, and says nothing of
whether the node is ready, nor what it runs: a process killed, crashed or
stopped past its service manager's bound leaves its last publication saying
its Storage stands Fine. A start is numbered as the process's first act,
before any attempt can refuse it, where until this day it was numbered as
the node began serving.

**A deploy restarts each node once, and waits once, after the last step
that changes what it runs** (open problem 138).

- *Microsoft DSC.* The Slice step and the certificate's, key's and
  anchors' File steps only place, and where the node runs leave its Service
  step a restart (`deploy.pending` in its configuration folder,
  `restart`); the Package step's install restarts a node that ran, after
  every file was placed, and leaves it `ready`. The Service step, last,
  restarts a node left `restart` once, and waits once for a node this
  deploy restarted, as `xmip-service --readiness` says, asked of the
  program the package installed. Until this day the Slice step restarted
  the node and asked it before its certificates and package were placed,
  so a node on a build without `--readiness` stopped the deploy before the
  step that would upgrade it, and a node whose slice and package both
  changed was restarted twice.
- *Ansible.* The restart handler skips a node its package's upgrade
  restarted after every file was placed; one readiness handler follows. On
  Windows a package whose own product code is not installed is installed
  over the one there (the MSI's `MajorUpgrade`, the same version again
  included), where an installed node's service made the package count as
  installed.

**What a switchover costs** (open problems 139 to 142).

- **Held, never refused across the hand-over.** An operation asked of a
  stopping primary is held until its stop has said who succeeds it, its
  loan given back first so the drain does not wait for it, then refused in
  words naming the successor; the successor holds every operation, and the
  standing asked on a node's kept connection, from its `Kept` until it
  serves. Where every Storage node refused, a node asks once more those
  that said they are standbys, so its request is answered whichever it
  asked first, and every wait on the stopping primary's queues is refused as
  it hands over, not as its stop begins.
- **Told, never asked again and again.** A primary hands a new follower a
  beat at once, so it is following before there is a write to hand it; a
  Storage node tells its node each change of what it is
  (`StorageNode::telling`), and `xmip-service` publishes at once
  (`Told::Storage`); `xmip-service --readiness --within` reads the node's
  file, its trust and where it publishes once, and its publication again as
  the operating system says the folder changed (`runtime::directory_watch`).
- **One sync and one durable write.** The successor syncs each database it
  wrote once, keeps its epoch in one durable write, and gives up its
  positions by writes not synced on their own, durable in order with its
  first sync as the primary; following no longer syncs every database
  again as it ends. Until this day: up to six syncs and four durable writes.
- **No handshake for another thread.** A node keeps as many connections to
  each standby as it held to the primary at once, opened on a thread of
  their own. TLS session resumption, which would make each new connection
  cheaper, stays off: a resumed handshake checks no certificate again
  (ADR-0033, amendment 2026-11-10), and open problem 119 stays open.

**Measured** (open problem 143) on Windows in the optimized build, the
machine shared with other workers' builds, before the change in one run and
after it in two, the fastest of five and the median:

| | before | after |
| --- | --- | --- |
| In memory, two Storage nodes, 25 stops: the standby serving as the primary, from the stop's start, no node asking | 0.63 ms, 0.74 ms | 0.44 to 0.61 ms, 0.49 to 0.66 ms |
| the same, a node writing all along | 1.96 ms, 2.16 ms | 0.53 to 0.74 ms, 0.60 to 0.85 ms |
| that node's longest wait across the stop | 6.34 ms, 7.10 ms | 0.70 to 1.02 ms, 0.83 to 1.17 ms |
| Deployed-like, three Storage nodes on disk, four writers, six stops: the successor serving | 25.0 ms, 30.5 ms | 10.6 to 16.1 ms, 14.3 to 19.1 ms |
| the writers' longest wait across the stop | 28.1 ms, 32.8 ms | 13.3 to 18.7 ms, 17.8 to 20.1 ms |
| writes and waits refused across the six stops | 733 and 180 | none, both runs |
| one write, before the first stop | 2.74 ms | 2.27 to 2.53 ms |

The deployed-like figure is the root's timing program's
(`.src/test/measured/switchover.rs`): three Storage nodes, each its runtime
database in RocksDB and its administration and audit databases in SQLite on
disk, its data keys under the platform's key store (DPAPI on Windows), its
certificate kept across its restarts, four threads of a node writing a
kilobyte each all along and one waiting, over six stops in order of a
rolling restart, each Storage node restarted only once every other follows
ready and the writes have gone on. A technology depends on its parent,
never the reverse, so persist links no engine: its own timing program
measures the hand-over in memory, and is held there. In memory the node
writing all along now writes a hundred times after its standby follows
before the stop, as a deploy's restart of the next node takes its time;
stopped the moment its standby followed, as the program stopped until this
day, it waited 6.0 ms, its connections to the new standby being opened on a
thread of their own, which that stop races.

Where the deployed-like 11 to 17 ms go, read once by probes in the code,
since taken out: the drain, writes under way finishing with their syncs,
1.8 to 3.0 ms; the successor's syncs, 1.2 to 1.3 ms, and its epoch's
durable write, 1.7 to 2.1 ms; the third Storage node asked over a new
connection, a full handshake, 2.7 to 4.5 ms; the positions given up, 0.2
ms, or some 5 ms where SQLite's commit checkpointed its log; and the three
stores opened, each data key unwrapped by DPAPI, 1.4 to 2.9 ms. The syncs
are load; the handshake and the unwraps are not, and are recorded.

**What it costs.** One frame more each way at a hand-over, and two thread
wakes in turn more, which the timing program holds (four, where it held
two); a node keeps as many connections to each standby as it holds to the
primary, each one more idle connection the standby serves; a refused
`follow` from a certificate no Storage node presented when last asked has
the primary ask each Storage node listed again once. Three or more Storage
nodes sharing one certificate cannot be told apart, and none follows: each
needs its own, as every deployment template gives it; two sharing one still
can, the primary's own place set aside, as the root's service tests have
them.

**Not closed.** Open problems 119 (every new connection a full handshake),
120, 123 and 144 stay open; open problem 122, *a primary handing on a whole
copy* over its bound on Windows, still fails persist's timing program
there (1.65 ms).

Held by persist's `standby/tests/handover.rs` (one primary of the epoch
with the successor's disk held past the silence; a certificate no Storage
node listed presents refused; a stop an operation outlasts taking no write
and naming no successor; a write asked through the drain answered) and
`costs.rs` (a beat at once and the node told; one durable write; the
connections kept), run against the code before the change on Windows
(`cargo test -p xmip-core-persist --features test-support --lib`):

```text
test storage::standby::tests::handover::a_successor_keeping_its_epoch_past_the_silence_leaves_one_primary_of_the_epoch ... FAILED
two primaries of epoch 2: the primary Storage node, epoch 2, no standby following, 23 writes held / the primary Storage node, epoch 2, no standby following, 23 writes held
test storage::standby::tests::handover::only_a_storage_node_listed_follows_by_the_certificate_it_proves_and_its_place_is_its_own ... FAILED
refused in words
test storage::standby::tests::handover::a_stop_an_operation_outlasts_takes_no_write_after_it_and_names_no_successor ... FAILED
a write after the stop's bound was acknowledged, its successor named: the primary Storage node, epoch 1, no standby following, 9 writes held; stopped in order, handing over to 127.0.0.1:58369, which kept epoch 2
test storage::standby::tests::handover::a_write_asked_while_the_primary_drains_is_answered_by_its_successor ... FAILED
refused across the stop: Err(Unreachable { reason: "no Storage node answered: 127.0.0.1:58362: a standby Storage node, epoch 1, ready; 127.0.0.1:58355: the primary Storage node, epoch 1, …" })
test storage::standby::tests::costs::a_standby_following_an_idle_primary_on_is_handed_a_frame_at_once ... FAILED
handed nothing for a beat: a standby Storage node of the primary at 127.0.0.1:58359, epoch 1, ready, handed nothing yet, 8 writes held
test storage::standby::tests::costs::a_successor_syncs_each_database_once_and_makes_one_durable_write_before_it_serves ... FAILED
assertion `left == right` failed: durable writes but its epoch's
  left: 4
 right: 1
test storage::standby::tests::costs::a_node_keeps_as_many_connections_to_a_standby_as_it_holds_to_the_primary ... FAILED
1 connection(s) kept to the standby
```

The last, run again, passed once by chance with one writer, and holds
three writers since. After the change persist's 242 tests pass, the
standby tests five times over. The runtime's `tests/running/ready.rs` (a
publication of an earlier start never ready), against the code before
(`cargo test -p xmip-core-runtime --all-features --test running`):

```text
test ready::a_publication_of_an_earlier_start_never_says_the_node_is_ready ... FAILED
ready by a publication of an earlier start: "activated: serial 1795489177101439800 of save sha256:e3b0…, the first this node ran; the Xmip Storage its program opened, Streams in chunks of 62 KiB"
```

and the deploy's Pester tests (`test/MsdscEnvironment.Test.ps1`: the
Slice step leaving a restart, a certificate placed leaving one, the Service
step restarting once and waiting once, the package leaving `ready`).

## Amendment, 2026-11-28: the test cluster is the Reference Environment

The owner, 2026-11-28: *CRE should evolve for all tests* (ADR-0028,
amendment 2026-11-28). The test clusters of the amendment of 2026-10-03,
`test/cluster.xmip` and `test/other/cluster.xmip`, are deleted: every
language's one fixture — `configure::fixture::test_cluster`, .NET's
`TestCluster`, PowerShell's `Get-XmipTestCluster` — reads the Reference
Environment, named by the one rule, and a test of two clusters takes the
second's name from its fixture, derived from the first's, with no file kept
for it. No fixture reads `XMIP_TEST_CLUSTER`, which is gone: the roll's own
run file, written by `Start-XmipTest` from the Reference Environment and
`-Nodes`, `-NodeRole` and `-NodeCapability`, reaches the roll as
`XMIP_SYSTEM_TEST_CLUSTER_FILE`, and `-Cluster` is gone from every command.
The names the owner types stand in the Reference Environment, and a test
still finds a node by what it declares or by its place.

## Amendment, 2026-12-02: only a node is looked for among the Storage nodes listed, and asking them again is bounded

Open problem 160, found 2026-11-24 and wider 2026-11-28 from the outside
review checked against the code: refusing a `follow` whose certificate no
Storage node listed presented, the primary asked every one listed again, a
handshake with each, multiplying a caller's effort by their number; and the
Storage server asked whether the caller was listed (`listed_as`) before it
asked whether it was a node at all, so every refused `follow`, a person's
included, started that round, with no bound on how often. This amends the
amendment of 2026-11-24, *only a Storage node listed follows*, whose
admission is otherwise as it was.

1. **The node first.** Who a caller of the cluster is stays decided as it
   was: a certificate that does not reach the cluster's anchors is refused
   by the TLS handshake before a request is read, and one that does is a
   node's where it authenticates a server, a person's otherwise (ADR-0034;
   `tls::peer::authenticates_servers`). Only a caller of a node's standing
   is looked for among the Storage nodes listed
   (`persist`'s `storage/server/admitted.rs`, `storage_node`); a person's
   `follow` is refused in words saying it is no node, and has the primary
   ask nobody.
2. **Asked again at most once at a time, and once a silence.** A node
   whose leaf no Storage node presented when last asked has each asked
   again, as one renews its certificate: one round at a time, and none
   within `[tuning] storage_silence` of the last one's end, counted on the
   monotonic reading of the Clock the node was handed (ADR-0068,
   amendment 2026-11-15; `standby/proven.rs`, `AskedAgain`). The
   silence, because a primary
   asks every one listed what it is that often anyway and keeps the leaf
   each presents, so a round sooner would learn at most a silence earlier
   what that asking learns; it is a deployment's assumption already, set
   per cluster and per node, and no key is added. A `follow` refused
   meanwhile is refused in words as none of the Storage nodes listed,
   asking nobody.
3. **What it costs.** A caller that is no node costs a handshake and a
   refusal, never one with each Storage node listed; a node of another
   role asking to follow, however often, costs at most one round of them a
   silence, beside the primary's own. A Storage node listed whose
   certificate changed is admitted by the next round, a refusal's or its
   primary's own, so it may wait up to a silence more to follow, asking
   again each beat until then.

Shown by `xmip-core-persist`'s `storage/standby/tests/admitted.rs`, on a
primary served alone, promoted by hand and settling nothing, the third
Storage node listed a listener that counts each connection and closes it:
a certificate of another authority and a person's start no round, twenty
refused `follow`s from a node of another role start one, and the Storage
node listed found by it follows on, asking none; and by
`standby/proven.rs`'s own tests, on a stepped clock with no sleep: one
round at a time, none within the interval, one again once it passed or
the one under way ended, and one that panicked holding none back. The
file reads no `Instant`, held by `test/Clock.Test.ps1`.

**Provenance.** The finding, confirmed against the code; the owner,
2026-12-02: *Yes, go ahead*. The interval and the wording are the
assistant's, for the owner to overrule.
