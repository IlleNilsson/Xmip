# Xmip terminology

Xmip uses one term for one concept, in code, configuration, documentation and
diagnostics.

This is the only vocabulary. `doc/glossary.md` was empty and is deleted.
`doc/architecture/glossary.md` was 363 lines written under the Interchange
vocabulary that ADR-0013 replaced; everything in it that survives is below, and
the file is deleted. If a term is not here, it is not defined.

## Process terminology

The bare word **Process** is ambiguous in Xmip and should not be used alone
unless the surrounding context makes the meaning unavoidable.

| Term | Meaning |
| --- | --- |
| **System Process** | An operating system process managed by Windows, Linux, macOS, or another host operating system. |
| **Xmip Service** | The main service on each node, and a process: the master long-running service. One per node, started by the operating system. It reads the configuration, builds and validates the execution tree, then registers, starts and supervises the Xmip Host Services. It is never in the message path: no Stream, Message or Journey passes through it. Its executable is `xmip-service`: a Windows service, a systemd unit or a launchd daemon, which any of those stops by draining the node (ADR-0018, amendment 2026-09-28). Until Host Services run in processes of their own, it runs the in-process Host Service itself. |
| **Xmip Host Service** | Loaded according to configuration to carry out work on incoming, executing and outgoing payload; a process. A long-running service registered and started by the Xmip Service to host one or more Modules and, when required, execute Extensions. Many per node. It does the work — Receive Locations, Xmip Work Processes, Send Locations — and holds the claim on what it is working on. Its service name and description are generated from configuration when it is registered, so an operator reading the service list can tell what each one does. |
| **Xmip Host Subprocess** | For things we do not want to execute within an Xmip Host Service; a process. It spawns with a name of its parent's name, a dash and something readable but short (ADR-0053, amendment 2026-10-06). Nothing spawns one yet: [decided, not built](architecture/estate-map.md#host-subprocess). |
| **Xmip Work Process** | A process that does work the designer, developer or end user has defined, from Xmip configuration and artifacts: the integration process. Designed in VS Code in a design format — BPMN 2.0 by default — compiled at design time into a **Work Process unit**, and run a turn at a time from the Ledger (ADR-0066, amendment 2026-10-22). It may run in-process of an Xmip Host Service or an Xmip Host Subprocess. A node declares one as `[[work_processes]]`, naming its flow by `module` and `unit` (ADR-0018, amendment 2026-10-06). |
| **Design format** | How a Work Process is drawn and saved: a technology behind `process::DesignFormat` that reads a design and compiles it to the one Work Process program. BPMN 2.0 is the default — the owner, 2026-10-22: *It can not be the only choice, just the default one* — and the only one built; a design names its format, `bpmn` where it names none. Every format works offline: a remote reference is refused, never fetched. |
| **Work Process unit** | What a design compiles into: a library a node loads through the C ABI (`xmip_module.h` section 13), declared `capability = "work-process"`, `stages = ["process"]`, `offline = true`, carrying the compiled program and advancing an Instance one **turn** at a time. A unit written by hand implements `process::Flow` itself. |
| **Process Instance** | One run of a Work Process: its state in the Ledger's Process Instance table, whole, between turns, holding no thread while it waits for a Message of its key or a time. Messages of one key are handed to it in the order the Ledger wrote them (ADR-0066, amendment 2026-10-22). It keeps **values of its own** across every Message it takes — what its design declares, in BPMN 2.0 its data objects, as an orchestration keeps its variables — apart from the values read from the current Message, and its history of Messages. Every surface lists it as running, waiting, failed, dismissed or completed; a failed one is kept as it stood before the turn that failed it, for an operator's Retry or Dismiss of that Message (ADR-0066, amendment 2026-11-25). |
| **Correlation** | What work is spread over, declared once for the cluster, `[[correlations]]`: its `keys` — `receive-location`, `receive-port`, `work-process`, `send-port-group`, `send-port`, `journey:origin`, `journey:subscription`, `journey:previous`, or a Message Context value, promoted properties among them — and its `on_failure`, `block` by default or `skip`. Named at a point — a Receive Location, a Receive Port, a Work Process, a Send Port Group, a Send Port, a Send Location — by `correlation`; a Send Port Group's holds its key for a delivery until every member has succeeded or failed, and by a Work Process's start or receive step to take Messages of one key to one Instance. The owner, 2026-10-22: *Equal values in a correlation set (aka hashtable) go in the same queue, different values go parallel depending on the value in the correlation set*; BizTalk's correlation type and set (ADR-0024 and ADR-0066, amendments 2026-10-22 and 2026-10-27). |
| **Sequence** | The one mechanism that lets work through a point one at a time per key: a queue in the Ledger per point and key, named by the point and the key's values in full. Work there goes on only while it holds the first place; the rest waits in the Ledger, holding no thread. A Receive Location's and a Receive Port's sequence holds a Stream end to end, until the last Journey born from it ends; by default every Receive Location has its own, one Stream at a time — the owner, 2026-10-22: *Default one stream, message, journey at a time* (`runtime-model.md` section 3, *Sequences*). It replaces the Sequential Send Port and its `order_key`. |
| **Batch**, **Debatch** | Two Work Process acts. A Batch collects Messages of one key until it has as many as it says or its time is due, and makes them one Message whose Sections are theirs, in the order received; a Debatch splits a Message into parts by a splitting unit and publishes each back through routing. Each makes a new Message generation (`MessageCreationSource::Batch`, `Debatch`). Splitting a Stream as it is received runs the same splitting implementation (ADR-0066, amendment 2026-10-22). |
| **Internal tests** | The code's own tests: cargo's, Pester's and .NET's, which every landing runs. They prove a crate, a cmdlet or a project and never run a cluster. One of Xmip's two kinds of test, beside the System Tests and the Systems Tests (the owner, 2026-11-23: *We can have internal tests and System Tests*; ADR-0028, amendment 2026-11-23). Two suites run them by hand: `Core.Estate`, the root's Pester files, and `Core.Internal`, the modules `-Test` names as a landing verifies each; either runs on another computer by `-ComputerName` (ADR-0028, amendment 2026-11-23, the second). |
| **Xmip System Tests** | The tests of Xmip's internals, the suite `Core.System`: the Reference Environment's node plan with every transport and every content contract driven through it continuously — Receive Locations fed, Send Locations watched, a verdict per pair published as health. Where a transport or contract is proven, and the source of real measurement; the demo runs them. They run as processes on one computer, every node a System Process there, `Start-XmipTest -Process` (`-Proc`), what runs where no switch is given; on the virtual machines of an environment deployed beforehand from the file's `[environment]` table, `-VirtualMachine` (`-VM`), every node a real node; or in a Linux container for every node and far end the run makes, `-Container` (`-C`), every node a real node too. No name is resolved any way. The owner, 2026-11-25: *System Tests tests the internals*. In prose the name is plural; in code singular, `xmip-system-test` and `*-XmipSystemTest*`. ADR-0028. |
| **Xmip Systems Tests** | The tests of how nodes interact, the suite `Core.Systems`: the same Reference Environment, the same rig and the same far ends, as processes on one computer, `-Process`, on the virtual machines of the deployed environment, `-VirtualMachine`, which then gives the run its node list and its operator certificate, or in containers the run makes, `-Container`. Started by its name alone. The owner, 2026-11-25: *Systems Tests tests how nodes interact*, and *The System Tests and Systems Tests are different*. ADR-0028. |
| **Integration** | One forward path: a Receive Location, its Receive Port, a Publication, a Subscription, an Xmip Work Process where the route has one — one that publishes hands its Message on to the next Subscription, still forward — a Send Port or Send Port Group, and a Send Location. It never runs backwards. A replay re-enters it forward, a new Journey with lineage to its source: at a Receive Location event or a Journey's start, at the Receive Port or its Publication, from the Dead Message Queue by re-publishing, and a stopped Journey by resuming from its last checkpoint (*Dead Message Queue* below; `architecture/runtime-model.md` section 14). It is the unit that works or not: the owner, 2026-11-11, *There is no such thing as a working installation. There is only working integrations, hence a gap is a gap, report it*; the Dependency Quest reports each gap (ADR-0072, amendment 2026-11-11). It is to replace the Xmip Application group (ADR-0064, amendment 2026-11-11, with its drawing, `architecture/integration-path.svg`): decided, not built (open problem 64). |
| **Xmip Application** | A group a developer designs: its routes, and later its transforms and Xmip Work Processes, drawn once in VS Code and kept as text in the repository, the `[[xmip_applications]]` section of `cluster.xmip`. A node's configuration binds it — which Application runs there, with which addresses and secrets. Named by the owner, 2026-09-26, BizTalk's word; ADR-0064. To be replaced by the **Integration** (ADR-0064, amendment 2026-11-11), and until that is built still what the code reads. |
| **Binding** | What a node's configuration says about an Xmip Application it runs: that it runs it, and the environment's side of it — addresses, secrets, which node takes which Receive and Send Location, and which nodes run each Work Process (ADR-0056, amendment 2026-11-13). The design is the Application's; the binding is the node's. ADR-0064. Whether a binding names integrations or their Locations once the integration replaces the Application is the owner's to choose (ADR-0064, amendment 2026-11-11). |
| **Transform** | What turns one Message's content into another's. Designed in VS Code, compiled at design time into a native module (ADR-0066). |
| **Floating Predictable Designer** | How a developer designs in VS Code: a designer that floats where the developer works, beside the sample or along the path, never in a dialog or a page of its own, and is predictable, offering at each place only what fits what comes before it, each gesture the design's text at once. *Sort out* and *Put together* are done in one; there is no Wizard. Said FPD; written out in Xmip's documents (the owner, 2026-12-05: *I hate, strong word, wizard. I prefer Floating Predictable Designers*; ADR-0064, amendments 2026-12-04 and 2026-12-05). |
| **Expression** | One line of Xmip's own expression language, shaped like SQL's WHERE clause: `MessageType = 'Order' and not Amount > 1000`. A Subscription's filter is one, and so are an Xmip Work Process's decisions and the values it keeps; a Transform's conditions will be. Compiled once into a tree and decided in three truths — true, false and *unknown*, where a value that is not there is unknown with its reason, never a silent false. A capability of its own, `xmip-core-expression`, which routing forming a Subscription uses directly and which uses path, never the other way (ADR-0066, amendment 2026-11-28); not a Path, which addresses a value in content. ADR-0066. |
| **Subscription** | What picks a published Message up — a Message, never a Journey — by its context values, its Receive Location, its Receive Port, its promoted properties and its other Message values, and takes it to an Xmip Work Process, a Send Port or a Send Port Group, a Journey its metadata on the way (ADR-0013, amendment 2026-10-29): a filter and a destination, drawn in an Xmip Application and bound by a node's configuration, and added and removed in that TOML and nowhere else (ADR-0013, ADR-0064). An operator lists them and pauses or resumes one — never removes one — in the Subscriptions view, `xmip subscriptions` and `Get-XmipSubscription`; a paused one holds what it matches in the Ledger, and a resume picks it up oldest first (ADR-0013, amendments 2026-09-30 and 2026-10-01). It is not an **Event subscription**. |
| **Event subscription** | A Party's standing request to be told what Xmip did: a filter over Event types, outcomes, a scope and a Party, held with a bounded queue in the hub of the process that took it, and never persisted (ADR-0065). An operator lists them, and pauses, resumes and removes one, in the Event subscriptions view, `xmip event-subscriptions` and `Get-XmipEventSubscription` (amendments 2026-09-29 and 2026-09-30); on the GUI's bar the view is named Ev Sub, the whole name its tooltip (the owner, 2026-12-05). It is not a **Subscription**, which picks a published Message up by its context values; where either could be meant, say Event subscription. |

