# ADR-0064: Developers design in VS Code, and an Xmip Application holds what they draw

- Status: Accepted
- Accepted: 2026-09-26, the owner, answering each question below as asked
- Date: 2026-09-26
- Related: ADR-0014 (operator surfaces; its 2026-09-10 amendment made the VS
  Code extension the developer's face), ADR-0031 (configuration is TOML),
  ADR-0046 (a route technology is a source the filter reads), ADR-0052 (the
  surfaces share one model), ADR-0072 (the Dependency Quest reports per
  integration, amendment 2026-11-11), ADR-0013 (a Subscription's
  Application, amendment 2026-11-11), `doc/planning/market-position.md`
  (*every competitor leads with a visual designer*), `doc/terminology.md`

## In brief

- Theme: Operating Xmip
- Subject: How a developer designs routes, transforms and processes, and where the
  design lives
- Name: Developers design in VS Code
- Order: 20
- Concepts: Xmip Application; Integration; designer; binding; Send Location target, destination::OWN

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

## Context

The owner, 2026-09-26: *So let's turn the focus to Developers. In VS Code a
developer needs graphical help to define routes, maps and processes. Like
BizTalk.* The VS Code extension validated a node's TOML and nothing else.
`market-position.md` had already called the missing designer the widest gap
Xmip has.

What each designer would edit, that day: routes are Subscriptions whose
filters the runtime already evaluates, written as text in one node's TOML;
transforms have seventeen transform technologies declared and no transform document;
processes are a name and settings, with no flow definition, and the
Xmip Process vocabulary is phase C's first open item.

## Decision

### 1. Routes first, then transforms, then processes

The owner, from three: routes first — they run already, so a drawn route can
be seen routing a Message in the System Tests the same day. Transforms follow; the
process designer comes after the Xmip Process vocabulary is settled.

### 2. An Xmip Application holds the design

The owner, from two (an application definition, or each node's
configuration): **an application definition.** A route is part of an
integration, drawn once and deployed to many nodes; a node's configuration
*binds* an Application — which one, where, with which addresses and
credentials per environment — as BizTalk's bindings do. The same route is
never written again per node.

Built 2026-09-26. The Xmip Application document is `XmipApplicationDocument`
in `xmip-core-configure` (`application.rs`, described in
`module/platform/configure/doc/application.md`): `[application]` with its
name, and `[[receive_locations]]`, `[[xmip_processes]]`, `[[send_ports]]`,
`[[send_port_groups]]` and `[[subscriptions]]` — each Subscription `route`'s
own, a filter in Xmip's expression language (ADR-0066) and its
destination — with no address in it. The binding is `[[applications]]` in the
node's configuration (`binding.rs`, `node-configuration.md`): the
Application's name, the path of its document, and each bound Receive Location
and Send Port with its node, transport, address, start and a reference to its
credentials. `configure::bind` joins the two and refuses an Application the
node was not given and a Location the Application does not declare; the
runtime's execution tree takes the Locations the bindings give its node and
every Subscription of every bound Application, and a bound Subscription routes
a Message at arrival (`arrival.rs`,
`a_bound_applications_subscription_routes_a_message`). `xmip_validate_v1`
reads either document and tells them apart by the `[application]` table, so
every surface validates an Application as it validates a node. Running an
Application in the System Tests is the next slice.

### 3. Its name is Xmip Application

The owner, from three (Xmip Application, Integration, Xmip Solution):
**Xmip Application**, BizTalk's word with the prefix Xmip Process carries.
`doc/terminology.md` gains the entry.

### 4. A design is text; the designer is a view of it

Every Xmip Application and everything in it is a TOML document (ADR-0031) in
the repository — diffed, reviewed and merged like code. A designer opens
that text and writes it back; a developer may edit either and the other
follows. Nothing is held only in a designer's state.

### 5. Xmip's rules in Rust, the drawing in the extension

What may connect to what, what a filter means, what is valid, how a design is
laid out: `xmip-lsp`, the Rust language server, answering the extension over
the language server protocol's custom requests, calling the runtime's library
for every rule the runtime owns (ADR-0052, code is placed once). The drawing
is a webview in the extension, the one place TypeScript lives, and it holds
no rule (the owner's rule of 2026-09-24).

Built 2026-09-26, the routes designer's first slice, clauses 4 and 5. The
rules are `xmip-core-configure`'s: an Application's routes as a graph
(`routes.rs`), a filter's text and its structure of rows and And and Or
groups, turned one into the other byte for byte (`filter.rs`), and the edits
a designer makes — declare a Receive Location, an Xmip Process or a Send
Port, add a Subscription, set its filter, connect it to a target — made to
the TOML in place, comments and layout kept (`edit.rs`). The runtime's
library forwards each through `xmip_operate.h` section 10
(`xmip_application_routes_v1`, `xmip_filter_structure_v1`,
`xmip_filter_text_v1`, `xmip_application_edit_v1`). `xmip-lsp` answers four
custom requests from them, places each node on the canvas and returns an
edit as the one text edit that makes it. The extension's custom editor, the
Xmip Application designer, draws the graph in SVG and edits a filter as rows
of property, operator, value and kind; it holds no rule and never writes
TOML, and the text editor and the designer follow each other both ways.

## Consequences

- The configuration model gains the Xmip Application document and the node's
  binding of it; `configure` parses both, the runtime starts what a node
  binds, and the System Tests run Applications instead of hand-written
  Subscriptions.
- The first designer draws an Application's routes: Receive Locations, the
  Subscriptions and their filters (property, operator, value, and/or
  groups, as BizTalk's filter dialog), and where each routes — an
  Xmip Process or a Send Port.
- Transforms need a transform document and a built transform technology before their
  designer; processes need the vocabulary and a flow definition.

## Provenance

**The owner's**, 2026-09-26: the requirement quoted in Context, and clauses
1, 2 and 3, each chosen from the options named there.

**The assistant's**: clauses 4 and 5 — design as text, the rules in the
language server, the drawing in a webview — drawn from the estate's standing
rules (ADR-0031; code is placed once; no TypeScript beyond the extension).
Each is the owner's to strike.

## Amendment, 2026-09-26: the extension aids the whole path

The owner, 2026-09-26: *The Xmip VS Code extension should aid all from
Receive Location, runtime configuration to Send Locations, to aid the
developers.* Routes were the first designer, not the extension's scope. It
aids everything a developer writes along the path:

- **Receive and Send Locations** — choose a transport from those Xmip has,
  fill in its settings in a form, choose the contract, the identity and the
  TLS it presents or requires; every setting explained and validated as it is
  typed.
- **The runtime configuration** — the node's document and its bindings of
  Xmip Applications: which Application, which node takes which Location, the
  addresses and credential references per environment.
- **Routes, transforms and Xmip Processes** — the designers of clauses 1 and 3.

What a form shows is never written in the extension: every technology
declares its own settings — names, kinds, defaults, what is required, what
each means — in its own crate, and the language server reads that one
declaration through the runtime's library (code is placed once). The same
declaration validates the TOML at start, fills the desktop editor, and
documents the technology.

Built 2026-09-26, the declaration. Its shape is `xmip-core`'s `settings`
(`Settings`, `Setting`, `Kind`, `Presence`, `Applies`): each setting's name,
kind — text, integer with its range, boolean, duration, address, a secret's
name, one of a list — default or requirement, one sentence of meaning and
the side that reads it, plain `const` data, and `Settings::read`, the one
reading of a Location's values through it. All 84 transports implement
`transport::Configured` — the declaration as `SETTINGS`, and `configured`,
the one constructor, taking what the declaration read — and all 21 Rust
contracts declare theirs through `ContractFactory::settings`; a technology
with none declares so, and each technology's test holds its declaration
sound and builds from a Location through it. A Location gains `settings`,
`contract` and `contract_settings` (`node-configuration.md`), and
`configure::location_problems` refuses an unknown setting, one for the other
side, a wrong kind and a missing required one, each naming the technology
and the setting, for every Location a node validates or starts. The
runtime's `catalogue` holds the declarations of the technologies it carries
and answers them through `xmip_operate.h` section 12,
`xmip_technology_catalogue_v1`, bound in `Xmip.Abi` as `RuntimeCatalogue`;
`xmip-lsp` completes and explains a Location's transport, contract and
settings from it and answers `xmip/technologies` for the form the next
slice draws. The runtime names no technology (`architecture.toml`: a
platform service depends on no technology repository), so a technology
enters its catalogue through `catalogue::carry`; which technologies the
runtime library the surfaces load carries is the owner's to decide.

## Amendment, 2026-09-28: a node carries what it loads

`catalogue::carry` is called when a node loads a technology
(`xmip-core-runtime`, startup phase 6), so the catalogue answers what a node
in this process loaded, and every validation in the process holds a
Location to it. A node that starts also holds each Location to the
declarations of every transport its program linked, before anything loads.
The runtime library the surfaces load runs no node and carries nothing
(ADR-0018, amendment 2026-09-28; open problem 20); which technologies it
should carry is still the owner's to decide.

## Amendment, 2026-10-03: one `cluster.xmip`, every designer a view of it

The owner, 2026-10-03: *Developers, Operators deal with the one xmip.toml
file … VS Code's Xmip Extension shall work against this one / cluster toml
file*; *At runtime, when they have been published/sectioned there are
multiple.* Developers and operators author one `cluster.xmip` per cluster, its
Xmip Applications among its sections; publishing sections it into the files
each node runs (ADR-0031, amendment of this date). The extension opens that
one file, and every designer — Cluster, Node, Receive Port, Receive
Location, Send Port, Send Location, Send Port Group, Prepare, Promote,
Demote, Route, Transformation, Xmip Process — is a view of its own sections of it.

Built 2026-10-03. An Xmip Application is a section of the cluster's file,
`[[xmip_applications]]`, and nowhere else: its `name` and its lists
(`xmip-core-configure`, `XmipApplication` in `application.rs`, `section.rs`,
read by `parse_application`, its one reading). The separate Application
document — its `[application]` header, a binding's `document` path and the
`*.application.xmip` files — is deleted: a binding binds the section of
its name and refuses any other key; `binding_problems` refuses one the
configuration does not hold and reports its design's problems, the slice
gives a node only the sections its bindings name, and the runtime reads
each bound section as the node starts. The System Tests' RoundTrip
Application is a section of its cluster's `configuration/Xmip-reference-environment.xmip`, and
each node's configuration is sliced from it. The designer's views are
configure's `views.rs` — one view per kind in the order above, each entry
wherever the file holds it (shared, a node's own, a binding's, an
Application section's) with its values and its path, a Route entry an
Application section with its routes — and its edits `view_edit.rs`, made
in place and refused where they would leave a node or an Application that
read unable to. Section 10 of `xmip_operate.h` became
`xmip_cluster_views_v1`, `xmip_filter_structure_v1`, `xmip_filter_text_v1`
and `xmip_cluster_edit_v1`; `xmip-lsp` answers `xmip/views` and
`xmip/edit` over the one file, and the extension's custom editor is the
Xmip cluster designer, the Application designer's routes and filter rows
its Route view. The Receive Port view lists each Application's
`[[xmip_applications.receive_ports]]` (ADR-0031, amendment 2026-10-01,
read by configure's `port.rs`). Prepare, Promote, Demote and
Transformation are shown and say the configuration does not define them
yet: no key was invented for them.

## Amendment, 2026-10-05: the Operation Desktop is a view of the same file

The owner, 2026-10-05: *Change it, we edit the cluster TOML file, drilling
down to nodes and artifacts from the overview of the cluster.* The
Operation Desktop's Configure page is a view of `cluster.xmip`
as the VS Code designer is, through the same `xmip_operate.h` section 10,
bound once in .NET as `RuntimeRules.Design`. Section 10 has a fifth
export, `xmip_cluster_slices_v1`, the one slicing (`configure::slice`) for
a surface; `xmip_cluster_views_v1` answers whether the text is a cluster's
or a node's (`document`). The Operation Web has no editor (the owner: *I do
not see that need for Operation Web version*). ADR-0031, amendment
2026-10-05.

## Amendment, 2026-10-13: create, edit, delete; suggestions, lookups, validations

The owner, 2026-10-13, trying the extension: *Nice attempt, but not really
useful VS Code extension*; what it must do: *Create, Edit, Delete.
Suggestions, Lookups, Validations*; and *Refine it and I'll try again.*
The text editor over `cluster.xmip` is where a developer works,
so it gains all six, each by clause 5: the rules in Rust, reached through
the runtime's library, and the extension only wiring.

Built 2026-10-13. `xmip-core-configure` says what an editor needs, in the
answer of `xmip_cluster_views_v1`: `written`, where each table, key and
value is (`written.rs`); `references`, each name standing for an entry
declared elsewhere — a Receive Location's `receive_port`, a Send Port
Group's `send_ports`, a Subscription's `destination`, a binding's `name`,
each bound Location's `name` and `node`, a node's own `node_name` — with
what it names and every name it may take (`references.rs`); and `keys`,
every key each table may hold, its kind, words and requirement, read from
configure's own types by listening to their `Deserialize`, so no key is
listed twice (`keys.rs`, `shape.rs`, `probe.rs`). The runtime adds its
`[tuning]` declaration beside them. `xmip_cluster_edit_v1` gains `rename`
(an entry or a node, and every name standing for it), `refer` and
`rename-key`, and `remove-entry` is refused while anything names the entry,
saying which reference holds it, unless `references`, which removes those
too (`reference_edit.rs`). `xmip-lsp` answers completion, hover,
definition, references, the outline, prepare-rename and rename, code
actions — add, rename, delete, delete with its references, and a quick fix
for each problem the runtime reports where the fix is determinable — and
three commands that make the edits; the extension registers **Xmip: Add**,
**Rename** and **Delete**, which ask only what the server sends them to ask.
Parties are not in the configuration yet, so none is suggested.

## Amendment, 2026-10-22: every kind the configuration defines has its view, and the gaps are filled

The owner, 2026-10-22, about the VS Code extension: *Go ahead and fill the
gaps.* The configuration had grown since 2026-10-13, and the editor and the
designer had not followed everywhere. Built 2026-10-22, each by clause 5,
in `xmip-core-configure` below both surfaces:

- **Every kind is defined.** The views are Cluster, Node, Party, Module,
  Receive Port, Receive Location, Send Port, Send Location, Send Port Group,
  Prepare, Promote, Demote, Route, Transformation and Work Process
  (`kinds.rs`). Prepare, Promote, Demote and Transformation list the calls to
  compiled units the file holds, and Module its `[[modules]]` (ADR-0066,
  amendment of this date); no kind is "not defined yet", so a view's
  `defined` is deleted with every use. The Cluster view holds `[operate]`
  and `[provision]` beside the other shared tables.
- **Parties.** `accept.party` names a Party of `[[parties]]`: suggested,
  looked up, renamed with it and guarding its deletion, as every other
  reference (`references.rs`). A new Party's `id` is minted by configure as
  it is added, never typed.
- **What may be set, offered.** Each entry of the views carries `offered`:
  every key its table may hold and does not write, its kind, whether it is
  required, and the words or names it may take — the reference's choices, a
  choice's words, the role words, and in `[tuning]` the runtime's
  declaration, which the runtime hands in with the role words
  (`offered.rs`, `Views::offering`). An array of unnamed tables, a Party's
  `identities`, is offered as the keys of one element — `mechanism`,
  `purpose` with its words `receive` and `send`, `value` — and added by the
  new edit `add-element`. The VS Code designer and the Operation Desktop's
  Configure page both draw it, as keys and values to pick, and hold no rule.
- **The kinds read right.** A key's kind was read wrong where an outer
  table refused its probe before reaching it — `[storage] listen`,
  `certificate`, `key` and `anchors` were offered as `any` — and is read
  now with every table above it given only the way down to it
  (`shape.rs`).
- **The calls.** A call's `module` and `unit` are references, the units
  offered those of the list's capability; an attachment offers only the
  calls whose unit serves the stage it is attached at; and a call's
  `settings` table is completed and explained from its unit's declaration,
  which the views answer as `units` beside the views.

**The technologies' declarations.** Asked what the runtime library the
surfaces load should carry, the owner, 2026-10-22: every technology's
declaration — names, settings, kinds and words, not the technologies'
code — so every Location's settings are suggested and checked on every
surface, each declaration placed once in its technology; and, from two
ways, a `declaration` feature in each technology crate, its code behind the
default, gathered by one crate the surfaces' build links. Decided, not
built (open problem 48): until then a surface's library carries none, and the
file Send Location's `name` pattern, like every transport's settings, is
checked only by a node that loads the transport.

**The runtime's library stays named.** Asked whether the extension should
find the runtime's library itself through the one rule, `RuntimeLibrary`,
the owner kept `xmip.runtime.library` required (2026-10-22): a Rust server
cannot call the .NET rule, and a second writing of it is the copy ADR-0052
deleted on 2026-09-24. The setting's description and the server's sentence
say plainly where to point it, and the extension's README,
`module/core/operation/gui/vscode/README.md` (*Building*), sets it.

## Amendment, 2026-10-22: the Work Process designer

Clause 1's third designer. The owner, 2026-10-22: *I would like
a Work Process to be designed in VS Code, but at the end of the day it is a
compiled piece executed when called upon*; the design format, BPMN 2.0
by default, and what it compiles to are ADR-0066's amendment of this date.

Built 2026-10-22. A `.bpmn` file opens in the **Xmip Work Process
designer**, the extension's default editor for it: Xmip's own TypeScript
and SVG, never bpmn-js (JavaScript, and its license demands a visible
watermark). The design is a standard BPMN 2.0 document with its BPMN DI, so
clause 4 holds as it does for the cluster's file: the text is the design,
the designer a view of it, and an edit is made in place in the XML, the
rest byte for byte. Clause 5 holds with one difference: what a design means,
how it is drawn and edited and what it compiles to are the design format's
(`xmip-core-process-bpmn`) and `xmip-core-process`'s, answered by
`xmip-lsp` itself (`xmip/process`, `xmip/processEdit`,
`xmip/processCompile`), because a design format is a technology and the
runtime's library, a platform service, names none (`architecture.toml`).
**Compile** writes the Work Process unit's crate and its `[[modules]]`
entry beside the design. Which design formats the runtime's library the
.NET surfaces load carries, so that the PowerShell module and the Operation
Desktop could compile a design too, is the owner's to decide, as which
technologies it carries is (amendment 2026-09-28); until then a design is
compiled in VS Code.

The same day, beside the kinds of the amendment above: a **Correlation
Set** is a kind of its own, the cluster's `[[correlations]]`, listed
after Work Process (`configure::kinds`), and a Receive Location's, Receive
Port's, Work Process's or Send Port's `correlation` is a reference to
one, followed, found and renamed as the others are
(`configure::references`; ADR-0031, amendment of this date).

## Amendment, 2026-10-28: a Location is entered by its address alone

The owner, 2026-10-28, of a draft that derived everything an address
already says — the transport, TLS, host, port, path and user — for file,
FTP, FTPS, SFTP, HTTP and HTTPS: *So let's do it.* The draft's questions,
answered with it as proposed: the separate keys go, with no alias, and a
Location given only an address starts.

- **The scheme chooses the transport.** Each transport declares the
  schemes it answers, in one place, `transport::Configured::SCHEMES` —
  `file`, `ftp` and `ftps`, `sftp`, `http` and `https`, `tcp`, `kafka` and
  every other technology's own — and a Location's address, read once by
  `net::scheme_of` (`ConfiguredLocation::scheme`), chooses the one that
  declares its scheme. An address with no scheme, a path such as
  `/var/xmip/in` or `C:\xmip\in`, is a file's (RFC 8089), as `file://` is.
  A node that carries no transport for a Location's scheme refuses to
  start it, naming the schemes it carries; two linked transports declaring
  one scheme are refused the same way (`Linked::scheme_problems`). The
  runtime's catalogue answers each transport's `schemes`, so every surface
  completes and checks a Location's settings by its address: the VS Code
  extension reads them by the scheme of the Location's `address`.
- **The address says the rest.** `Configured::own_terms` hands a technology
  its address after `scheme://`, or whole where the technology reads the
  scheme itself: `ftps://` and `https://` ask for TLS, the user part of
  `sftp://party-x@host/in` or `ftp://party-x@host/in` is who logs in, the
  path of an FTP address the directory listed and stored in, an absent port
  the scheme's own (21, 80, 443). A send names its target in those terms
  (`Sending::target`).
- **Deleted, with every use:** a Location's `transport` key; FTP's `tls`
  setting, `ftps://` saying it; the `user` setting of FTP and SFTP, the
  address saying it; and FTP's `delete_after_retrieve` — the verdict
  decides what becomes of a file read, never a setting (ADR-0024,
  amendment of this date).
- **A Location starts unless it says `start = false`.** `start` defaults to
  `true` on every Receive Location, Send Port and Send Location; what every
  surface shows for one that says `false` is `configure::NOT_STARTED`, now
  *not started: the configuration says false*, where it said *does not say
  true* while only `true` started one (the owner, 2026-10-13).

An HTTP Receive Location entered as `https://` would listen in TLS, which
the HTTP transport does not terminate yet: it is refused as it binds, in
words saying to enter it as `http://`. `xmip-service` links FTP and FTPS
beside file, HTTP and SFTP (the root crate's `transport-ftp`), and the
personal-computer site names FTP and HTTP. Provenance: the ruling is the
owner's, 2026-10-28; the names `SCHEMES`, `own_terms`, `scheme_of`,
`PATH_SCHEME` and `Sending::target`, and the wording of `NOT_STARTED`, are
the assistant's, for the owner to overrule.

## Amendment, 2026-10-29: a Location's `secret`

Step 3 of the address-only Locations the owner agreed on 2026-10-28: a
Location's `credentials` key is `secret`, the name of the secret it
presents to the party it connects to, never the secret, which the
Administration Database keeps (ADR-0019, amendment 2026-10-29). A name a
secret cannot have is a problem every node's binding reports, in words
naming the Location (`configure::ConfiguredLocation::secret_name`, read by
`settings::location_problems`, the one check the runtime and every surface
ask). Steps 4 and 5 are not built.

## Amendment, 2026-11-07: the Wizard and the Guides

The owner, 2026-11-07: *for the VS Code extension we need wizard and
guides. How to sort out files and streams and also how to put them
together. There is a jungle of knowledge out there that has to be
formalized in Xmip Design, VS Code extensions*; asked how it starts, *Go
ahead*. Clause 5 and the amendment of 2026-09-26 decide where the
knowledge lives: in the technology it is about, declared once, never in
the extension.

- **A technology declares how its form is recognized.** Beside its
  settings, each technology that reads a form — a contract above all —
  declares the signs of it as plain data: the bytes it begins with and
  where (`ISA` for X12, `UNA` or `UNB` for EDIFACT, `MSH|` for HL7 v2), its
  media types, its file name patterns; and, where signs are not enough, a
  probe of its own that reads a sample and answers how sure it is and why.
  A module from a third party declares the same and is recognized the same
  way: the set of forms is open.
- **A technology declares what it fits with.** Which contracts read its
  form, what commonly comes before and after it (an X12 interchange and its
  acknowledgment), and which of its settings a developer sets first.
- **The Wizard** is the extension's step-by-step way through both, entered
  two ways, from a sample or from a goal. *Sort out*: a sample file or
  Stream is given; the runtime answers what it most likely is, with the
  evidence, and which contract reads it. *Put together*: from the Receive
  Location through contract, prepare, transform and route to the Send
  Location, offering at each step only what fits the step before; what it
  makes is written as the Xmip Application's text (clause 4), which the
  designers then show.
- **Fluent, not a traditional wizard.** The owner, 2026-11-07: *I'd like
  the wizards and guides to be more of a fluent UI, not like traditional
  Wizzards and Guides*; *For example the Flat-file wizard in biztalk, not
  very intuative*. That wizard asks for delimiters, tags and records page
  by page, in the abstract, and shows only at its end whether the schema
  reads the file. Here the work is on the sample itself: Xmip proposes its
  reading first, overlaid on the sample — records, fields, the header, what
  repeats, with the evidence; the developer corrects it there, by pointing
  at the text (this line is a header, split here, this repeats); the
  sample, what it parses to and the text being written stand side by side,
  each correction read again at once; and every step is already the
  Application's text, so nothing is finished or abandoned, and anything can
  be undone or edited later in the designers.
- **The Guides** are the same declarations, written as text a developer
  reads: one per technology — what it is, how it is recognized, what it
  fits with, its settings — and one per way through, each generated, never
  authored, so a Guide cannot say what the technology does not.
- **The runtime in Rust, the Wizard and the Guides in .NET.** The owner,
  2026-11-07: *The wizards and guides can be built in dotnet, no issue with
  the GC. All VS Code things can be built in .NET. The Runtime has to be
  built in Rust.* The declarations are the technologies' own, in their Rust
  crates, and the runtime's library answers them through the ABI
  (`Xmip.Abi`); the Wizard's steps and the Guides' writing are .NET, which
  reads them there, as the PowerShell module and the Operation Desktop do
  (ADR-0014). The extension's TypeScript only draws.

Decided, not built. It needs first what open problem 48 decided and did
not build: the runtime library the surfaces load carrying every
technology's declaration. The Wizard's form — its pages, what each shows —
is asked of the owner before it is drawn. Provenance: the ruling is the
owner's, 2026-11-07; recognition and fit as declarations, the two ways in,
and the names Wizard, Guide, *Sort out* and *Put together* (his words) are
the assistant's drafting, for the owner to overrule.

The Wizard of this amendment is superseded by the amendment of 2026-12-04:
there is none, and both ways in are the designers'. Recognition and fit as
declarations, the Guides, and the runtime in Rust with what reads it in
.NET stand.

## Amendment, 2026-11-10: a Send Location sends where its configuration says

Found 2026-11-10, while the System Tests board was made to read as an ERP
integration: a Send Location of Kafka, MQTT, NATS and the other brokers sent
to a topic named after its broker. Since the amendment of 2026-10-28 the
runtime named every send's target the Location's address in its
technology's own terms (`Sending::target`) — `host:9092` for
`kafka://host:9092` — and a technology whose address names the server and
whose settings name the destination on it reads a target without a scheme
as a destination alone.

- **The technology says what its Location's sends name.**
  `transport::Configured::own_target`, beside `own_terms`, is the target
  every send from a Location at an address names; the runtime asks it once,
  as it builds the Location's transport (`LinkedTransport::target`). By
  default it is the address in the technology's own terms, for a technology
  whose address is where a send goes: file, FTP, SFTP, HTTP, TCP, UDP and
  the rest send where they did.
- **The empty target is the configured destination.** A technology whose
  address names a server and whose settings name the destination on it
  names `transport::destination::OWN`, the empty target, and reads it as
  that destination: Kafka and Redpanda (`topic`), MQTT (`topic`), NATS and
  NATS JetStream (`subject`), RabbitMQ (`queue`), Redis Streams (`stream`),
  IMAP (`mailbox`), ActiveMQ (`destination`), AMQP (`exchange` and
  `routing_key`), IBM MQ (`queue_manager` and `queue`, which now applies to
  a Send Location too), Amazon SNS (`topic_arn`), Amazon Kinesis (`stream`),
  Azure Service Bus (`queue`), Azure Event Hubs (`hub` and `partition`),
  Google Pub/Sub (`project` and `topic`), Peppol (`party`), and CANopen,
  EtherCAT and IO-Link (the object or parameter their settings name). The
  AWS, Azure and Google ones and the fieldbus ones read the empty target so
  already, as AS2 and AS4 do; the brokers, IBM MQ and Peppol gained it.
- **The empty target is read once**: `transport::destination::named`, which
  every technology that takes it as what its Location configured asks in
  place of its own comparison — the ones above, Amazon SQS, Azure Event
  Grid, AS2 and AS4.
- **A target naming another still wins**: a topic alone, or
  `kafka://host:9092/invoices`, as before. The reading for a server and one
  destination on it is written once, `transport::destination::on_server`,
  which Kafka, MQTT, NATS, NATS JetStream, Redpanda, RabbitMQ, Redis Streams
  and IMAP call in place of the copy each kept.
- **Peppol keeps its address whole.** `peppol://ap.example/as4` is read under
  AS4's schemes (`as4::SCHEMES`), where `peppol://` is `as4://` on the wire;
  `own_terms` had cut it to `ap.example/as4`, which no AS4 transport reads,
  and a Send Location then named that as a participant. A Peppol address
  guarded by TLS has no scheme of its own yet; the directory and a target
  URL still name an `https://` access point.

A technology whose address names its destination itself keeps it: an
Amazon SQS queue URL, an Event Grid topic endpoint. Open, and not decided
here: the object stores (S3, Google Cloud Storage, Azure Blob), NFS and SMB
take the name of each object a send writes from its target alone, so a
Send Location writes every Message
under one name; the SQL technologies take a send's table and column, and
SMTP its recipient, from the target only, which no setting names; and the
AWS, Azure and Google technologies are handed their endpoint without its
scheme (`own_terms` of `aws-sns://…`), which their HTTP client does not
read as a URL. Provenance: the defect is the 2026-11-10 finding; the names
`own_target`, `destination::OWN`, `destination::named` and
`destination::on_server`, the empty target rather than the address with
its scheme, and `peppol://` as `as4://` on the wire, are the assistant's,
for the owner to overrule.

## Amendment, 2026-11-11: the integration replaces the Xmip Application group

The owner, the morning of 2026-11-11, in this order. Shown BizTalk's
Applications (07:00): *I do not like the BizTalk way, I do not like
applications for integration.* At 07:05: *What I would like is a dependency
tree, a Quest, to tell me how things are connected within Xmip* — the
Dependency Quest (ADR-0072, amendment 2026-11-11). At 07:12: *There is no
such thing as a working installation. There is only working integrations,
hence a gap is a gap, report it.* At 07:15, asked whether an integration is
one path from a Receive Location through its Subscriptions and Work
Processes to a Send Location, and so the unit in place of the Xmip
Application group: *Yes it is, it never goes backwards, but there is
replay. Read up on it, it is in there.* Shown the drawing below (07:30):
*Yes the image was correct*; at 07:40: *It is nice, good. So simple so
correct, it has to be in the video and presentation*; at 07:45: *I miss
Auditing in the image though*, and the audit lane was added.

![An integration's path from Receive Location to Send Location, where replay enters it, and the audit each step writes](../architecture/integration-path.svg)

1. **An integration is one forward path.** Receive Location, Receive Port,
   Publication, Subscription, a Work Process where the route has one, Send
   Port or Send Port Group, Send Location. A Work Process that publishes
   hands its Message on to the next Subscription, still forward
   (`runtime-model.md` section 9, *Subscription Instances form a chain*); a
   Subscription with no Work Process leads straight to its Send Port or Send
   Port Group. It never runs backwards.
2. **Replay re-enters the path forward.** A replay is a new Journey, its
   lineage recorded to its source and to the original Journey where one
   exists, entering the path at a retained source and going on forward
   (`runtime-model.md` section 14; `terminology.md`, *Dead Message Queue*):
   at a Receive Location event, or a Journey's start for its whole travel;
   at the Receive Port, as the Message entered it, or its Publication; from
   the Dead Message Queue, re-published and matched again with the context
   it gathered; and a stopped Journey resumed from its last checkpoint, with
   the Message generation current there. The source is unchanged, and the
   replay is itself audited.
3. **The integration replaces the Xmip Application group.** What clause 2
   made an application definition, clause 3 named Xmip Application and the
   amendment of 2026-10-03 made the cluster's `[[xmip_applications]]`
   section is no longer the unit: the integration is. Only an integration
   works or has gaps, never an installation, and the Dependency Quest reports
   each gap per integration. Clause 3 had weighed *Integration* as the
   group's name on 2026-09-26; it now names the path, never a group.

**What changes when it is built** (open problem 64). The
`[[xmip_applications]]` section and its one reading (`XmipApplication`,
`parse_application`) give way to the integration, with no alias; the slice
gives a node what it runs of each integration; the runtime's execution tree
takes those steps, and what a node publishes of a Subscription names its
integrations where it names the Application that draws it (ADR-0013,
amendment 2026-11-11); the designer's Route view draws integrations, each
one path, and *Put together* in the designer writes one (amendments
2026-11-07 and 2026-12-04); the System Tests' RoundTrip Application becomes its
integrations; and every surface follows, the C ABI, the command line,
PowerShell and the GUI in that order. Whether a binding
then names integrations or the Locations they hold is **left open**, the
owner's to choose before it is built. Also left open, for him: how a
response is drawn on a path that never runs backwards — a Work Process's
answer, carried back to the caller by the Receive Location that took the
request, or a far end's response Message, recorded by the same Journey
(`runtime-model.md` section 11).

**What stays.** One `cluster.xmip` per cluster, which developers and
operators author and which is sliced into each node's file (amendment
2026-10-03); every designer a view of its own sections of it (clauses 4
and 5); Subscriptions added and removed in that TOML and nowhere else
(ADR-0013, amendment 2026-09-30).

Decided, not built: until it is, the Xmip Application is what the code
reads. The drawing goes into the video and the presentation
(`asset/brand/presentation`), which wait on the owner's answer about the
voice tool.

Provenance: the owner's, 2026-11-11: an integration is one path that never
goes backwards, replay re-entering it; it is the unit in place of the Xmip
Application group; only integrations work, never an installation; the
drawing, with its audit lane. The assistant's, for the owner to overrule:
the question's list of steps, read from `runtime-model.md` sections 9
and 10; the replay entry points, read from section 14 and `terminology.md`
as he asked; the drawing's layout and words; and what changes and stays
when it is built.

## Amendment, 2026-11-15: a Location's `timeout` is declared, read and kept once

Found in the placement review the owner asked for on 2026-11-13 (*Do we
have all code in the modules, repos that we should*; *Good that you found
it, fix it*): 78 transport technologies each declared a `timeout` of their
own, the same name and kind, and the SQL family one more for its six; each
read it in its own `configured`, and 77 kept it through a builder of their
own, `timing_out_after`.

- **Declared once.** `transport::configured::timeout` is the setting: a
  duration named `timeout` (`configured::TIMEOUT`), each technology giving
  the side that waits, its default where it has one, and its meaning in
  its own words. Every technology declares through it, the SQL family
  through `transport::sql::TIMEOUT`.
- **Read once.** `transport::Configured::open` reads it and hands it on
  through `Configured::timing_out_after` once `Configured::configured`
  built the transport; no technology reads it in its own `configured`.
  A part built inside `configured` that waits as well — Redpanda's Admin
  API client — reads the same setting there by its one name; M-Bus's
  serial port waits, on each read, what its master hands it.
- **Kept once.** `Configured::timing_out_after` is the one builder, which a
  loopback and a test build with too; a technology says only where it
  keeps the timeout, `Configured::timeout_kept`: an `Option<Duration>`,
  unbounded until given, or a `Duration`, its own default until given
  (`configured::TimeoutKept`). OBD-II and UDS keep it in their ISO-TP link;
  one that declares no timeout keeps nothing, as by default.
- **What an operator sees is what the node waits.** Every technology's
  `timeout` keeps its name, kind, meaning and side, and its default where
  it had one, so what `configure` refuses and what `node-configuration.md`
  says stay as they were; no default moved and no bound was raised. Seven
  that declared none yet waited one where it is left out now declare that
  wait, which the language server and the desktop editor offer: KNX, J1939
  and ISO-TP 1 s, LoRaWAN 5 s (each its `DEFAULT_TIMEOUT`, which its own
  constructor waits too), OBD-II and UDS 1 s, their ISO-TP link's
  (`iso_tp::DEFAULT_TIMEOUT`), and M-Bus 5 s, the serial port's
  (`serial::TIMEOUT`). What a node does is unchanged, but for M-Bus: a
  Location's timeout bounds only a read of its meter, a write to the port
  waiting the port's own 5 s.

Not moved, as they are not technologies: the clients and the far ends a
technology speaks through or stands up — the AWS, Azure and Google
technologies' HTTP clients and sessions, the event bindings' wires — each
take the timeout their transport or their test hands them through a
`timing_out_after` of their own. Found, and answered the same day: KNX,
M-Bus, J1939, ISO-TP, LoRaWAN, OBD-II and UDS declared `timeout` optional
with no default, yet waited where it was left out; each declares the
default it already waited, so what an operator sees matches what the node
does. M-Bus's is 5 s, not the 1 s first found: its master's own 1 s was
handed to the line it reads, and a serial port, the line every M-Bus
Location reads its meter on, waited its own 5 s whatever it was handed,
so a meter that did not answer was waited on 5 s, and a Location's
timeout reached the port only because M-Bus's `configured` read it a
second time. A defect, fixed the same day: a serial port read as a line
waits what it is handed (`transport::line::Line::receive`), so the master
hands every read the Location's timeout, and M-Bus's `configured` no
longer reads it. OBD-II and UDS wait their ISO-TP link's 1 s, as their
meaning says.

Two more in the serial port, found and fixed the same day. It was opened
for every write and every read, so a meter's answer that came between
M-Bus's transmit and its receive arrived while no handle was open and was
lost; and a read its wait ran out on failed, where a line promises `None`
when nothing arrived and a Receive Location an empty receive. What stands:
a serial line opens its port at its first use, through what it is handed
to open it with (`serial::Opens`, ADR-0068; the operating system's,
`serial::SystemPorts`, unless another is), and keeps it open, shared by
every clone, for as long as its Location uses it; a port that fails is
closed, and the next use opens it again. Each read sets the wait it is
handed on the open port (`serial::Port::wait`, `serialport`'s timeout), each
write the port's own `timeout`. A read the wait runs out on with nothing is
nothing arrived, to a line and to a Receive Location; a frame begun and cut
off by the wait is an error, as a line says nothing arrived only when
nothing did. The loopback line is a port of the same kind, so every
loopback test reads and writes as a device is read and written.

One more, found the same day and answered by the owner's decision: the
port kept open was each Location's own, and the operating system opens a
serial port for one handle at a time — exclusively on Windows, and as
`serialport` opens it everywhere else — so several M-Bus meters on one
multi-drop bus, or a Send and a Receive Location on one port, left every
Location but the first refused, a retryable "opening COM3" every cycle.
What stands: **one port per device path per node, shared by every
Location naming it.** What the Locations of a node share is handed in as a
trait (`transport::Sharing`, ADR-0068), never a process-wide global: the
runtime makes one for each node it starts, `transport::Shared`, and hands
it to every transport it builds there once, after `on_node`
(`Configured::shared_by`), as it hands each the node's pins; a test hands
in its own. A serial line takes from it the port of the device its
Location names, by the path, opened through what the first line naming it
opens with; a line built outside a node keeps one of its own. M-Bus hands
it on to its line (`transport::line::Line::shared_on`), IO-Link to its
port. **Each exchange holds the port from its transmit through its
receive** (`serial::Exchange`; `Line::exchange` for a protocol on a line),
so one Location's answer never reaches another: an M-Bus telegram and its
answer, an IO-Link ISDU whole, as another Location's M-sequence inside it
would reach the device as part of it. A port that fails is closed for
every Location on the device and opened again once, by the next exchange
of any of them; Locations on two devices hold two ports and never wait on
each other. Each exchange runs at its own Location's speed, set on the
port where another Location left it at another (`serial::Port::speed`), as
meters on one M-Bus line may each speak their own.

Two left open by it, decided by the owner the same day. A Receive
Location's read held the shared port for its whole wait, 5 s by default,
so a Send Location on the same port waited up to that long: a breach of
the millisecond rule (`CONTRIBUTING.md`). What stands: **a receive holds
the port only while a frame arrives.** It looks at the port without
waiting; until bytes are there it waits on the port's watch
(`serial::Watch`, which the open port gives, `Port::watch`) holding
nothing, and once they are there it takes the port and holds it until the
frame is whole or cut. A writer waits at most for a frame in flight; an
exchange still holds the port from its transmit through its receive. The
watch is the platform's own wait for a readable port, never a read, a
sleep or a polling interval: `poll` on Unix, on a copy of `serialport`'s
descriptor (`transport::socket::ready`); on Windows `WaitCommEvent` for
`EV_RXCHAR`, overlapped, as Microsoft says it should be "so the other
threads of the process can perform I/O operations during the wait"
(*Monitoring Communications Events*). `serialport` (4.10.1, its latest) opens a COM port for
synchronous I/O, on which Windows runs one call at a time, so a wait on it
held every write, and it offers no wait that reads nothing; so on Windows
the serial technology opens the port itself through the system's calls,
for overlapped I/O and set as `serialport` sets it — eight data bits, no
parity, one stop bit, no flow control — in one file under the estate's
unsafe rule (`serial/src/system.rs`; ADR-0050, amendment 2026-09-25), and
`serialport` is Unix's alone. Each read, write and wait for a first byte on
it is waited for by the estate's one overlapped wait,
`net::system::overlapped::waited`, which the named pipe and the TCP
connect take too, public for it and ended early as well by a stop the
port's close sets; the serial file keeps only what is the port's own: its
open, its settings and the starts of its operations. One receive waits on
a port's watch at a time, as Windows takes one `WaitCommEvent` on a
port; another waits for what that one sees. A port closed while a receive
waits on its watch ends
that wait, and the close waits for it, so nothing holds the device open
once the port is closed. Driven on a bench port handed in through
`serial::Opens` (`serial::bench`), as no device is on the build machine;
and on Unix on a real descriptor, a pseudo-terminal pair in the Linux
guest (`serial`'s `shared_port/pseudo_terminal.rs`): a send goes while a
receive waits idle, an idle receive wakes as bytes come, and a close ends
a waiting receive and lets the terminal go. The calls to Windows are proved
on a device by open problem 24's option C.

And M-Bus's frame count bit (EN 13757-2) was each Location's, one bit for
every meter it called, so two Locations reaching one meter toggled it
apart and the meter took the second's telegram for a repeat of the
first's. What stands: **the bit is the meter's**, by its primary address,
the one address the technology calls a meter by: kept with the port on a
node, under its path in what the node's Locations share, so every Location
reaching a meter alternates one bit; held across each call; toggled once
the meter answered; and set for the meter's next call by its reset
(`SND_NKE`), as before. On a line nothing is shared on, the bits are the
Location's own. That the node hands every Location the one sharing is
proved by the runtime's running tests: two serial Locations naming one
device on a node go through its one port (`linked::built_on`, the rest of
a Location's build, for a test that builds the transport on a bench).

Provenance: the assistant's, 2026-11-15, carrying the placement review;
no decision of the owner's was needed until the last finding, for which the
owner decided, the same day: one port per device path per node, shared by
every Location naming it; each exchange holding the port's lock from
transmit through receive; the sharing handed in by the node as a trait,
no process-wide global; then a receive holding a shared port only while a
frame arrives, its idle wait for the first byte without the port's lock
and with no sleep or polling interval; and M-Bus's frame count bit kept
per meter on the shared port, what a reset does kept. The names
`configured::timeout`, `TIMEOUT`, `TimeoutKept`, `timeout_kept`, the four
technologies' `DEFAULT_TIMEOUT`, `serial::Opens`, `Port`, `Port::speed`,
`Port::watch`, `Watch`, `SystemPorts`, `Exchange` and `bench`,
`transport::Sharing`, `Shared`, `Configured::shared_by`, `Line::exchange`,
`Line::shared_on` and the runtime's `linked::built_on` are the
assistant's, for the owner to overrule.

## Amendment, 2026-11-16: the designer is xmip-core-operate's

**Provenance.** The owner, 2026-11-13: *Good that you found it, fix it*, of
the placement review that found the designer's only Rust caller to be the
runtime's section 10 exports. Where it went is the assistant's.

- **The designer lives in xmip-core-operate's `design`** (ADR-0058,
  amendment of this date): the views of the cluster's file artifact by
  artifact, an Xmip Application's routes, a filter's rows and its text,
  every edit in place, what an editor suggests, looks up and renames by,
  and the JSON section 10 hands the language server and the Operation
  Desktop, beside the exports that carry it. What it does is unchanged,
  and so is section 10.
- **xmip-core-configure keeps what a document means**: its reading, its
  binding, its slicing, its kinds of document, a Subscription's entry as
  the file writes it, and the types the designer reads the keys from. The
  designer reads through it; configure depends on nothing of the designer,
  and dropped `xmip-core-path`, which only the filter's rows read.
- **The language server** reaches it as before, through the operating
  library, now `xmip_core_operate` (ADR-0027, amendment of this date), its
  `xmip.runtime.library` setting naming that file.

Built 2026-11-16, the assistant's. Held by xmip-core-operate's tests of the
designer, moved with it.

## Amendment, 2026-11-26: the technologies' declarations, steps 1 and 2

The first of open problem 48's plan, which the owner decided on 2026-10-22
(the amendment of that date, *The technologies' declarations*): the runtime
library the surfaces load carries every technology's declaration — names,
settings, kinds and words, never the technologies' code — by a
`declaration` feature in each technology crate, its code and its
dependencies behind the default feature, gathered by one crate the
surfaces' build links. Built 2026-11-26, the assistant's, for five
transports and the two vendor crates their settings come from:

- **A technology's declaration is two `const`s in its `declaration`
  module**, `src/declaration.rs`, beside its code: `declaration::SETTINGS`
  and `SCHEMES`. Its `Configured` reads them
  (`const SETTINGS: &'static Settings = declaration::SETTINGS;`), so each
  is written once. A setting siblings share stays where it was —
  `aws::access_key::ACCESS_KEY_ID`, `azure::key_name::key_name`,
  `amqp::presenting::USER` and `VIRTUAL_HOST` — its module built with the
  declaration and the code beside it behind the default feature.
- **The `declaration` feature** in `xmip-core-transport-file`, `-ftp`,
  `-amqp`, `-aws-s3` and `-azure-event-hubs`, and in `xmip-core-transport-aws`
  and `-azure`. `default` is `declaration` and every dependency only the
  code uses, each made optional; the code is compiled under the default
  feature itself, `cfg(feature = "default")`, the declaration under
  `cfg(feature = "declaration")`. A vendor crate a declaration takes from is
  a dependency without its default (`aws`, `azure`), its `declaration`
  turned on by the technology's and its `default` by the technology's
  default. A feature that is code, FTP's, aws-s3's and azure-event-hubs'
  `tls`, turns the default on with it. A default build is what it was, so
  `xmip-service` links each as before.
- **Step 1's test**, `test/Declaration.Test.ps1`, beside the offline gate
  it is modeled on: every crate declaring the feature is built at once with
  it alone (`cargo tree --no-default-features --features declaration`,
  offline, in the workspace) and compiles nothing beyond its capability's
  own build and other technologies' declarations. It failed before, no
  technology declaring the feature, and a declaration made to pull in the
  http technology fails it, naming the crates.

What these settled, each decided by the assistant, for the owner to
overrule:

1. **A declaration may build its capability whole.** The transports'
   `timeout` is declared through the capability
   (`transport::configured::timeout`, the amendment of 2026-11-15), and the
   capability builds only the estate's codec, ASN.1, network and SQL
   libraries, the context and `rustix`, which the surfaces' library links
   already through the runtime. So the capability has no `declaration`
   feature of its own, and *heavy* is whatever a technology's code is built
   on beyond its capability: the http technology and its TLS, a client
   library, a vendor's code.
2. **The code is behind the default feature itself**, as the owner's words
   put it, with no feature of its own name; `declaration` is a feature of
   its own, which the default includes.
3. **The declaration is the module `declaration`, its `SETTINGS` and
   `SCHEMES`**, one file and one name in every technology, so a gathering
   crate reads each the same way, and a technology's `lib.rs` grows by its
   gates alone: written in `lib.rs`, the declaration took amqp's to 415
   production lines and aws-s3's to 407, past the 400 the style holds.

Step 2's next batches, built the same day as the first, the assistant's:

- **The vendors and the databases**: `xmip-core-transport-aws-kinesis`,
  `-aws-sns`, `-aws-sqs`, `-azure-blob`, `-azure-event-grid`,
  `-azure-service-bus`, `-google-cloud-storage` and `-google-pub-sub`, and
  `-db2`, `-mariadb`, `-mssql`, `-mysql`, `-oracle`, `-postgresql` and
  `-sqlite`. aws-kinesis, aws-sns and aws-sqs take `access_key_id`, and
  azure-service-bus `key_name`, by the vendor crate's `declaration`;
  azure-blob signs as its own `account` and takes nothing of the Azure
  crate. A SQL technology's wire hands `transport::sql`'s `Configured` the
  declaration's `SETTINGS` and `SCHEMES`, the settings every SQL Location
  shares staying `transport::sql`'s.
- **File and web**: `xmip-core-transport-http`, `-sftp`, `-smb`, `-nfs`,
  `-webdav`, `-as2`, `-as4`, `-peppol`, `-websocket`, `-imap`, `-pop3` and
  `-smtp`. None takes a setting from the technology it rides on.
- **The brokers**: `xmip-core-transport-activemq`, `-rabbitmq`, `-kafka`,
  `-redpanda`, `-mqtt`, `-nats`, `-nats-jetstream`, `-redis-streams`,
  `-ibm-mq`, `-msmq`, `-dds` and `-coap`. rabbitmq takes `user` and
  `virtual_host` by amqp's `declaration`, and nats-jetstream `name` by
  nats's; redpanda rides on kafka, msmq on http and dds on udp in their
  code alone.
- **Network and system**: `xmip-core-transport-tcp`, `-udp`,
  `-unix-socket`, `-named-pipe`, `-thread`, `-serial`, `-syslog`, `-snmp`,
  `-dns`, `-mdns`, `-ssdp`, `-dhcp`, `-mllp`, `-dicom` and `-ethernet`. A
  declaration is the same on every operating system — unix-socket's where
  no Unix domain socket is reached, named-pipe's for the Windows pipe and
  the FIFO alike, serial's with no port, ethernet's without a raw socket —
  so a Location's settings are suggested on any surface; only the code
  keeps its target `cfg`s. mdns rides on dns, and mllp on its HL7
  acknowledgement, in their code alone; syslog, mllp and dicom ride on the
  capability's sockets, not on the tcp or udp technology.
- **The CAN, process and serial families**: `xmip-core-transport-can-bus`,
  `-canopen`, `-iso-tp`, `-j1939`, `-uds`, `-obd-ii`, `-cotp`, `-s7comm`,
  `-hart`, `-wireless-hart`, `-m-bus`, `-wireless-m-bus` and `-modbus`. uds
  and obd-ii take ISO-TP's identifiers and wait by iso-tp's `declaration`,
  and m-bus its port's wait by serial's; can-bus carries canopen, iso-tp,
  j1939, uds and obd-ii, cotp carries s7comm, hart wireless-hart, m-bus
  wireless-m-bus, and serial hart, each in the code alone. A declaration
  builds with no kernel CAN socket and no radio; `socketcan`, which is code,
  turns the default on.
- **The field and plant buses and the radios**: `xmip-core-transport-bacnet`,
  `-dnp3`, `-ethercat`, `-ethernet-ip`, `-iec-60870-5-104`, `-iec-61850`,
  `-io-link`, `-knx`, `-opc-ua`, `-profinet` and `-secs-gem`, and
  `-lorawan`, `-zigbee` and `-bluetooth`. tcp under EtherNet/IP, ethernet
  under EtherCAT and PROFINET, cotp and ethernet under IEC 61850 and serial
  under IO-Link are the code's alone; EtherCAT takes the dictionary's
  `index` and `subindex` by canopen's `declaration`. Each declaration is
  the same on every platform, one with no raw socket, serial port or radio
  included.
- **The contracts**: `xmip-core-contract-asyncapi`, `-avro`, `-csv`,
  `-edi-edifact`, `-edi-x12`, `-fhir`, `-fixed-width`, `-graphql-schema`,
  `-hl7-v2`, `-json-schema`, `-openapi`, `-protobuf`, `-regex`,
  `-schematron`, `-sql`, `-toml`, `-toon`, `-wsdl`, `-xml-schema` and
  `-yaml`. None takes anything of the contract capability, so the
  capability, the Stream and every parser are behind the default, and
  `xcore` is a declaration's one dependency; toon rides on json-schema in
  its code alone.

Every transport crate, 88, and every contract, 20, declares the feature, and `test/Declaration.Test.ps1`
holds each. What the batches settled, each decided by the assistant, for
the owner to overrule:

4. **A constant a declaration reads moves with it**, into `declaration.rs`
   or the crate root built with it: aws-kinesis's `SHARD`,
   azure-service-bus's `MAX_WAIT` (out of `client`), AS4's test service and
   action (out of `envelope`), Peppol's billing invoice and process,
   WebDAV's `LOCK_TIMEOUT`, NFS's `DELETE_AFTER_RETRIEVE` and the kind of
   an `AUTH_UNIX` id, IMAP's `DELETE_AFTER_FETCH` and POP3's
   `DELETE_AFTER_RETRIEVE`; nats's `DEFAULT_NAME`, ibm-mq's
   `DEFAULT_CHANNEL` (out of `client`) and `DEFAULT_WAIT`,
   nats-jetstream's `DEFAULT_CONSUMER` and `DEFAULT_BATCH`, dds's `TIMEOUT`
   and `BUFFER` and CoAP's `ACK_TIMEOUT`; http's `SCHEMES` left the crate
   root for `declaration::SCHEMES`. Nine public paths moved with them,
   which nothing in the estate used but nats-jetstream, now reading
   `nats::declaration`.
5. **A side file that held a declaration is renamed or split**: mariadb's,
   mysql's and oracle's `configured.rs` became `declaration.rs`; db2's
   keeps the code reading `tls`; aws-kinesis's, ibm-mq's and msmq's
   `settings.rs`, left with the `Configured` impl alone, became
   `configured.rs`; AS4's and Peppol's `settings.rs` keep theirs.
6. **A feature that is code turns the default on**, or moves into it:
   db2's `tls` and http's `test-support` turn it on as FTP's `tls` does,
   and mariadb's and mysql's capability `tls`, which `client_tls` needs
   and the declaration does not, moved from the dependency into the
   default.
7. **A carrier the code rides on is the code's dependency**, optional
   behind the default, and never a declaration's: http under AS2, AS4 and
   WebDAV, AS4 under Peppol, tcp under SFTP, the Azure crate under
   azure-blob. Only a setting shared through a crate (aws's, azure's,
   amqp's `presenting`) makes it a declaration's dependency. sqlite's
   declaration takes nothing of the capability, so the capability is
   behind its default, as file's is.
8. **A setting two technologies wrote alike is one `Setting`**, in the
   carrier's `declaration`: nats-jetstream's `name`, nats's default and
   all, is `nats::declaration::NAME`, so nats is a dependency of its
   declaration. dds's `buffer` description, whose line continuations
   were lost into runs of spaces, reads as written.
9. **serial's `port` feature is deleted**, its dependencies the
   default's: the port is code, so `port` named the default's build. io-link
   and the System Test, which took serial without its default for the
   framing, take it whole; it builds on a box with no serial stack,
   refusing a port none has. m-bus reads `serial::declaration::TIMEOUT`,
   so serial's root path is gone.
10. **A type moves to a file of its own where the gates pass the line
    limit**: snmp's `Envelope`, `src/envelope.rs`.
11. **A crate-root path a reader outside the crate names stays, as a
    re-export of `declaration::`**: ethernet's `XMIP_ETHERTYPE`, and
    canopen's `STREAM_OBJECT`, iso-tp's `ECU_ID` and obd-ii's `FUNCTIONAL`,
    and ethercat's `STREAM_OBJECT` and io-link's `STREAM_PARAMETER`, which
    the service test reads. Paths no one read moved: j1939's `identifier::`
    constants, obd-ii's `pid::` ones, cotp's `tpdu::DEFAULT_SIZE_CODE`,
    which iec-61850 and s7comm now read from `cotp::declaration`, and the
    field buses' and radios' timeouts and objects. j1939's abort reasons
    and the answer a verdict sends went to `transfer.rs`, lorawan's and
    zigbee's radios to `radio.rs`, each `lib.rs` within the line limit.
12. **What two declarations wrote alike, or a declaration and its code,
    is written once**: EtherCAT's `index` and `subindex`, which CoE reads
    from the slave's CANopen dictionary, are canopen's `INDEX` and
    `SUBINDEX`, so canopen is a dependency of ethercat's declaration; and
    IO-Link's rates, the `rate` setting's choices and the baud the code
    opens the line at, are one table, `declaration::RATES`.
13. **A contract's declaration is `SETTINGS` and `NAME`**, both read by its
    `ContractFactory`: what a Location naming it gives it, and the word a
    Validate step's `format` names it by (`csv`, `xml-schema`); `NAME`,
    since `SETTINGS.technology` is the module's name already. The media
    type a contract describes stays code. The twenty `reference` settings
    differ in kind and meaning, so none is shared.
14. **Every transport and every contract declares it**:
    `test/Declaration.Test.ps1` refuses a technology of either capability
    without the feature, and each capability's guide (`adding-a-transport.md`,
    "The declaration"; `adding-a-contract.md`) says how one is written.

Step 3, the gathering crate, built the same day for every transport, the
assistant's: until then a surface's process carried no declaration, so VS
Code suggested no transport setting, aws-s3's `access_key_id` and the file
Send Location's `name` among them.

- **The gathering crate**, `xmip-core-declaration`, a new Operation
  repository at `module/core/operation/declaration` (`architecture.toml`):
  `TRANSPORTS`, each a `Transport` of its `settings` and `schemes`, by
  module name, every one of the 86 transports a dependency without its
  default and with its `declaration`, one `transport!(…)` line each.
  xmip-core-operate links it in its node build and carries each
  declaration into the runtime's catalogue once in the process, through the
  runtime's one way in, `catalogue::carry` (`operate::catalogue::carried`),
  before `xmip_technology_catalogue_v1` answers, `xmip_validate_v1`
  validates or `xmip_start_v1` plans. The command line, which validates
  through the runtime Rust to Rust, carries them the same way before
  `xmip validate`. `test/Declaration.Test.ps1` holds that it gathers every
  transport declaring the feature and compiles nothing more; a contract's
  declaration is not gathered until problem 217 settles how the catalogue
  carries one.
- **Proven**, each test failing before and passing after: the language
  server offers `access_key_id` in an `aws-s3://` Send Location's settings,
  `name` in a file Send Location's and `node` in an `opc.tcp://` Receive
  Location's, over the built library (`language.rs`);
  `xmip_technology_catalogue_v1` answers aws-s3's `access_key_id` and
  file's `name` with their sides; and `xmip_validate_v1` and
  `xmip validate` refuse a file Send Location's `named`, which its
  technology does not declare.

What step 3 settled, each decided by the assistant, for the owner to
overrule:

15. **The gathering crate is `xmip-core-declaration`, in Operation**: the
    surfaces' library is Operation's, and Operation may depend on a
    technology where a platform service may not. It lists each capability's
    technologies apart (`TRANSPORTS` now; the contracts' list once problem
    217 is settled), since the catalogue carries each with its
    capability. A vendor crate, aws or azure, is no technology of its own
    and is not listed: it comes with the transports whose declarations take
    from it.
16. **Carried once, on first use**, by each export that reads the
    catalogue, never as the library loads: nothing runs under the loader.
    The phone's remote build carries none, having neither section 6 nor 12.
17. **Carried is checked, as well as suggested.** Once carried, a surface
    validating a node holds each Location to its technology's declaration as
    a node does, which is the rule's *checked on every surface*: a setting a
    technology does not declare, a required one missing or one of the other
    side is refused on the desktop, in the editor and by `xmip validate`.
18. **The command line carries them too.** It links the operating library
    Rust to Rust and validates through the runtime, not the ABI, so it
    carried none; one call before `xmip validate` makes it a surface the
    rule holds on, as the language server and the desktop are.

Found: since the estate is one workspace (ADR-0016, amendment 2026-11-20),
cargo fetches the original git source of every `[patch]`ed crate, so
nothing in the workspace resolves while a declared crate's repository does
not exist, and a new repository is created on origin by the owner
(repository model, section 10) before the crate that needs it lands; he
created `xmip-core-declaration` the same day. Open problem 48 stays open for
the contracts' carrying (problem 217), the other capabilities' technologies
and the designers' *Sort out* and *Put together* and the Guides (the
amendments of 2026-11-07 and 2026-12-04).

## Amendment, 2026-12-04: the designers are fluent and interactive; there is no Wizard

The owner, 2026-12-04: *I'm thinking of the designers, Not a fan of
wizards. I like it fluent and interactive*; asked whether the Wizard goes
and its two ways in move into the designers, *Go ahead*. The amendment of
2026-11-07 had already made the Wizard *fluent, not a traditional wizard*;
this one takes the rest of the way: no Wizard at all.

- **There is no Wizard.** No step-by-step way through, no pages, nothing
  entered apart from the designers. The amendment of 2026-11-07's Wizard is
  superseded, and with it the question its form would have put to the
  owner.
- ***Sort out* is done in the designer, on the sample.** A sample file or
  Stream given to a Receive Location in the designer is read at once: the
  designer shows the runtime's reading of it overlaid on the sample — what
  it most likely is, with the evidence; its records, fields, header and
  what repeats — and which contract reads it. The developer corrects the
  reading there, by pointing at the text (this line is a header, split
  here, this repeats), and each correction is read again at once.
- ***Put together* is done in the designer, along the path.** From a
  Receive Location on, the designer offers at each place in the path only
  what fits what comes before it — contract, prepare, transform, route,
  Send Location — where the developer is working, never in a dialog.
- **A sample runs through the design.** A sample given to a route, a
  transform or a Work Process is carried through it in the designer, and
  each step's result is shown in place, beside the text being written.
- **Every gesture is the text.** As clause 4 has it, what a designer makes
  is the design's text at once, so nothing is finished or abandoned, and
  anything can be undone, or edited later in the text editor or the
  designer.
- **What stays**, from the amendment of 2026-11-07: recognition and fit as
  each technology's declarations; the Guides, generated from them and never
  authored; the runtime and the declarations in Rust, what reads them for
  VS Code in .NET through the ABI, and the extension's TypeScript drawing
  only.

Decided, not built: it needs first what open problem 48 still holds open,
the runtime library carrying every technology's declaration. Provenance:
the ruling is the owner's, 2026-12-04; the first five bullets are the
assistant's drafting from the way of working the amendment of 2026-11-07
described, for the owner to overrule.

## Amendment, 2026-12-05: the designers are Floating Predictable Designers

The owner, 2026-12-05: *We need a new term, as I said I hate, strong word,
wizard. I prefer Floating Predictable Designers, FPDs*; and, told that FPD
is no public acronym, *Write it out if you want to, everyone is just going
to say FPD*.

- **The name.** The designers of the amendment of 2026-12-04 are Floating
  Predictable Designers, in the terminology, the documents and every
  surface that names them; said FPD, written out.
- **Floating**: a designer comes to where the developer works — on the
  sample, beside the text, at the place in the path — and never opens a
  dialog or a page of its own.
- **Predictable**: at each place it offers only what fits what comes before
  it, the same gesture always does the same, and each gesture is the
  design's text at once, so nothing it does is hidden or surprising.
- **Wizard is retired**, in the terminology's retired terms, so a word for
  a step-by-step way through does not come back.

Provenance: the name is the owner's, 2026-12-05; the reading of its two
words is the assistant's, offered to him the same day and not overruled.
