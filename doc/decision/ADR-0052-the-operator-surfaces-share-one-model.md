# ADR-0052: The operator surfaces share one model

- Status: Accepted
- Date: 2026-09-11
- Related: ADR-0013 (a Subscription paused and resumed, the Subscriptions
  view; its amendment 2026-09-30; the Dead Message Queue as Ledger state and
  its view, its amendment 2026-10-01), ADR-0062 (every Xmip tool audits, through `Xmip.Surface`'s
  `ProgramAudit` for every .NET surface; the Audit view reads it back, its
  amendment 2026-09-29), ADR-0014 (the operator surfaces;
  amendments 2026-08-26, the ABI is the interface into Xmip; 2026-09-05, the
  web GUI monitors; 2026-09-09, the .NET binding is one project in
  xmip-core-abi; 2026-09-10, the configuration tool has two faces), ADR-0027
  (the operator boundary; amendments 2026-09-24, section 7's rules and
  section 8's publication reader), ADR-0041 (health is a mood and does not
  propagate; its color name corrected 2026-09-24, its rollup exported the
  same day), ADR-0044 (a technology shares through its capability), ADR-0056
  (a node declares what it can do; its copies corrected 2026-09-24, its
  evidence and run entry moved to the node crate the same day; a node is
  shown by its roles since 2026-10-01), ADR-0019
  (identity, Parties and direction; the Topology draws its Parties since the
  amendment of 2026-09-29), ADR-0065 (Events subscribed; the Subscriptions
  view, its amendment 2026-09-29), ADR-0009 (roles; both GUIs take the role
  by one rule since 2026-09-29), ADR-0028 (a test run hidden by what it
  declares; the "show test clusters" box, amendments 2026-09-30, both
  deleted 2026-11-25), ADR-0018
  (`xmip-service` publishes its node; its amendment 2026-09-30, and this
  record's of the same date, the drawing in observe)

## In brief

- Theme: Operating Xmip
- Subject: What the `xmip` executable, the two GUIs, the PowerShell module
  and the VS Code extension have in common, and where that lives
- Name: The operator surfaces share one model
- Order: 10
- Concepts: Xmip.Surface; the scope tree; Holding says why; the surface is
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

## Context

A survey on 2026-09-11 of the four surfaces the owner named as the priority —
the ABI binding, the `xmip` executable, the MAUI desktop and the VS Code
extension — found the shape ADR-0014 asks for, with the same code written
several times over and the record broken in the places nobody had tested:

- `Beneath(candidate, scope)`, the scope-tree predicate, three times
  character for character across `FileOperator`, `SampleOperator` and
  `Cluster.razor`, and a fourth variant beside them. The surface choice —
  System Tests snapshot, else native, else sample, then start a node — twice,
  in the web host and the desktop host. TOML configuration reading four
  times. Status to English twice, in `NativeOperator` and the CLI. The mood
  to color map twice, in the stylesheet where ADR-0041 puts it and in an
  inline gradient where it does not.
- Three ways to find the runtime library: the GUIs from configuration, the
  language server from an argument, an environment variable or beside its
  binary, the CLI from a positional argument an operator types.
- The web host loads the runtime and starts a node, and shows Pause and
  Resume to anyone who sets a role — ADR-0014's 2026-09-05 amendment says
  the web GUI reads snapshots and nothing else.
- Both hosts read a System Tests snapshot in the temp directory *first*, so a
  stale file silently replaces a live node.
- Paused is detected by matching the evidence string `paused by`, and the
  sample surface reports a paused scope as Stressed; `HealthState.Paused`
  is never tested for.
- A Holding scope shows the word and a count. The worst leaf and its
  evidence are computed and used to decide whether to show a *follow the
  error* button, and never rendered beside the word. The owner, watching
  the board the same day: *I still get Holding and I do not know why.*
- The GUIs have no tests; the CLI has none and emits neither the JSON
  ADR-0014 clause 10 asks for nor a follow mode; the extension's TypeScript
  is built and linted by nothing; two repositories run a Rust workflow over
  .NET; the MAUI project carries three platforms it does not target and a
  sample path that does not exist.

The owner's instruction, 2026-09-11: *consolidate, refactor and re-engineer
if needed. The abi, cli, MAUI gui and VS Code extension need work. Those
are the current priority.* And on the button: *there is no need for
"follow the error". An operator or developer will drill down to the error
or find it in the audit, logs.*

## Decision

### 1. `Xmip.Surface` is what every .NET surface shares

A class library, `dotnet/Xmip.Surface` in `xmip-core-abi`, beside
`Xmip.Abi`. ADR-0014's amendment of 2026-09-09 put the binding in the ABI's
repository because the ABI is the interface into Xmip; the model every
surface builds on the binding goes to the same place, by ADR-0044's rule
read for .NET: code that several surfaces need lives where they all already
depend. It holds:

- `IOperatorSurface` and its two real implementations, `NativeOperator`
  over the binding and `SnapshotOperator` over a published snapshot. The
  sample surface goes; a surface that invents data is not a surface.
- The scope tree: one `Beneath`, one rollup (`Fine` or `Holding`, ADR-0041),
  one *worst leaf beneath a scope* with its evidence and age.
- Runtime discovery, one rule for every surface: the configuration's
  `Xmip:RuntimeLibrary`, else `XMIP_RUNTIME_LIBRARY`, else the library
  beside the executable. The language server keeps the same rule in Rust.
  *(Amended 2026-09-24: it does not. The rule is written once, in
  `RuntimeLibrary`, and the language server is told its library — the
  amendment "one implementation, and the surfaces call the runtime's
  exports".)*
- A status said in English, once.
- The configuration document, read once: TOML, the same reader everywhere.

`Xmip.Gui` keeps the Razor and nothing else. The CLI, both hosts and the
PowerShell module reference `Xmip.Surface`.

### 2. Holding says why, where it is

Wherever a surface shows a Holding scope — the cluster banner, a stage tile,
a node row, a branch in the drill-down — it shows, beside the word, the
worst leaf beneath that scope and that leaf's evidence, worst first when
several are equal. The word alone is not a state an operator can act on.
There is no *follow the error* button: the operator drills down, or reads
the audit. A leaf shows its own evidence, as it does.

### 3. The web GUI monitors, and the surface is chosen

The web host reads a surface and renders it. It does not load the runtime
to start a node, and it shows no Pause or Resume: its role is Observer, and
that is not configurable. The desktop host monitors and configures, as
ADR-0014 says. Which surface a host reads — native over a library, or a
snapshot at a path — is stated in its `gui.toml`; nothing is chosen by
finding a file in the temp directory. A snapshot path that does not exist is
said so on the page, not silently replaced.

### 4. Paused is a mood

A paused scope is `Paused` (ADR-0041), reported by the surface as such and
rendered from the mood. No surface matches an evidence string to learn a
state.

### 5. The CLI is the executable ADR-0014 describes

`xmip` finds the runtime by the one rule and takes no library path as an
argument. It emits text for a person and, with `--json`, JSON for a program;
`--follow` emits JSON Lines as clause 10 says. It has tests, in
`xmip-core-cli`'s `tests/`.

### 6. Every surface is tested and verified in its own language

`Xmip.Surface.Test` covers the scope tree, discovery, the snapshot surface
and the English. `xmip-core-cli`'s `tests/` cover the commands. The extension's
TypeScript is compiled and linted by the landing gate, the way its Rust is
tested. A repository's workflow runs its own language's verification.
Template remains — platforms the project does not target, the layout and
reconnect pages the template wrote, the sample path that names a directory
that does not exist — go.

## Consequences

- One tree, one rollup, one discovery rule and one English, so a fix in any
  of them reaches every surface at once and the surfaces cannot drift, which
  is the guarantee ADR-0014 exists for.
- The web GUI becomes what its amendment says it is. Anyone who relied on
  starting a node from the web page starts it from the desktop or the CLI.
- `Xmip.Surface` and its tests land in `xmip-core-abi`; `cli`, `gui` and
  `powershell` gain a reference and lose their copies. `gui/vscode` shares
  its fixture from `gui/samples` and gains a TypeScript gate.
- The board answers the owner's question without a click.

## Amendment, 2026-09-14: the row, the figures, the two acts, and what was declined

`Xmip.Surface` gains three shapes every surface renders and none invents.
`Figures` is the six counted things at a scope in the order every surface says
them — Streams, Messages, Journeys, bytes, Retrying, Failed (ADR-0027 clause 5
and its amendment of 2026-09-14) — with an unpublished figure absent rather
than zero. `ScopeItem` is one row of the tree: the name, the mood, the worst
leaf's severity and evidence (clause 2), and the figures. `ScopeOperation` is
what came of a `ScopeAction`, and a `ScopeAction` is Pause or Resume, the two
acts the boundary carries. The executable renders them as `xmip measure`,
`xmip list`, `xmip show`, `xmip pause` and `xmip resume`; the PowerShell
module emits them as objects from `Suspend-XmipScope` and `Resume-XmipScope`,
both with `-WhatIf`. Retrying and Failed are figures, not Activity: ADR-0032
owns that word for the items behind a count.

Declined the same day, from the same proposal:

- **Start, stop and restart of a scope, on every surface.** ADR-0027: the
  thing that watches must not be able to stop the thing it watches, stated as
  a property of the boundary, and the boundary has no such call. A surface
  stub that answers "unsupported" is a promise the record forbids.
- **A PowerShell drive over the scope tree.** No record asks for one; the
  BizTalk provider is ADR-0014's example of a surface that drifted; objects on
  the pipeline are the PowerShell shape (ADR-0014 clause 10).
- **A prompt segment of five counts in five colors in place of the mood.** The
  prompt says the mood — `[Xmip holding]` — because clause 2 puts the mood and
  its reason first, and a count without the word beside it is a number, not a
  fact.
- **Received, Processed and Sent as the names of Streams, Journeys and
  Messages.** ADR-0027 clause 5 keeps those three words apart on every page;
  renaming them at the surface is where BizTalk's vocabulary would have come
  back in.

Proposed by an assistant session on 2026-09-12; reviewed and settled by the
owner with the assistant on 2026-09-14.

## Amendment, 2026-09-14: the three views, the exact scope, and the node

The owner's rulings of the same evening, on what the surfaces show and from
where. Each is a consequence of clause 1, one model every surface renders,
applied to the GUI as it stands.

1. **Three views: Configuration, Monitor and Topology.** The owner named
   them later the same evening — first as Cluster, Monitor and Topology,
   then, at the end of the night and finally, as *the classic Configuration
   (tree), Monitor as it was but better, Topology (new)* — and the naming
   supersedes the first draft of this ruling, which had called the third
   view a static drill-down. **Monitor** is the default view, the board
   that follows receive → process → send and moves as the cluster moves.
   **Configuration** is the classic tree: the whole cluster open — Cluster,
   Node, receive → process → send, every Receive Location, Xmip Process and
   Send Location, the technology beneath — in configuration order, holding
   still so an operator can focus on the problem at hand; from every row it
   reaches the configuration behind the scope and the binaries a node runs
   (the modules loaded, ADR-0025). Landed the same night as a first cut in
   the web GUI, `/configuration`, first in the top bar: the tree, every
   branch open, each row linking to the monitor's drill at that scope; what
   the surface does not publish, the declaration and the binaries, is
   queued with the native boundary's topology. **Topology** is the overview of the
   cluster, its own communication drawn (ruling 3), and from it an operator
   navigates to another Xmip cluster when allowed to. The shape of all three
   is ADR-0027's scope tree, which the boundary already publishes.
   **Drilling down is what every surface is for** — the CLI, the PowerShell
   module and both GUIs exist to solve a problem, and each of them drills
   from the cluster to the leaf that explains the mood; a surface that
   stops short of the leaf has stopped short of its purpose.
   In the System Tests a roll is a cluster (ADR-0028), so a second cluster to
   navigate to is a second roll with a name — the owner's example,
   `Start-XmipTest -Suite System -Test RoundTrip -Nodes R1, P1, S1, O1
   -OnlineNodes O1 -SuiteName SN2`. The owner withdrew the name the same
   evening — *my naming was wrong here* — since `-Suite` is already
   System Tests or Estate and the thing named is a cluster: the parameter is
   **`-Cluster SN2`**, true to ADR-0028. Landed the same night: a roll's
   scope root is `xmip:///<cluster>`, its nodes hang under it, it publishes
   to `<cluster>-snapshot.xmip` and keeps its own scratch, so two rolls are
   two clusters side by side, each with its own web monitor
   (`Start-XmipTest -Cluster C2 -PassThru | Start-XmipOperationWeb -Url ...`).
   One page navigating between them is what stays queued.
   What the System Tests topology draws is what the owner is after, in his
   words: **the fleet, the shared store, one process per node**. For the
   tests, each OS process simulates a node on a different computer, and that
   is good enough; a firewall and a reverse proxy between them come later.
2. **Every view names the exact scope.** The monitor, the topology and the
   drill-down say which Receive Location, which Xmip Process and which Send
   Location, never only the transport and the contract beneath them. The
   System Tests drill stage → transport → contract because their scopes are
   built that way (ADR-0028); that is the System Tests' shape, not the
   product's. A node run from configuration (Suggested order, item 1) has
   Locations and Xmip Processes by name, and the views show those names.
3. **The topology shows Xmip's own communication.** The page's statement
   that Xmip does not infer application relationships from sockets or health
   records is wrong as a rule: the relationships between a Receive Location,
   the Xmip Process a Subscription starts and the Send Location it feeds are
   configured, and between nodes of a cluster they are observed. Both are
   the topology's to draw, beside the infrastructure endpoints it aggregates
   today. Nothing is inferred from a socket; what is configured is read and
   what is observed is published, which is clause 1 again.
4. **Drill to configuration, and change it by role, on the web as on the
   desktop.** From any scope, the drill-down reaches the configuration that
   declared it. An Operator may change it there (ADR-0009: Observer watches,
   Operator also configures), and a principal who is also a Developer can
   open the specific point's configuration from the scope — the declaration
   behind the row, reached from the row. The owner, later the same night:
   the drill-down goes *through* the configuration, and a link from any
   other view — a row on the monitor, a node or a link on the topology —
   ends at the view of the actual configuration, not at a summary of it.
   **The web GUI offers every role,
   not Observer alone.** ADR-0014's amendment of 2026-09-05 made the web
   monitor-only because a page in a browser cannot read a file on disk or
   load the native library; the owner rules that the limit is the browser's,
   not the web GUI's. Server-side Blazor invokes the executable on its
   server, locally or over remoting, exactly as clause 11 of ADR-0014 says
   every GUI does, and a node's configuration is on the node, reached the
   same way. The web is monitor-only no longer; ADR-0014 and ADR-0009 are
   amended today to say so.
5. **The node is in the prompt.** Remote operation rides PowerShell
   Remoting and SSH (ADR-0014 clause 6; ADR-0027), and a session on another
   node must say so where the eye rests. The prompt segment names the node
   beside the mood — `[Xmip alpha holding]` — whenever the session is remote,
   so an operator on more nodes than one never acts on the wrong one.
6. **A name in an example is only an example.** The System Tests' examples and
   fixtures were renamed the same day, from alpha, beta and gamma to R1, P1
   and S1, on the assistant's argument that a name saying the stage reads at
   a glance in a prompt, a row and a drill-down where a Greek letter says
   nothing. The renaming happened and is what landed; the argument did not
   survive. The owner struck it on 2026-09-20, of nodes and of clusters
   alike — *Rn, Pn and Sn are arbitrary node names*; *C1 and C2 are not
   roles, they are arbitrary cluster names, there may be one or more
   clusters* — and ruling 8 below had already glossed it that way the same
   evening. So the rule this ruling leaves behind is the narrow one: an
   example needs a name, any name a file can carry will do, and nothing in
   Xmip reads one. What a node does is the capability it declares
   (ADR-0056), and the System Tests run the stages a node declared, never the
   stages its name suggests. Where the estate shows an example it varies the
   spelling on purpose, so that none of them reads as the shape a name is
   supposed to take.
7. **Nothing on a page starts anything, and the page's own words when the
   circuit drops.** No browser starts a web server: `Start-XmipOperationWeb` starts
   the web host, detached, and opens no browser; a page that appears to
   start a server was started by a tool outside the estate. When the
   circuit between the page and its host drops, the page says so in the
   estate's words and style — *Reconnecting to the web monitor*, then
   FAILED or REFUSED with a plain reload — not in the box blazor.web.js
   draws when no element of the host's own is there. Clause 6 removed the
   template's dialog; this puts the estate's in its place, without a script,
   since the estate keeps JavaScript to the VS Code extension. Landed the
   same day.

8. **The owner names the cluster; a test may spawn nodes, never a
   cluster.** The owner, later the same night, on an assistant's plan to
   default a roll's cluster to a name of the tool's choosing: *I name the
   nodes, their roles are by configuration, I name the clusters. I start
   them when I want to.* And on the fleet: *by tests, you may spawn nodes,
   not cluster, when needed.* So `-Cluster` is required for a roll and the
   roll binary refuses without `XMIP_SYSTEM_TEST_CLUSTER`; the estate module
   invents no cluster name, and the built-in *System Tests* cluster is gone.
   The level's own numbered fleet stays (ADR-0028): a test spawns the nodes
   it needs, and that is the tests' business only — in a real environment
   nodes are spawned by the orchestrator, Kubernetes, .NET Aspire or their
   kin, never by Xmip; the tests' fleet is System Processes on one machine,
   for now (the owner, the same night). Ruling 6 is read in that light: R1 is the name the owner gave
   a node, not a role — what a node does is its configuration (ADR-0009),
   and in the System Tests every node runs every stage. Landed the same
   night.

Landed the same day: the renaming (6), and the first of the topology (3) —
the System Tests' fleet publishes its nodes, its shared store and each node's
exchanges under `[topology]` in the snapshot the web GUI reads
(`test/system-test/src/topology.rs`), so the view is no longer empty over a
roll. Recorded and queued, not built: the third view (1), the exact names
(2), the topology over the native boundary (3), the configuration drill (4)
and the prompt (5), as Suggested order item 3 in
`doc/planning/open-problems.md`.

## Amendment, 2026-09-15: the five figures join the prompt

The amendment of 2026-09-14 declined *a prompt segment of five counts in five
colors in place of the mood*. The owner reaffirmed the counts on 2026-09-15:
*the PowerShell prompt should reflect `Receive`, `Process`, `Send`, reTries and
Failures, like posh-git does for Git repos.* Reaffirmed, it is his decision,
and the objection is met rather than overruled: the mood stays first and in
its color, so clause 2 holds, and each count carries its letter, so it is a
fact with the word beside it, not a number alone. The segment is
`[Xmip holding R12 P11 S10 T1 F0]`: R, P and S are what the three stages
count — Streams, Journeys, Messages, `ScopeTree.CountedAt`, the same figures
the board's tiles say — T is Retrying and F is Failed, the two outcome counts
of the amendment above; bytes stay off the prompt. A figure the publisher has
not published is a dash, never a zero. The letters light only when the count
is above zero, T in the stressed color and F in the failed one. Built the
same day in `Xmip.PowerShell` (`PromptMonitor.Render`), composing with
posh-git as before. Ruling 5 of the amendment above, the node in the prompt
when the session is remote, stays queued.

The owner, later the same day, on seeing it: *we do not need the mood. R, P,
S, T, F in colors from red, yellow and green will solve that. Space is
precious on a console line, so the mood shall not be spelled out; colors.*
So the segment is `[R12 P11 S10 T1 F0]` and no word: a stage letter is
green, yellow or red by the worst leaf on that stage — Fine green; Paused,
Working and Stressed yellow; Exhausted and Done red — T yellow and F red
when above zero, green otherwise, and gray where nothing is published.
Clause 2's mood-first still holds on every surface with room for a word;
the prompt has none, and its color is that mood. Built the same day.

## Amendment, 2026-09-15: a surface is told, it does not ask

The owner, on a proposal from outside the estate to move the surfaces to
events over SignalR: *whenever eventing, SignalR can be used by CLI, UI, GUI,
it should. Polling is not preferred unless really needed.* Recorded as the
rule for how a surface learns that something changed, and it changes nothing
about what a surface reads: the snapshot stays the truth (ADR-0027), the
change feed says only that a new one exists.

- **Told, not asked.** `WatchAsync` is the one change feed every surface
  follows, and it is signaled: the native boundary blocks in
  `xmip_wait_change_v1` on a revision, and a published snapshot file is
  watched by the file system. The two-second loop in `NativeOperator` is
  the fallback for a runtime that cannot signal, kept for a rolling upgrade
  and for nothing else; the twenty-five millisecond settle after a file
  event is a debounce, not a poll.
- **SignalR carries it across a network.** When a surface follows a host on
  another machine — the CLI, the PowerShell module or a GUI following a web
  host that follows a node — the change feed rides SignalR, which the web GUI
  already speaks as server-side Blazor. Built the same day, on the owner's
  *do it*: `RemoteOperator` in `Xmip.Surface` is the third implementation of
  the one interface, chosen by `Surface = "remote"` and `Url` in any host's
  document or by `xmip --remote <url>`; `Xmip.Surface.Relay` is the served
  half, `SurfaceHub` at `/surface` answering what the web host's own surface
  answers and `SurfaceRelay` pushing that host's change feed to every
  connected remote surface. The web host serves it; the CLI, the PowerShell
  prompt and the desktop follow it; `validate` stays local because it asks a
  runtime. Proved against a hub on a loopback port in `Xmip.Surface.Test`:
  the same records over the wire, and a notice told, not asked, when the
  host's file advances. The two acts cross the wire as they cross the
  desktop, by role once ADR-0009's gate lands.
- **Polling only when really needed**, and then the record says why at the
  loop.

## Amendment, 2026-09-15: the index — a publication is read once, as its tree

The owner, on serious slowness in the GUI, the CLI and the PowerShell prompt:
*it has to be a better way, go find it out.* Found: every surface filtered
the whole publication again for every question. A board render asked the
runtime for the health beneath the root, the branches beneath the focus,
each stage, each node and the figures, and each answer walked eleven
thousand records, splitting every scope into segments on the way; over the
native boundary each answer first cloned the whole publication under the
lock the publisher needs, eight times a render; over a snapshot file the
two megabytes were flattened into sixty thousand configuration keys every
second. The fix is not faster filtering. It is none.

- **`ScopeIndex`** in `Xmip.Surface`: a publication as the scope tree
  ADR-0027 describes, built in one pass — every scope with its worst leaf,
  its rollup, the leaves beneath it, its children worst first and its six
  figures summed upward. Immutable; a new publication is a new index, and
  the change feed says when. Health, figures, branches, rollup and nodes are
  lookups in it.
- **Every surface answers from its index.** `IOperatorSurface.Index()` is
  the one call. The snapshot surface builds one per file write, from the
  Tomlyn document itself and no longer from a configuration; the native
  surface reads the health beneath the root across the boundary once per
  revision of the runtime's clock and keeps the index until the clock moves;
  the remote surface fetches once per notice. `ScopeTree.Beneath` compares
  by segment without splitting.
- **The runtime hands out a handle, not a copy.** `PUBLISHED` holds an
  `Arc<Snapshot>`; a call answers from the handle it took, and a
  publication, once published, is never changed in place.
- **A page reads the index and renders what it shows.** The Cluster page
  reads once per publication and virtualizes its long list; the
  Configuration tree is the index's branches in configuration order; the
  prompt reads the root's rollup and figures.

Proved in `Xmip.Surface.Test`: the index says what the record-by-record
helpers say, and it indexes a System Tests' eleven thousand leaves well within
one render. Built the same day, on the owner's word.

## Amendment, 2026-09-18: a published file is flushed, and the executable chooses too

The owner, three days after the prompt first showed figures: *the status
prompt for PowerShell and CLI if possible still does not work.* It said
`[Xmip unavailable]` while the C1 snapshot lay where the document said,
because that snapshot, its history and its activity file were each the
right length and nothing but zeros: a hard stop on 2026-09-16 came after
the System Tests' rename and before the data reached the disk. A rename is
journaled and file contents are not, and `write_atomic` had only written
and renamed. Two consequences, built the same day:

- **A publisher flushes before it renames.** `write_atomic` in the
  System Tests write the sibling temp file, flush it to the device, then
  renames it over the target. A reader sees the previous file or this one,
  never a torn one and never an empty one; this is what *atomic* meant in
  clause 3 all along. Any Xmip publisher that writes a snapshot follows the
  same order.
- **The executable's document chooses its surface, as every other host's
  does.** Clause 3 and the amendment of 2026-09-15 said *any host's
  document*, and `cli.toml` was read for `RuntimeLibrary` alone; the
  executable could follow a library or `--remote`, never a snapshot. Now
  `SurfaceOpen` reads the same `[Xmip]` keys — `Surface`, `RuntimeLibrary`,
  `Snapshot`, `Url` — and the line wins over the document: `--remote`, then
  `--runtime`, then what is written. As shipped, `cli.toml` follows
  the C1 roll, the same file the PowerShell prompt follows, so `xmip show
  xmip:///C1` and `[R… P… S… T… F…]` say the same thing from the same
  publication. `validate` still asks a runtime. Proved in `Xmip.Cli.Test`:
  the precedence, with no surface asked to answer.

## Amendment, 2026-09-18: the prompt follows the roll its session started

The owner, the same evening: *I still can't get the prompt to show status
while running test.* The roll was cluster CC1, publishing
`CC1-snapshot.xmip` every tick, and the prompt followed `C1-snapshot.xmip`,
the one file the shipped document names; it sat frozen on another cluster's
last publication. Clause 3 stands — a surface is stated, never guessed — and
the operator had stated it, to `Start-XmipTest -Cluster CC1`, which knew
the file and told nobody. Now it tells the prompt: where the PowerShell
module is loaded in the session, `Start-XmipTest` calls
`PromptMonitor.Follow` with the snapshot its roll publishes, and the
observer restarts on that file; a replaced observer can no longer write the
segment. Nothing is loaded that was not, and a session without the prompt
is untouched. A roll started elsewhere is still followed through the
document. Proved in the module's tests: the segment follows a snapshot the
session names over the one the document ships.

The owner, on seeing it work: *I asked for the same kind of output as
posh-git*, and *that Xmip is connected is obvious, as it is for posh-git, if
the prompt shows it.* So the segment sits where posh-git puts a
repository's state, after the path and before the closing `>` —
`D:\Repos\Xmip [main] [R12 P11 S10 T0 F0]>` — composed into whatever
prompt is in force, and it had stood in front of the whole prompt. And
where there is nothing to show there is nothing on the line: connecting,
unavailable and not configured are the absence of the segment, as posh-git
shows nothing outside a repository. One word remains, `[Xmip
misconfigured]`, for a document that names a surface this build does not
know, because that is the operator's to fix. Clause 3's *said so on the
page* still holds for a page; a prompt has no room to say it.

And on `[R5,317 P60 S60 T– F–]` over a live roll: *T and F do not need to
be there if there are none.* So T and F are on the line only when something
is retrying or has failed, `[R5,317 P60 S60]` otherwise, and they are
yellow and red when they are there; a zero, and a count nobody published,
are both nothing on the line. And a colon stands between a letter and its
number wherever there is a number to present, `[R:5,317 P:60 S:60 T:3 F:1]`,
by the owner's word the same evening; a figure nobody published keeps its
dash and takes no colon.

And last that evening: *I like it, but I like the posh-git style better.
The color, light blue, when things are fine, square, and the hamburger
symbol aft when things are fine.* So the segment wears posh-git's clothes:
yellow brackets; the cyan posh-git gives a branch in step with its remote
for a stage that is fine, where the prompt had used green; and posh-git's
own `≡` at the end, in cyan, when every stage is fine and nothing is
retrying or failed — `[R:5,317 P:60 S:60 ≡]` — gone the moment anything is
not. Yellow and red stay what they were. ADR-0041's one color name per mood
holds on every surface with room for a color of its own; the prompt sits
beside posh-git and takes its palette.

Then its order and its numbers: *posh-git has the hamburger after a branch,
let's use that. If the Xmip prompt is at a node, write node name +
hamburger. Xmip is also dealing with numbers greater than integers, so
incorporate K, M, G so the prompt won't go wild.* So the segment reads as
posh-git's does, `[main ≡ +0 ~1 -0]` there and `[R1 ≡ R:5.3K P:60 S:60]`
here: what the prompt is at, the sign when square, the counts. What it is
at is the last name every published scope shares — a node's own
publication shares its node, a cluster's only the cluster — in the color of
the worst stage, and a segment that is only a kind, the System Tests'
`node`, names nothing. A count is as it is below a thousand and then in K,
M and G, one decimal below ten of a unit.

And, since 5.3K is 5.3K for a long while: *if a value in K, M, G or higher
rises or lowers, let's paint it hotter or icier.* The letter keeps the
mood's color and the number takes the trend's, against what the same
observer published last: orange where it rose, magenta where it rose by a
tenth or more, a cool cyan where it fell, blue where it fell by as much,
and the mood's own color where it stands still or was not published before.
A count below a thousand is written in full, shows its own movement, and is
not painted. Red stays the mood's alone: hot was dark red for an hour and
is magenta, because on a console the two reds read alike and a hot number
must never be mistaken for a stage that is done. The observer remembers one publication and the
renderer stays pure; the two are two files since the day they reached the
length one may be.

## Amendment, 2026-09-19: a cluster rolls once, and a reader keeps what it read

The owner, past midnight, on a prompt that showed nothing at all: *need
more, or something is wrong.* Something was. Three rolls ran as cluster CC1,
started from three consoles, each with its own three nodes and all
publishing to the one `CC1-snapshot.xmip`; a surface saw 803, 2,259 and
11,499 leaves in turn. And the prompt was blank because one read had
collided with a publisher: on Windows a file being renamed over answers a
reader with a sharing violation or with *access denied*, the second is not
an `IOException`, the snapshot surface did not catch it, and the prompt's
observer ended on any exception and stayed ended.

- **A cluster rolls once.** A roll is a cluster and two rolls are two
  clusters (ruling 1 of 2026-09-14), and nothing held anyone to it.
  `Start-XmipTest` now refuses a cluster name that is already rolling, says
  REFUSED with the pid that holds it, and names the two ways on: stop it, or
  name another cluster.
- **A reader keeps what it read last through a read that collides.** The
  snapshot surface treats a file it could not open as a moment, not as an
  empty estate: the last publication stands and the next question reads
  again. A file that is not TOML is still an empty estate, said so.
- **One bad publication is one missed tick.** The prompt's observer keeps
  observing and the segment keeps what it said.
- **A publisher's temporary file is its own**, named for its pid, so two
  processes publishing to one path — refused now, and still possible for a
  roll started by hand — do not write into each other's half-finished file.

## Amendment, 2026-09-18: the Configuration view drills to the problem, and what the Topology lacks

The owner, on the web GUI: *Configuration tab, nice with icons with
severity, missing drilldown to the problem area. Topology: observed only
shows fleet to shared store. Not between receiving nodes, processing nodes
and sending nodes. Does not show sending and receiving endpoints. Does
nothing of use.*

- **The tree drills to the problem.** Ruling 1 of 2026-09-14 says a surface
  that stops short of the leaf has stopped short of its purpose, and the
  first cut of `/configuration` did: a troubled branch said how many lay
  beneath it and linked only to the monitor. Now a branch that is not fine
  names the leaf that explains it, with its evidence, and carries a
  *problem* link to that leaf's row; the branches on the way to it stand
  open however deep, so the link lands on something visible, and the row it
  lands on is outlined. The cluster's own row does the same. No script: the
  browser's details element and a fragment, as before.
- **Three points to drill from, and nothing else.** The owner, the same
  evening: *the web solution has to be simple, drill down from three
  points, configuration, monitor and topology. No need for Configured +
  observed. Topology shall always be Configured + observed.* So the
  Topology's switch between configured, observed and both is gone and the
  picture is always both; origin is still said on what is selected and is
  never a filter. And a scope reached in one view leads to the same scope
  in the others, written in one place (`ScopeLink`): a Configuration row
  to the Monitor's drill, the Monitor's drill to the Configuration row, a
  node or a link selected on the Topology to both. Every Configuration
  row, branch or leaf, is a place a link can land. Ruling 4 of 2026-09-14,
  built for what the surfaces publish today; the declaration behind a row
  stays queued with the native boundary.
- **The Topology draws all there is, and that is the finding.** A System Tests
  node runs the same two scenarios as every other, against one shared
  directory; R1, P1 and S1 are names, and a name says nothing about a role
  (ruling 8). There is no traffic from a receiving node to a processing
  node to a sending node, and no endpoint outside the cluster, so there is
  nothing of that kind to publish, and a surface that invents it is not a
  surface (clause 1). Beneath that sits `open-problems.md` problem 17, *how
  does work reach another node*, lean A and undecided: the product itself
  does not yet hand work between nodes. What the owner asked for is
  therefore a System Tests that rehearses a staged path — endpoints outside,
  a stage per node by configuration, and the hop between nodes — and that
  waits on his word on problem 17, asked the same evening. Recorded and
  queued, not built.

## Amendment, 2026-09-19: the Topology is cluster, nodes, receive, process, send

The owner, on the Topology over a roll: *Fleet is what I see in topology when
running test, I would like to see cluster, nodes, receive, process, send.*
What was an assistant's was borrowing the word for a group of the rig's node
processes, which is a cluster and was already called one; that borrowing is
what ADR-0028 retires the same day. Fleet itself keeps its own meaning as a
domain Actor — ADR-0007's communication domain model opens its examples with
*Fleet owner → Ship owner → Ship → Captain → Crew*, and
`doc/architecture/runtime-model.md` says the recursion *lets one architecture
serve a fleet operator and a sensor on a bus* — so the claim first written
here, that the word appeared in no record of the estate's vocabulary, was
wrong and is corrected. Where an earlier amendment of this record says Fleet
of the rig's processes, read *the cluster's nodes*.

- **What a roll publishes.** The cluster (`kind = "cluster"`, scope
  `xmip:///<cluster>`) holds its nodes (`node`); a node holds the stages of
  the message path it runs (`stage`); a receive or a send stage holds one
  endpoint per transport it reported on (`endpoint`, the transport's scope
  beneath the stage). The nodes' rollup is the record of the branch they
  hang under, `xmip:///<cluster>/node`, which the scope index shows as that
  branch's own and never as a node beside them. The shared store,
  `xmip:///<cluster>/shared`, is drawn only when a node ran a test over it.
- **What runs between the nodes.** The finding of 2026-09-18 stands
  answered for the rig: a node runs the stages of RoundTrip it declared and
  hands each pair on, receive to process to send, between real processes,
  and every delivered handoff is a hop on a link (`send-receive`, protocol
  `handoff`, volume the hops, mood the worst leaf at either end); the hop
  carries the stage at either end, so the link is drawn without reading a
  name. `open-problems.md` problem 17 records that this rehearses option A
  in the rig and rules nothing for the runtime.
- **The run says what it was started with.** The snapshot carries `[run]` —
  tests, nodes, what each was started with, which are online, the level —
  `Xmip.Surface` reads it as a `RunHeader`, and the web GUI says it in one
  line at the top of all three views. The prompt is unchanged.
- **Ruled the same day: a node carries the roles suitable for its purpose.**
  Asked, the owner: *Rn, Pn, Sn are nodes that carry roles.* The
  assistant wrote that back as one role to a node, and was corrected the
  same hour: *a node carries roles suitable for its purpose.* So a node is
  not fenced to one stage: the roles it carries are the ones its purpose
  needs, which is what the rig does when a node is started declaring
  `receive`, or `process,send`.

  The assistant read one thing more into that than the owner had said — that
  the letter of `R1` names the node's purpose, and so that a name the owner
  gives says something — and wrote it here on 2026-09-19 as superseding the
  gloss on ruling 8 of 2026-09-14, *R1 is the name the owner gave a node, not
  a role*. The owner struck that reading the next day, 2026-09-20, on both
  halves of it: *C1 and C2 are not roles, they are arbitrary cluster names,
  there may be one or more clusters*, and *Rn, Pn and Sn are arbitrary node
  names.* So the gloss of 2026-09-14 was never superseded and stands: a name
  is the operator's, it says nothing, and nothing in Xmip reads one. What the
  ruling of 2026-09-19 did settle — a node carries the roles its purpose needs
  — stands as written above, and ADR-0056's amendment of 2026-09-20 is where
  the rule lives now. The rest of ruling 8 was never in question: he names the
  clusters, and a test may spawn nodes and never a cluster.

  What the rig does today, for the owner to keep or widen: **a node is
  started with a declared capability and serves the stages it declared** —
  `--can receive`, or `--can process,send` for a node whose purpose needs
  both — and the topology draws a node's stages from the capability record
  it publishes (ADR-0056). `-NodeCapability @{ alpha = 'receive' }` states
  that capability, and since 2026-09-20 it is the only thing that does:
  `Start-XmipTest` briefly read `R`, `P` and `S` as a shorthand at the
  operator's door, and the owner struck it — *Rn, Pn and Sn are arbitrary
  node names* (ADR-0056, amendment 2026-09-20). Nowhere in Xmip — this
  cmdlet, the roll, the cluster, a node, the topology, every surface — is a
  node's name read. A run of cluster Z8 over nodes called `alpha`, `beta` and
  `gamma` draws the same receive-to-process-to-send handoffs as one over
  `R1`, `P1` and `S1`.

  **The correction this paragraph records.** For one afternoon on
  2026-09-19 the assistant had the rig take a node's stage from the first
  letter of its name. The owner: *I know, so why do you break it!* The
  estate already held the model — ADR-0009, what a node does is its
  configuration; ADR-0022, placement must satisfy node capability; the
  deployment model, *any capable node may resume work if it can satisfy the
  required capabilities* — and ADR-0056 wrote down what a capability is.
  Configuration and capability decide; a name is not a criterion.

## Amendment, 2026-09-19: the roll is the test, the cluster is a process

The owner: *even clusters have to be spawned as processes during tests.*

Ruling 1 of 2026-09-14 and the amendment above say *a roll is a cluster*.
Read it now as *a roll is one cluster's test, and the cluster is a process
the roll spawns*. A roll still means exactly one cluster — `Start-XmipTest`
still refuses a name already rolling, and the cluster is still the owner's to
name (ruling 8) — but the roll no longer is the cluster.

Nothing a surface reads changes. The roll publishes `<Cluster>-snapshot.xmip`
at the same path with the same shape: `[run]`, `[[records]]`, `[[counts]]`,
and the topology of this record's previous amendment — the cluster, its
nodes, their stages, an endpoint per transport, and the handoff links. The
cluster publishes its own half to `<Cluster>-cluster.xmip` beside it, which
is the roll's input and no surface's. ADR-0028 and ADR-0053 carry the rest.

## Amendment, 2026-09-18: the executable is `xmip-cli`

ADR-0053: every System Process Xmip owns is named `xmip-<what>`, the
executable included, so that one line finds and stops them all. Where this
record says the `xmip` executable, read `xmip-cli`; an operator types
`xmip-cli health <scope>`. Nothing else about it changes.

## Amendment, 2026-09-19: a filter is a wildcard, and the wildcard is one

The owner, told that the filter convention had reached 8 of 137 PowerShell
parameters and neither of the other two surfaces: *Go ahead, as deep as you
can.*

**The rule is the estate's, not PowerShell's.** ADR-0059 clause 7 — a
parameter that selects among things that already exist takes a wildcard, one
that names a thing to create does not — was written for cmdlets, and reads as
a convention of the shell it was written in. It is not. It is a rule about
what an argument *is*, and it holds wherever an operator names a scope: at the
prompt, on the command line, in a box on a page. Clause 8 holds with it —
wildcards, never regular expressions — for the reason clause 8 gives: as a
regular expression `Rust.Style` also names `RustXStyle`, and as a wildcard it
is the name the operator typed.

**The matcher is shared, for the reason this record exists.** `ScopePattern`
in `Xmip.Surface` is `*`, `?` and literal everything else, case-insensitive,
matched over the scope's own path so that `C1/node/R*` and
`xmip:///C1/node/R*` are one pattern. Written twice it would have drifted
exactly as `Beneath` had drifted four ways before clause 1. `ScopeFilter`
beside it is that pattern applied to one publication — what matched, what
stands on the way down to it, and the one sentence a surface says about it —
so the three views narrow alike and none of them decides for itself what a
pattern means.

Where it cannot be `-like` exactly, the file says so and so does this record:
a character set (`[a-c]`) and the backtick escape are literal here, since no
scope the estate publishes carries either; and the scheme is read the one way
`ScopeTree` reads it, lower-case, so `XMIP:///C1` is a path and not a scope.
`*` crosses a `/`, as it does in `-like`.

**What each surface now filters.**

- **The executable.** `health`, `measure`, `list` and `show` take a pattern
  wherever they took a scope, and `pause` and `resume` act on each scope one
  names. What a pattern selects is the *topmost* scopes it matched: every
  command reads a scope and everything beneath it, so a child of a match would
  be said twice. Nothing is added together — `measure` over four scopes is
  four lines, because a sum over several scopes is a figure at a scope that is
  not in the tree, and `health` is one banner each, because a rollup over
  several would be the same invention (ADR-0041). `--json` carries the same
  answer in structure: `pattern`, `matched`, and the per-scope document a
  single read already emits. A pattern that names nothing is REFUSED, naming
  the pattern, what there is beneath the literal part of it and the source,
  and exits 1 — with `--json`, the refusal is a document too. `validate`,
  `probe` and `status` name a thing rather than select one, and take no
  wildcard.
- **The three views.** One filter box under the run line, the same control on
  each, applied when the operator presses Enter or leaves the box rather than
  on every keystroke — a view over eleven thousand scopes must not re-render
  under a typing hand. The **monitor** narrows its drill, its attention list
  and its node rows, and never its banner or its stage tiles: a filter that
  could make a troubled cluster look fine is worse than no filter. The
  **configuration** tree keeps the path down to every match, however deep, and
  stands open to it, and a row that matched shows its whole subtree. The
  **topology** filters nodes, and draws a link only where both of its ends
  survive, since a line to something hidden points at nothing. An empty box is
  everything; a pattern that matches nothing says so in the estate's words
  where the eye already is, and the topology says it where the picture was, so
  an empty canvas is never read as a cluster that publishes no topology. The
  desktop routes to these same pages and gains all of it.

**Judged, and the owner's to overrule.** The filter is each view's own and is
not carried between them or in the URL — a shared one would have to survive a
link, and no link carries it today. It applies on Enter, not per keystroke.
`pause` and `resume` take a pattern although they act: one act already reaches
everything beneath the scope it names (ADR-0027), so a pattern names several
subtrees rather than opening a wider one, and the exit is non-zero unless
every one of them applied.

**Not done.** The VS Code extension has no filter — its surface is its own and
its language is the one place TypeScript lives. The PowerShell module is
untouched: it already obeys, and widening the rule to the other 129 parameters
is a reading of each one, not a change of this kind. `--follow` re-matches its
pattern at every notice, which is built but proved only in the unit tests, not
against a live roll. ADR-0059 is the other agent's this session and was read,
not edited; the decision index was not regenerated, since nothing here changes
a record's In brief.

## Amendment, 2026-09-20: a face holds more than one cluster and says which

The amendment of 2026-09-14, ruling 1, landed two rolls side by side and wrote
down what it had not built: *from it an operator navigates to another Xmip
cluster when allowed to* — *one page navigating between them is what stays
queued*. That gap is what the owner met with `-Cluster C1` and `-Cluster C2`
rolling at once, and it was wider than a missing page:

- **The prompt reported C2 and said nothing of C1.** `Start-XmipTest` calls
  `PromptMonitor.Follow` on every start (amendment of 2026-09-18), so the last
  roll started won and the segment silently followed one publication of two.
- **The web views showed neither.** A host started without `-Snapshot` falls
  back to its own `gui.toml`, which names the native surface, and the page
  read `NATIVE — no runtime library at … · nothing recorded · 0 node(s)`.
- **The documented easy path refused itself.** `Get-XmipTestStatus |
  Start-XmipOperationWeb` piped two objects at a `[string]` parameter, and the
  second host found 5087 held.

**Nothing is added together, at any surface.** A cluster is a whole scope tree
with its own root (ADR-0027), and the amendment of 2026-09-19 already settled
what a surface may do with several of anything: a sum over several scopes is a
figure at a scope that is not in the tree, and a rollup over several is the same
invention (ADR-0041). Two clusters are two publications, side by side, and no
banner, tile, figure or prompt ever spans them. What is shared is the face.

- **`ClusterSurfaces` in `Xmip.Surface`** is one `IOperatorSurface` per cluster
  with a name above them — the shape chosen over one surface that answers per
  cluster, because that second shape would put a cluster argument on every call
  of clause 1's interface and invite exactly the rollup this record forbids.
  A cluster is named once, when the set is opened, from what its publisher says:
  `[run].cluster`, else the one first segment every published scope shares. Kept,
  not re-read — **a cluster keeps its name and its place in the chooser whatever
  becomes of its publisher**, and does not vanish from under the operator's
  hand. A roll that ends leaves its file, so its last publication still stands
  and reads as one (clause 3); a cluster whose surface answers nothing at all —
  the file taken away — is still in the chooser and says it has stopped
  publishing.
  **Two surfaces naming one cluster are REFUSED**, for the reason
  `Start-XmipTest` refuses a cluster already rolling: a face that held two could
  not say which it was showing. `Xmip.Surface.Test` proves the two, the one, the
  roll that ends mid-read and the refusal.
- **A host names its clusters in its document or on its line.** `Xmip:Snapshot`
  takes a path as before or a list — `Snapshot = ["…/C1-snapshot.xmip", …]`,
  `--Xmip:Snapshot:0=… --Xmip:Snapshot:1=…`. A list wins over a path, because
  the two reach the same key from different sources and a line naming two
  clusters must not be quietly replaced by the one the shipped document names.
- **`Start-XmipOperationWeb` takes several and starts one host.**
  `Get-XmipTestStatus | Start-XmipOperationWeb` over two rolls is one host
  serving both. The parameter is `[string[]]`, still bound by property name from
  the pipeline, and the command gathers the pipeline in `process` and starts the
  host once in `end`; before, the body was one `end` block and a second object
  produced a refusal rather than a second cluster.
- **The three views say which cluster they are on, and move between them.**
  The cluster is in the address — `?cluster=C2` — so a link carries it, a reload
  keeps it, and two tabs watch two clusters. The chooser sits at the head of the
  **run line**, not on a line of its own: the owner has said twice that these
  views are crowded, there is a run line and a filter line already, and which
  cluster a view shows belongs beside what that run was started with. A host
  holding one cluster draws nothing new and writes the addresses it always
  wrote. Every link out of a view carries its cluster, since a link that dropped
  it would land on the other cluster's tree at a scope that is not in it; and
  moving cluster starts the drill and the filter over, for the same reason.
  `ClusterView` is where a page reads the set, names what it chose and follows
  that cluster's change feed — written once, as clause 1 asks, and it replaced
  the same watch copied into all three pages.
- **The prompt says there is more than it shows.** It still reads one
  publication, and the segment is untouched but for one thing: where the session
  named more rolls than the one it follows, the name carries how many it is not
  showing — `[C2+1 ≡ R:5.3K P:60 S:60]`, the count in the gray this segment
  already gives what it has no figure for. None beside is nothing on the line,
  as everything else here. The others are **named by the session**, never counted
  from files in a directory: `Start-XmipTest` says what is rolling when it
  follows the roll it started, and `Stop-XmipTest` says it again when one ends,
  so the count cannot outlive the cluster. Clause 3 holds — a surface is stated.

**The executable owes one thing, and it is not several clusters.** `xmip-cli`
answers one question at one scope and ends; it has no session to navigate and
nothing it could combine. What it lacked over two rolls was a way to say *which*
without editing `cli.toml`, so it gains `--snapshot <path>`, between
`--remote` and `--runtime` in the precedence the amendment of 2026-09-18 set,
and reads the first where a document names several. The desktop routes to the
same pages and holds its one surface as a set of one. The VS Code extension is
untouched: its surface is its own, and this changes nothing it reads.

**R, P and S are a rate, not a total.** The owner, the same day, on the segment
this amendment had just widened: *the CLI/PowerShell status number does not mean
anything over time. There has to be a logical cap on summarizing the R, P, S, T
and F numbers or do a completely different prompt visualization.* Asked to
choose between a rate, a rolling window and a sparkline, he picked **the rate —
what is moving now**. A total is bounded by uptime and grows whatever happens; a
rate is bounded by throughput, and it can say `R:0/s`, **stalled**, which a
rising total can never say. That is the whole of the change.

- `[C1 ≡ R:1.2K/s P:240/s S:238/s]`. Everything else on the line is exactly as
  the owner left it — the K/M/G ladder, the hotter and icier trend, posh-git's
  yellow brackets and cyan, the `≡` when square, the node or cluster in front,
  T and F only when above zero. This changes what the number means, not how the
  line looks.
- **T and F stay counts.** A retry total and a failure total mean something and
  should be small, and they keep the rule they already had.
- **One publication is no interval and therefore no rate**, and that is the dash
  this segment already shows for a figure nobody published — never `0/s`,
  because on this line `0/s` means stalled and *not known yet* is not stalled.
  So does a figure that fell: a counter only falls where its publisher started
  over, and two publications of two runs are not an interval.
- **The calculation is `FigureFlow` in `Xmip.Surface`**, so a second face reads
  one rate rather than computing its own (clause 1). The clock is the reader's:
  a published snapshot carries no observation time for its counts, and the
  prompt reads at every notice, so the interval between two reads is the
  interval between two publications. A trickle is written `0.3/s` and never
  rounded to `0/s`, on the same *one decimal below ten of a unit* the K, M and G
  ladder already uses.
- **The trend color still earns its place, and the judgment is stated rather
  than assumed.** Over a total it answered *is anything moving*, which the rate
  now answers outright; over a rate it answers a different question — *is the
  rate climbing or falling*, whether a cluster is speeding up or winding down —
  and no digit on the line says that, because `1.2K/s` is `1.2K/s` across a wide
  band. The rule that a number below a thousand is not painted holds for the
  reason it always did: 238/s to 241/s is visible in the digits.
- **The executable keeps totals, and this record says so rather than leaving the
  two surfaces silently different** (ADR-0014's amendment). An invocation is one
  sample, with no interval; a rate from a single reading would be the average
  over the publisher's whole uptime, which is the number being retired. With
  `--follow` there are samples, and clause 10's JSON Lines already carry each
  document's figures, so a program computes the rate exactly rather than being
  handed a rounded one. The web board is unchanged and was already right: its
  stage tiles have said *+412 last round · 240/s* since `English.Flow` was
  written, and the prompt was the one surface still saying a total.

**Judged, and the owner's to overrule.** `+1` glued to the name, rather than a
word or a second bracket, because space on a console line is precious and
posh-git's own `+` never sits against the branch name. The chooser on the run
line rather than in the top bar beside Configuration, Monitor and Topology,
because
the top bar is what a view *is* and the run line is what it is *of*. A cluster
the host does not hold falls back to the first rather than refusing, because a
roll that ended leaves links behind. And the surface relay serves the first
cluster alone: a remote surface reads one tree, and a tree of two clusters is a
scope in neither.

## Amendment, 2026-09-24: scope containment has two writers and one set of cases

**Struck by the owner, 2026-09-24:** *Code shall be uniquely placed, used by
others, who in turn have unique code used by others. It is common sense.* Two
writers held to one set of cases are two copies, and a language boundary is no
reason for a second: the surface calls across it. The amendment "one
implementation, and the surfaces call the runtime's exports", below, replaces
this one; `src/scope-vector.xmip` and both tests that read it are gone. What
follows is kept as it was ruled, so the record shows what was struck.

Open problem 25, row k: `ScopeTree.Beneath` read a scope by its path, the
scheme and the authority gone as ADR-0027 clause 3 says, while the runtime's
`observe` compared the whole text — so `xmip://edge-01/n/receive/a` was
beneath `xmip:///n` on a surface and not in the snapshot that paused it.

**The rule is `observe::Scope` in the runtime and `ScopeTree` on the
surfaces, both on purpose.** `Scope::contains` is what the snapshot and the
activity log answer by. Clause 1 keeps the scope tree in `Xmip.Surface`,
and it stays there: the owner, 2026-09-24, ruled that `ScopeTree` keeps its
own writing, because a surface loads no Rust library — the snapshot and
remote surfaces run with no runtime beside them, and a board compares
thousands of records at a time.

**One set of cases holds the two to one rule.**
`src/scope-vector.xmip` in xmip-core-observe is the statement: each case a
scope, a candidate, whether one contains the other, and where useful the
path and whether it is the root. A test in `observe` reads it and
`ScopeTreeTest` in `Xmip.Surface.Test` reads the same file, copied beside
the test assembly from the estate checkout. A change to the rule is a
change to that file first, and fails whichever writer did not follow.

The cases cover the root in its four spellings, the authority on either
side, text without the scheme, a slash at either end, the lower-case scheme
(`XMIP:///C1` is a path), and a prefix of segments rather than of
characters (`n` does not contain `nx`). A query and a fragment are not
stripped on either side; nothing the estate publishes carries one yet, and
the cases record that behavior so a change to it lands in both at once.

## Amendment, 2026-09-24: the command line and PowerShell share, down the layers

The owner, 2026-09-24: *Force some love down the layers, CLI and PowerShell
shall share.* Clause 1 already said what the .NET surfaces share; an audit the
same day (open problem 25) found the executable and the PowerShell module
still writing several of the same answers twice, and the cmdlets short of
what the executable could do. Each moved to the lowest layer both already
reach — `Xmip.Abi` where the answer is the binding's, `Xmip.Surface` where it
is the model's — and each face now renders it; neither writes it.

- **Which surface an invocation reads**, the line over the document —
  `--remote`, `--snapshot`, `--runtime`, then the document, then the runtime
  rule — is `SurfaceChoice.Stated` over a `SurfaceLine`, and whether it
  answers is `SurfaceChoice.Answering`. The executable, the prompt and every
  cmdlet that reads a scope ask it. So `Get-XmipHealth`, `Suspend-XmipScope`
  and `Resume-XmipScope` take `-Remote`, `-Snapshot` and `-Library` as named
  parameters in the executable's order, `-Library` is no longer mandatory, and
  with none of them the module's own `powershell.toml` decides, as
  `cli.toml` decides for the executable: clause 1's one discovery rule,
  reaching the cmdlets at last. `Test-XmipNodeConfiguration -Library` finds
  its runtime by `RuntimeLibrary.Stated`, as `xmip-cli validate --runtime`.
- **What a scope argument selects** is `ScopeSelection`, moved out of the
  executable: the cmdlets' `-Scope` takes a wildcard over the scopes that
  exist, answered per topmost scope and never rolled up, and refuses one
  that names nothing with the executable's REFUSED sentence — the amendment
  of 2026-09-19 carried to the module it had left untouched.
- **The two acts** are `IOperatorSurface.Control` on every surface; the
  cmdlets' own pause and resume over the binding are gone.
- **A validation** is the `ConfigurationVerdict` `xmip-cli validate`
  renders; `Test-XmipNodeConfiguration` emits it in place of a shape of its
  own.
- **What a status code means** is `StatusMeaning` in `Xmip.Abi`, and a code
  the header does not define is `unknown` on both faces (the cmdlet said
  `Unknown`). **The two boundaries** are `AbiBoundaries`, and `Get-XmipAbi`
  now says the operator boundary too. **Whether a probed module conforms**
  is `ModuleProbe.Result.Complaint`, which the cmdlet now reports as the
  executable always exited on it.
- **A mood in text** is `English.Mood`'s word, lower case, on every command
  (`xmip-cli health` printed the enum's name); **a figure** is
  `English.Figure`'s, for the executable and the topology inspector alike;
  **nothing at a scope** is `English.NothingAt`'s sentence on both faces.

Each rule is tested once, where it lives — `Xmip.Surface.Test` and
`Xmip.Abi.Test` — and the faces' tests call through it. What the estate
module (`Xmip/`, the script module) repeats of `Xmip.Surface` — a node's
declared capability, a snapshot read record by record, the worst leaf — is
not moved: no record says whether that module may load a built assembly, and
the question is the owner's (open problem 25). *(Moved the same day: the
script module loads the operator module and calls it — the next amendment.)*

## Amendment, 2026-09-24: one implementation, and the surfaces call the runtime's exports

The owner, 2026-09-24: *Code shall be uniquely placed, used by others, who in
turn have unique code used by others. It is common sense.* And, against
collapsing everything into one place: layered, one home per concept. The
amendment "scope containment has two writers and one set of cases", above, is
struck by it. Each rule below has one implementation, in the crate that owns
it; the runtime's native library forwards it to the surfaces as a C export —
one call into the owner and no logic of its own (`xmip_operate.h` section 7,
ADR-0027's amendment of the same date); `Xmip.Abi` binds each export once
(`RuntimeRules`); and every surface calls it.

| Concept | The one implementation | Export | Callers |
|---|---|---|---|
| Scope containment, a scope's parts | `node::Scope::contains`, `Scope::segments` (xmip-core-node, since 2026-11-13; ADR-0027, amendment of that date) | `xmip_scope_contains_v1`, `xmip_scope_parts_v1` | `ScopeTree.Beneath` and `Parts`, and through them `ScopeIndex`, `ScopePattern`, every face, and the script module's `Get-XmipTestResult` |
| The stage words, a declaration's parse | `node::Stage::WORDS`, `Stage::declared` (xmip-core-node) | `xmip_stage_words_v1`, `xmip_stage_declared_v1` | `ScopeTree.Stages`, `NodeCapability.Ordered`, and the script module's `ConvertTo-XmipNodeCapability`, its RoundTrip refusal and its roster reading |
| A mood's word, the mood a word names, its color's name | `observe::Health::word`, `named`, `color` (xmip-core-observe) | `xmip_health_word_v1`, `xmip_health_named_v1`, `xmip_health_color_v1` | `English.Mood`, `MoodOf`, `Color`, and through them `SnapshotOperator`, the GUI (`MoodClass`), the prompt (`SegmentRender.Traffic`), the command line and `Get-XmipTestResult`; the System Tests' publisher, which is Rust, calls `Health::word` and `named` itself |
| The worst-first order | `observe::Standing` and `Standing::worst_first` (xmip-core-observe), which `Snapshot::health` sorts by | `xmip_health_order_v1` | `ScopeTree.WorstFirst`, `Worst` and `Branches`, `ScopeIndex` (one call per publication, every "which is worse" after it a lookup of the runtime's answer), the prompt's worst stage and `Get-XmipTestResult -Worst` |
| Runtime discovery | `RuntimeLibrary` (`Xmip.Surface`) | none: it finds the library the others are called in | every .NET surface and, through the operator module, the script module |

- **Every surface loads the runtime library**, a snapshot or a remote one as
  much as a native one. `RuntimeLibrary.Rules` loads it once per process: the
  library the surface's own configuration found (`Find`, `Stated`), else the
  rule with nothing configured, beside `Xmip.Surface`'s own assembly — beside
  the executable, or beside the module in PowerShell. A surface with no
  runtime says where it looked and how to put one there, and answers no rule
  from a copy. "A surface loads no Rust library", the reason of the struck
  amendment, is withdrawn with it.
- **Runtime discovery is the one rule a surface cannot ask the runtime for**:
  it has to find the library before it can call anything in it, so the rule
  is written once, in `RuntimeLibrary`, and nowhere else. The Rust copy the
  language server used (`abi::runtime_library`) is deleted, and the server
  looks for no library of its own: it loads the one `--runtime` names, which
  the VS Code extension passes from its `xmip.runtime.library` setting, and
  says on every validation when none is named. A Rust process cannot call a
  .NET rule, and a .NET surface cannot call a Rust one before the library is
  found; one writing, and the Rust consumer told, is the only way to one.
- **In a composed estate the runtime lies beside every .NET output.**
  `Xmip.Abi`'s project copies the library `cargo build` leaves in
  xmip-core-runtime's `target/debug` into the output of everything that
  references it — the cli, the PowerShell module, the GUI hosts and each test
  project — where the rule's last resort finds it. A deployment puts its own
  there.
- **The script module uses the operator module.** `Xmip/` builds
  `Xmip.PowerShell` once per change into `.local-work/operator/<key>`, the key
  naming what it is built from, and the first command that needs it imports
  its binary module from there — never from the project's `bin/`, which it
  would lock, and without the prompt integration (`Import-XmipOperatorModule`;
  note of 2026-10-13). `ConvertTo-XmipNodeCapability` calls
  `NodeCapability.Ordered`; `Get-XmipTestResult` reads a snapshot through
  `SnapshotOperator`, which now says the scope it publishes at (`Root()`),
  lists it worst first and names the worst by `ScopeTree.Worst`. Its word
  list, its TOML walk and its mood ranking are gone.
- **The stylesheet paints names, not moods.** An element in a mood carries the
  mood's word and its color's name (`MoodClass`); the sheet renders each name
  to its token as `--mood` and decides no mood's color (ADR-0041's amendment
  of 2026-09-14, corrected the same day).
- **Each rule is tested once, where it is written** — `observe`'s `scope.rs`
  and `health.rs`, `node`'s `stage.rs` — and the runtime's `rule.rs` (`src/ffi/`) proves
  each export forwards and has the shape `xmip-core-abi` declares.
  `Xmip.Abi.Test` proves the crossing, `Xmip.Surface.Test` that the surface
  returns what the export returns, and `test/XmipTest.Test.ps1` and
  `Xmip.Gui.Test`'s `StylesheetTest` that no copy is written again.

## Amendment, 2026-09-24: the last cross-language copies, and a publication read once

The amendment above left seven copies standing, each written in Rust and
again in .NET (open problem 25, "still to do in phase B"), and one set of
presets in the wrong crate. The owner's rule of the same day applies to each
unchanged: one implementation in the crate that owns it, a one-line forwarder
in the runtime's library, one binding in `Xmip.Abi`, and callers.

| Concept | The one implementation | Export | Callers | Copies removed |
|---|---|---|---|---|
| The rollup: a parent is Fine or Holding | `observe::Health::rolled` | `xmip_health_rolled_v1` | `ScopeTree.Rolled`, and through it `Rollup`, `Branches`, `ScopeIndex`, `English.Rollup`, `MoodClass` and every face; `Snapshot::worst` in Rust | `ScopeTree.Rolled`'s own comparison; `Snapshot::worst`'s inline one |
| Counted words and the kind a stage counts | `observe::Counted::word`, `named`, `ALL`, `at` (new `observe/.src/counted.rs`, `Counted` moved there) | `xmip_counted_word_v1`, `xmip_stage_counted_v1` | `English.Kind` (the command line's figure names), `ScopeTree.CountedAt` (the board's tiles, the prompt); the System Tests and the publication reader in Rust | the System Tests' `counted_name`, `counted_named` and `COUNTED`; `SnapshotOperator.ParseCounted`; `ScopeTree.CountedAt`'s table; `MeasureCommand`'s six literal keys |
| Whether a stage pauses, what a thing at it is called | `node::Stage::pausable`, `Stage::location` | `xmip_stage_pausable_v1`, `xmip_stage_location_v1` | `ScopeTree.Pausable` (the Cluster page's pause button), `ScopeTree.Location` (the Configuration page's kind) | `Cluster.razor`'s `IsPausable`; `Configuration.razor`'s three stage cases |
| A node's capability evidence and a run's entry for it | `node::Capability` (`evidence`, `from_evidence`, `entry`, `from_entry`; new `node/src/capability.rs`, moved from the System Tests) and where the record sits, `observe::capability` (`scope`, `declared`) | `xmip_capability_published_v1`, `xmip_capability_entry_v1` | `NodeCapability.Declared` (now given the record's scope, and null for any other record), `NodeCapability.Started`, and through them `ScopeIndex`, `RunHeader` and the Configuration page's kind | the System Tests' `Capability` and its hand-built `name=a+b` in the roster and the run; `NodeCapability`'s `declares `/`; online;` parse and its `=` split; `ScopeIndex.Declaration`'s and `Configuration.razor`'s test of a leaf called `capability` |
| The topology model and its words (node kind, origin, pattern) | `observe::topology` (`Topology`, `TopologyNode`, `TopologyLink`, `NodeKind`, `Origin`, `Pattern`), moved from the System Tests | section 8, as values | the System Tests draw with it; every surface reads it through the reader below | the System Tests' string-typed model; `SnapshotOperator.ParseNodeKind`, `ParseOrigin`, `ParsePattern` |
| The run header | `observe::Run`, moved from the System Tests (which keeps only `run::started`, filling it) | section 8 | `RunHeader.From` | `RunHeader.Read`'s TOML walk |
| A publication's shape: its keys, its words, what an unknown word reads as | `observe::Publication` (`of`, `whole`, `to_toml`, `read`, `snapshot`) | section 8: `xmip_publication_read_v1` and its seven companions (ADR-0027's amendment of the same date) | `SnapshotOperator` through `Xmip.Abi`'s `PublicationReader`, and the System Tests' roll, cluster and nodes in Rust | the System Tests' `SnapshotReport` and its readers; `SnapshotOperator`'s TOML walk (`Rows`, `Text`, `Number`, `Real`, `ParseState`, `ParseObserved`, the topology parse) |
| The history file (a node's throughput over time) | `observe::Curve` (`of`, `to_toml`, `read`; new `observe/.src/curve.rs`) | section 8: `xmip_curve_read_v1`, `xmip_curve_points_v1`, `xmip_curve_free_v1` | `Get-XmipHistory` through the operator module (`PublicationReader.Curve`); the System Tests' `history_toml` | the System Tests' `HistoryReport`/`PointReport`; `Get-XmipHistory`'s `ConvertFrom-Toml` walk and its `-Counted` word list (now refused against the runtime's words) |
| The activity file (the recent items) | `observe::Recent` (`of`, `to_toml`, `read`; new `observe/.src/recent.rs`) and `ItemKind::name`/`named` | none: no surface reads the file yet | the System Tests' `activity_toml` | the System Tests' `ActivityReport`/`ItemReport` and its own `kind_name` word list |
| The language server's validate entrypoint and its shape | `abi::operate::XMIP_VALIDATE_ENTRYPOINT`, `ValidateFn` (and `StartFn` beside it) | — (a Rust-to-Rust copy) | `xmip-lsp`'s `runtime.rs`; the runtime's `ffi/start.rs` proves both exports have the declared shape | `runtime.rs`'s own `ENTRYPOINT` bytes and `ValidateFn` |

- **A publication is read in one place.** `SnapshotOperator` hands the file's
  text to the runtime and builds its index from what comes back; it names no
  key and no word. What a reader does not know it decides once, in
  `observe::Publication`: a mood no one is called is Stressed, so it shows (the
  surface's rule until now); a counted kind no one is called is skipped (the
  System Tests' rule until now — the surface counted it as Streams, which
  inflated a figure); a topology word falls back as the surface's did. A count
  crosses at the scope it was recorded at: the surface put every count at the
  publication's own scope, which only a roll's file made true.
- **Where a node publishes its capability is the snapshot's to say.** A
  surface asks whether a record is a node's declaration by giving the runtime
  its scope; it no longer reads meaning from a leaf's name.
- **The topology's parents are Fine or Holding.** ADR-0041 already decided
  it: the System Tests draw the cluster, a node, a stage, an endpoint and the
  shared store in the mood of a record at its own scope, else
  `Health::rolled` over the worst beneath it, with that record's evidence; a
  link, which is no parent, keeps the worst leaf at either end. Until
  2026-09-24 a parent carried its worst leaf's own mood.
- **The history file and the activity file each have one writing.** A
  history is `observe::Curve`, read for `Get-XmipHistory` by the runtime; the
  cmdlet walks no TOML and refuses a counted word the runtime does not name.
  The activity file is `observe::Recent`; nothing outside the System Tests
  reads it yet, so it has no export — the day a surface reads it, it reads
  through one beside the curve's.
- **Message treatment presets are `message`'s.** `MessageTreatment::CONVERSATION`,
  `BUSINESS` and `PASS_THROUGH` are associated constants beside the type, and
  `Default` is `BUSINESS`; the runtime's `generation.rs` wrote them as three
  functions and is left with the generation itself.

Tested once where each is written — `observe`'s `health.rs`, `counted.rs`,
`capability.rs`, `topology.rs`, `publication.rs`, `curve.rs` and `recent.rs`, `node`'s `stage.rs` and
`capability.rs`, `message`'s `lib.rs` — with the runtime's `rule.rs`,
`rule/node.rs` and `publication.rs` proving each export forwards and has the
declared shape, `Xmip.Abi.Test` the crossing, and `Xmip.Surface.Test` that
the surface answers what the export answers.

## Amendment, 2026-09-25: the surfaces audit through one class

ADR-0062: every Xmip program audits through `xmip-core-audit`. What the .NET
surfaces share for it is `Xmip.Surface`'s `ProgramAudit`: the program's
name, the directory its configuration names (`Xmip:AuditDirectory`, resolved
as `Xmip:RuntimeLibrary` is), `Record`, `Failed` — one exception, one record
— and `WatchUnhandled`, each a call into the runtime's `xmip_audit_v1`
(ADR-0027, amendment of the same date) and none a record of its own. When
the runtime's library cannot be loaded at all, `ProgramAudit` writes one
entry to the operating system's log itself, saying why; that writer,
`OperatingSystemLog`, is the only one in .NET. The two GUI hosts add
`Xmip.Gui`'s `AuditLoggerProvider`, which makes every error a host logs a
record — a Blazor circuit that dies among them — and the web host a
`CircuitHandler` for who was connected; the command line records each
command and its exit, and the PowerShell module every cmdlet's failure
through one base class and the prompt's failures where it used to swallow
them.

## Amendment, 2026-09-25: one cluster row, a topology that drills by address, and traffic on the line

The owner, on the web monitor over a roll: *Configuration looks weird, two
headers for the cluster*; *Topology does not work, one can't drill down to
nodes*; *even when testing, the topology does not show configured traffic or
its usage.* Each was reproduced over a real publication — cluster T1, nodes
alpha, beta and gamma declaring receive, process and send — before it was
changed, and each was a fault of its own layer.

- **Configuration: the cluster heads the tree once.** The page drew a row of
  its own above the tree — the cluster's name taken from the first segment of
  a scope, its rollup, its worst leaf — and the tree's first row was the same
  cluster again. The row above is gone; the tree's cluster row carries its
  problem link and a link to the same thing on the Topology, as every row the
  topology draws now does. A row's kind is what the publisher's topology says
  the thing is (`observe::topology`: cluster, node, stage, endpoint, and
  beneath an endpoint the technology), where a topology is published: read
  from the depth alone, a System Tests cluster — its nodes beneath a `node`
  segment — came out one level off, the nodes' rollup branch saying *node*,
  a node *scope*, a receive stage *receive location*. Without a topology the
  depth is all there is and decides as before.
- **Topology: the drill is in the address, and every node is a link.** The
  canvas opened on the cluster alone — one box, no line, since every link ran
  inside it — and the only way down was a click that selected it and a
  button in the inspector, neither of which a prerendered page can press and
  nothing linked to. Now the canvas opens on the one top-level thing there is,
  so a cluster shows its nodes and the handoffs between them at once; the node
  open is `?focus=<id>` in the address (`ScopeLink.TopologyAt`), so the trail
  is links, a reload keeps the place and cluster → node → stage → endpoint is
  a chain of addresses; every node on the canvas is a link, to its own drill
  where something is beneath it and to its Configuration row where nothing is
  (ruling 4 of 2026-09-14); and the inspector says the open node in full with
  its Configuration and Monitor links, lists what is beneath it with the same
  three links each, and lists every link inside it. A line is still selected
  by a click, for its whole record.
- **Traffic: configured and observed, and what passed, on the line.** The
  fault was in what the System Tests published. It drew a link only for a pair
  of stages a handoff had crossed, marked every one `both` whether or not
  anything configured it, and wrote a rate of zero always. So a path the
  roster configured and nobody used was not drawn at all, and usage was a
  total with no rate. `topology.rs` now draws every pair the roster configures
  when the run hands RoundTrip along declared stages — receive to each node
  that declared process, process to each that declared send, since the
  roster picks one by a hash of the pair — `configured` with volume zero and
  evidence saying no handoff was observed, `both` once a hop crossed it, and
  `observed` for a hop no configuration declares. The rate is the rise in a
  link's volume over the seconds between two publications, and it is a model
  rule, so it is written once in `observe`, `Topology::rate_since`, and the
  roll states it; no surface computes one (superseded by the amendment of
  2026-11-10: over a window of thirty seconds, `topology::window::Window`,
  which every publisher states). The view draws what was stated:
  each line carries `English.Traffic` — `598 · 8.7/s`, or
  `configured · no traffic observed` on a dashed line — and the per-second
  wording is `English.Rate`, which the board's `English.Flow` now calls
  rather than writing its own.
- **Found on the way: a roll the status could not follow and the stop left
  behind.** A brutal roll's first round outlasted the three silent rounds
  after which the cluster judges a node hung, so every node was killed and
  restarted into the same wait — hundreds of processes, most of them gone or
  not yet a child by the time `Get-XmipTestStatus` read their parent, which
  therefore said *Nodes: none*, and `Stop-XmipTest` asked none of them to
  leave and ended their cluster under seventeen. A node that has not published
  once is now starting, not hung, for two minutes (the System Tests'
  `cluster/member.rs`; superseded by the amendment of 2026-09-26: ten
  seconds, and liveness by beats rather than rounds); a node is its roll's by the tree or by the location it
  declared in the roll's cluster (ADR-0053); and after the cluster
  `Stop-XmipTest` ends every process declared in it.

Proved by `Xmip.Gui.Test` (`ClusterTopologyTest`: one cluster row, the kinds
the publisher says, every node a link, the drill by address, configured and
observed traffic both drawn and said), `Xmip.Surface.Test` (the fixture's
three links with their origins and rates, `English.Traffic`), `observe`'s
`topology.rs` (`rate_since`; superseded by the amendment of 2026-11-10:
`topology/window.rs`), the System Tests' `topology.rs` (a configured
path drawn before its first handoff) and `cluster.rs` (a starting node is not
restarted), and `test/XmipTest.Test.ps1` (a stopped roll ends every process
declared in its cluster and nothing declared in another).

## Amendment, 2026-09-25: the topology's words from observe, the nodes counted, and an open node framed

Four things left over from the amendment above, each fixed in its own layer.

- **The words are observe's.** The web GUI kept a word list of its own for a
  topology kind, an origin and a pattern (`TopologyWords`): the class each was
  styled by, and the name a person read — *virtual machine*, *configured and
  observed*, *Publish → consume*. `observe::topology` writes both once now,
  `word` and `name` beside each value; the runtime forwards them by value
  (`xmip_topology_kind_words_v1`, `…_origin_…`, `…_pattern_…`, section 8 of
  `xmip_operate.h`); `Xmip.Abi` binds them (`PublicationReader.Words`); and
  `English.Word` and `English.Name` are what a surface calls, as it calls
  `English.Mood` for a mood. The GUI's copy is gone. A class is now the
  published word, so `publishconsume` became `publish-consume`.
- **The nodes are what the publisher draws as nodes.** The Monitor over a
  cluster of three said *1 node(s)*: it counted the scopes directly beneath
  the root, and a roll puts its cluster there and its nodes beneath
  `xmip:///<cluster>/node`. `IOperatorSurface.NodeScopes` is the one answer —
  the topology's things of kind node, where a topology is published, and the
  scopes beneath the root only where none is, which is a node's own
  publication — and the Monitor counts and lists what it gives.
- **The crumb at the root leads somewhere.** The Monitor's crumb linked the
  root to `configuration#s-xmip----`, an anchor no row carries, since the
  tree begins beneath the root. `ScopeLink.Configuration` writes the root as
  the tree itself, from its top.
- **An open node is framed, and what leaves it goes outside.** Open at a
  node, the canvas drew the node's children and beside them every other
  top-level thing — the cluster's box, with the other nodes' traffic drawn
  into it. Now it draws the node's frame, labeled with the node, and its
  children; a line that leaves the node runs to one marker outside the frame
  labeled *outside*, and the inspector names that end the same way.

Proved by `observe`'s `topology.rs`, the runtime's `ffi/topology.rs` and
`wire.rs`, `Xmip.Abi.Test` (`RuntimeRulesTest`, `OperateAbiTest`),
`Xmip.Surface.Test` (`EnglishTest`, `ClusterSnapshotTest`: the fixture's
three nodes) and `Xmip.Gui.Test` (`ClusterTopologyTest`: the Monitor's three
nodes, an open node framed with its traffic outside; `ThreeViewsTest`: the
root's crumb).


## Amendment, 2026-09-25: the node a scope is on is observe's

Open problem 25, row q. The Monitor's rows named a record's node by
`ScopeTree.Node`, which took the first segment — the cluster, for every
record a roll publishes under `xmip:///<cluster>/node/<name>` — while the
prompt's `SegmentRender.At` looked for the literal `node` segment itself, and
`ScopeTree.Stage` and `ScopeIndex` took any stage word anywhere, so a node
called `send` read as a stage. The scope's shape was known in three places and
known three ways.

`observe::Scope::node` and `observe::Scope::stage` are the one reading: the
node is the segment after the `node` marker beneath the cluster, and none
where there is no marker — the cluster is never a node; the stage is the
first stage word beneath the node, or beneath the cluster where the scope is
on no node. The runtime forwards both as `xmip_scope_node_v1` (ADR-0027,
amendment 2026-09-25), `RuntimeRules.Node` binds it, and `ScopeTree.Node`
and `ScopeTree.Stage` call it; `SegmentRender.At` asks `ScopeTree.Node` of
the prefix every record shares, and `ScopeIndex` files a record under
`ScopeTree.Stage`. No surface reads the marker or a stage's position any
more.

Proved by `observe`'s `scope.rs`, the runtime's `ffi/rule.rs`,
`Xmip.Abi.Test` (`RuntimeRulesTest`, `OperateAbiTest`),
`Xmip.Surface.Test` (`ScopeTreeTest`: the surface returns what the export
returns), `Xmip.Gui.Test` (`TwoClustersTest`: a Monitor row names `gamma`,
the rollup no node and no row the cluster) and the PowerShell prompt's
tests.

## Amendment, 2026-09-26: a node is alive by its beats, and starting for ten seconds

The owner, 2026-09-26: a System Tests node that has not shown it is alive
counts as starting for **ten seconds**, after which its silence is a hang and
the cluster restarts it. The two minutes of the amendment of 2026-09-25 were
an agent's number, and they treated the symptom. The cluster judged a node
silent by the rounds it published, and a brutal roll's first round takes far
longer than ten seconds with seventeen nodes on sixteen cores, so any
allowance measured in rounds either restarts a node that is working or waits
minutes for one that hangs. The same day the owner set the scale: *If
something takes more than a millisecond, apart from load, something is
wrong.*

Liveness is now separated from round completion. A node beats (the
System Tests' `heartbeat.rs`). Its first beat is the first thing it does —
the command line read, then the beat, before it audits, declares itself or
loads a test — and lands within milliseconds of the process being asked to
start (tens of milliseconds measured on the owner's machine, the operating
system's own start-up included). Then it beats every tenth of a second from
a thread of its own. The beat travels on the channel the node already had:
a file in the directory its publication is in, `<name>.beat` beside
`<name>.xmip`, holding when it beat and how many rounds it had finished. It
is kept tiny and is a plain overwrite, neither flushed nor renamed, because a
beat ten times a second must cost no more than a small write; rewriting the
whole publication that often would not. It is the System Tests' and not
observe's, because only the cluster reads it; no surface does. The cluster
(`cluster/liveness.rs`) tells each node the interval it judges by, and ten
seconds stays the outer bound: a node is hung when it has not beaten within
ten seconds of its start, or has not beaten for ten seconds — a hundred
beats — after its last one. How long a round takes decides nothing, and neither does
how long the cluster takes: it reads a node's beat again right before it
judges that node, because its own pass over every publication outlasted ten
seconds in the first live brutal roll and restarted the nodes it had read
first.

That pass was itself the defect the owner's millisecond names, and it was
measured. On nineteen brutal nodes' publications, 2.1 MB between them, in the
debug build `Start-XmipTest` runs: reading them took 5.5 ms, parsing them
6.75 s, merging and the rollup 46 ms, serializing the cluster's own file
0.64 s, and the roll's parse of that file 5.4 s. The cluster read every node's
file every 25 ms, parsed each that had changed, rebuilt its view and
published it every tick, whether or not anything in it had changed. Now a
pass reads each node's beat alone, and reads and parses a node's publication
only when the beat's round count moves (a node beats at once when it
finishes a round, so none is missed); the view is rebuilt, and the cluster's
file written, only when a node's round was read or what the cluster says of a
node's process changed; and the System Tests build their dependencies
optimized in the debug profile, since toml and serde unoptimized were twenty
times slower. Measured again: a pass over an idle node costs about a third of
a millisecond (a test holds it under one, and that nothing is parsed
again), and all nineteen publications parse in 0.32 s, serialize in 0.16 s
and re-read in 0.35 s — work done once per change, not per tick. A node
that beats and has not finished a round is *starting: beating, its first
round under way*; one that has not beaten is *starting, no beat yet*; a
restart says the node stopped beating.

Proved by the System Tests' `cluster/liveness.rs` (ten seconds from the start,
ten seconds after the last beat, and never a round), `heartbeat.rs` (the
first beat is on disk when the heartbeat starts, within milliseconds, and
beats go on between rounds), and `cluster.rs`: a spawned node's first beat
lands within a second of the spawn — generous for a loaded runner, and not
seconds — a node that beats but has not finished a round is never restarted,
a node that never beats is restarted once its allowance is over, and a node
that stops beating is restarted, a yellow.

## Alternatives considered

**A `Xmip.Surface` repository of its own.** Rejected for now: it would be a
fifth .NET project with one consumer group; the ABI repository already hosts
the binding and the surfaces already depend on it. If it grows a life of its
own, ADR-0016 says how it moves.

**Keep `SampleOperator` for demos.** Rejected: a surface that invents
records is how a stale or fake board goes unnoticed, which is the failure
this record is correcting. A demo reads a published snapshot.

## Provenance

The priority and the ruling on the button are the owner's, 2026-09-11. The
survey, the library, its home and the clauses are the assistant's drafting
of *consolidate, refactor and re-engineer if needed*.

The ruling of 2026-09-24 — scope containment keeps two writers, held
together by one shared set of cases, because a surface loads no Rust library
— is the owner's, and he struck it the same day: *Code shall be uniquely
placed, used by others, who in turn have unique code used by others. It is
common sense.* The amendment that replaces it — one implementation per
concept in its owning crate, forwarded by the runtime's exports and called by
every surface — is the owner's ruling and the lead's design, drafted by the
assistant; the choice of .NET as the one home of runtime discovery, with the
language server told its library, is the assistant's, for the owner to
overrule. ADR-0027's amendment of 2026-09-24 declares the exports, and
ADR-0041's and ADR-0056's amendments point here. The amendment "the last
cross-language copies, and a publication read once" is the assistant's
carrying out of the lead's list of the same day under the same ruling; the
reader's choices for a word nobody knows are the assistant's, for the owner
to overrule; rolling the topology's parents up and giving the history and
activity files one home are the lead's instruction of the same day.

The instruction of 2026-09-24 — the command line and PowerShell share, and
logic goes down the layers — is the owner's; what moved where is the
assistant's drafting of it.

The ten seconds of 2026-09-26 as the outer bound after which silence is a
hang, the first beat within milliseconds and a beat interval well under a
second are the owner's, the same day; separating a node's beats from its
rounds is the lead's design. The tenth of a second, the beat file beside the
publication and its form are the assistant's, for the owner to overrule.

## Amendment, 2026-09-26: every view drills to the problem

The owner: *in the operation web one should be able to drill down to a
problem, regardless of whether I go through the Configuration, Monitor or
Topology view. It is all about solving the problem*, and *I do not care about
looks, I care about data.* Every view is a way into one drill: from any item
that is not healthy, step by step to the failing scope and its evidence — the
reason, the Message and its Journey, the failure-time state. The path is one
model, shared by the three views and by the CLI and PowerShell through their
scope argument, so a problem found in one view is reached the same way from
the others. A number a surface shows is the source's number, or it is a
defect.

Finding the problem, the owner went on, *is being able to drill down to
locations and actual streams to find out what is faulty*: the drill ends at
the Receive or Send Location and the Streams that passed or failed there, each
with its arrival, outcome, reason and evidence, never at a summary.

## Amendment, 2026-09-29: the Topology draws the Parties outside the nodes

The owner: *Something is sending streams to a Xmip Node. A Xmip Node sends
streams to somethings.* The Topology stopped at the nodes: a cluster's
receive stages received from nothing drawn and its send stages delivered to
nothing drawn. What is outside is drawn now, by **Party** (ADR-0019), never
by transport far end — the System Tests' receive and send stages each face 80
and more transports, and a box per far end would be unreadable.

- **A Party is a kind of topology thing.** `observe::NodeKind::Party`, word
  `party`, is declared once in `observe::topology`, crosses as
  `XMIP_TOPOLOGY_PARTY` (15, section 8 of `xmip_operate.h`; the runtime's
  `wire.rs`, `Xmip.Abi`'s `TopologyNodeKind.Party`), and every surface reads
  its word and name from the runtime as it reads every other kind's.
- **One box per Party and side.** A Party that sends into a Receive Location
  is drawn once, linked to each receive stage it sends into; a Party a Send
  Location delivers to is drawn once, linked from each send stage that
  delivers to it. Each link carries what its stage counted
  (`Counted::at`: Streams at receive, Messages at send), its mood the worst
  leaf beneath that stage's endpoints, and its evidence names the transport
  that leaf is under. The Party's box is Fine or Holding over the worst it
  faces (ADR-0041). Which side a Party is on is said by its links, never by
  its id or its name.
- **The System Tests' Party is its own.** A System Tests cluster has one Party,
  `party-x` — the identity its Receive Locations accept and its Send
  Locations present (the System Tests' `identity::PARTY`, written once) — and
  its test peers are the far end of every transport. It is drawn on each side
  it is on.
- **Senders left, receivers right.** Where Parties are drawn the canvas reads
  as the streams run: a Party that sends left of the frame, the things inside
  in columns each after what its links say feeds it, a Party delivered to
  right of the frame. Without Parties the canvas is the ring it was.
- **A Party opens to its transports.** A Party has nothing beneath it and no
  configuration Xmip draws; opened, it is drawn where it stands, selected,
  and the inspector lists every stage it talks to with that stage's
  endpoints, worst first by the runtime's order, each in its state and one
  click from its record.

Proved by the System Tests' `topology.rs` (the Parties, their links, the
aggregated counts and the worst leaf), `observe`'s `topology.rs`, the
runtime's `wire.rs`, `xmip-core-abi`'s `operate/publication.rs`,
`Xmip.Abi.Test` (`OperateAbiTest`: the header's values), `Xmip.Surface.Test`
(`ClusterSnapshotTest`: the fixture's two Parties and their links) and
`Xmip.Gui.Test` (`ClusterTopologyTest`: the sender left of the nodes, the
receiver right, a Party opened to its transports).

Provenance: the owner's words above and his acceptance, on 2026-09-29, of
the proposal they answer — Party boxes left and right of the nodes, a
Party's transports and their state in the inspector, and no box per
transport far end. The ids, the column layout and the aggregation are the
assistant's drafting, for the owner to overrule.

## Amendment, 2026-09-29: a fourth view, the Audit, and the wildcard in Rust

The owner: *The operation web needs an audit view: audited entries in the
clusters. Drill-down, sorting and filtering.* ADR-0062, amendment of this
date, is the record; what it changes here:

- **Four views.** `TopNav` links Configuration, Monitor, Topology and
  Audit, in both hosts. The Audit view is a `ClusterView` like the others —
  the run line, the cluster chooser and the filter box are the same — and it
  reads through `Xmip.Surface`'s `ProgramAudit.Read`, which calls the audit
  capability's one reader across `xmip_audit_read_v1`; the page filters,
  sorts and pages nothing itself. Its drill, filters, sort and page are in
  the address, written by `ScopeLink.Audit`, so the amendment of 2026-09-19's
  *the filter is not carried in the URL* does not hold for this view: a
  record found is a link to send. The Monitor's crumbs link a scope to its
  audit.
- **The wildcard is Rust's.** The matcher clause of the amendment of
  2026-09-19 placed in `ScopePattern` is `observe::wildcard::matches` now,
  forwarded as `xmip_scope_matches_v1` (`xmip_operate.h` section 7) and
  bound as `RuntimeRules.Matches`; `ScopePattern.Matches` calls it, and its
  own copy is deleted. The audit read filters by it, and a rule is placed
  once (the amendment of 2026-09-24). What it matches is unchanged, and
  `ScopePatternTest` holds it; a star before a literal star now backtracks as
  `-like` does.

Provenance: the owner's requirement; the form, the fourth link and the move
are the assistant's, for the owner to overrule.

## Amendment, 2026-09-29: a fifth view, the Event subscriptions, and the role both hosts take

The owner: *Now we need operation to have a view of event subscriptions.
Subscriber, Cluster, Node, Action. One should be able to pause, resume and
remove event subscriptions.* ADR-0065, amendment of this date, is the
record; what it changes here:

- **Five views.** `TopNav` links Configuration, Monitor, Topology, Audit
  and Event subscriptions, in both hosts. The Event subscriptions view is a
  `ClusterView` like the others, and it reads through
  `IOperatorSurface.EventSubscriptions` and acts through
  `IOperatorSurface.Act`; its drill, pattern and order are
  `EventSubscriptionQuery`'s and in the address, written by
  `ScopeLink.EventSubscriptions`, as the Audit view's are (the names since
  2026-09-30, ADR-0065's amendment of that date).
- **The role is wired as the amendment of 2026-09-14 ruled.** Until this
  date the web host was hard-wired Observer, two weeks after this record
  and ADR-0014 said the web offers every role. Both hosts now take the role
  by one rule, `RoleAssignment` in `Xmip.Surface` since 2026-10-06, for
  each proven caller: a role the run states, `Role` in `gui.toml` else
  `XMIP_ROLE`, is the role, and a word that is no role is Observer; a run
  that states none has its role from the directory — the System Tests' fake
  one allows the tester (ADR-0009, amendment 2026-09-14, *the tester is
  God*) — and with no directory the role is Observer (ADR-0009, amendment
  2026-10-06). An Operator is offered the acts; an Observer is shown the
  list and no act.

Provenance: the owner's requirement; the fifth link and the one role rule
are the assistant's drafting of what the records of 2026-09-14 ruled, for
the owner to overrule.

## Amendment, 2026-09-30: the tab is Event subscriptions, before Audit

The owner, 2026-09-30: *rename Subscriptions tab to Event subscriptions and
move it to before Audit tab.* The view is Event subscriptions at
`/event-subscriptions`, the tabs read Configuration, Monitor, Topology,
Event subscriptions, Audit, so it is not taken for a Subscription, which
picks a published Message up (doc/terminology.md). ADR-0065's amendment of
2026-09-29 names the view the same.

## Amendment, 2026-09-30: a sixth view, the Subscriptions, before Event subscriptions

The owner, 2026-09-30: *We actually need a Subscription view, for all
subscriptions per cluster, with pause and resume, but not remove. That is
handled with the TOML configuration files.* ADR-0013, amendment of this
date, is the record of what a Subscription's pause holds; what it changes
here:

- **Six views.** `TopNav` links Configuration, Monitor, Topology,
  Subscriptions, Event subscriptions and Audit, in both hosts. The
  Subscriptions view, at `/subscriptions`, is a `ClusterView` like the
  others: every Subscription the cluster's nodes route by, drilled cluster →
  node → Subscription, every step a link carrying the cluster; its columns
  the Subscription's name, cluster, node, what it subscribes to, where it
  leads, its state, what it picked up, what it holds and since when; sorted
  by any column from its head, narrowed by the scope-pattern box, bounded
  rows and no Virtualize. The opened Subscription shows its entry as the TOML
  says it and the file it comes from. It reads through
  `IOperatorSurface.Subscriptions` and acts through `IOperatorSurface.Act`;
  its drill, pattern and order are `SubscriptionQuery`'s and in the address.
- **Pause and resume, and no remove.** An Operator and above are offered
  pause and resume, each recorded in the host's audit as
  `subscription.<act>`; an Observer is shown the list and no act, by the one
  role rule of the amendment of 2026-09-29. No surface offers a remove, and
  the view says in words that a Subscription is added and removed in the
  TOML configuration of the Xmip Application that draws it.
- **One name each.** The view named Subscriptions is this one; the one the
  amendment of 2026-09-29 made is Event subscriptions in every identifier of
  both hosts too — its page, its table, `ScopeLink.EventSubscriptions` — so
  no name in a surface reads as the other noun (ADR-0065, amendment
  2026-09-30). `xmip-cli subscriptions` and `Get-XmipSubscription` are the
  Subscriptions'; `xmip-cli event-subscriptions` and
  `Get-XmipEventSubscription` the Event subscriptions'.

Provenance: the owner's requirement, quoted; the tab's place before Event
subscriptions, the view's columns and form and the renames are the
assistant's drafting, for the owner to overrule.

## Amendment, 2026-09-30: one "show test clusters" box on every view

The owner, 2026-09-29: *When tests are run it's got to be hidable. Like when
tests are run include a checkbox if CT cluster should be shown or not in the
operation tools.* A cluster is hidden because its run declared itself hidden
when it was started (ADR-0028, amendment of the same date), never because of
its name.

- **One box, where the chooser is.** The run line every view draws
  (`RunLine`, shared by the web and the desktop) carries one checkbox, *show
  test clusters*, beside the cluster pills it governs: on Configuration,
  Monitor, Topology, Subscriptions, Event subscriptions and Audit alike. It
  is off unless the address says `hidden=include`, and ticking it keeps the
  rest of the address (`ScopeLink.Hidden`).
- **In the address, like the cluster.** Every link a view writes carries the
  box beside the cluster (`Carry`: the cluster where more than one is listed,
  and `hidden=include` where the box is ticked), so a link, a reload and a
  second tab reproduce the view. The Audit view's query says it in the same
  word, the audit capability's `hidden=include`.
- **Off, a hidden cluster is not there.** `ClusterSurfaces` holds every
  cluster and lists, reaches and names only those its one rule shows
  (`Listed`, `Several`, `For`, `Showing`, each told whether the face
  includes what is hidden; the rule is `observe::run::shown` through
  `RuntimeRules.Shown`, over the declaration read once with the name). A
  hidden cluster is not a pill, an address naming it lands on the first
  cluster listed, and no link leads to it; its audit records are neither
  counted nor grouped. A host that holds nothing else reads a surface that
  holds nothing and says why in its source line.
- **On, it is there and says test.** Its pill, its audit group and each of
  its audit records say `· test` after their name, in words
  (`English.Test`) and outlined dashed — never a mood's color or the
  brand's — and its run line ends *hidden test run*.
- **The other surfaces.** `xmip-cli audit --include-hidden`,
  `Get-XmipAudit -IncludeHidden` and `Get-XmipTestStatus -IncludeHidden`,
  and each record and group says `hidden` in JSON and `Hidden` as an object.
  `xmip-cli` and the PowerShell module's other commands read the one surface
  a line or a document states, and a surface stated is shown, hidden or not.

`HiddenClusterTest` (every view, the box off and on, a CT that declared
nothing, the audit) and `ClusterSurfacesTest` hold it.

Provenance: the requirement and the checkbox are the owner's, quoted. Hiding
by declaration is the lead's ruling under the owner's rule that nothing is
read out of a name; the box's words, its place on the run line, the address
word and the marking are the assistant's drafting, for the owner to overrule.

## Amendment, 2026-09-30: a running node publishes, and the drawing is observe's

`xmip-service` publishes the node it runs (ADR-0018, amendment of this
date), so the views show a real node and not only a System Tests roll. What it
changes here:

- **One drawing.** The cluster, its nodes, their stages and the endpoints
  beneath them (the amendment of 2026-09-14, ruling 3), and the Parties on
  each side (the amendment of 2026-09-29), are drawn by
  `observe::topology::draw` and `observe::topology::party` — moved there
  from the System Tests, which drew them alone until this date. The System Tests
  call them and add only what a roll has: its handoffs and its shared
  store. A running node calls them through `Running::publication`. Which
  Party is the publisher's to say: the System Tests' `party-x`, and a node's
  `any-party` while its configuration can name none. An endpoint is the
  segment beneath a stage: a transport in a roll, a Location on a node.
- **One writer.** Every publication is written whole or not at all by
  `observe::publication::write_atomic` (`Publication::write`), moved there
  from the System Tests.
- **A node's publication.** Its `node` is the node's location,
  `xmip:///<cluster>/node/<name>`, and a face names its cluster by the one
  first segment its scopes share, as it names any publication without a
  `[run]`. Its `orders` is the node's own, so the Subscriptions view acts on
  a service node as on a roll. `Get-XmipProcess` lists the file a process
  declared it publishes as `Snapshot`, which `Start-XmipOperationWeb` binds.

`observe`'s `topology/draw.rs` and `publication.rs`, the runtime's
`running/publication.rs` and the root crate's
`.src/test/measured/publication.rs` prove it; the System Tests' topology
tests hold the roll's picture unchanged.

Provenance: the requirement is ADR-0018's amendment of this date; moving the
drawing and the writer instead of copying them follows the owner's rule that
code is placed once (`CONTRIBUTING.md`). The wording is the assistant's
drafting, for the owner to overrule.

## Amendment, 2026-10-01: a node is shown by its roles

What every surface says of a node's declaration — the run line, the
topology's inspector, the configuration tree's `capability` row,
`Get-XmipTestNode`, `xmip-cli health` — now says its roles: `nodes
alpha=receiving beta=processing+sending gamma=sending`, `receiving ·
online`, `no role · offline` (ADR-0056, amendment 2026-10-01). The ruling of
2026-09-19 that *a node carries the roles suitable for its purpose* is now
literal: the roles are `NodeRole`'s, and the stage words the rig declared in
their place are gone. `NodeCapability.Ordered` calls `NodeRole::declared`
through `xmip_role_declared_v1`, `NodeCapability.Stages` reads which stages
a node serves through `xmip_role_stages_v1`, and the script module's
`ConvertTo-XmipNodeRole`, its RoundTrip refusal and its roster reading call
them (ADR-0027, amendment of the same day). No surface writes a role word.

## Amendment, 2026-10-01: a seventh view, the Dead Message Queue — built 2026-10-03

**Provenance.** The owner, 2026-10-01, validated part by part with the
assistant: he wants a new operation view, **Dead Message Queue**.

An accepted Message that no Subscription matched is Ledger state with its
receive context, validation results, promoted properties and each
Subscription's reason for declining (ADR-0013, amendment of this date;
`runtime-model.md` section 9). The view:

- **Lists it per cluster and node**, as every view drills.
- **Opens one** to show its promoted properties and every Subscription's
  decline.
- **Offers Replay as an Operator act**, once a Subscription is added or
  fixed: the Message is re-published with the context it accumulated. An
  Observer sees the list and no act, by the one role rule of the amendment of
  2026-09-29.

Its place among the tabs, its columns, and the command line's and
PowerShell's forms were the build's to propose, every surface following in
the same change (ADR-0014).

What the view reads and acts through was built 2026-10-03
(`runtime-model.md` section 9): each node keeps its queue in the Ledger and
publishes its oldest hundred entries in its snapshot (`[[dead_messages]]`,
`observe::DeadMessage`: node, Message, place, Receive Location, time, gate
verdicts, promoted properties, declines), and Replay is an order on the noun
`dead-message` with the one act `replay` (`observe::Noun::DeadMessage`),
taken by the node as Pause is and audited.

The view and its forms were built 2026-10-03, every surface in the one
change. `Xmip.Surface` holds the one query, `DeadMessageQuery` — the drill
(cluster, node, one Message), the scope pattern over each entry's node and
`<node>/dead-message/<message>`, and the columns received (the default,
oldest first), message, cluster, node, receive-location and declines — and
the act, `DeadMessageAct.Replay`, through `IOperatorSurface.Act`: applied in
the node's process (`xmip_dead_message_replay_v1`), left as an order over a
snapshot, read and acted on over a remote surface, and gated by
`GatedOperator` at the hub as every act is (the amendment of 2026-10-03
below). The tab is **Dead Message Queue**, `/dead-messages`, after the
Subscriptions whose declines it shows: an entry is no mood and its row is
not painted; one opened lists its gate verdicts, promoted properties and
declines in the order written; Replay is on every row and on the one opened
for an Operator, audited by the host as `dead-message.replay`. The command
line is `xmip-cli dead-messages [pattern]` with `--message <id>` to open one
and `--replay` as the act, and PowerShell is the one cmdlet
`Get-XmipDeadMessage` with `-Message` and `-Replay`, a table to list and a
list view to open one. The record names the header's `location`
`ReceiveLocation`, so it is never read as where a drill stands.

## Amendment, 2026-10-02: the desktop opens every cluster too

The owner, 2026-10-02: *make it so that the desktop version opens multiple
clusters too.* The amendment of 2026-09-20 had the desktop hold "its one
surface as a set of one". It now opens its surfaces by the web host's one rule,
`SurfaceChoice.OpenAll`: one snapshot per cluster where its `gui.toml`
names several (`Snapshot` as a list), and moves between them as the web does.
Configure's commands still answer one surface, the first cluster's
(`SurfaceChoice.OpenFirst`'s rule), which is the one a node is started from.

## Amendment, 2026-10-03: a snapshot is read once per change, and never by a render

Measured 2026-10-02: one System Tests cluster snapshot (2 MB, 11,504 records)
read through `SnapshotOperator.Topology()` took 867 ms, and the Topology
page's first render over two clusters 1,751 ms. The snapshot was already read
once per file write; but the System Tests rewrite it every tick, the page that
rendered after a tick read it on the render, and the chooser above every view
asks every cluster whether it still publishes, so each render read every
changed cluster. By the millisecond rule (CONTRIBUTING) that is a defect.

- **A followed snapshot is told, not asked** (the amendment of 2026-09-15
  read for a file). While anything follows `SnapshotOperator.WatchAsync`, the
  follow reads each new publication once, before it announces it, and every
  question is answered from that reading without touching the file. A read
  that meets the publisher mid-replace is tried again rather than announced.
- **A face's set follows its snapshots.** `SurfaceChoice.OpenAll` follows
  every snapshot it opens (`ClusterSurfaces.Follow`) until the set is
  disposed, so the clusters a view does not show are read off the render too.
- **The read itself is load.** The TOML reader is `toml` 1 (`observe`, from
  0.8; the file it writes is byte for byte the same), which halves the parse;
  `ScopeIndex.Build` walks the records in the runtime's worst-first order once
  and orders every scope's children in one call. What remains — the parse of
  2 MB and the index of eleven thousand records, about a quarter of a second
  in the debug library the surfaces load — is proportional to the
  publication. `SnapshotReadCostTest` reports it and holds the view's bound:
  a followed view in well under a millisecond (measured 3 to 4 µs).

## Amendment, 2026-10-03: an act over the hub is the proven caller's, by the host's role

The amendment of 2026-09-15 said the two acts cross the wire as they cross
the desktop, *by role once ADR-0009's gate lands*; until this date they
crossed with no role asked at all, and as whoever the caller named. ADR-0009's
amendment of this date is the record; what it changes here:

- **The hub gates every act, once.** `SurfaceHub` serves each act through
  `GatedOperator` in `Xmip.Surface`, a surface over the host's own that
  reads as it reads and refuses an act, in words and audited, unless the
  host's assigned role may operate. No hub method checks a role itself.
- **No act carries a name across the wire.** The hub's act methods take
  none, and `RemoteOperator` sends none; the act is the subject of the
  client certificate the host checked; over loopback without one, the
  operating system user the host runs as (the owner, 2026-10-03, *Go with
  A*: only someone logged on to that machine can reach loopback); from
  anywhere else without one, no act is taken.
- **The role is `Xmip.Surface`'s.** `Role`, `Roles` and `RoleContext` moved
  from `Xmip.Gui` so the relay, beneath the GUIs, can ask it.

Proved in `Xmip.Surface.Test` (`SurfaceHubTest`) against a hub on a loopback
port over the test cluster's names: an Observer host refuses every act, an
Operator host takes each as the certificate's subject and never as the name
the caller gave, on loopback without a certificate the act is the host's
own user, and from elsewhere without one nothing is taken.

## Amendment, 2026-10-05: events between processes and machines over gRPC

The owner, 2026-10-05, restating the amendment of 2026-09-15 for every
process, not only the surfaces: *Of course polling is the only way in some
circumstances, but not preferred. Events is the way to go, even between
processes using gRPC over net pipe, even between machines using gRPC over
TCP.*

- Between two Xmip processes on one machine, a change is told over gRPC on
  a named pipe; between machines, over gRPC on TCP. Polling stays only where
  the far end offers nothing else.
- The two-second fallback in `NativeOperator` that the amendment of
  2026-09-15 kept for a rolling upgrade is compatibility, deleted
  (delete-don't-deprecate before GA).

- **SignalR is between a server and a GUI client.** The owner, asked how
  this meets the 2026-09-15 amendment's SignalR: *SignalR is between a
  server and a client using a GUI.* So the CLI and the PowerShell module,
  which that amendment had follow a web host over SignalR, follow over
  gRPC.

## Note, 2026-10-05: a remote surface recovers on its own loop, and is told it is stale

The amendment of 2026-09-15 has a remote surface follow over SignalR with
automatic reconnect, which gives up after its last retry. `RemoteOperator`
now tells every watch at once when its connection closes — the source
saying unreachable and why — returns no stale publication while it is
down, and recovers through one loop (0, 2, 10, 30 seconds, the last
repeated) for a lost connection and a failed first one alike. That loop is
the one place a surface asks rather than is told, because there is nothing
to be told by while the host is unreachable. Found by an external review,
2026-10-05.

## Amendment, 2026-10-06: a time span, paused and widened

The owner, 2026-10-06: *The Monitoring & Topology view, during tests has to
show that everything is at some time. Have a time span filter of 1 minute and
inject faults every 50 seconds would work. Then one could pause, expand the
time span to investigate the historical errors.*

- **The Monitor and the Topology view show a time span**, one minute by
  default: what happened in the last minute decides what they show, so a
  fault shows while it is in the span and the board returns to green after.
- **Pause** holds the view at a moment while the cluster runs on; **widen**
  the span — minutes, hours — to see the faults that have passed, each
  drillable as now. Resuming returns to the live, one-minute span.
- The span reads the history the nodes keep (ADR-0029); a fault outside
  what history keeps is said to be outside it, never shown as green. Every
  surface takes the span: the CLI and the PowerShell module as a parameter.
  Not built. The System Tests' fault every 50 seconds is ADR-0028's amendment
  of the same date.

## Note, 2026-10-12: the remote surface is the runtime's, over gRPC

Built as ADR-0014's amendment of this date: the CLI, the PowerShell module
and the GUIs follow a node over gRPC to its operate listener, not a web
host over SignalR. `RemoteOperator` in `Xmip.Surface` is a face over
`xmip_operate.h` section 17; the recovery loop of the note above (0, 2, 10
and 30 seconds, the last repeated) is the runtime's (`plane::remote::RETRY`),
for a connection lost and a first one that failed alike, and a read while
it recovers says unreachable at once. The amendment of 2026-09-15's
`SurfaceHub`, `SurfaceRelay` and SignalR client are deleted; the change feed
across a network is the node's own wait on its next revision.

## Note, 2026-10-13: between processes on one machine over gRPC on the node's local endpoint

The amendment of 2026-10-05 said a change is told *between two Xmip
processes on one machine over gRPC on a named pipe*; until this date an
operator surface on a node's own machine loaded the runtime into its own
process instead (`NativeOperator`), which answered only for the nodes that
process ran. Built as ADR-0014's amendment of this date: every .NET surface
operates a node on its own machine over gRPC to the node's operate
listener at its local endpoint — a named pipe on Windows, a Unix domain
socket elsewhere — and on another at its operate address. `LocalOperator`
and `RemoteOperator` are two faces of one `ListenerOperator`, which tells
every watch first and reads the publication by the next question, so a
change reaches a .NET watch in about 0.3 ms on the local endpoint. The
surface a host chooses (clause 3) is `"local"`, `"snapshot"` or `"remote"`;
`"native"` is deleted, and a choice that names no node says so.

## Note, 2026-10-13: an act is written to Xmip Storage, and every node honors it

Decided by the owner, 2026-10-13: *Acts go to Xmip Storage. Nodes are
consumable: pause, resume, retry, dismiss and replay are written to Storage
with who and when, and every node honors them; reading live state from a
node over gRPC stays. Order files are deleted with every use; snapshot files
are for tests only. Built once Storage is assembled in the service (open
problem 33).*

- **The model's acts change where they land, not what they are.** Every
  surface keeps the acts it has — on a Subscription, a Journey, a Dead
  Message, an Event Subscription, a scope's pause — and the one gate that
  admits them (ADR-0009); what an admitted act writes is a record in Xmip
  Storage's administration data, who and when beside it, and every node the
  act concerns honors it from there, so a node that is replaced or restarts
  finds what was decided. `deployment-model.md` section 7 already has it:
  *operator state: what is paused, by whom and when — every node honors a
  pause*.
- **Reading stays live**: a surface reads and follows a node over gRPC
  (note of 2026-10-12; ADR-0014, amendment 2026-10-13).
- **The order file goes** — `xmip_order_v1`, `.src/service/orders.rs` and
  the per-node act exports — with every use, once the act through Storage is
  built; the snapshot file stays only for tests.
- **Not built**: Storage is not assembled in the service (open problem 33),
  so an act still reaches one node, over its operate listener or as an
  order file
  ([`operator-acts-through-storage`](../architecture/estate-map.md#operator-acts-through-storage)).

## Note, 2026-10-13: the operator module is built once per change

`Start-XmipTest` took 9.3 seconds to return, 8.5 of them in its first
`Write-XmipAudit`: `Import-XmipOperatorModule` built `Xmip.PowerShell` into a
new temporary directory in every session, whether or not anything had
changed. Anything over a millisecond beyond its load is a defect to find,
not a wait (CONTRIBUTING).

- **The build is kept under a key.** `.local-work/operator/<key>`, the key
  the path, length and last write of every source of `Xmip.PowerShell`,
  `Xmip.Surface` and `Xmip.Abi` (their `bin/` and `obj/` aside) and of every
  runtime library `Xmip.Abi.csproj` may copy beside them
  (`Get-XmipOperatorModuleKey`). A session that finds the directory imports
  from it; a change makes a new key and one build.
- **No build writes where a session has loaded** — the reason, of
  2026-09-03, for never loading from `bin/`. A build is made beside its key
  and moved into it whole; an earlier key's build is removed only when no
  process holds its binary module open.
- **Measured**: the first load in a new session with nothing changed went
  from 3.7 seconds (an incremental build) to between 90 and 230
  milliseconds, of which about 60 is the key and the rest PowerShell's first
  run of the module's own code; a change still rebuilds, in about 2 seconds.
  `test/OperatorModule.Test.ps1` holds the key and the reuse decision.

## Amendment, 2026-10-30: an eighth view, the Secrets

The GUI's Secrets view, `/secrets`, ordered by the owner as the third piece
of the secrets (ADR-0014, amendments 2026-10-29 and 2026-10-30), stands
on the bar between the Event subscriptions and the Audit. It is a thin face
as the others are: what it lists and sets is `Xmip.Surface`'s, behind the
one gate, and it stands at one node, since a secret is a node's.

## Amendment, 2026-11-10: motion follows traffic

The owner wants the System Tests board to read as an ERP integration, from
and to, with pulses traveling between the nodes (the demo of 2026-12-18).
Over a run of real nodes every live node pulsed at the fastest rate and
nothing traveled: a node's activity was one while its System Process said
it was alive, whatever it carried (`observe::topology::draw`); a link's
rate was its rise since the one publication before, about a second, so a
link carrying a Message every few seconds read zero in most rounds; only
the System Tests' roll stated a rate at all, so a node read directly said zero
on every link; and a line ran a particle every 3.2 seconds whether anything
had passed over it or not, on a straight path beside the curve it was drawn
as. Which links exist is not changed here: where the System Tests' traffic
flows is being redesigned beside this. **So on a run of real nodes — C1,
the demo's board — no line is drawn yet, and only the nodes move**: no
node publishes what it hands another, and the roll matches its Parties to
endpoints by transport while a real node names each endpoint by its
Location. The links between real nodes are open problem 62, to land by
2026-12-08; drawn since 2026-11-11 (the amendment *traffic between nodes,
measured where it passes*, below).

- **What moved is measured over a window, once, in observe.**
  `observe::topology::window::Window` keeps a publisher's readings of what
  it drew, about one a second however often it publishes (`STEP`), and
  states on each new drawing, per second, each link's rate and each drawn
  thing's activity, measured from the newest reading at least `SPAN` —
  thirty seconds — old, or from the oldest while the publisher has
  published for less. A drawn thing's activity is the most of the Streams,
  Journeys or Messages counted on a stage of the message path
  (`Scope::stage`) at and beneath its scope that rose — its busiest stage,
  so a Stream received and routed on one node is not counted twice; the
  cluster's beneath its nodes, where its mood is read too
  (`draw::node_rollup`); never what the System Tests' scenarios count at the
  cluster in the roll's own process, nor a test's gauge beneath a node (the
  daily backlog's depth, counted as Messages, which falls as it drains) —
  or what its links carried into it or out of it, the more of the two,
  where that is more, which is how a Party moves; what passes through a stage is not counted once coming in and
  again going out. A figure that fell is a publisher that started over,
  measured from the reading it fell in; a clock that steps back — a time
  sync, a restored virtual machine — finds every reading later than the new
  one, and the window starts over; a figure no longer drawn is forgotten.
  Drawn, everything is still: nothing moved is zero, never a share of the
  nodes alive. `Topology::rate_since` is deleted.
- **A round costs one pass.** A reading holds every figure in the drawing's
  own order, and where each of the snapshot's counts adds is worked out
  once and kept while the drawing and the counts keep their shape, so a
  round searches for no figure. Observe's timing program holds a drawing
  of 1,201 things, 3,000 counts and 1,000 links under a millisecond
  (`tests/measured`; about 0.2 ms). As first built, each drawn thing
  measured the whole snapshot three times and walked every link: 101 ms for
  as many, a round growing with the square of the cluster (the review of
  2026-11-11).
- **Every publisher states it.** The System Tests' roll keeps one window over
  its rounds; a running node's drawing is stated by the window its
  publisher keeps (`Running::publication(source, window)`, held by
  `xmip-service` from one publication to the next; ADR-0018, amendment of
  this date), so a surface over a node moves too. A stopped node is drawn
  without one, and still.
- **`activity` is per second.** A topology node's `activity` crosses as it
  did, a double (`XmipTopologyNode`, section 8 of `xmip_operate.h`), and now
  says what moved through it per second over its publisher's window rather
  than a share from zero to one; `load` still runs from zero to one.
- **On the canvas, motion follows traffic.** `Motion` in `Xmip.Gui` is the
  one rule from what was stated to how the canvas moves. A rate is read in
  bands, one more for every doubling, the tenth above 511 a second, and the
  band drawn holds while the rate stays within it widened by a fifth at
  each end: `TopologyGraph` keeps each line's and each node's band by id
  from one round to the next, so a rate that wanders within its band, or a
  steady one read a little each side of a band's edge — one a second
  measured as 0.99 and 1.02 — changes nothing drawn, and no pulse starts
  over when the next round is read; band zero is still, at once. A line
  carries pulses only where its rate is above zero, riding the drawn curve
  (`mpath`) from its sender to its receiver, leaving as often as its band
  says: a pulse takes 3.2 seconds along a line at the first band and 0.8 at
  the tenth, and each leaves a quarter of that after the one before however
  many ride, so a retry's next attempt adds a pulse and moves none already
  riding. The pattern keeps its pulses — four on a stream, two on a request
  and its response or a session with the second running back, one per
  attempt on a retry, one otherwise — and the sheet's three channels,
  pattern, origin and health, are as they were; a pulse is drawn at a
  radius of six, five on a stream's wider line, outlined in the paper at
  2.5 so it stands off its line. A line keeps its element by its link's id
  from one round to the next. A node pulses at its band's speed and is
  still where nothing moved through it, and the inspector's Activity says
  what moved in words — `6/s through it`, `0.03/s through it` for one
  Message in the half minute, `idle: nothing moved` — never a percent.
  `English.Moving`, which every surface writes a rate by, writes a trickle
  below a twentieth with two decimals and below a two-hundredth `<0.01`,
  never `0`; until 2026-11-11 one Message in the window was written `0/s`
  beside a line its pulse rode.
- **The board still computes a rate of its own.** The Monitor board and the
  prompt read `FigureFlow.Between` in `Xmip.Surface`, the rise between the
  two publications a reader saw, one round; the Topology reads the window's.
  *No surface computes one* holds for the Topology alone until the
  publication carries the window's figures per scope and every reader takes
  them (open problem 63).
- **Paused, or reduced, where traffic is still shows.** The same pulses
  stand along the line at their places, drawn always and shown by the
  stylesheet where the canvas is paused (*Pause movement*) or the reader's
  system asks for reduced motion (`prefers-reduced-motion: reduce`), and a
  node that carried traffic keeps its ring at the strength of what moved.
  Each of those rules comes after, and is at least as specific as, the rule
  it overrides.
- **The Desktop and the Web alike.** Both host the one component and load
  the one stylesheet, `_content/Xmip.Gui/xmip.css`, which a test now holds.

Proved by `observe`'s `topology/window.rs` (a burst keeps moving through the
rounds after it and stops once it left the window; a thing is as active as
its busiest stage and idle when nothing moved; the cluster moves with its
nodes and never with a test run at the cluster; a gauge a test keeps
beneath a node never moves it, and its stages do; what passes through a stage
moves it once; a publisher that started over is measured from its new
start, past the oldest reading too; a clock that steps back starts the
window over; a drawing of another shape carries what was read; a reading
kept about once a second) and `topology/draw.rs` (drawn still), observe's
timing program `tests/measured` (1,201 things in one pass, under a
millisecond), the runtime's `running/publication.rs` (what the node counted
moves its drawing over its publisher's window) and `tests/running` (what a
running node received moves the drawing `Running::publication` states), the
root crate's `.src/test/measured/publication.rs` (the service's Party link
moves as it receives), the System Tests' `roll.rs` (each round drawn with what
moved over the roll's window) and `topology.rs` (two rounds through the
roll's window), `Xmip.Surface.Test` (`EnglishTest`: a trickle is never `0`;
`ClusterSnapshotTest`: every drawn thing of the fixture as active as its
links carried), and `Xmip.Gui.Test` (`MotionTest`: the bands and the band
drawn holding, pulses a quarter apart, the radius, a trickle in words;
`TopologyMotionTest`: pulses where traffic moved and none where it did not,
on the drawn line from the sender, the answer running back, paused pulses
standing, a node idle at zero, the inspector's words, a steady rate read
each side of a band's edge keeping its pulses and its ring, a retry's next
attempt moving no pulse already riding; `StillMotionStylesheetTest`: pause,
reduced motion, the pulse's outline and both hosts on the one sheet).

Provenance: the owner's request of 2026-11-10, with the review of the first
plan for it taken as requirements, and the review of 2026-11-11 of what was
built — the cost of a round, a clock that steps back, a restart past the
oldest reading, the readings kept, the cluster's scope, a trickle written
`0`, bands at round rates, pulses spaced by their count, the pulse's size,
the fixture's old meaning, and tests that passed without the change. The
thirty seconds, the step of a second, the bands and their fifth, the
durations and the inspector's words are the assistant's drafting, for the
owner to overrule.

## Amendment, 2026-11-11: Work Process wherever a stage is read, each name once

The owner, 2026-11-10: *it is "Work Process", never "Process"*. ADR-0018's
rename of 2026-10-06 (*"Xmip Process" names nothing any more … every type,
symbol, command word and label follows*) had not reached the Monitor: its
middle card took its title from the stage word capitalized, and called each
Subscription beneath it a work process.

- **The title is the runtime's.** `node::Stage::title` says Receive,
  Work Process and Send, and crosses section 7 (`xmip_stage_title_v1`;
  ADR-0027, amendment 2026-11-11). `English.Stage` reads it.
- **One rule reads a stage segment by its title**, `ScopeIndex.Label` in
  `Xmip.Surface`: a scope where a stage begins reads as its title, any other
  as its segment. The Monitor's crumbs (`ScopeTree.Trail` over the index),
  its drill rows and the Configuration view's rows call it, and the
  Topology's stage label is observe's (`topology::draw`). The CLI and
  PowerShell print the scope itself, which still says `process` until
  ADR-0027's kind-and-name layout of 2026-10-06 is built: they print no
  label of a stage.
- **What a card counts** is `node::Stage::location`'s: Receive Location,
  Subscription, Send Port — a Send Location of a Port named apart from it
  sits beneath that Port (ADR-0027 and ADR-0018, amendments 2026-11-11). The
  Work Process card says *Subscription ×N · no Work Process placed* while the
  process stage holds Subscriptions alone
  (`IOperatorSurface.NoWorkProcessPlaced`, a Subscription known by its node
  and name in the publication's Subscriptions, never by its words), so it
  never teaches that a Subscription is a Work Process. The words
  Subscription and Send Port are the owner's to confirm (ADR-0027,
  amendment 2026-11-11).
- **Each name once.** `IOperatorSurface.Locations` gave one scope per node,
  so a Subscription every node holds was counted once per node; it now gives
  each name once, its first scope in ordinal order.
- **The prompt keeps R, P, S, T, F.** Its stage letter is the stage word's
  first, upper-cased (`SegmentRender`), never the title's, which would draw
  W: the letters are the owner's, above.

Tested in `node` (`stage::tests`), the runtime (`ffi::rule::node`),
`Xmip.Abi.Test` (`OperateAbiTest`, `RuntimeRulesTest`: the three words),
`Xmip.Surface.Test` (`EnglishTest`, `ScopeTreeTest`, `DrillTest`: three
Subscriptions on two nodes count three; `FromToTest`: a stage segment reads
as the Work Process in the label and the trail, and the card's rule),
observe (`topology::draw`: the stage labels), `Xmip.Gui.Test`
(`MonitorDrillTest`: the card titles and words; `ServedWordsTest`: the crumb
and the Configuration row read Work Process, the card says no Work Process
is placed) and `Xmip.PowerShell.Test.ps1` (the letters stay R, P, S).

Provenance: the owner's words of 2026-11-10; the build is the assistant's,
2026-11-11, and its review the same day put the label rule in one place and
gave the card its words.

## Amendment, 2026-11-11: one merge of snapshots, every table

A reader that shows several publishers as one view merges their snapshots,
and the System Tests' roll and cluster process each did it with their own
copy, which carried health, counts, Subscriptions and Event subscriptions
and dropped the unheard members, the Dead Message Queue and the failed
Messages. So the board the Web and Desktop read never offered Replay,
Retry or Dismiss on what a node really held. The merge is observe's now,
once: `Snapshot::merge` copies every table, a pause with what it held, and
the System Tests' copy is deleted with its callers (ADR-0028, amendment
2026-11-11, which also carries the orders to the nodes).

Provenance: the judged design of 2026-11-11; built the same day.

## Amendment, 2026-11-11: traffic between nodes, measured where it passes

The amendment of 2026-11-10 left the links between real nodes to open
problem 62: a real node hands work on only through Xmip Storage
(`terminology.md`, Xmip Storage), publishes nothing of it, and the roll
drew only its own simulated hops. So, the traffic between nodes is
measured where it passes, at the Storage nodes, and drawn there:

- **A Storage node counts what each node's requests came to, from their
  answers** (`persist`, `storage/server/counted.rs`): the Publications a node
  wrote — a Publish answered with its claims, a Work Process's Turn answered
  yes — and the Journeys it took and handed on — a HandOn answered yes, and
  a Turn. A claim is not traffic: one another holder won, and the claim a
  send scan takes and gives back on each pass over a Journey not yet due,
  count nothing, nor does a request refused, failed or answered by a
  standby. Counted against the node its certificate was issued for, its
  common name read once per connection by `tls::Name::common_name`, the one
  reading of it, and added atomically; a person's connection is never
  counted. `StorageServer::peers` hands the counts out.
- **A Storage node draws it** (`runtime`, `running/publication/drawn.rs`):
  a link from each node that wrote into it, `node/<peer> → node/<self>`,
  and to each that took work on from it, `node/<self> → node/<peer>`,
  publish → consume over `observe::topology::XMIP_STORAGE`, observed,
  carrying the count; a direction nothing crossed is not drawn, and only a
  node the cluster's bindings place a Location on is drawn — a certificate
  of node standing naming any other, from an authority another cluster
  shares or a host name an outside authority issued, draws nothing
  (`running::starting::bound_nodes`). A receiving node draws a link from
  each Receive Location to each Subscription it routed by (ADR-0018,
  amendment 2026-11-11).
- **The roll merges each node's drawing by its name**
  (`observe::Topology::merge`): the node owns itself and what is beneath it,
  `node/<name>` and `node/<name>/…`, and nothing else; for an owned thing
  both drawings hold, the node's wins but for its mood where the roll's is
  worse, which comes with its evidence, so a Receive Location the
  fifty-second fault strikes is drawn as the Monitor shows it; a link is the
  node's where either end is, so its Party links, saying their Locations'
  transport, join as it drew them. A node the roll reads, not simulates, is
  drawn with the one Party a running node draws (`party::ANY_PARTY`); the
  simulated keep their Parties over their transports. The roll records
  Carried's verdicts before it draws (`roll::round::assembled`), and its
  window then states each merged link's rate, so the pulses travel R → D1
  → S at the rate measured.

Left in open problem 62: what a primary ships to its standby, drawn D1 →
D2. Tested in tls (`name`: a common name read in any case, order and
escape), persist (`server::counted`: a node's traffic counted against its
node across its connections, a person's never; a lost claim, a claim given
back and a Publication a standby, a refusal or a failure answered count
nothing), the runtime (`drawn`: a Storage node draws the traffic from and
to each node the cluster binds, never itself, never a node it does not
bind), observe (`topology`: a node's own drawing wins for what it owns, a
worse mood stays with its evidence, and its links join) and the System Tests
(`roll`: a read node's drawing joins the cluster's and its traffic moves
between the nodes over two rounds; `roll::round`: a served round holds only
the nodes beneath its root and draws a struck Location as it is).

Provenance: the judged design of 2026-11-11 and its skeptics' finding
that only persist knows which Storage node a request reached; built by the
assistant the same day, and its review the same day moved the counting to
the answers, the reading of a node's name to `tls`, kept the drawing to the
cluster's nodes and the merge to what a node owns.

## Amendment, 2026-11-11: from and to on every observation

The owner, 2026-11-10: *from and to in every observation*. Until this day
the only from and to a person saw were in the System Tests' delivery
evidence and the Topology's link evidence. Said once now, in observe, and
read by every surface:

- **One rule** (`observe::topology::from_to`): for a Receive Location's, a
  Subscription's or a Send Port's scope, and what is beneath one, the hops
  of the integration's forward path as the drawing and the Subscriptions say
  it — the sending Party and its transport, the Receive Location and its
  node, each Subscription that routed what it took, the Storage node it was
  written into, each Send Port those Subscriptions reach and the node that
  sends it, and the Party it delivers to; for a node's, the Parties and
  nodes that hand it work and those it hands work to. What the drawing has
  not seen is left out, never guessed. Its words — `from`, `to`, the one
  `line`, the `path` and what a Dead Message Queue entry's to says,
  *no Subscription* — are observe's, and cross section 8
  (`xmip_publication_from_to_v1`; ADR-0027, amendment 2026-11-11).
- **A Subscription publishes the Send Ports its destination reaches**,
  `send_ports` (`ConfiguredSubscription::ports`), through section 14
  (ADR-0013, amendment 2026-11-11).
- **Read once in `Xmip.Surface`:** `Xmip.Abi` asks for every thing a
  publication's topology draws as it reads it (`TopologySnapshot.Paths`),
  and `IOperatorSurface.FromTo` answers any scope with the nearest drawn
  thing's at or above it; `ScopeItem` carries it on every row.
- **Every surface, in order:** the CLI's `health`, `list` and `show` print
  and write `from` and `to`, and `subscriptions` the Send Ports;
  PowerShell's `Get-XmipHealth` and `Get-XmipScope` carry From and To, and
  the Subscription view the Send Ports; the GUI's drill rows and Needs
  attention rows say the line (`FromToLine`), the Topology inspector the
  From and To of the thing it is open at, the Dead Message Queue's rows from
  their Location to *no Subscription*, and the Subscriptions view the Send
  Ports each reaches.

A Party is `any-party` until the owner answers on a designed Party key
(open problem 33), so from and to start and end there. Tested in observe
(`topology::from_to`: a Receive Location's, a Send Port's and a node's path
over a three-node fixture with the Storage hop, and nothing on no node),
the runtime (`ffi::from_to`: the export over a read publication;
`ffi::subscription`: `send_ports` listed), `Xmip.Abi.Test`
(`RuntimeSubscriptionsTest`: both cross), `Xmip.Surface.Test` (`FromToTest`:
a row and what is beneath it) and `Xmip.Gui.Test` (`ServedWordsTest`: every
row needing attention says from and to).

Provenance: the owner's words of 2026-11-10 and the judged design's piece
7; built by the assistant on 2026-11-11 after the review found it missing.

## Amendment, 2026-11-12: the bar, most wanted first

The owner, 2026-11-12: *Monitor is the most desired view in my opinion, then
comes Topology, then Dead Message Queue, then Configuration, Subscriptions,
Event subscriptions, Audit and last secrets. Please argue with me.* The
assistant argued for the Dead Message Queue before the Topology, as the one
view where something waits on a person, the Subscriptions beside it, where
a Message no Subscription took is usually fixed, and the Reports, which his
list left out, between the Audit and the Secrets; the owner: *So lets go
ahead.*

`TopNav`, the one bar both hosts show, links the nine views in this order:
Monitor, Dead Message Queue, Subscriptions, Topology, Configuration, Event
subscriptions, Audit, Reports, Secrets. The desktop's own links follow
them, as before. Every earlier amendment's order on the bar is replaced by
this one; where a view sits is said here alone.

## Amendment, 2026-11-12: an operator arranges the bar

The owner, 2026-11-12: *An operator has to be able to rearrange the major
tabs, stored in Cookies*; *The Desktop version can have a local TOML file,
like for cookies*; and of where the bare address opens: *First page in the
operator view is Monitor, unless sorted other.*

- **The order is the operator's own.** `BarOrder` in `Xmip.Gui` holds the
  nine views, their default order — the amendment above — and the one rule
  for an order kept anywhere: a word it does not know is dropped, a view
  named twice counts once, and a view it does not name follows in the
  default order, so a view added later is never lost. The amendment above
  says the default; this one says it is a default.
- **Arranged on the bar itself.** A view dragged onto another takes its
  place; *Arrange* shows a ‹ and a › beside each view, the keyboard's way,
  and *Reset* goes back to the default. Arranging is a view of one's own and
  no act on Xmip, so every role may, and nothing is audited. The desktop's
  own links follow the nine, as before.
- **Kept where the host keeps a person's view** (`IPreferenceStore`, the
  theme's store too, amendment below). The Web host keeps it in the
  browser's cookie `xmip-bar`, read as a page is asked for and handed to the
  circuit, so the bar is drawn in it from the first paint; a circuit cannot
  write a cookie, so keeping an order asks the host's `/preferences`
  address, which writes the cookie — deleting it where the order is the
  default — and sends the browser back to a path on itself only
  (`PreferenceCookie.Back`). The cookie is `HttpOnly` and
  `SameSite=Strict`. The Desktop keeps it in `preferences.toml` in the app's
  data folder, its `[bar]` table's `order`, edited in place so whatever else
  the file holds stays (`PreferenceFile`). Both hold the same text: the
  views' words, separated by commas.
- **The bare address opens the first view.** The Monitor has its own
  address, `/monitor`, and every link to it is built there (`ScopeLink`);
  `/` opens the first view on the operator's bar, the Monitor unless they
  arranged another first, and `/` with a query is the Monitor's still, so a
  link built before is not broken.

No script of Xmip's own is involved: dragging is Blazor's own events.
Tested in `BarOrderTest` and `TopNavTest`.

Who decided what. The owner's: arranging, the cookie, the Desktop's TOML
file and the first view as the start. The assistant's, for the owner to
change: dragging with Arrange and Reset beside it, the cookie's and the
file's names, and every role arranging.

## Amendment, 2026-11-12: the theme is the operator's choice

The owner, 2026-11-12: *Themes are missing, I like Dark Mode. Make it a
choice.*

- **Three choices: the system's, light and dark.** The system's follows the
  operating system and is where every operator starts; *Theme* on the bar,
  beside *Arrange*, turns it to light, to dark and round again, and says
  which is in force. `ThemeChoice` in `Xmip.Gui` is the one rule: its word,
  what a word kept is read as — one the rule does not know is the
  system's — and what the button turns it to next. A view of one's own, no
  act on Xmip, so every role may.
- **Kept where the bar's order is** (`IPreferenceStore`): the browser's
  cookie `xmip-theme`, handed to the circuit with the bar's, written at the
  host's `/preferences` address and deleted where the choice is the
  system's; the Desktop's `preferences.toml`, its `[theme]` table's
  `choice`. The two stores, for the bar and the theme, are one per host.
- **Painted by the stylesheet alone.** Every host draws inside one frame
  (`Themed`), whose `data-theme` sets the color scheme; every color token in
  `xmip.css` holds a light value and a dark one (`light-dark()`), so no rule
  is written twice. The page's text and paper follow the theme (`--text`,
  `--paper`, `--ground`); the bar stays ink in both, with lime as the
  chosen view, and text on lime stays ink; each mood takes a lighter cut on
  dark paper, so a word in it stays legible. The frame fills the window.

Tested in `BarOrderTest` (the rule, the cookie's value, the file's
`[theme]` beside what else it holds) and `TopNavTest` (the button turns the
frame's theme at once and the file keeps it).

Who decided what. The owner's: themes as a choice, dark among them. The
assistant's, for the owner to change: the system's as the start, the
button's order, the cookie's and the table's names.

## Amendment, 2026-11-13: what a primary copies to each standby, drawn

The amendment of 2026-11-11, *traffic between nodes, measured where it
passes*, left in open problem 62 what a primary ships to its standby, drawn
D1 → D2. The owner approved the design of 2026-11-12, *the operation node,
the standby's copying, and how the cluster's nodes are related*, all
thirteen of its recommendations; this is its first landing piece, the copy
relation alone, so the Topology shows DS1 → DS2 moving, Web and Desktop
alike, with no code of either surface's own.

- **The primary counts what it hands each standby, by the node the
  standby's certificate names** (`persist`, `storage/standby/followers.rs`;
  ADR-0056, amendment 2026-11-13): each write, each entry of a whole copy,
  and the bytes of the frames that carried them, added atomically as each
  frame is sent; `StorageNode::followers` hands them out with how far
  behind each standby is, and the primary's standing reads the same list.
- **The primary's node draws it** (`runtime`,
  `running/publication/drawn.rs`, fed by `Reached::followers`): a link
  `node/<primary> → node/<standby>` for each standby following now,
  pattern Streaming, protocol `observe::topology::XMIP_STORAGE`, origin
  observed, its evidence beginning with the relation, *copies to*, then
  the writes copied, the entries copied whole, the bytes, how many writes
  behind, and where the standby connected from — *copies to: 48213
  write(s) copied, 61 MiB; 3 write(s) behind; the standby connected from
  …*. Its volume is what moved, each write and each entry copied whole, so
  the window the primary's publisher keeps states the rate it copies at
  (amendment 2026-11-10) and the pulses travel primary → standby at it;
  the roll merges it as any node's link (`Topology::merge`).
- **Who the standby is comes from what the primary knows of it**, the
  common name of the certificate it proved, read by `tls::Name`, never a
  name's letters and never its address. A standby whose certificate names
  no node, or names the primary itself, draws nothing; a standby not
  following now draws nothing, and its own `<node>/storage` record says
  why. Unlike the traffic of 2026-11-11, the copy link is not limited to
  the nodes the cluster's bindings place a Location on: a Storage node is
  placed none, and a node handed the Ledger is shown wherever it is.
- **A standby not ready is drawn as such by its own record**, not by the
  link: copying or catching up, its `<node>/storage` is Working (ADR-0056,
  amendment 2026-11-13), and its node is drawn in its worst record's mood.
  Only the standby knows how far its bootstrap is, kept durable across its
  restarts; a standby started again while it catches up asks to follow
  from where it is, and its primary cannot tell it from a ready one.

Until the relations by role land (the design's second piece), the
relation is said in the link's evidence and its id, `<from>→<to> copies
to`, so it never meets a link of Journeys taken on between the same two
nodes; that piece gives every link its relation as a field, across the
ABI, and one id rule. Tested in persist (`standby::followers`: a standby
known by its node across its connections, counted on; one naming no node
known by its address for its connection alone; `standby/tests/handed.rs`:
a whole copy's entries and then each write counted against the standby's
node over mutual TLS), and the runtime (`drawn`: the primary draws one
link to each standby by its node, moving at its rate over the window,
none to an unnamed one or itself; `storage`: the primary of two Storage
nodes hands its node the standby by name with what it copied, a standby
and a node reaching Storage none; `storage::reached`: a standby copying or
catching up stands Working).

Who decided what. The owner's: the design and its first piece, *copies
to*, the standby known by its certificate's node. The assistant's, while
designing, for the owner to change: the volume as writes and entries
together, the id with the relation, the copy link drawn whatever the
bindings place, and a standby not ready shown by its own record.

## Amendment, 2026-11-13: the cluster's nodes related and stood by role

The owner, 2026-11-12: *I miss how the cluster nodes are related*;
*Related by its role in the cluster, not by name*; *We got to straighten
out the map. It has to focus on roles*; *There has to be a tooltip,
regardless of Web or MAUI. what are nodes purpose*. This is the second
landing piece of the design he
approved on 2026-11-12 (all thirteen recommendations), sections 5.1 to
5.5, one change across observe, the runtime, the ABI and every surface.

- **Relations, by role, configured** (`observe::topology::relate`, one
  rule, fed members — a node's name as an opaque id, its declared roles and
  its place in `[storage] nodes` — and nothing else of it). Every member
  not declaring storage *writes into* the configured primary, the first
  `[storage] nodes` lists; the primary *hands work to* every member serving
  process or send, and *copies to* each later-listed Storage node; a member
  declaring operational and/or monitoring *operates*, *monitors* or
  *operates and monitors* every other member — drawn, as the owner chose.
  Standbys are reached through *copies to* alone, and every other line says
  which standby is asked if the primary is gone; the configured lines never
  move with a promotion. Each is drawn configured (dashed, its volume zero)
  until traffic crosses it; what is placed on a node labels its line (*PX1
  writes into DS1; Work Process: none placed*) and never adds one; its mood
  is the worse of its ends' `<node>/reached` and `<node>/storage`, with
  that record's words. The rig's receive → process → send pairing is the
  same module's (`relate::handed`), which the System Tests' hand-off calls.
  Relations are the cluster's facts: the roll draws them from the cluster
  file (`Roster::members`, `configure::cluster::storage_places`), and a
  lone node's own publication draws none.
- **One id rule**, `observe::topology::link_id(from, to, relation)`, for
  every link — a Party's, a Location's to its Subscription, the hand-off,
  the traffic a Storage node measured (now *writes into* and *hands work
  to*) and the copy link of this morning's amendment, whose id
  `<from>→<to> copies to` goes. `Topology::merge` joins a configured link
  and an observed one sharing an id into the observed one, configured and
  observed both (`Origin::joined`), in either order.
- **Across the ABI, changed in place** (pre-GA, no `_v2`; held by the
  drift tests in Rust and .NET): `XmipTopologyLink.relation`
  (`XmipTopologyRelation`, its words by `xmip_topology_relation_words_v1`);
  `XmipTopologyNode.roles`, the declared role words, and `.place`, its
  place in `[storage] nodes` or -1; `xmip_publication_layout_v1` and
  `XmipTopologyPlace` (section 8); `xmip_role_purpose_v1` (section 7).
  The C, C++, Java and Python bindings carry neither section 8 struct.
- **The map, by role** (`observe::topology::layout`): TX-Parties,
  receiving, Storage, sending, RX-Parties left to right; the operation band
  on top, each of its nodes where its lines run clear, nearest the middle;
  processing over Storage, shifted across as little as lets the operation
  lines pass; the first-listed Storage node on the path row and the others
  below it, half a column toward sending; executing in a lane of its own
  below. Within a column, the place in `[storage] nodes`, then the scope as
  bytes: renaming may reorder within a column and never moves a node across
  one. Inside a node its stages stand Receive, Work Process, Send. Only
  configured lines place anything, so traffic never moves a node. The
  reader computes it through the export, for every focus as it reads a
  publication; a publication carries facts. `TopologyGraph.razor` scales
  the places to its canvas, Web and Desktop alike, and its stopgap layout
  (`Flowing`, `Apart`, `Stacked`, `Ring`, `Holder`, the order by label)
  is deleted. Tested: a renamed cluster stands the same, swapped roles swap
  places, the listed order stacks Storage, traffic never moves a node, no
  line runs within 0.05 of the unit square of a thing it does not join —
  the test cluster with a Party facing each node, and with one to three
  Parties a side — and a drill lays out its stages in path order. Held to
  the millisecond rule: the runtime lays out every focus once per
  publication it reads (`layout::every_focus`), the operation band's search
  is bounded, and observe's timing program holds every focus of the
  176-thing publication `SnapshotReadCostTest` reads, and of a cluster
  related by role drawing as many, under a millisecond — the first build
  added about 100 ms to that read.
- **A stand-in Party facing each node** (`observe::topology::party`):
  where a publication cannot say which Parties a Location takes, the one
  `any-party` per side is gone, and one Party faces each node on each side,
  numbered per side in the order the nodes stand on the map
  (`layout::place_order`), its id naming the node it faces, so a node's own
  drawing and the roll's meet whatever number each gave it. Its labels are
  the owner's (2026-11-13): *TX-Party 1, 2, …* for those sending into the
  receiving and executing nodes, and *RX-Party 1, …* for those the sending
  and executing nodes deliver to. From and to say the Party as drawn.
- **Every surface says it.** `English.Traffic` puts the relation before
  the figure — *writes into · configured · no traffic observed*, *copies to
  · 48,213 · 310/s* — the legend lists the relations, and the inspector's
  Traffic list says relation, origin and evidence. A node's purpose — each
  declared role with its meaning, `node::NodeRole::meaning`, composed once
  by `NodeRole::purpose` — is its tooltip on the Topology and on the
  Monitor's node rows, Web and Desktop alike, and a node row's purpose in
  `xmip list` and `Get-XmipScope` (`ScopeItem.Purpose`).

Left: a running node still draws the traffic its Storage node measured
only for the nodes the bindings place a Location on (`bound`); drawing
every member waits on the members a node can know, which membership
through Xmip Storage gives (the design's fourth piece). A running Storage
node says no place of its own; the cluster's drawing carries it from the
cluster file.

Who decided what. The owner's: the design and its decisions — relations to
the configured primary only, the operation node's lines drawn, the grid,
the layout computed by the reader — the purpose tooltip, the numbered
Parties facing each node and their labels. The assistant's, while
building, for the owner to change: the link id `<from>→<to> <relation word>`; a node's roles carried
as their words and its place as -1 where none; the purpose one role a
line; the relation's mood from the ends' reach and Storage records; the
clearance of 0.05 and how the operation band and the processing band move
to keep it; the order within a column by scope; the legend leaving
*traffic* out.

## Amendment, 2026-11-13: the cluster's rollup in observe, and one gatherer of a cluster's view

ADR-0027 decision 8 left the cluster's view to whoever asks each node, and
until today the System Tests' roll and its cluster process were the only ones
that did, each with rules of its own. The design the owner approved on
2026-11-12, section 3.3, puts each rule in its home; this is its third
landing piece, with no change in what any surface shows (ADR-0028, amendment
of this date).

- **The rollup at `<cluster>/node`** is observe's, `observe::rollup::nodes`:
  the worst leaf beneath every node, which node carries it, one point of
  severity below it; every leaf Fine is Fine, nothing published is Working.
  Whoever assembles a cluster's view calls it, the System Tests' cluster
  process and the gatherer below.
- **One gatherer, `runtime::plane::gather`**, beside `Remote`, built with
  the surfaces' `remote` feature and not tied to `node`. Who the members are
  is the cluster's one seam, `xcluster::Membership`: each `Member` its
  scope, what it declares, where its operate listener answers, its place in
  `[storage] nodes` and when it stopped in order, by which the gatherer
  relates and draws it and says it stopped. How this process reaches each
  member — what it follows it through, the identity it presents, and where
  it says it reached it — is the caller's, a `Reach` for each
  (`Gatherer::start(root, by, &membership, &reach)`), since no membership
  knows a process's identity; `by` names the node gathering in the view's
  source, *gathered by …*. What a member is followed through is one seam,
  `plane::gather::Follow`: a `Remote` over its operate listener, or the
  gathering node's own publication in process (`gather::own`), since a
  node's service account holds no role on its own listener.
  The run's roster is its one implementation today; membership through Xmip
  Storage is the design's next piece. Each member is followed with its `Remote` — told as
  its publication advances, read then, never asked again and again — and a
  gatherer hears every member once before it starts. **One assembler**
  takes the latest of every member as any is heard and assembles the
  cluster's view, what is heard meanwhile together, next: every member's
  snapshot merged by `Snapshot::merge`; its `<node>/reached`, the one rule
  (`plane::gather::reached`) — Fine at where it is reached, Exhausted (Done
  since 2026-12-03, ADR-0041's amendment of that day) *did
  not answer* and why, Paused *stopped in order* and when; the rollup; and
  the cluster drawn by `draw::members`, then `relate::relations`, then what
  each member drew of itself merged by its name, then what moved stated by
  the gatherer's one window, so no rate is computed in a second place (open
  problem 63). Its source says how many of the members answered. A caller
  with a view of its own merges what was heard into it at its own time
  instead (`Gathered::merged`), as the System Tests' roll does.
- **Held to the millisecond rule.** The runtime's timing program assembles a
  view drawing as many things as the 176-node publication
  `SnapshotReadCostTest` reads, both as that publication draws (175 members
  declaring no role) and as a cluster related by role draws (25 members),
  and holds the processor time of an assembly under a millisecond. The first
  build took 5.6 ms: observe's drawing and relating asked the snapshot about
  one scope at a time, each a pass over every record that copied and sorted
  what it found, and every id and scope was written by `format!`, which grows
  its text several times. So observe orders a snapshot's records by path
  once a drawing and searches them (`snapshot::Beneath`), draws each member
  from its own records, relates each member's reach and placement once,
  relates nothing where no member relates, merges every member's drawing
  through one index (`Topology::merge_each`; `merge` is its one-drawing
  case), and writes its ids and scopes in one allocation
  (`topology::draw::joined`). What each finds is what it found before, held
  by observe's tests and by `Beneath`'s own against `Snapshot::health`.

Who decided what. The owner's: the design, its pieces and their order. The
assistant's, while building, for the owner to change: the caller's `Reach`
beside the membership; a member said *stopped in order* at the severity a
pause publishes;
a gatherer that hears every member once before it starts; the gatherer's
source line; holding the assembly's processor time rather than the wall
clock, which a machine shared with builds reaches.

## Amendment, 2026-11-13: an act is taken, asked or refused, on every surface

The note of 2026-10-13, *an act is written to Xmip Storage, and every node
honors it*, is built (ADR-0014, amendment 2026-11-13): the model's acts —
on a Subscription, a Message in a Dead Message Queue, a Message that failed
— change where they land and not what they are. An act reaching a node's
operate listener is admitted by the one gate, written to Xmip Storage at
that node's door, taken by the node that owns what it acts on, and
answered with what that node decided.

- **A third outcome, asked.** Where the owning node did not take the act
  within the door's `[tuning] operate_act`, the door answers *asked*: the
  act is in Xmip Storage, never lost and never expiring, and its node takes
  it as soon as it runs. Section 17 says it `XMIP_E_AGAIN`, no failure.
- **Every act's record carries it.** `SubscriptionOperation`,
  `DeadMessageOperation`, `MessageOperation` and
  `EventSubscriptionOperation` keep `Applied` and gain `Outcome`, one of
  `Xmip.Surface.ActOutcome`'s `Taken`, `Asked` and `Refused`, read from the
  status once (`ActOutcomes.Of`) by the one surface every face acts
  through, `ListenerOperator`.
- **Every face says it in words**, in the order of the surfaces: the
  command line prints `ASKED.` and the node's sentence and exits 0, and
  `--json` says `outcome` beside `applied` (`ActOutcomes.Said`, one rule
  for `OK.`, `ASKED.` and `REFUSED:`); the PowerShell module's act cmdlets
  return the record, its `Outcome` `Asked`, with a warning carrying the
  sentence; the Web and the Desktop say the node's own sentence, *asked of*
  the node, *not taken yet*, never as a refusal, and audit it as no failure
  (`ActSaid.Answer`, `ActSaid.Recorded`).
- **A snapshot is never acted on**: the snapshot surface declines every
  act in one sentence (`SnapshotOperator.NotActed`), and no list it reads
  says where an order is left; every face acts at a node's door.

Provenance: the owner's decision of 2026-10-13 and his agreement of
2026-11-12 to the design; the outcome's words and where each face says it
are the assistant's.

## Amendment, 2026-11-13: one surface per cluster, and the cluster its monitoring node gathered

The design the owner approved on 2026-11-12, section 3.4: *a host now names
one surface per cluster, each of its own kind (CL1 local at OP1, CL2 a
snapshot): `ClusterSurfaces` and `SurfaceChoice.OpenAll` take a list of
`{ Surface, Local|Address|Snapshot }`. `ListenerOperator` follows `Cluster`
where the node it reaches answers one, decided by that answer and never by a
name, and its own publication where the node refuses.* And section 3.5, every
surface in order: *CLI: `--remote`/`--local` at a monitoring node answers for
the whole cluster; `health`/`status` say gathered by OP1. PowerShell: the
same through `Xmip.Surface`; the prompt shows the cluster when it follows a
monitoring node. GUI Web and Desktop: a per-cluster surface choice; the
source line CL1, gathered by OP1, 9 of 9 reached.* Section 3.4 again:
*`Start-XmipOperationWeb` points the web host at OP1's local endpoint.* Built
as the .NET half of the design's fifth piece; the gatherer and section 17's
calls are the runtime's (the amendment above, *one gatherer of a cluster's
view*; ADR-0027, amendment 2026-11-13, *a monitoring node gathers the
cluster's view*).

- **Several clusters are named one way, `Clusters`.** `[Xmip] Clusters` is a
  list of tables, each naming its `Surface` and the `Local`, `Address` or
  `Snapshot` that word reads — `--Xmip:Clusters:0:Surface=local
  --Xmip:Clusters:0:Local=…` on a line — each opened by the one rule a single
  surface is and refused in its own keys. It wins over `Surface`, for the
  reason the amendment of 2026-09-20 gave: a line naming two clusters must
  not be quietly replaced by the one the shipped document names. A command
  and the prompt read the first. That amendment's list of snapshots,
  `Snapshot = [...]` and `--Xmip:Snapshot:0=…`, is deleted with every use:
  `Snapshot` is one path, one cluster.
- **A cluster not answering yet is named when it first publishes.** A
  surface that has published nothing when the set is opened — a node, one
  per cluster, not answering yet — names no cluster and is refused with
  nothing; it is named by its first publication and keeps that name, as the
  amendment of 2026-09-20 has a cluster keep its name. A name another
  cluster holds already is not taken.
- **The runtime decides what is followed.** `ListenerOperator` waits on
  section 17's follow of `XMIP_REMOTE_FOLLOWS_ANSWERED` — the cluster's view
  where the node answers one, else its own, the node's answer deciding as
  each connection is made — and reads what each telling says it follows:
  `xmip_remote_cluster_v1` for the cluster, `xmip_remote_publication_v1` for
  the node's own (`Gathers`).
- **The source line is the runtime's words.** Following the cluster, a
  surface's `Source` is where the node is reached and then what the gathered
  view says of itself — the cluster, gathered by which node, and how many of
  its nodes it reached — never composed in .NET. Every face that says a
  source says it: `xmip health`, `measure`, `list`, `show` and the listings,
  in text and `--json`; each `Get-XmipHealth` record's `Source`; the run line
  of the Web and the Desktop. `xmip status` says what a status code means
  and reads no surface.
- **The prompt shows the cluster** where it follows a monitoring node, read
  from what every published scope shares, as it always was, never from a
  name; `PromptMonitor.Follow` takes a stated line as well as a snapshot, so
  a session can point it at that node.
- **`Start-XmipOperationWeb -Local`** names a node's local endpoint, one
  cluster each, beside any `-Snapshot`, bound from the pipeline by property
  name as `-Snapshot` is; the host is told every cluster it reads as the
  `Clusters` list, and `Get-XmipOperationWeb` reads them back (`Local`,
  `Snapshot`).
- **Not yet**: `Get-XmipTestStatus` naming a roll's monitoring node's
  endpoint, so that the pipe follows CL1 at OP1, and the first run's
  `-Local`, are the System Tests' proof (the design, section 7).

Proved in `Xmip.Abi.Test` (the header's names and values; a cluster read,
refused before a listener gathers and followed after; a follow of what the
node answers saying which), `Xmip.Surface.Test` (`ClusterListTest`,
`GatheredClusterTest`), `Xmip.Cli.Test` (`GatheredClusterTests`),
`Xmip.Gui.Test` (`GatheredClusterViewTest`), the PowerShell module's Pester
suite and the estate's `XmipTest.Test.ps1` (the host's line written and read
back).

Who decided what. The owner's: the design, its pieces and their order. The
assistant's, while building, for the owner to change: the key `Clusters` and
its form; deleting the list of snapshots; a cluster named by its first
publication; `Source` on each `Get-XmipHealth` record; `PromptMonitor.Follow`
over a stated line; `-Local` bound by property name.

## Amendment, 2026-11-14: a gatherer's view assembled with each text written once

The runtime's timing program failed a landing on 2026-11-14 with the
machine half loaded by other programs: an assembly of a cluster's view took
0.76 to 1.09 ms of processor time for 175 members declaring no role and
0.64 to 0.78 ms for 25 members related by role (the fastest of five over
50, three rounds each). Nothing in the gather path had changed; the bound
held its thin headroom no longer. Measured phase by phase, most of an
assembly was allocating, at 120 to 190 ns each, and searching again what
was searched already. Observe now:

- **Keeps each record by its scope** and each count by its scope and what
  it counted, read from the record (`snapshot::kept`), where every record
  and count carried a copy of its scope as its key.
- **Orders a snapshot's paths segment by segment** (`snapshot::Beneath`),
  so what is beneath a scope is one run of them: a node's records are
  borrowed, never copied out, and a node's stages and what it declared are
  read in one pass over them (`Beneath::leaves`); what is beneath a leaf of
  a scope is asked without writing that scope out
  (`Beneath::records_beneath`, `worst_beneath`).
- **Writes each text of the drawing once**, into the thing that keeps it: a
  node's scope moved into it, what is placed on a stage borrowed from the
  snapshot, a relation's placement written at its length.
- **Finds an id by a hash of its own** in `Topology::merge_each`, where each
  was hashed twice by SipHash, and tells a node's own ids by `draw::owns`
  without writing its id out; the rollup reads its leaves in one pass.

What is drawn is what was drawn: the same view, health records, rollup,
drawing and window, held by observe's tests, `Beneath`'s against
`Snapshot::health`, and the whole assembly compared before and after. The
same rounds now take 0.48 to 0.55 ms and 0.46 to 0.65 ms. What remains is
mostly the view's own texts: about 1,600 allocations an assembly, each a
text the view keeps.

Who decided what. The owner's: the millisecond rule, whose cure is speed and
never a larger bound. The assistant's, while building, for the owner to
change: the paths ordered segment by segment, a record kept by its own
scope, and the index's own hash.

## Amendment, 2026-11-16: what operates is xmip-core-operate's, and abi keeps the binding

Clause 1 put `Xmip.Surface` in `xmip-core-abi`, beside `Xmip.Abi`, by
ADR-0044's rule read for .NET: code several surfaces need lives where they
all already depend. ADR-0058, clause 1, says a Foundation module has no
verb, and abi is Foundation: a definition, the headers and the bindings
that declare them. By 2026-11-13 abi's `dotnet/` held about 10,500 lines of
`Xmip.Surface`, 1,000 of `Xmip.Surface.Relay` and 7,400 of a model in
`Xmip.Abi/Operate` that loads the runtime and calls it, beside some 1,300
lines that declare the header. The owner, 2026-11-13: *Good that you found
it, fix it*; and 2026-11-16, *Go ahead*, to the repository. What stands now:

- **What operates is `xmip-core-operate`'s**, an Operation repository at
  `module/core/operation/operate` that the command line, PowerShell and the
  GUI share. Its `dotnet/` holds `Xmip.Operate`, the Operate model —
  `NativeRuntime`, `Operator`, `RuntimeRules` and every section it calls,
  `PublicationReader`, `RemoteNode`, `ServedNode` and the records each reads
  back — in the namespace `Xmip.Operate`, `Xmip.Surface` over it,
  `Xmip.Surface.Relay`, and the tests of each; its crate, the C ABI's
  operating exports over the runtime, is its Rust half (ADR-0027).
- **`Xmip.Abi` is the binding and no more**: each export's symbol
  (`OperateAbi`), the structs and values that mirror the header, the module
  boundary (`Module/`), `AbiBoundaries`, and how .NET text crosses, one
  string (`PinnedStr`) or several in one buffer (`Utf8Pack`). A file stays
  by what it does: a header's mirror stays, a call goes, and the header's
  topology values stay in abi's `Topology.cs` while the records drawn from
  them went. `Xmip.Abi.Test` holds the binding to the headers; a test of a
  call, which earlier amendments name in `Xmip.Abi.Test`, is
  `Xmip.Operate.Test`'s.
- **The runtime's library is copied beside its users by `Xmip.Operate`**,
  which loads it, and `build/Xmip.Operate.Native.props` packages it into a
  phone host. The library's name and clause 1's discovery rule
  (`RuntimeLibrary`) are as they were.
- **Every surface references `Xmip.Surface` in xmip-core-operate** by
  project path, and `Xmip.Abi` where it reads the binding itself — the
  command line's and PowerShell's `abi`, `status` and `probe`. Clause 1's
  place, beside the binding in `xmip-core-abi`, is superseded; what it says
  `Xmip.Surface` holds stands.

Who decided what. The owner's: that abi keeps the header and its binding,
and the repository what operates moves to. The assistant's, while building,
for the owner to change: the line drawn by what a file does, the header's
values split out of `Topology.cs`, the library's copy following its loader,
`Utf8Pack` made public beside `PinnedStr`, and the model's tests a project
of their own, `Xmip.Operate.Test`.

## Amendment, 2026-11-16: the .NET surfaces write no operating system's log

`Xmip.Surface`'s `OperatingSystemLog`, the one .NET writer of the Windows
Event Log and the local syslog, is deleted: it was a second writer of what
audit's technologies write (ADR-0062, amendment of this date). A .NET
program reaches the operating system's log only through `xmip_audit_v1`,
whose `ProgramAudit` falls back to the log xmip-core-operate's library
hands audit, and `Record`'s outcome says so. When the runtime's library
cannot be loaded at all, `ProgramAudit` writes no entry of its own: the
outcome is refused, in one sentence that says why first
(`ProgramAudit.Unreached`). `Xmip.Surface` no longer takes
`System.Diagnostics.EventLog`.

## Amendment, 2026-11-17: the document is read by the runtime, so it names no runtime

**Amends clause 1's runtime discovery and *the configuration document, read
once*.** The owner's refactoring of 2026-11-13 (*Do we have all code in the
modules, repos that we should*; *Good that you found it, fix it*) found two
things a .NET surface did itself that the runtime does:

1. **The configuration document, read once — by the runtime.** `TomlDocument`
   read a host's document with Tomlyn and edited a document's syntax tree
   with it, a second TOML parser beside the one the runtime reads its
   configuration with. Every TOML read or write .NET makes now crosses
   `xmip_operate.h` section 27 to `xmip-core-configure` (ADR-0031, amendment
   of this date): `TomlDocument.Read` and `Add` build the configuration from
   `TomlConfigurationSource`, whose provider hands the file's text to
   `xmip_document_read_v1` and keys what comes back as the configuration's
   paths, an array's entries by position; `TomlDocument.Set` sets or removes
   one key through `xmip_document_set_v1`, comments and layout kept, which the
   Desktop's preferences are kept by. The package is deleted, with its
   syntax-tree editing.
2. **Runtime discovery, one rule, without the document.** A document the
   runtime reads cannot name the runtime that reads it: the library is loaded
   before the document is. `Xmip:RuntimeLibrary` and `RuntimeLibrary.Find`
   are deleted, and the rule is a library stated for one invocation
   (`--runtime`, `-Library`), else `XMIP_RUNTIME_LIBRARY`, else the library
   beside the executable (`RuntimeLibrary.Stated` and `Choose`); a statement
   is made before the document is read (`SurfaceChoice.Answering`,
   `ModuleSurface.Stated`). The shipped `gui.toml`, `cli.toml` and
   `powershell.toml` say so where the key stood.
3. **The probe's judgment** (amendment 2026-09-24, *ModuleProbe.Result.
   Complaint*) is the runtime loader's now (ADR-0012, amendment of this date):
   `ModuleProbed.Refusal`, from `xmip_module_probe_v1`, is what `xmip probe`
   exits on and the cmdlet reports.

## Amendment, 2026-11-18: what every surface shares is Rust, section 28 of the header

**Amends the amendment of 2026-09-24, *the command line and PowerShell
share*, where it places a rule in `Xmip.Surface` or `Xmip.Abi` and tests it
there, and the amendment of 2026-11-16, where it keeps `AbiBoundaries` in
`Xmip.Abi`.** The command line is Rust (ADR-0014, amendment 2026-11-17),
and a rule it and the .NET surfaces both apply is written once, in Rust, in
`operate::surface` of xmip-core-operate: the command line calls it as Rust,
and every .NET surface through `xmip_operate.h` section 28, "the surface".
`Xmip.Surface` keeps the public shapes the pages and cmdlets read and what
is .NET's own — `IConfiguration`, the async follow over the runtime's
blocking wait, `ClusterSurfaces`, the role check of `GatedOperator`, the
platform keeper's marshalling — and decides nothing it once decided:

1. **28.1, a publication's scope tree.** `ScopeIndex` holds the runtime's
   tree (`xmip_scope_index_*_v1`) and the records it was built from; the
   tree answers each scope with its records by their place in the
   publication, so .NET maps a place to the record it already holds and
   copies no text. `ScopeEntry` is deleted. A scope's parent, node scope and
   name, a row (`ScopeItem`), the sum of figures, what a wildcard selects
   and its refusal (`ScopeSelection`, `ScopePattern`) are the runtime's
   (`xmip_scope_relative_v1`, `xmip_figures_sum_v1`,
   `xmip_scope_index_select_v1`).
2. **28.2, a surface.** A snapshot and a node's operate listener, here or
   on another machine, are one runtime handle each (`xmip_surface_*_v1`):
   opened, read once per publication, followed — one follow a handle,
   however many wait, and in .NET one thread waiting on it for every
   watch, each told through a queue of its own, so no watch holds a thread
   of the pool (`HeldSurface`) — asked to act, to list the Messages that
   failed and the secrets, and to set one. Which surface a line and a
   document state,
   and which files a remote presents, are the runtime's
   (`operate::surface::choice`, `xmip_surface_decided_v1` and
   `_named_v1`); a host hands its environment's variables across, since a
   variable .NET set never reaches the process's own on Unix. `ChangeFeed`,
   `PathArrival` and the listener's own follow are deleted. A snapshot's
   file is stamped without opening it (`runtime::directory_watch::stamp`),
   and an unchanged reading crosses with no JSON. A follow told of a change
   also asks which file is there (`runtime::directory_watch::identity`), so
   a copy renamed over the last is a new publication on Windows as on
   Linux, though Windows gives it the creation time of the file it replaced
   and the copy keeps the write time and length. As the amendment of
   2026-10-03 says, a followed snapshot's view after a change answers from
   memory: before .NET tells a watch, it reads the publication and asks
   once what every view asks of it — the run's line, the tree at the root,
   the nodes and what each declared (`PublicationReading.AskAhead`).
3. **28.3, what a surface says and how it orders a list.** The sentences,
   a run's line, a node's declaration, a validation's verdict, an act's
   outcome and its words, who acts, and the three noun queries with the one
   order every surface sorts by — ordinal, text by its code points — are
   the runtime's (`xmip_sentence_v1`, `xmip_list_query_v1` and the rest),
   each asked once where its answer does not change: a `RunHeader` asks
   once a publication, and a publication's list each question once, handed
   across with the members the query reads (`ListQuery`).
4. **What a status code means and the two boundaries** — this record's
   amendments of 2026-09-24 and 2026-11-16 put `StatusMeaning` and
   `AbiBoundaries` in `Xmip.Abi` — are abi's Rust (`status_meaning`,
   `boundaries`), exported by operate (`xmip_status_meaning_v1`,
   `xmip_boundaries_v1`) and bound in `Xmip.Operate` (`StatusMeaning`,
   `AbiBoundaries`): `Xmip.Abi` loads no library, so it declares the shape,
   `XmipStatusMeaning`, and the binding answers.
5. **Three answers about files** the .NET surfaces wrote again are the
   runtime's too: a person's request signed into its chain's file
   (`xmip_operator_sign_file_v1`), an upgrade's scripts written into a
   folder (`xmip_database_write_v1`) and the name a cluster's authority is
   made under (`xmip_authority_name_v1`).

Each rule is tested once, where it lives now — operate's and abi's Rust
tests — and `Xmip.Operate.Test` and `Xmip.Surface.Test` test the binding
over it; the amendment of 2026-09-24 placed those tests in
`Xmip.Surface.Test` and `Xmip.Abi.Test`.

Nothing an operator waits on got slower; on the C1 snapshot, the Monitor,
Topology, Configuration, Subscriptions and Dead Message Queue views and
`Get-XmipHealth` and `Get-XmipScope` answer faster than before.

## Amendment, 2026-11-20: the surfaces' .NET tests hold on Linux

**Provenance.** The owner, 2026-11-20, once the Linux build machine had the
.NET 11 SDK: *So where are we at? [It] got .NET 11. So maybe use that
feature if you can.* The four causes below, their fixes and their tests were decided by
the assistant while building, told to the owner.

**Amends the amendment of 2026-09-19, *a reader keeps what it read*, and the
note of 2026-10-13, *the operator module is built once per change*.** The
Linux build machine got the .NET 11 SDK on 2026-11-20, and the first .NET
run there, of the tree landed at 5a7043e, passed 806 of the 816 tests of
`Xmip.Operate.Test`, `Xmip.Surface.Test`, `Xmip.Abi.Test`, `Xmip.Gui.Test`
and `Xmip.Operations.Test`. The ten failures were four defects, each found
at its cause:

1. **A folder made tells the directory watch on Linux too.** A snapshot
   follow begun before its publication's folder is made waits on the
   nearest folder above it for the folder to be made
   (`operate::surface::snapshot_watch`). Windows's change notification tells
   of a folder's name and kqueue of a write to the directory, but inotify
   was asked only for a file closed after writing and anything renamed in,
   so on Linux the follow never heard the folder and waited until it was
   stopped. `runtime::directory_watch` on Linux and Android now asks for
   what is made in the directory too and tells of a folder made; a file
   only made still tells once it is written and closed, so a drop directory
   is woken no earlier for a file begun. Every reader of a followed
   snapshot follows through that one watch: the command line in Rust, the
   PowerShell module and both GUIs through section 28.2.
2. **A collision with the publisher is each system's own.** The amendment
   of 2026-09-19 found Windows's: a file being renamed over answers a
   reader with a sharing violation or *access denied*, and the reader keeps
   what it read last. Linux has neither. No open is refused for sharing
   there — .NET's `FileShare.None` is an advisory lock that no reader takes
   — and the publisher renames a whole file over the last
   (`observe::publication::write_atomic`), so a reader holding the last
   file reads it whole and the name is the next one's, whole.
   `SnapshotOperatorTest.AReadThatCollidesWithThePublisherKeepsWhatWasReadLast`
   made Windows's moment with a handle sharing nothing and a byte added in
   place; on Linux the handle refused nothing and the surface read the
   test's own half-written file, a write no publisher makes. It runs on
   Windows alone: elsewhere it is skipped with its reason
   (`Assert.SkipUnless`), so a run there reports it Skipped and says why,
   not Passed (the Linux run quoted below was made while it still returned
   early there, and counted it among the passed);
   operate's
   `a_publication_renamed_over_a_file_being_read_is_read_whole_on_every_system`
   holds the publisher's real collision on every system: the next
   publication renamed over a file a reader holds open, the surface
   answering the next whole and the reader reading the last whole. Nothing
   in the reader changed.
3. **The operator module's assemblies load with it.** The estate module
   names types of the operator module's assemblies itself —
   `[Xmip.Surface.ProgramAudit]` in `Write-XmipAudit`,
   `[Xmip.Surface.ScopeTree]`, `[Xmip.Abi.Operate.Counted]` and the rest —
   and PowerShell finds a type only among the assemblies loaded. Importing
   `Xmip.PowerShell` loaded `Xmip.Surface` on Windows as it read the
   cmdlets, and on Linux not until a cmdlet ran, so on Linux
   `Build-XmipService`, whose first act is its audit, failed at once, as
   every command that audits did. `Import-XmipOperatorModule` loads the
   assembly of each project the operator module is built from, from the
   folder it imported it from (`Import-XmipOperatorAssembly`), and
   `test/OperatorModule.Test.ps1` holds, in a session of its own, that every
   type the module names is found.
4. **The remote build is found at the estate's root by the estate's
   rule.** `Xmip.Operate.Test`'s `RemoteBuildTest` looked for the folder
   `.ai-interaction` above its assembly, which a copy of the estate without
   its working area lacks, and so looked in its own `bin`. It finds the
   root as every .NET host and test does, the directory holding
   `architecture.toml` (`TomlDocument.BasePath`), the rule
   `Get-XmipRepositoryRoot` follows. With 3, `Build-XmipService -Remote
   Desktop` builds the remote build on Linux, and its eight tests run there.

Before, on Linux, `dotnet test Xmip.Surface.Test` and `dotnet test
Xmip.Operate.Test` in `module/core/operation/operate/dotnet`, with
`XMIP_RUNTIME_LIBRARY` naming operate's Linux build (paths from the copy's
root):

```text
Failed Xmip.Surface.Test.SnapshotOperatorTest.AReadThatCollidesWithThePublisherKeepsWhatWasReadLast [10 ms]
  Assert.Equal() Failure: Values differ
  at ... SnapshotOperatorTest.cs:line 54
Failed Xmip.Surface.Test.SurfaceArrivalTest.ASnapshotWatchBegunBeforeItsDirectoryFollowsOnceItIsMade [30 s]
  Assert.True() Failure
  at ... SurfaceArrivalTest.cs:line 42
Failed!  - Failed:     2, Passed:    11, Skipped:     0, Total:    13, Duration: 30 s - Xmip.Surface.Test.dll (net11.0)
no remote build at module/core/operation/operate/dotnet/Xmip.Operate.Test/bin/Debug/net11.0/<the working area>/target-remote/debug/libxmip_core_operate.so: at the estate's root in PowerShell, Import-Module -Name ./Xmip/Xmip.psd1; Build-XmipService -Remote Desktop
```

(the working area's own name left out, as a record names no file in it).

`Build-XmipService -Remote Desktop` at the copy's root, in PowerShell 7.7.0
on .NET 11.0.0:

```text
Write-XmipAudit: Xmip/Build-XmipService.ps1:191
     | Unable to find type [Xmip.Surface.ProgramAudit].
```

and the runtime's new test, run against the watch before this change
(`cargo test -j 8 --lib directory_watch -- --test-threads 4` in
`module/platform/runtime`, the landing's patch given):

```text
directory_watch::tests::a_folder_made_in_the_directory_tells_the_watch --- FAILED
told of the folder made: Timeout
test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 327 filtered out; finished in 5.00s
```

After, on Linux: every type the module names found once the operator module
is imported, in a session of its own (what `test/OperatorModule.Test.ps1`
holds; Pester is not on that machine), `Build-XmipService -Remote Desktop`,
then the five projects with `dotnet test`, and the two new Rust tests:

```text
Xmip.Abi.Operate.Counted found: True
Xmip.Surface.ProgramAudit found: True
Xmip.Surface.ScopeTree found: True
==> OK: built the runtime's remote build, Desktop
Passed!  - Failed:     0, Passed:   110, Skipped:     0, Total:   110, Duration: 2 s - Xmip.Operate.Test.dll (net11.0)
Passed!  - Failed:     0, Passed:   320, Skipped:     0, Total:   320, Duration: 8 s - Xmip.Surface.Test.dll (net11.0)
Passed!  - Failed:     0, Passed:   220, Skipped:     0, Total:   220, Duration: 1 s - Xmip.Abi.Test.dll (net11.0)
Passed!  - Failed:     0, Passed:   155, Skipped:     0, Total:   155, Duration: 9 s - Xmip.Gui.Test.dll (net11.0)
Passed!  - Failed:     0, Passed:    11, Skipped:     0, Total:    11, Duration: 5 s - Xmip.Operations.Test.dll (net11.0)
  Passed Xmip.Surface.Test.SurfaceArrivalTest.ASnapshotWatchBegunBeforeItsDirectoryFollowsOnceItIsMade [875 ms]
  Passed Xmip.Operate.Test.RemoteBuildTest.TheRemoteBuildLoadsAndItsRulesAnswer [15 ms]
test directory_watch::tests::a_folder_made_in_the_directory_tells_the_watch ... ok
test surface::snapshot::tests::a_publication_renamed_over_a_file_being_read_is_read_whole_on_every_system ... ok
```

On Windows the record has the round-18 worker's report of 2026-11-20 and no
output lines: its table gave the same five projects 110, 320, 220, 155 and
11 passed, none failing, the two Rust tests passing with them, and
`test/OperatorModule.Test.ps1` 14 passed. The landing's own .NET part runs
the five projects again on Windows before anything is pushed.

## Amendment, 2026-11-21: the estate's tooling builds the runtime library it reads, where none is

**Provenance.** The owner, 2026-11-21, on the plan whose first round this
is: *Go ahead.* The causes, the fixes and their tests below were decided by
the assistant while building, told to the owner.

**Amends the note of 2026-10-13, *the operator module is built once per
change*.** The estate's Pester suite, run on the Linux build machine in a
copy of the tree landed at c7161e3 with an empty build directory, failed
215 of its tests, nearly all in a test file's setup at the first rule read
through `Xmip.Surface`: *The runtime's rules are not loaded: no runtime
library at* `.local-work/operator/<key>/libxmip_core_operate.so`. Three
causes, none of them a rule's:

1. **The operator module had no runtime library beside it.** `Xmip.Operate`
   copies `xmip-core-operate`'s library beside whatever references it from
   the directory cargo builds in, and a landing builds it there before
   anything is tested. A machine no landing had built it on gave the
   operator module none, and every rule read through it failed; Windows
   passed only because a landing had once built one.
   `Build-XmipRuntimeLibrary` answers the library where cargo builds
   (`Get-XmipEstateLayout`'s `Build`: `CARGO_TARGET_DIR` where it is set,
   else the workspace root's `target`, ADR-0016, amendment 2026-11-20),
   built there first from the working tree (`cargo build --lib` in
   `module/core/operation/operate`) where it is not there yet; one already
   there is used as it is. `Build-XmipOperatorModule` calls it before
   `dotnet build`, so a build of the operator module always has the library
   to copy; the library built is one more input of the build's key, so the
   next session builds the operator module once more, and never again for
   it. `test/Example.Test.ps1` takes the library it judges configurations
   with from it rather than spelling the directory and the file name again,
   and the landing names the library it built (`XMIP_RUNTIME_LIBRARY`) by
   it, so where the library lies is said once.
2. **The Linux machine's PowerShell was the snap**, found the day before:
   it runs `pwsh` on its base's C library, core22's glibc 2.35, and the
   library cargo builds against the machine's own needs glibc 2.38
   (``version `GLIBC_2.38' not found``), so no rule loaded however the
   library was found. `prerequisite.toml` says so under PowerShell; the
   owner replaced the snap with Microsoft's 7.7.0 package.
3. **Two tests held Windows's ways rather than the rule**, and now hold the
   rule on both systems: the forgotten-process test took
   `Get-Command sleep` as one command where `/bin` and `/usr/bin` both
   name one, and takes the first on `PATH`, as a shell runs it; the Windows 11 machine's
   test of the Hyper-V template builds an answer holding the Administrator
   secret, which only Windows encrypts and reads, so it is skipped
   elsewhere and says why, `DeployMachine.Test.ps1` holding the refusal off
   Windows.

Six tests read `git ls-files --recurse-submodules`, and the copy on the
build machine carries no git metadata, so each run there first gives its
copy a git index of its own. The 54 tests skipped on Linux are 45 that need
Microsoft DSC v3 or Ansible, which that machine does not have, and nine that
hold another system's way or need root.

Before, on Linux (PowerShell 7.7.0, Pester 6.2.0), the tree landed at
c7161e3, nothing built:

```text
   MESSAGE: The runtime's rules are not loaded: no runtime library at <estate>/.local-work/operator/C60959EBA3564151/libxmip_core_operate.so. Build it (cargo build in module/core/operation/operate), or set XMIP_RUNTIME_LIBRARY.
PESTER passed 450 failed 215 skipped 9 in 117 s
```

After, on Linux, the change, nothing built (the runtime library built by
the suite's first session):

```text
     cargo|    Compiling xmip-core-operate v0.1.0 (<estate>/module/core/operation/operate)
     cargo|     Finished `dev` profile [optimized + debuginfo] target(s) in 1m 26s
PESTER passed 622 failed 0 skipped 54 in 247 s
```

On Windows, the landing's verification run in full before the landing,
since the change reaches the landing's own tooling: Pester passed 669,
failed none and skipped 7; the root crate's lints and its 52 Rust tests
passed; and its six timing tests, run alone, held their bounds.

## Amendment, 2026-11-25: the theme is chosen in Settings, behind a cog

The owner, 2026-11-25: *The button to switch mode (System, Light & Dark) is
in the wrong place. There should be a cog wheel, settings, where that and
other settings can reside.*

**Amends the amendment of 2026-11-12, *the theme is the operator's
choice*:** the theme is no longer a button on the bar that turns it round.

- **A cog at the bar's end opens Settings.** One component for both hosts,
  `Settings` in `Xmip.Gui`, drawn by `TopNav` after the role: a button
  named *Settings* for a screen reader, its cog drawn inline as a line in
  the text's own color like every icon (`.icon` in `xmip.css`), that opens
  the panel beneath it and says so (`aria-expanded`). The cog again, Escape
  — focus back on the cog — or a press anywhere outside closes it. Lime
  while open, as *Arrange* is while pressed.
- **A setting is a row.** Each row of the panel is its name and its
  choices, a group named by its row; another setting is another row. The
  theme is the first and, today, the only one: the system's, light and
  dark side by side, each by `ThemeChoice.Name`, the one in force pressed.
  Choosing the one in force keeps nothing, since the Web host's keeping
  loads the page again. `ThemeChoice.Next`, what the bar's button turned
  the theme to, is deleted.
- **Kept and painted as before.** The store, the cookie, the Desktop's
  `[theme]` table and the frame (`Themed`) are unchanged; the Web host
  reloads the page on a choice and so closes the panel, and the Desktop's
  stays open.
- **On a phone** the cog stays at the bar's right edge while the bar
  scrolls beneath it, and the panel is a sheet at the screen's foot over a
  dimmed page, each choice at least 44px tall.

Tested in `TopNavTest`: the bar holds the cog, named and closed, and no
theme of its own; the cog opens Settings, whose Theme row offers the three
with the one in force pressed; choosing the one in force writes nothing,
light and dark turn the frame at once and the Desktop's file keeps the
choice; the cog, Escape — focus back on the cog — and a press outside
close it. `StylesheetTest` holds the one `.icon` rule to the text's own
color.

Who decided what. The owner's: a cog, Settings, the theme in it, and room
for other settings there. The assistant's, for the owner to change: the
three choices side by side in place of a button that turns round, the cog
at the bar's end after the role, closing by Escape and by a press outside,
and the sheet at a phone's foot.

## Amendment, 2026-11-25: a Storage node says where it stands, and the primary stands on the path by what it reports

The owner, 2026-11-25: *Also the DS2 standby node is not shown.* Looked
into the same day over his System Tests snapshot of 2026-11-24: every view
drew DS2 — the Topology below DS1 with *copies to* between them, the
Monitor's Nodes, the Configuration tree — but none said it was the
standby. Its box said *node*; the Monitor's hover said *declares no role*
(ADR-0018, amendment 2026-11-25); and the map stood DS1 on the path only
because its scope sorted first: the run's cluster file listed no `[storage]`
(`Write-XmipTestCluster`), so no Storage node said its place, and the
layout fell back to the scope's bytes, a name.

- **A Storage node of several says where it stands, as it reports itself
  running.** `observe::topology::StorageStanding` — primary, standby, or finding
  its primary — is a drawn node's `standing`, drawn by the node itself
  from its election (`storage::Reached::elected`), never read from its
  record's words, and the node's alone when a cluster's drawing merges it.
  Header section 8 carries it as `XmipTopologyNode.standing`, the runtime's
  words: *Storage, primary*, *Storage, standby*, *Storage, finding*. A box
  says them beneath its label, and its hover with them (`English.Kind`).
- **The primary stands on the path by what it reports.** The layout stands
  there the Storage node reporting itself the primary; where none does, the
  one `[storage] nodes` lists first; where none is listed, the first the
  cluster declares — never the first by its name. After a switchover the
  new primary stands on the path and the former one below it; the
  configured relations stay with the first listed, as the amendment of
  2026-11-13 says, and the traffic draws at the new primary.
  `relate::listed` takes the members' order for those listed nowhere, in
  place of their names' bytes.
- **The run's file lists the run's Storage nodes.** `Write-XmipTestCluster
  -Storage` writes `[storage] nodes` with each Storage node of the run, in
  the order the System Tests' file lists them, so the roll's drawing says
  each one's place.

Tested in observe (`topology::layout`: the one reporting itself the
primary stands on the path whatever its place and name, the first listed
where none reports, the first declared where none is listed;
`topology`: a standing crosses TOML and is the node's own in a merge),
the operate library (`ffi::publication`: the reader hands a standing over
in the runtime's words), the shared pages (`TopologyRolesTest`: a box and
its hover say *Storage, standby*, and after a switchover the new primary
stands on the path) and the PowerShell module (`XmipTest.Test.ps1`: the
run's file lists the run's Storage nodes in the listed order).

Who decided what. The owner's: the report. The assistant's, for the owner
to change: the standing drawn by the node from its election rather than
read from the words of its `<node>/storage` record, the three words, and
the first declared where nothing is listed.

## Amendment, 2026-11-25: the "show test clusters" box is deleted

The owner, 2026-11-25, asking *Why do you need to roll your own cluster now
when we have established an estate for tests*, and then deciding: *So remove
your test cluster and the checkbox to show it or not.* The hidden run is
gone (ADR-0028, amendment of this date), so the box of the amendment of
2026-09-30 has nothing to show or leave out, and it goes with every use of
it:

- **The run line carries no box.** `RunLine` draws the cluster pills, the
  run's line and the source, on every view of the web and the desktop
  alike. No pill, audit group or audit record says `· test` or is outlined
  dashed, and no run line ends *hidden test run*; the stylesheet's
  `.run-hidden` and `.test` rules are gone.
- **The address carries the cluster alone.** No view reads `hidden=include`:
  `Carry` is the cluster a link was written on, `ScopeLink.Hidden` is gone
  and `ScopeLink.Cluster` takes the path and the cluster.
- **Every cluster held is listed.** `ClusterSurfaces` lists every cluster it
  holds (`Clusters`; `Listed`, `Hidden` and `AnyHidden` are gone),
  `Several` is whether it holds more than one, and `For` and `Showing` take
  the cluster asked for alone: that one where it is held, else the first.
  The surface that held nothing where every cluster was hidden, `Withheld`,
  is gone.
- **The other surfaces** say no `hidden` in JSON and no `Hidden` on an
  object: `AuditEntry`, `AuditGroup`, `PublishedRun`, `RunHeader` and
  `AuditQuery` lose it.

`HiddenClusterTest` and the hidden cases of `ClusterSurfacesTest` are
deleted; `ClusterSurfacesTest` and `ClusterListTest` hold the set as it is.

Provenance: the decision is the owner's, quoted. Keeping `Carry` as the one
record of what a link carries, now the cluster alone, is the worker's
drafting, for the owner to strike.

## Amendment, 2026-11-25: what a view stands on is on a status bar at the window's foot

The owner, 2026-11-25: *In the operations view there is a lot of
information, static information. Like CN, cluster name and what not. That
should be on a status bar at the bottom of the page. It should be on the
bottom of the page regardless of the user's navigation, scrolling.*

**Amends the amendments of 2026-09-20 and 2026-09-26** (the cluster
chooser on the run line, and the run line above every view's data) **and
the navigation's role** (ADR-0009, amendment 2026-10-06): the facts move,
nothing is said twice.

- **One status bar, on every view of both hosts.** `StatusBar` in
  `Xmip.Gui`, a footer landmark (`role="contentinfo"`, named *Status*),
  fixed at the window's foot whatever is scrolled or opened. Both hosts
  draw their views in one frame, `Frame` — the theme (`Themed`), the
  navigation with what the host adds to it (`TopNav`), the view and the
  status bar — so no view of either host is without it.
- **What it says**, as label and value: *signed in*, who the runtime's gate
  proved the caller to be (`RoleContext.Who`), or *nobody proven*; *role*,
  the one assigned, its description on hover (`Roles.Describe`); *cluster*,
  the one in view; *source*, where the records come from, what a gathered
  view says of itself included; and *run*, what the run was started with,
  the runtime's one line, where the publisher says it. It reads the cluster
  the address names and follows that cluster's change feed as every view
  does (`ClusterView`), so it moves with the operator's navigation.
- **Moved, not copied.** The run line is gone: what an operator acts on
  stays above the view's data — the cluster chooser where the host holds
  more than one cluster (`ClusterChooser`), the filter, every button — and
  a host with one cluster draws no line above the filter. The navigation no
  longer shows the role or who holds it; the Settings cog stands at its end.
- **Nothing stands behind it.** The bar keeps one height: a fact too long
  for the window scrolls the bar sideways rather than wrapping, and the
  frame keeps that height and the safe area clear at its foot, so the end
  of every page is above it. On a phone it is the same line; the Settings
  sheet, the error banner and the reconnect panel stand over it. Painted in
  the page's own paper and text, its labels muted, in either theme; the
  brand is not on it.

Tested in `StatusBarTest`: every view of the bar, in the frame, stands over
one status bar, a contentinfo landmark, saying those five facts in that
order, the cluster fixture's own; no view and not the navigation says the
run, the source, the role or who; an Operator's role is described and a
caller nothing proved is *nobody proven*; and the stylesheet fixes the bar
at the foot and keeps its height clear beneath the frame. `TwoClustersTest`
holds that the bar follows the cluster the address names;
`GatheredClusterViewTest` and `ThreeViewsTest` the source and a run that
says nothing.

Who decided what. The owner's: a status bar at the bottom, always there,
holding the static facts. The assistant's, for the owner to change: the five
facts and their order — who first, the run's long line last — the one
height that scrolls sideways, the shared frame, and the page's paper
rather than the navigation's ink.

## Amendment, 2026-11-28: the surfaces follow the UI rules

**Provenance.** The owner, 2026-11-28: *Also all UI need to use tooltips
for explanation and underlying information*; and, of the standard UI
features proposed as estate rules, *Do it*. The rules have one home,
`doc/governance/ui-style.md`; this amendment records only what they change
of this record.

- **The bare address opens the last view**, where the amendment of
  2026-11-12 said *the first view*: the view a person was on when they left,
  kept by the host's preference store as the bar's order is, and the first
  view on the bar where they have none. Decided, not built: open problem
  243.
- **The theme follows high contrast too.** The system's theme, the first of
  Settings' choices (amendment 2026-11-25), follows the operating system's
  high contrast as well as its light and dark. Decided, not built: open
  problem 243.
- **The cluster in view is its short name**: the status bar's *cluster*
  (amendment 2026-11-25), each cluster in the chooser and the drill's
  cluster crumb say the short name the cluster's file declares, their
  tooltip carrying the file's name, the short name, the run's name and the
  file, by the one rule (`ClusterNamed`, the runtime's
  `operate::surface::cluster_named`; ADR-0028, amendment 2026-11-28). The
  link a chooser draws keeps the run's name, which the address carries.
  Tested in `ClusterNamedTest`.

## Amendment, 2026-11-28: a cluster is named by its file

The owner, 2026-11-28: *Cluster name CT rolled by, that is not what we
want*; *CT should not exist* (ADR-0028, amendment 2026-11-28). A cluster's
name is the one its file declares, so the rulings of this record that a
roll's `-Cluster` is required and names the cluster, and that two rolls
under two typed names are two clusters side by side, read as that
amendment says: no command a person types names a cluster, a cluster rolls
once on a computer, and two clusters at once are two files (open problem
249). The cluster in view, the amendment above, is shown by the same rule,
its tooltip naming the short name only where it is not the cluster's name,
and the link a chooser draws keeps the cluster's name, which the address
carries.