Every System Process and every service Xmip owns is named `xmip-<what>` —
`xmip`, `xmip-gui-web`, `xmip-system-test-<cluster>-node-<node>` — and declares its name,
its location and its purpose, test or runtime, so that one line finds them
all and one line stops them all (ADR-0053). Where there are many of a kind,
`<what>` says which: a System Tests process carries its suite, its cluster and
what it is, so a list of twenty reads as a tree (amendment 2026-09-20).

When a person writes or says **Process** without qualification and the meaning
is not clear, the correct response is to ask whether they mean **System
Process**, an **Xmip Host Service** or an **Xmip Work Process**.

## Compiled units, their stages, and what Xmip does not call a Pipeline

What a developer designs beyond a route is compiled, and the configuration
refers to it (ADR-0066, amendment 2026-10-22; the owner: *They are compiled
units. They just have to be referred to in the VS Code extension, ending up
in the TOML configuration.*).

| Term | Meaning |
| --- | --- |
| **Compiled unit** | A function a Module provides, declared in its manifest, `[[modules.manifest.units]]`: its name, its capability — prepare, promote, demote, transform, work-process or validate — the stages it serves, that it works offline, and the settings a call to it gives. Called, it is handed the stage it is called at. |
| **Promote unit** | A compiled unit of the capability `promote` in a Module's own library: values read out of a Message's content into its context, at receive alone, through the table `xmip_module.h` section 14 declares. A library holds one, its descriptor's module `promote` and its standard the unit's name; opened once for each step entry with its settings, then called per Message. Written in Rust, or in C# over `Xmip.Module` and published with NativeAOT (ADR-0075). The standard unit Promote is the built-in module `xmip`'s. |
| **Step entry** | A call to a compiled unit with its arguments: an entry of `[[preparation_steps]]`, `[[promotions]]`, `[[demotions]]` or `[[transformations]]`, naming its module, its unit and its settings. A Receive or Send Port or Location attaches entries by name. |
| **Receive Preparation**, **Process Preparation**, **Send Preparation** | A prepare unit called at the receive, process or send stage. One unit may serve several, *just an enum away what it does in what situation* (the owner, 2026-10-22): decompress on receive, compress on send. Only a prepare unit is a Preparation; *A transformation is not a prepare, just so we are clear.* |
| **Debatching** | Splitting one Message into a Message per record. On receive — a `debatch` unit attached by `debatch = "<entry>"`, after Prepare and Message creation, before the Contract — and in an Xmip Work Process. All or nothing (the owner, 2026-10-27: *If one fails, they all fail*): each record written as soon as it is complete, routed only once every record is split and validated, in its inbound order, then a Journey of its own carrying the values that keep the records together (ADR-0031, amendment 2026-10-27). One splitting implementation, called from both (the owner, 2026-10-22: *can we go with both?*), `xmip-core-runtime`'s `split`. Built in a Work Process; the receive's is decided, not built (open problem 47). |
| **Batching** | Gathering Messages into one, in an Xmip Work Process alone (the owner, 2026-10-22: *It is not stream friendly.*). Built (open problem 47). |
| **Standard unit** | A compiled unit of the module built in, `xmip`, there out of the box at receive, at process and at send: Compression, CharacterEncoding, TransferEncoding, TextNormalization, Encryption and Signature (prepare); Validate; Promote; Demote; Convert, Stylesheet and Script (transform); Debatch (debatch, declared and not built). Named as any module's unit is, `module = "xmip"`, and no `[[modules]]` entry declares the module (ADR-0066, amendment 2026-10-22). |
| **Engine** | A technology a standard unit chooses among by its `engine` setting, the end user's choice (the owner, 2026-10-22: *let the end user choose*): an XSLT engine for Stylesheet, none linked yet; an OpenPGP engine for Encryption and Signature, `rpgp` the first. Each declares what it implements, so a step asking for more is refused when it is opened. |
| **Works offline** | What a dependency, a standard, a technology or a compiled unit must be to be used at all: holding no code that can reach a network, whatever its settings. A manifest says it, `offline = true`, of its module and of each unit; a module is updated only on the end user's request, after a review (ADR-0045, amendment 2026-10-22). |

**Pipeline** is BizTalk's word and not Xmip's: its stages are Xmip's steps
on the Port and the Location (ADR-0031, amendment 2026-10-22). Decode and
Encode are a Preparation and message security; Disassemble and Assemble the
Contract with its deserialization or serialization; Validate is
validation; Resolve Party is ADR-0019's identity steps; Pre-assemble is
Transform and Demote on send.

## Roll and Role

Two words, one letter apart, both chosen. The owner read one for the other on
2026-09-20, which is the evidence that this section was owed: **role** is a
type in the code and **roll** had never been written down here at all.

| Term | Meaning |
| --- | --- |
| **Roll** | One continuous run of a test suite. The System Tests roll: they drive their tests round after round and do not stop until they are told to or their duration runs out. `Start-XmipTest` starts a roll, `Stop-XmipTest` ends one, and `xmip-system-test-roll` is the System Process it runs as. A roll runs exactly one cluster (ADR-0028), and the cluster is a process the roll spawns, not the roll itself (ADR-0052, amendment 2026-09-19). A cluster rolls once on a computer: a second roll of a cluster already rolling or building there is REFUSED, since its nodes' local endpoints would collide (ADR-0028, amendment 2026-11-28). |
| **Simulated node** | A node of a System Tests run that the run spawned: a System Process on the computer the run is on, `xmip-system-test-<cluster>-node-<node>`, which emulates the node over a directory the run's nodes share. Every node of a run on one computer is one. Its name is the cluster file's, the same a real node of that name has (ADR-0028, amendment 2026-10-21). |
| **Real node** | A node of a System Tests or Systems Tests run on a virtual machine of its own, `-VirtualMachine`: `xmip-service` installed and started there by an environment template (`deploy/dsc`), never by the run. Every node of such a run is one: it answers over its operate listener as that node, or the run is REFUSED before it starts; the run never spawns, configures or stops it, reads what it publishes, and says in `[run] real` which nodes are real (ADR-0028, amendments 2026-10-21 and 2026-11-25). |
| **Test level** | Where a test's nodes run: level 1 one computer, `-Process`, the System Tests' and the Systems Tests' nodes processes of `xmip-service` on loopback where the run builds it and simulated where not, and the estate's tests (ADR-0028, amendment 2026-10-22); level 2 the Reference Environment's nodes on virtual machines of their own, `-VirtualMachine`, an environment template's, the same scenarios with real nodes (ADR-0028, amendment 2026-11-25); level 3 an end user's own environment (the owner, 2026-10-19). A level is never a *circumstance*: that word is implied identity's (ADR-0050), what a drop folder's path says of a file. |
| **Reference Environment** | Xmip's one definition of an environment: the cluster file the System Tests and the Systems Tests use, `test/core/system-test/configuration/Xmip-reference-environment.xmip`, with its nodes, their roles, its Parties and its Xmip Applications, and in its environment table the far ends, the machines and the network they run on, drawn in the Reference Environment deck (`asset/brand/presentation/Xmip-reference-environment.pptx`). The System Tests, the Systems Tests and the demo run it, as processes on one computer (`-Process`), on the virtual machines an environment template deployed from it (`-VirtualMachine`) or in containers (`-Container`); an end user's own environment, test level 3, is measured against it. Every node in it is optional, and one node with all roles is the smallest Xmip. It declares its short name, `[service] short_name`, and no `cluster_name`, so its short name is its cluster's name everywhere — the scope root `xmip:///<cluster>`, the run's own cluster file `<Path>/<cluster>.xmip`, the snapshot `<cluster>-snapshot.xmip`, each local endpoint `xmip-<cluster>-<node>`, each process `xmip-system-test-<cluster>-node-<node>`, `.local-work/deploy/<cluster>` and the network `Xmip-<cluster>` — and every surface shows it, each surface's tooltip carrying the rest (ADR-0028, amendment 2026-11-28). It is every test's cluster: Rust's `configure::fixture::test_cluster`, .NET's `TestCluster.Read` and PowerShell's `Get-XmipTestCluster` read it, a test of two clusters takes the second's name from its fixture, and it grows whenever a test needs something it lacks. Named by the owner, 2026-11-26: *Yes, go with the reference environment* (ADR-0028, amendment 2026-11-26). Never the *test estate* or an *Estate Cluster*: the estate is the repositories. |
| **Environment template** | A desired-state template that creates an Xmip environment, never a lab: the machines (`deploy/dsc/msdsc/hyperv` and `libvirt`) and what runs inside them (`deploy/dsc/msdsc/environment`), and the same set in Ansible, `deploy/dsc/ansible`, each for Windows and Linux alike (ADR-0015, amendments 2026-10-09, 2026-10-21 and 2026-11-11). Which node runs on which machine is the cluster file's own `[environment]` table, the **environment table**, which slicing gives no node: the network, the domain, every machine's defaults, the machines that differ or run no node, and the far ends, which `Deploy-XmipEnvironment -Path <cluster file>` reads, the environment named for the cluster that file declares, the technology, msdsc or ansible, and the hypervisor its parameters, msdsc and the host's kind where left out (`deploy/dsc/README.md`); the environment keeps the technology that made it and refuses the other (ADR-0015, amendment 2026-11-25). |
| **Role** | What something is permitted or expected to be. A Node has `NodeRole`, eight of them: Receiving, Processing and Sending serve one stage of the message path each; Executing is their sum, all three in one process, the low-latency role; Operational changes runtime state, Monitoring reads it, Development is the System Tests'; Storage is Xmip Storage, the doorway every other node calls for all storage (ADR-0056, amendments 2026-10-01). A node declares its roles and never has one read from its name. An operator has a role at a surface: Observer, Operator, Developer (ADR-0009). Neither has anything to do with a roll. Executor, Reader and Writer were `deployment-model.md`'s names for node roles until 2026-10-01 and are not words any more. |

A node's **capability** is what it declares in ADR-0056's terms — its roles,
which say the stages of the message path it serves, and its Node
capabilities — published at `<node>/capability` and never read from its
name. A **stage** (receive, process, send) is where a Message is on its path
and a segment of a scope; a node does not declare a stage, its roles serve
them.

A **Node capability** is a word naming what a node's environment gives it:
a firewall opening, software installed, a system it reaches —
`firewall-party-e`, `order-approval-module`. A node's roles are Xmip's; its
Node capabilities are named by whoever runs it, declared under its own
`[nodes.<name>] capabilities` in the cluster's file, lowercase letters,
digits and hyphens. Xmip reads no meaning from one and only matches it,
with one exception it asks after itself: **online**, a route to the
internet (ADR-0045); a node declaring nothing is offline. The precedent is
Azure Pipelines' agent capabilities and the demands a job makes of them,
Kubernetes' node labels and the selectors a workload places itself by, and
BizTalk's Hosts, the server groups a handler or an orchestration is bound to
(ADR-0056, amendment 2026-11-24: *Node capabilities is better*). Never a
*user capability*.

A **requirement** is what a piece of work needs of the node that takes it,
in the same terms: the stage it needs served — a Receive Location the
receive stage, a Send Port the send stage — and the Node capabilities its
`requires` names, `online` among them where it reaches off the machine
(`node::Requirement`). **Placement** is the match: among the nodes whose
capability satisfies the requirement, in the cluster's file's order, the
next in turn takes the work, and where none does it is refused, naming the
requirement and every node considered (`cluster::place`). Placement never
reads a node's name, and a Subscription filters on what a Message holds,
never on a node. The **Rotation** is the one turn
every round robin of the cluster takes, Xmip Storage's over the Storage
nodes and placement's (`cluster::Rotation`). A **member** is a node of the
cluster as the others reach it — its node, its sync and operate addresses,
what it declares — and the **membership** is the cluster's record of them,
kept in Xmip Storage (`cluster::Member`, `cluster::Membership`; ADR-0056
and ADR-0058, amendments 2026-11-13): the administration database's
`membership` table, a row each node writes as it starts and again as it
stops in order, saying the save it runs too, kept, never deleted.

A node declaring the monitoring role **gathers** its cluster's view: it
follows each member as a surface would and assembles every member's
records, each one's `<node>/reached`, the cluster's rollup and its drawing,
at the cluster's scope, its source saying the cluster, the node that
gathered it and how many of its nodes it reached (`plane::gather`,
`xmip_remote_cluster_v1`). A surface reaching that node follows this
**gathered view** and answers for the whole cluster; reaching any other, that
node's own publication. The node's answer decides, never its name (ADR-0052,
amendment 2026-11-13).

## Target and Site

Two words for what a deployment's program is built with, each a TOML file
under `deploy/` (ADR-0015, amendment 2026-10-01). A node's roles are the
Role row above, and its technologies are its user's choice (amendment
2026-10-19).

| Term | Meaning |
| --- | --- |
| **Target** | What a node's program runs on: `device` (a microcontroller, no_std), `edge` (a Raspberry Pi, industrial PC or gateway), `computer` (a person's own machine), `server` (an on-premises service) or `hosted` (a virtual machine or container at a hosting provider). A target says whether a build can be an embedded Storage node — RocksDB and SQLite, never one for the other (ADR-0015, amendment 2026-10-01) — which key store it carries, and what it refuses, each with its reason; a role or technology needing what it refuses is refused. A cluster and a hybrid are arrangements of nodes on targets, not targets. `deploy/profile/target`. |
| **Site** | One deployment's choice of a target, its node roles and its technologies, by repository name, `deploy/site/<name>.xmip`, and so what its `xmip-service` is built with: `Build-XmipService -Site <name>`. The build sets what is possible; the node's TOML picks from it at run time. |

## PowerShell

Two names one letter apart, for two different products:

| Term | Meaning |
| --- | --- |
| **Windows PowerShell** | A proper noun: version 5.1, on .NET Framework, shipped with Windows and not updated. Xmip does not run on it. |
| **PowerShell** | Version 7 and later, Core edition, cross-platform, installed and updated separately. What Xmip requires. |
| **PowerShell on Windows** | PowerShell 7 running on a Windows machine. A deployment, not a product. |

"Windows PowerShell users" and "PowerShell users on Windows" are different
populations, and the second is much larger and updates much faster. Say which
you mean. `#requires -PSEdition Core` is the line between them, and it is
enforced rather than advised — ADR-0021.

## Definition and Instance

| Term | Meaning |
| --- | --- |
| **Definition** | A named Xmip configuration object declared in TOML. It declares what may exist and how it is configured. A Definition describes what a node may handle; it does not process a message by itself. |
| **Instance** | The runtime execution of a Definition, created when the runtime uses that Definition to handle a specific Message, Stream, action or execution scope. An Instance is auditable, and traceable and trackable according to policy. |

Definition means configured in TOML. Instance means running, or previously run.
The pairing is mechanical and the names are formed the same way every time:

```text
ReceivePortDefinition        -> ReceivePortInstance
ReceiveLocationDefinition    -> ReceiveLocationInstance
SubscriptionDefinition       -> SubscriptionInstance
ProcessDefinition            -> ProcessInstance
SendPortDefinition           -> SendPortInstance
SendLocationDefinition       -> SendLocationInstance
ContractDefinition           -> (evaluated, not instantiated)
```

A Definition may declare a name, kind-specific configuration, a Handler
reference and Handler configuration where applicable, runtime-affecting
configuration values, contracts or contract references, security requirements,
and tracing and tracking settings.

Runtime persistence records Instance state, outcome, failure, retry and
recovery information. Configuration declares what may exist; persistence
records what did happen.

## Module, Handler and Extension

A **Module** is compiled code loaded during Xmip Host Service startup according
to configuration, ABI-verified per ADR-0012. A Module may declare Handlers and
Extensions.

A **Handler** is a technology-specific trait implemented by a Module, called by
the runtime through a stable boundary. HTTP, FTP, SFTP, Kafka, File, CANBUS,
FHIR and HL7 are Handlers.

An **Extension** is a utility capability declared by a Module and executed when
an artifact references it. Extensions are verified during startup but not
loaded, unless Xmip later defines a preloading policy. Rust, .NET, Bash and
company-specific utilities are Extensions; another runtime is hosted in an Xmip
process only when configuration invites it (ADR-0018, amendment 2026-10-05).

The distinction is purpose, not mechanism:

| | Handler | Extension |
| --- | --- | --- |
| Purpose | technology | utility |
| Binds Xmip to | communication, protocol, format, transport | reusable executable capability |
| Loaded | at startup | on reference |

`handler` is **not** a repository-name segment — ADR-0011 retired it there, and
`xmip-core-transport-ftp` is the repository that ships the FTP Handler. Handler
remains correct as the name of the runtime role. The two rules are not in
conflict and are frequently misread as if they were.

A Module may provide Transport Handler, Content Handler, Logic Handler, Store
Provider or Management Module capabilities.

## Identity, Party and direction

A **Party** is an actor Xmip recognizes, per ADR-0007 and ADR-0008. It holds
the identities it is recognized by and the identities Xmip presents when
reaching it. One registry, both directions, configured as `[[parties]]`,
each an `id` written once with it, a `name` and its `identities`, each
identity its mechanism, its purpose — `receive` or `send` — and its value
(ADR-0031, amendment 2026-10-01; read since 2026-10-13; ADR-0019,
amendment 2026-10-20). The Topology draws a Party on
each side it is on: left of the nodes whose receive stages it sends into,
right of the nodes whose send stages deliver to it (ADR-0052, amendment
2026-09-29).

How two of a cluster's nodes are related is a **relation**, by the roles
each declares and the order of `[storage] nodes`, never by a name: *writes
into*, *hands work to*, *copies to*, *operates*, *monitors*, *operates and
monitors* (ADR-0052 and ADR-0056, amendments 2026-11-13). A node's
**purpose** is what its roles are for, each said with its meaning
(`node::NodeRole::purpose`), shown on hover over it on every surface.

Another system or organization that sends to or receives from Xmip is a
**Party**, plural **Parties**, and the estate has no other word for it. The
owner, 2026-09-29: *Partner is the wrong word. It is Party, plural Parties.*

| Term | Meaning |
| --- | --- |
| **Transport identity** | Who opened the connection. Read before Message creation. Mandatory. |
| **Message identity** | On whose behalf the content was produced. Requires the Message to exist. Optional, and absent for most representations. |
| **Implied identity** | An identity nothing presented, evidenced by circumstance — path, permissions, source address. Still authenticated, against that evidence. A drop folder's circumstance is the whole path of each file dropped, never the folder (the owner, 2026-10-21; ADR-0019). |
| **Alignment** | Whether the two identities must resolve to the same Party. `none`, `relaxed` or `strict`, per Receive Location. |

A **Receive Location** declares a closed set of mechanisms and Parties it
accepts; anything else is refused at authentication rather than attempted. A
**Send Location** presents a configured identity, inherited up through Send
Port and Send Port Group to the Sending Process where it is not set.

On receive Xmip is the server and the counterparty is the producer. On send
Xmip is the client and the counterparty is the consumer. The two never infer
from each other: ADR-0006 for send, ADR-0019 for receive and for everything
both share.

Authentication always precedes authorization. **Anonymous is an authenticated
outcome, not a skipped gate** — the claim is "nobody", it is verified as such,
and authorization then decides whether nobody may post here.

A certificate is **used** the same way everywhere and **provisioned** from a
source a node's configuration names (ADR-0034; ADR-0033, amendment
2026-10-13):

| Term | Meaning |
| --- | --- |
| **Purpose** | What a certificate is for: `receive`, what a Party reaches, server authentication alone; `node`, between nodes, server and client authentication; `operator`, a person's surface reaching a node's operate listener, client authentication alone, its subject the person (ADR-0034, amendment 2026-10-15). |
| **Operator certificate** | A person's certificate, purpose `operator`: the surface makes its own key and a request naming the person, and the cluster authority signs it after an approval out of band. The caller it proves is `CN=<person>`. Never obtained by a node. |
| **Source** | Where a purpose's certificate comes from: an ACME directory, the cluster's authority, the node itself (self-signed), or an operator's files. A technology of `xmip-core-provision`; none is a default. |
| **Provisioner** | One purpose's certificate kept in its place and obtained again at two thirds of the life it was issued with. |
| **Cluster authority** | The cluster's own certificate authority (`internal-ca`), whose certificate every node holds as its anchor; it issues node certificates, answers ACME — the premises' own ACME service, with renewal information and revocation, for Xmip's nodes and any third party's client — and signs an operator certificate's request and a carried request. Every node certificate comes from it; Let's Encrypt serves the public server side alone (ADR-0034, amendment 2026-10-22). |
| **Register** | What the cluster authority keeps beside its key: every certificate it signed, each revocation and the revocation list it publishes at the plain-HTTP address its certificates name. Inspected, revoked from, exported and backed up from every surface. |
| **Renewal due** | A certificate two thirds through its life: when a provisioner obtains again, the window ACME Renewal Information (RFC 9773) opens, and what a node's health says at `<node>/certificate/<use>`, Stressed, so an air-gapped node's operator makes the next request. |
| **Carried request** | A node's certificate request written to a file where no network reaches the cluster authority, carried to it and signed there, the chain carried back and imported on the node; each step checks the file it is given and is audited. |
| **Local endpoint** | A node's operate listener on its own machine — a named pipe on Windows, a Unix domain socket elsewhere — and the one way a surface on that machine reaches the node. Its caller is **proven by the operating system**: the account the connecting process runs as, lent for identification alone on Windows, the kernel's word on the peer on Unix, verified as `peer-credentials` by the authentication gate (ADR-0009, amendment 2026-11-01); only the node's account, the machine's administrators and whom `[operate] admit` names may open it, on Unix a socket `0660` of `[operate] group` where `admit` names anyone (ADR-0014, amendment 2026-10-21). Not **loopback**: a tcp connection over loopback proves where a caller is, not who, and presents a certificate like any other (ADR-0009, amendment 2026-10-21). |
| **Relay** | An identity a node's `[operate] relay` names — a web host's account, or its certificate's subject — that may act on the node for a caller it serves: it hands the node the caller's **possession proof** (`Vouch`), the node verifies it and answers a handle of its own, and every act for that caller is the caller's, admitted by the role the node's `[operate]` lists the caller's own certificate with and audited `through` the relay. Relaying grants no act of its own (ADR-0009, the second amendment of 2026-11-01, and the amendment of 2026-11-02). |
| **Door** | The node an operator's surface reaches with an act: it admits the caller by the caller's own role and writes the act to Xmip Storage, asked of the node that owns what it acts on, whose **act watch** takes it, judges the caller again by its own lists and decides it once — *taken*, *refused* or *failed* — or the door answers ***asked*** where that node did not take it within `[tuning] operate_act`. A door carries an act to a node outside its own process only where it declares the operational role (ADR-0014 and ADR-0009, amendments 2026-11-13). |
| **Possession proof** | What a relay hands a node to show its browser held its key (ADR-0009, amendment 2026-11-02): the browser's handshake with the relay's listener, recorded, whose `ServerHello` random is bound to a fresh nonce the node issued that relay (`Nonces`), and whose client CertificateVerify the node verifies with the browser's certificate's key before it vouches. TLS 1.3 and 1.2 alike; a resumed session proves nothing, so the relay resumes none. |
| **Secret** | The proof a Location presents to the party it connects to — a `password`, a `key` (an SSH private key) or a `certificate` with its private key — named on the Location, `secret = "<name>"`, and never in configuration: kept in the Xmip Administration Database, a table of its own, its value sealed by Xmip whatever store keeps it, set with `Set-XmipSecret`, `xmip secret` or the GUI's Secrets view and never read back out (ADR-0019, amendment 2026-10-29; ADR-0014, amendment 2026-10-30). The common word for it; not "credential". |

## Arrival and Departure

**Arrivals are handled by Receive Locations. Departures are handled by Send
Locations.** The words are chosen to read as one board: an operator watching an
estate is watching things come in and things go out, and the two halves are
deliberately symmetric so that neither needs its own vocabulary.

A Stream **arrives** three ways:

| | |
| --- | --- |
| **Pushed** | something connects and sends it. HTTP, SOAP, gRPC, AS2, MLLP. |
| **Detected** | Xmip is watching and it appears. A folder, a queue, a table, an inbox. |
| **Scheduled** | a timer fires and Xmip goes and fetches it. Xmip is the client. |

A Message **departs** three ways, and they are not the same three:

| | |
| --- | --- |
| **Pushed** | Xmip connects and sends it. |
| **Collected** | Xmip holds it and something comes and gets it. |
| **Scheduled** | a timer fires and Xmip sends what has accumulated. |

**A Stream can arrive by being detected; a Message cannot depart by being
detected**, because nothing outside Xmip is watching on Xmip's behalf. What
replaces it is collection — and the difference matters operationally, not just
grammatically. A pushed departure fails at Xmip and is Xmip's to retry; a
collected one waits, and its failure mode is nobody turning up. Reported as one
number, an unreachable Party and an idle one look identical.

Between the two sits the **Ledger**, which holds every Stream, Message and
Journey until *every* departure is settled. The owner, 2026-10-30: *The
Ledger is the evidence of messages being traveled by a Journey*, and *I can
travel, a journey is recorded*: the Message travels, each one's travel
recorded as its Journey. A Message with two destinations reached and one
awaiting collection has an unfinished Journey, and the Ledger is the only
place that state can live without lying about it in one direction or the
other. What the Ledger holds is **durable** once it is on disk: a sender is
acknowledged, and a far end sees a Message, only then (ADR-0018, amendment
2026-10-20).

A Receive Location whose far end tells it of a change — a drop directory the
operating system watches — rests until told, and its **recovery sweep**
(`[tuning] receive_sweep`) lists what no word announced; one nothing tells
**polls** at its poll interval (ADR-0024, amendment 2026-10-20).

How a Stream arrived is separate from how its identity was established — see
*Identity, Party and direction* above, and ADR-0019 clause 8.

## Message and Section

A **Message** is a processing unit over immutable content. It has a message id, metadata,
and one or more Sections.

A **Section** is a stream contained within a Message, with a section id,
metadata and a stream reference. Sections may reuse stream references when the
content is unchanged.

A **large Message** is one over its node's ceiling (`[tuning]
whole_chunks`, the most of one Message a step may hold whole). Only a
Receive Location, Receive Port or Send Port that says so takes one
(`allow_large_message`): it streams it a chunk at a time, never whole, in
the node's large lane, and routes it on what it carries beside its content.
A large Message nothing takes is a Dead Message saying why (ADR-0018,
amendment 2026-12-03; `architecture/runtime-model.md` section 3).

A **Journey** is metadata on a Message: the record of its travel to one
Subscription. The owner, 2026-10-30: *Stream first, goes into a message,
handled by a journey.* The Stream comes first and goes into a Message; the
Message is handled by its Journey through Xmip, which records the travel,
never traveling itself; the Journey ends when the Message is sent out as a
Stream (ADR-0013, amendment 2026-10-29). The owner, the same day: *the message is
centric, journey is a support for the message*. Once a Message is altered by
Prepare, Transform or Assign, that is recorded in its Journey (the owner,
2026-10-30).

**The content is immutable; the Message's context grows.** Three things
happen to a Message, and only two of them make a new one:

| | What changes | Message id | Generation |
| --- | --- | --- | --- |
| **Enrichment** | context only: the identities settled at arrival, promoted properties, validation results, execution history | the same: the Message is rebuilt under its identifiers, never edited in place | the same |
| **Assignment** | context: values set from a literal or another value | new, from a previous or a created Message | next; the Sections are shared |
| **Transformation** | content: a new Stream | new, from a previous or a created Message | next |

The owner, 2026-10-22: *Transformation and Assignment wherever they
occur, create a new message from a previous or created message* — the
source may be a Message a Work Process constructed itself. And: *Assignments
are not configured, they are done by primarily Work Processes*: no key of
the configuration names one; a Work Process's compiled code assigns through
the assign capability.

So "immutable" means the Streams a Message's Sections reference never change,
and a recorded generation is never rewritten — not that nothing is ever
added to what Xmip knows about it (`xmip-core-message`: *The Stream is
immutable. The Message is not.*). Every generation is kept. **Routing alone
does not create a new Message**, and promotion for routing is held beside
the Message rather than in it. Enrichment at arrival is
[built, in the assembled service](architecture/estate-map.md#arrival); Assignment
belongs to an Xmip Work Process and Transformation to the steps of a Port or
Location, both [decided, not built](architecture/estate-map.md#artifact-steps).

## Audit and Failure Persistence

**Audit** is the persistent accountability record of Xmip actions and outcomes.
Failures are always audited. These lifecycle events are always audited and are
not optional:

- entry into Xmip
- leaving Xmip
- assigned
- transformed
- passed on
- picked up
- sent
- failure

Audit policy may add successful actions beyond these. It may not remove them.

**Failure Persistence** is mandatory and is part of auditability. When a failure
occurs, Xmip persists the Message in its failure-time state: message id,
message metadata, section metadata, stream references or stored streams as
policy requires, Instance context, failure reason, failure classification, time
of failure, and the runtime place where the failure occurred.

It exists so Xmip can inspect, report, recover, retry, move to the Dead Message
Queue, or explain what failed and why.

## Ledger

The durable work store of a cluster: Xmip Storage's **runtime database**.
Named on 2026-10-01 (the owner: *ToDo is a bad name, propose a better one*;
the assistant proposed Ledger; the owner: *Ledger is good*).

Every Stream, in chunks, every Message and every Journey lives in it until
completion or retention, and is archived before either, with claims, the
state of each Xmip Work Process, retry, failure and replay state, the Messages a
paused Subscription holds, and audit records as first written. Selecting
work is a query over state; completing work is a state transition. That
makes it a queue in every sense that matters — durable, survives restart,
ordered where ordering is configured — while being no kind of message
broker. A write counts only once the database has it durably.

**It belongs to the cluster, not to a node.** Every node reaches it through
Xmip Storage, and works on it by a time-limited claim, so when a node dies
another picks its work up. Behind Xmip Storage it is a database on a server
IT runs, or RocksDB on an embedded Storage node.

**The comparison is BizTalk's MessageBox, and so is the warning.** BizTalk's
was one shared SQL database holding every message and subscription for the
whole group, which made it the contention point the entire product was
eventually tuned around. Behind a database server the Ledger is a shared
database too, and its write rate is the cluster's limit; what differs is
that no node writes it directly, only Xmip Storage's operations do.

It is not a broker, and Xmip requires none. `xmip-core-transport-rabbitmq`,
`-msmq`, `-kafka` and `-ibm-mq` are integration targets — things Xmip talks to
on somebody's behalf — not infrastructure it runs on.

**What is due** in a Send Port's queue is what a send scan reads, and
nothing else: each Journey due since it was held, and each retry whose due
time has come. What **waits** for a retry and what **failed** and waits for
an operator are held too, in parts of the queue a send scan never reads, so its cost follows what is due, not what is
held (the owner, 2026-10-19; ADR-0013, amendment 2026-10-21).

The databases, the roles and the split with IT's infrastructure are in
`architecture/deployment-model.md` sections 3, 7 and 9; the execution model it
implements is `architecture/runtime-model.md` section 3.

## Xmip Storage

The doorway to all storage: the nodes declaring the **Storage** role, whose
operations — write a Stream chunk, write a Message, claim a Message, hand it
on, write an audit record — every other node calls,
never a database directly, round robin over the Storage nodes. More than one
Storage node is the safety. Only a node with the Storage role stores; every
other node reaches one through `[storage] nodes`, over Xmip's mutual TLS with
the certificate `[storage]` names, and a one-machine node carries the role
(ADR-0056, amendments 2026-10-20 and 2026-10-22). Several embedded Storage
nodes are a **primary**, serving every operation, and its **standbys**, each
copying the primary's writes behind it; one is promoted only where every
Storage node listed answers and none is a primary, so a primary that
vanishes is waited for until there is a witness, while one stopped in
order hands over to a standby holding every write it took, its
successor, promoted at once, and only a Storage node listed follows, by
the certificate it proves; each promotion raises the **epoch**, and a
primary of an earlier one is not asked (ADR-0056, amendments 2026-10-22,
drafted, 2026-11-08, 2026-11-23 and 2026-11-24). It always keeps three databases, one to each
data domain, whatever the backend: the **runtime database**, which is the
Ledger; the **administration database** — administration, deployment state,
cluster membership, operator state, and the Subscriptions each Host Service
writes from its TOML as it starts, shared across the cluster
([decided, not built](architecture/estate-map.md#shared-subscriptions)); and
the **audit database** — audit kept over time, moved there by the audit
keeper ([decided, not built](architecture/estate-map.md#audit-through-storage)),
a database of its own so it may be on other storage (ADR-0070, amendment
2026-10-10). The rest of a node's configuration
it reads from its TOML as it starts and holds as its execution tree in
memory (ADR-0031, amendments 2026-10-01 and 2026-10-02). Behind it is a database server IT
runs (option A, PostgreSQL first; [decided, not built](architecture/estate-map.md#database-server)),
the three databases separate on IT's servers, or, for a single machine or an
edge site, an **embedded Storage node** keeping RocksDB and SQLite itself,
with no failover (the owner, 2026-10-01;
[built, in the assembled service](architecture/estate-map.md#embedded-storage)). Xmip encrypts up
to the Storage node, over its own TLS; behind a database server, encryption
at rest is IT's; an embedded Storage node, test nodes included, encrypts its
own files itself (ADR-0063, amendment 2026-10-01).

Every database records its **schema version** — the release of the schema it
holds — in a table of its own, `schema_version`, one row for each version it
has held; it holds the highest. A release's schema only adds to the one
before, and its **upgrade** is the difference between the two, one script to
each database, `04-<domain>-upgrade-<from>-<to>.sql`; nothing is dropped or
renamed. An embedded Storage node brings its databases to its build's version
as it starts; a database server's are brought there by IT, who runs the
scripts. A Storage node refuses a database newer than its build, and
publishes the version each holds at `<node>/storage/<domain>` (open problem
41; ADR-0015, amendment 2026-10-20).

## Dead Message Queue

**Dead Message Queue.** Where an accepted Message goes when **no Subscription
matched it**, and where a Journey's Message goes when its Replay or Retry
finds the Work Process or the Pub/Sub configuration changed since it stopped
(ADR-0069; not built). It is state in the Ledger, not a store of its own: the
Publication that matched nothing, kept with each Subscription's reason for
declining (`architecture/runtime-model.md` section 9). An Operator lists it per
cluster and node, opens one entry and replays it once a Subscription is added
or fixed — in the Dead Message Queue view, `xmip dead-messages` and
`Get-XmipDeadMessage`; an Observer sees the list and no act (ADR-0052,
amendment 2026-10-01). On the GUI's bar the view is named DMQ, the whole
name its tooltip, and everywhere else it is written out (the owner,
2026-12-05: *in the GUI use DMQ for Dead Message Queue and Ev Sub for Event
Subscriptions. Use tools we have, tooltips*).

The expansion was written down for the first time on 2026-08-26. Every document
in the repository used the abbreviation and none defined it, including this one,
which had been using it in the definition above.

**It is not a dead letter queue, and the resemblance is the problem.** Everyone
arriving from BizTalk, MSMQ, RabbitMQ or Kafka reads three letters ending in Q
and expects the place where failures land. In Xmip it is not:

| | Goes to the Dead Message Queue |
| --- | --- |
| Accepted Message, no Subscription matched | **yes** |
| Journey failed | no — the Journey is `Failed` and its Message stays with it |
| Stream rejected at the receive boundary | no — no Message was created to queue |
| Journey dismissed by an operator | no — `Dismissed`, per ADR-0013 |

So the Dead Message Queue answers one question: *this arrived, Xmip took ownership, and nothing
wanted it.* That is a routing problem, usually a missing or mistyped
Subscription, and it is fixed by adding the Subscription and replaying — not by
the failure-triage path that a dead letter queue implies.

The Message is preserved with its receive context, validation results,
correlation and trace references, audit references, failure reason, timestamps,
artifact identities and subscription evaluation metadata. That last one is why
the queue is useful: the operator's question is which Subscription nearly
matched, not what was in the body.

**It is the only queue of its kind.** There is no Dismissed Journey Queue and no
Failed Journey Queue, because a Journey in a terminal state is not homeless — it
is persisted, it holds its execution position, and it is found by query rather
than by being filed somewhere. ADR-0013 records why.

The practical difference is what replay does:

- **From the Dead Message Queue** — *re-publish*. Add the missing Subscription and match again
  against the Message **with the context it already accumulated**. This is not
  a re-receive: envelope context, promoted properties and validation results
  are preserved and reused, and what changed is the Subscription set.
- **From a terminal Journey** — *resume*, from the last checkpoint before it
  stopped, restoring the Journey position **together with the Message
  generation current at that position**.

Both halves matter in both cases. A Journey accumulates execution history,
lineage, the Subscription Instance chain and checkpoints; a Message accumulates
receive context, promoted properties, validation results and its generation
lineage. Neither story replays without the other — and because Transformation
and Assignment create new Messages, a Journey position is meaningless without
knowing which generation it referred to.

The tension with retention — "an accepted Message shall never disappear" against
policy-driven expiry — is an open question in ADR-0013 and is not settled here.

## Startup

**Startup** is the Xmip Service building a validated execution tree from
configuration and starting the Xmip Host Services that do the work; the tree
identifies the Modules to load, the Xmip Work Processes to start and their
required Modules, and the Extensions to verify but not load. The nine phases are `architecture/runtime-model.md` section 21,
*Startup*, from ADR-0018.

## Saving, slicing, delivery, acceptance and activation

Five words for what happens between an edit to `cluster.xmip`
and a node running by it, never one for another. **Saving** writes the
file, validated by the runtime; **slicing** takes it apart into each node's
`node.xmip`; **delivery** puts a slice on its node; **acceptance** is
the node validating what it was given and answering; **activation** is the
node running by it, when what reads it starts again. Saving and slicing are
built; delivery and acceptance to another node are not, so a save that says
OK has not reached any node but the one the desktop starts
(`module/platform/configure/doc/cluster-configuration.md`, *Saving is not
delivering*; ADR-0031, amendments 2026-10-05; open problem 31).

A node holds three things of its slices, never one for another (ADR-0031,
amendment 2026-11-12): its **candidate**, the `node.xmip` it was given and
never writes; its **pin**, what it trusts the next slice by, the highest
serial seen among it; and its **active configuration**, the last slice that
ran. Acceptance pins a candidate as seen; activation makes it the active
configuration, and a candidate refused before the node accepts work is
never made active and runs nothing.

## Report and Quest

Two words, never one for the other. The owner, 2026-11-07: *A report
presents existing data, a Quest probes for data to present in a Report.*

| Term | Meaning |
| --- | --- |
| **Report** | Presents data: what already exists (configuration and records), or what a Quest probed for it; read and never authored by hand (`xmip-core-report`, `module/core/operation/report/doc/reports.md`). Every Report is in one list, on every surface, and says with a small icon and its words whether it is quick, presenting data that already exists, or takes longer, presenting what a Quest probes first (the owner, 2026-11-10; ADR-0072, amendment 2026-11-10); one not built yet is listed as not yet available. |
| **Quest** | Probes for data a Report then presents: it acts on an installation to find out. Named by the owner 2026-11-05 and cut to what is needed on 2026-11-12, none designed yet: the Firewall, Security, Resilience and Dependency Quests (ADR-0072, amendment 2026-11-12). The **Regulation Quest** (agreed 2026-11-08) takes the regulation as a parameter — GDPR, the patient data law, the Cyber Resilience Act, NIS2, the AI Act — and a module may add one. For each of the regulation's requirements it probes for the evidence or the gap, and for the actions that close a gap. The operator applies an action; the Quest never does. The Regulation Report presents the evidence and gaps it finds and never says "compliant": compliance is the customer's legal judgment. It reads at three levels (agreed 2026-11-08): the regulation with its tally of evidence, gaps and not applicable; a row per requirement with its state; one requirement with the Locations, Streams and settings behind it and the actions that close it. GDPR is the first regulation, and the Quest seam every Quest uses is ADR-0072. The **Dependency Quest** (agreed 2026-11-11; the owner: *a dependency tree, a Quest, to tell me how things are connected within Xmip*) reads at three levels: the cluster with its tally of integrations, things, connections and gaps; a row per **Integration**, which works or has its gaps, never the installation; and one integration in full, each step with what it needs and what needs it, each link live or not, its replay entry points and the audit events each step writes. Every gap is reported, every time, with the action that closes it, which the operator applies (ADR-0072, amendment 2026-11-11); decided, not built (open problem 65). |

## Pressure and capacity

Three words, accepted with ADR-0076 on 2026-12-03. *Provision* is not one
of them: in Xmip it is obtaining a certificate (ADR-0034).

| Term | Meaning |
| --- | --- |
| **Pressure** | What a resource a node bounds holds against its most, the work waiting for room in it, and how long the oldest of that work has waited: each pool's threads, the Send pool's places, the Work pool's turns, each lane's carries and byte budgets (ADR-0076 clause 1; `observe::pressure`). Published at `<node>/pressure/<resource>` as four figures, beside the Ledger's sync time and the room left where Xmip Storage keeps its files. Pressure sustained across a window, never a queue's depth alone, makes a resource Stressed, and at its most Exhausted (clause 2); waiting work that keeps up is Working. *Backpressure is the normal state, not an incident* (`architecture/runtime-model.md`). |
| **Capacity advice** | What diagnosis says of a Stressed or Exhausted leaf: the bottleneck and the figures that show it sustained, what would relieve it in placement's terms, the benefit to expect, the constraints, and first whether capacity helps at all (ADR-0076 clauses 3 and 4). Shown on every surface; decided, not built. |
| **Capacity request** | The capacity advice published as an Event to a Party the organization authorized by subscribing it, opened once per bottleneck and closed when the pressure ends (ADR-0076 clause 6). Xmip never adds a node, a machine or a resource itself; decided, not built. |

## Retired terms

| Retired | Use instead |
| --- | --- |
| **Adapter** | Handler. |
| **Plugin** | Module, Handler or Extension, depending on the exact meaning. |
| **Wizard** | Floating Predictable Designer. Xmip has no step-by-step way through, no pages (ADR-0064, amendments 2026-12-04 and 2026-12-05). |
| **Artifact** | The explicit Definition or Instance name. |
| **Enabler** | The explicit Definition or Instance name. |
| **Tracking** | Split, not renamed. The accountability record is **Audit** (`xmip-core-audit`); storing the actual Message for inspection and replay is **retention** (`xmip-core-retain`). `crates/xmip-tracking` was an early `xmip-core-audit` under BizTalk vocabulary, and ADR-0014 names four observation capabilities where a fifth would contradict it. See `architecture/observability-model.md`. |
| **Kernel** | `xmip-core-runtime`, or "the runtime". Six documents used Kernel for the stable runtime core. There is no Kernel repository and there will not be one — ADR-0018 folded service and host into `xmip-core-runtime` — and the word collides with the operating system kernel in a product that discusses System Processes constantly. |

## Open

One term is deliberately not resolved above.

**The Interchange family.** Half decided, and the deciding record was found
after this note was first written.

`architecture/glossary.md` described a *tree*: a root interchange per incoming
Message, a **child interchange with a new id** per transformation or
assignment, and the persisted history of everything sprung from the original.

**ADR-0008 contradicts that and wins**, being Accepted: Assignment and
Transformation create "a new message form with a new messageId and the **same**
interchangeId". So the identifier is **stable** across every generation
descended from one reception. It is a correlation identifier, not a chain, and
generation is tracked by message id.

It is also not Journey renamed. ADR-0013 clause 5 is explicit that a Journey is
one line of execution, **not** a tree, with one Journey per matched
Subscription — so one reception with three matched Subscriptions has three
Journey ids and, per ADR-0008, one interchange identifier across all of them.

So Interchange named a third axis that neither ADR-0013 nor this document
covers — the generation lineage of Messages, where routing creates no new
generation but assignment and transformation do:

```text
Publication              one event, one identity, immutable
  └── Journey            one per matched Subscription   (ADR-0013)
        └── Message      generation 1 -> 2 -> 3         (unnamed)
```

Interchange History also carried retention semantics nothing else does: the
history is persisted until every Message sprung from the incoming Message has
left Xmip or reached a terminal outcome, at a detail level set in TOML —
metadata only, stream references, selected Sections, full message states or
full payloads — and must be recoverable and viewable under retention and
security policy while it is active. That is a real requirement with no current
home.

What remains open is only the **name**, since "Interchange" is retired. A stable
identifier spanning one reception and all its descendants is exactly what
ADR-0013 calls a **Publication** — "one event, one identity, immutable". They
may well be the same identifier under two names, which would remove the concept
rather than rename it.

Recommendation: test whether `interchangeId` and the Publication identity are
the same thing. If they are, say so and delete one. If they are not, name the
remaining axis **Generation** and say what a Publication cannot express. Either
way the retention semantics belong to `xmip-core-retain`, which ADR-0013
clause 2 already made the owner of retained Streams. Not decided.
