# Xmip — Open Problems and Possible Solutions

Options per problem, with a lean. Nothing here is decided.

**A problem keeps its number for life.** The numbers are cited from outside
this file — ADR-0024 cites 18, ADR-0014 cites 16, ADR-0002 and
`allocation.toml` cite 19 — so renumbering would silently repoint a citation at
someone else's problem. Sections are ordered so the numbers ascend; they are
not renumbered to make them.

There is no problem 12, and nothing is missing. A renumbering pass moved its
subject to 14 and Succession to 15 while the register was still small enough
for that to be safe. It is not any more, which is what the paragraph above is
for.

**Resolved problems stay**, at the end, with what resolved them. A register
that deletes its answers cannot be told from one nobody has read.

**Every unresolved problem says what Xmip's first Linear release needs of
it**, in one line directly under its heading: `**At GA:** required.`,
`**At GA:** after GA.` or `**At GA:** not needed.`, then one sentence in a
user's terms: what a BizTalk Server or MuleSoft user moving to Xmip meets at
GA without it, why they can wait, or why the problem should be closed (the
owner, 2026-12-03: *For the rest do as you recommend*). A problem filed
carries its line from the start; a resolved problem carries none.
`test/OpenProblem.Test.ps1` holds both.

---

# Runtime safety

## 13. Nothing bounds a publication chain — **option A landed**

**At GA:** after GA. Neither BizTalk nor MuleSoft detects a publication loop at
all, and Xmip's depth ceiling already refuses one naming its Subscription and
Work Process; cycle detection and a budget can follow.

*Option A landed 2026-09-03 as ADR-0026. B and C stay open, which is what
the lean below said would happen.*

Every Journey carries a depth, a node configures a ceiling, and
`Journey::following` — the only way a chain grows — refuses the link that
would pass it, naming the Subscription and the Work Process rather than a
number. It was cheap because the chain did not exist yet: `following` was
called nowhere outside its own tests, so nothing publishes back into Xmip and
nothing can loop today. The bound shipped with the chain, exactly as the lean
said to do it.

What is still true below: a depth limit cannot tell a loop from a long
legitimate chain, cycle detection needs the chain persisted and cheap to walk,
and an execution budget needs traffic to measure. The trailing paragraph is
untouched by ADR-0026.

A Process may publish back into Xmip. A Subscription may start a Process. So a
Process that publishes a Message matching a Subscription that starts the same
Process is a loop. Before ADR-0026 the runtime had no depth limit, no cycle
detection and no execution budget; it now has the first of the three.

Recovered from `message-runtime-context.md` during the ADR-0020 consolidation,
2026-08-26, where it sat as two of six unanswered questions: how are
Subscription Instance chains bounded, and how are repeated publication chains
controlled. Neither was ever answered.

This is the classic way an integration platform takes itself down, and it does
it at three in the morning with a message that looked ordinary.

| option | effect |
|---|---|
| **A. Depth limit on the Subscription Instance chain** | simple, cheap, catches the direct case; a long legitimate chain and a loop look identical near the limit |
| **B. Cycle detection over artifact identities** | precise — the same Subscription firing twice for one lineage is the actual signal; needs the chain persisted and walked on every publication |
| **C. Execution budget per originating Message** | covers loops and runaway fan-out together, in one number an operator can reason about; the number is arbitrary until someone has production data |
| **D. Publication generation counter with a ceiling** | cheapest to implement, and it is A wearing a different name |

**Lean: A now, B later, C eventually.** A is one integer on the chain and can
ship with the chain itself. B is the correct answer and needs the chain to be
persisted and cheap to walk, which is a `xmip-core-persist` question. C is what
an operator actually wants — "this Message has cost enough" — but the budget
number is unguessable before there is traffic to measure.

Whichever wins, the failure must name the cycle, not just refuse: the operator
needs the Subscription and the Process that formed the loop, or they are
reading configuration files at three in the morning.

**Also unanswered from the same document**, and smaller: what exactly is
preserved, what exactly is recovered, the canonical representation of Message
content at each lifecycle stage, and whether a Message Contract is a first-class
Artifact Definition or a module-provided validation capability.

---

# Governance

## 15. Succession

**At GA:** after GA. A moving user's Messages and operators meet nothing of it;
a buyer's procurement may ask who succeeds one personal account, which problem
274, where Xmip lives at GA, answers in part.

AGPL protects the code. The name, the GitHub account, the manifest registry and conformance
have no successor. Everything currently depends on one personal account.

| option | effect | cost |
|---|---|---|
| **A. Move to a GitHub organization, add a second owner** | survives one person stopping | an afternoon |
| **B. DCO on contributions** | clean provenance for a future transfer | a file and a CI check |
| **C. Register the trademark** | protects the name specifically | money, jurisdiction-by-jurisdiction |
| **D. Written statement of intent** | says what should happen; not binding alone | an hour |

**Lean: A first, then B.** An organization with two owners is the single cheapest thing that
changes the outcome if you stop — everything else protects assets that an organization is
already holding. C matters only once someone else wants the name.

---

# Capabilities

## 16. Can a Receive Location bind to a discovered endpoint?

**At GA:** after GA. Neither BizTalk nor MuleSoft binds a receive endpoint to a
device found by discovery, so a moving user configures fixed addresses as they
do today.

**Not a filing question.** `mdns`, `ssdp`, `dns` and `dhcp` are transports and
that is settled — `repository-model.md` section 5 explains why what a Stream
carries does not decide which capability moves it. Receiving an mDNS
announcement as a Stream that becomes a Message is transport, plainly.

The open question is the other feature, which uses the same protocols and is
not transport at all: **the runtime using discovery to find an endpoint and
bind a Receive Location to it.**

Today a Receive Location is configured with an address. On an edge or
industrial node the address is frequently not knowable in advance — the PLC,
the camera, the sensor gateway appears on the network and announces itself.
Configuration that requires a fixed address cannot express that.

| option | effect |
|---|---|
| **A. Nothing. Addresses stay static** | works for every estate where someone can write the address down. Rules out the edge case Xmip explicitly targets |
| **B. A Receive Location may declare a discovery predicate instead of an address** | *bind to whatever announces service type `_opcua._tcp` on this subnet*. Expressive, and it makes the set of Receive Location Instances change at runtime |
| **C. Discovery produces Messages; a Process creates the binding** | uses only what exists — an mDNS announcement is a Message, a Process reacts. No new configuration model, and the estate becomes self-modifying, which is worse |

**Lean: B, and it is a decision record when it happens.** It changes what a
Definition means: today a Receive Location Definition yields a known set of
Instances at startup, and under B the set is discovered and mutable. That
touches the Definition and Instance model in `runtime-model.md` section 21, the
execution tree built at startup in ADR-0018, and identity — an endpoint that
announced itself has claimed nothing, so ADR-0022's classes apply as
`anonymous` until something proves otherwise.

C deserves naming because it will look attractive: it needs no new concepts.
That is exactly its problem — an estate that reconfigures itself through its own
message flow has no configuration anyone can read.

---

# Carried in from must-remember.md

## 19. What `must-remember.md` still knew when it was retired

**At GA:** required. A BizTalk administrator queries tracked messages and opens
their bodies in the Administration Console; no Xmip surface finds a Message by
a promoted property or shows its body.

Carried in on 2026-08-30, when that file was deleted. Most of it had gone
false — it said the submodules were planned when 43 were real, that no module
loading existed when ADR-0025 had landed, that no identity implementation
existed when the three gates did. A next-steps list that is mostly wrong is
worse than none, because it is trusted exactly when nobody is checking.

Three of its items are still open, and this register is where they belong:

- **Tracking and message search.** Finding a Message by a promoted
  property is not built: the laid-out columns a search reads wait on the
  owner (`deployment-model.md`, *Proposed 2026-10-09: laid-out columns, in
  the clear*; the amendment drafted for ADR-0063).
- **Cluster coordination.** The consolidation the owner agreed on
  2026-11-07: the cluster code moved from Foundation to Platform, where it
  runs the sync plane, the protocol between nodes (ADR-0067); placement by
  a node's stages; and membership through Xmip Storage. One Rotation for
  Storage's round robin and placement is the assistant's, told to the
  owner the same day. **Begun 2026-11-13:** `xmip-core-cluster` is Platform
  at `module/platform/cluster`, its pure part built — the members moved
  from `xmip-core-event`, placement over `node::Requirement` and
  `Capability::satisfies`, refusing what no node satisfies, and the one
  Rotation — and `test/Layer.Test.ps1` holds the layers (ADR-0058 and
  ADR-0056, amendments 2026-11-13). **Membership through Xmip Storage is
  built the same day:** each node writes its row of the `membership`
  table as it starts and stops in order, follows the members through
  Xmip Storage's wait, implements `xcluster::Membership` over them, and
  flags a save not its peers' (ADR-0056, amendment 2026-11-13). **Also
  built the same day:** persist's Storage client turns on the Rotation, and
  the sync plane is the cluster's behind `sync`, its bounds `[tuning]`
  keys, and Event delivery with it behind `delivery` — the hub, its
  subscribers, an operator's acts, the forwarder and the Event link's
  conversation — `xmip-core-event` keeping what an Event is and running
  nothing (ADR-0058, ADR-0065 and ADR-0067, amendments 2026-11-13). Left:
  `configure` placing through it, and `[sync]`, read by a node that then
  joins the plane.
- **A typed configuration loader.** The surfaces' library carries every
  transport's declaration and no contract's (problem 48), which is what
  remains. **The
  reading resolved 2026-11-17:** what the estate's PowerShell reads and
  writes of a configuration Xmip runs — a cluster's `cluster.xmip`, a node's
  document — is read by `configure`, the runtime's one reader, through the
  operator module (`Read-XmipConfiguration`, `xmip_operate.h` section 27),
  as every .NET surface's documents are; its own manifests stay on
  `Read-XmipToml` and PSToml, by decision (problem 25, row u; ADR-0031,
  amendment 2026-11-17).

---

# The operator surfaces

## 20. An operator session is a host process, and nobody has said which

**At GA:** not needed. Close it: every surface operates a node through the
node's operate listener and holds no runtime state, option C in effect, so no
operator session sits beside a node's identity contexts.

ADR-0014's amendment of 2026-08-26 made every operator surface a client of
the ABI, loaded in-process. So a PowerShell session calling it holds runtime
state, which makes it a host process — and ADR-0022 clause 3 says different
identity contexts must not share one.

The amendment recorded this in one sentence and left it: *that needs settling
before anything ships*. It was never filed here, so the register did not carry
it while two records were written on top of it. ADR-0027 adds a second reason
and settles nothing.

An operator is a person with a Kerberos ticket, or a service account, or a
shared secret in a script. The node they are operating runs identity contexts
of its own. Whether the session may sit beside them is exactly the question
ADR-0022 exists to answer, and it does not answer this one.

| option | effect |
|---|---|
| **A. The session is its own identity context, always isolated** | simple, and honest about what a session is; an operator surface can never run inside a Host Service, so a local GUI is a separate process |
| **B. The session inherits the context it authenticated as** | matches what an operator expects; makes co-residency depend on who is logged in, which is the property ADR-0022 says must be derived and never configured |
| **C. The surface holds no runtime state; it talks to the Xmip Service** | dissolves the question by reversing the amendment, and reintroduces the chokepoint the amendment removed |

**Lean: A, and it is close.** ADR-0022 derives a class from *how an identity is
proven*, and a session proves the operator, not the node. B is what people will
assume and it makes an isolation rule depend on a login. C is the one to argue
about properly, because it is the only one that questions the amendment rather
than working under it.

## 21. Packaging does not cover a surface that ships native libraries

**At GA:** required. BizTalk's administration tools install on an
administrator's workstation, while Xmip's packages carry no PowerShell module
or Operation Desktop with the native library each needs.

The .NET surfaces P/Invoke a C ABI, so `powershell` and `gui` carry native
libraries per platform and per architecture — Windows, Linux, macOS, x64 and
arm64, and arm64 is not optional under ADR-0015.

ADR-0015 packages the **node**: MSI through winget, `.deb` and `.rpm`, an OCI
image, a portable archive. A PowerShell module is none of those. It is
installed from a gallery or a file share, by someone who is not installing
Xmip, onto a machine that may not have it.

Recorded by ADR-0014's amendment in one line — *ADR-0015 packages the node and
does not yet cover a PowerShell module shipping native binaries* — and filed
here on 2026-09-03, with the other two consequences it left loose.

| option | effect |
|---|---|
| **A. One module carrying every runtime identifier** | one artifact, works offline, and every operator downloads five platforms to use one |
| **B. A meta-module with per-platform packages** | what .NET tooling already does; needs a gallery that resolves them, which an air-gapped estate does not have |
| **C. The surface requires a local Xmip install and loads its libraries** | nothing to package; makes the PowerShell module useless on an administrator workstation, which is where it is most wanted |

**Lean: A, revisit if size becomes real.** Air gaps are a stated target and B
fails them. C is the tidiest and it defeats the point: an operator surface that
only runs on the server is a shell prompt with extra steps.

## 22. Nothing starts Xmip on a device

**At GA:** after GA. Neither BizTalk nor MuleSoft runs on a microcontroller,
and service managers on Windows, Linux and macOS already start a node, so a
board's reset and watchdog can wait.

`deployment-model.md` section 6 says the installer registers the Xmip Service
**where services exist**, and section 8 says a configured node has the service
**registered and running where services are supported**. Both sentences are
carefully true and neither says what happens where they do not.

A Meadow-class board has no service manager. There is no SCM, no systemd, no
launchd — the runtime *is* what the board runs, and it is entered from reset
rather than started by anything. ADR-0018 gives the Xmip Service nine startup
phases and a supervisor that registers and deregisters Host Services by name,
and on a microcontroller there is nobody to register with and nobody to
supervise it in turn.

Filed 2026-09-03, when `registration.rs` landed and had to name the case it
does not handle. `ServiceManager::None` is that name. The three platforms
that do have a service manager are answered; this is the fourth deployment
target the owner named — cloud, on-prem, computer, device — and it is the one
with no answer.

| option | effect |
|---|---|
| **A. The runtime is the entry point; supervision is the hardware watchdog** | honest about the platform: reset is the only restart a board has. Host Services stop being separate processes and become tasks, so ADR-0018 clause 3 means something different here than on a server |
| **B. A tiny supervisor task inside the firmware** | keeps ADR-0018 shape — something registers and restarts the rest — at the cost of writing a scheduler Xmip does not otherwise need |
| **C. Devices run the purpose-compiled runtime and no Service concept at all** | `deployment-model.md` section 2 already has the purpose-compiled runtime, and this says the Service is a server idea. Cleanest, and it makes one word mean two things across the range |

**Lean: A, and it needs ADR-0018 amended rather than reinterpreted.** The
watchdog is what actually restarts a stuck board and pretending otherwise buys
nothing. What A costs is that *Host Service* stops meaning a registered
operating system service and starts meaning a supervised unit of work, which
is a terminology change and terminology.md does not permit that quietly.

C is the tempting one and should be resisted for the reason the deployment
model already gives: **the runtime semantics are identical on all of them.**
A device that has no Service has different semantics, not fewer modules.

Since 2026-10-13 the packages register through `xmip-service --install`
(ADR-0015, amendment 2026-10-13), which refuses where `ServiceManager::None`
holds; it answers nothing here.

---

## 24. There is no serial bus, so no serial protocol is proved on one — **option A landed**

**At GA:** after GA. M-Bus, HART and CAN buses are no BizTalk adapter or
MuleSoft connector, and the bus in process and Linux's pseudo-terminal prove
them already; com0com on Windows can wait.

*Option A landed 2026-09-24, on the owner's "get it done":
`serial::bus::Bus`, an in-process multi-drop bus with addressed devices,
silence, collision, turnaround, unsolicited frames, a lost character and a
break condition. M-Bus meters and HART field devices are devices on it, two of
each proved on one bus; their stand-in lines are gone. The frame line both
declared for themselves is one trait, `transport::line::Line`, in the
capability they share (ADR-0044), and wireless M-Bus uses it too. A serial
port reads a protocol's frames by the length the protocol says
(`Framing::Measured`), so a real port and the bus are the same boundary. Two
of the four riders named below are not on a serial line: DNP3 is implemented
over TCP only, and WirelessHART is radio with a time-slotted `Radio` of its
own. Option C, a real port behind com0com or a pty, stays open. From
2026-11-15 the port is handed in (`serial::Opens`) and the loopback line is a
port of that kind, so the port's own paths — kept open between a write and a
read, each read's wait set on it, a read that times out with nothing being
nothing arrived — are what the tests drive; the driver is still C's to prove.
The same day the bus became a bus on a real port too: a device has one port
per node, shared by every Location naming its path (`transport::Sharing`,
handed in by the node), each exchange holding it from transmit through
receive, so several meters on one multi-drop line are each a Location
(ADR-0064, amendment 2026-11-15). The two left open by it were decided by
the owner the same day: M-Bus keeps its frame count bit per meter, with the
port, so two Locations on one meter alternate one bit; and a receive holds
the port only while a frame arrives, waiting for its first byte on the
port's watch holding nothing — `poll` on Unix, `WaitCommEvent` on Windows,
where the serial technology now opens the port itself for overlapped I/O,
as `serialport` opens it for synchronous I/O, on which a wait held every
write, each operation waited for by net's one overlapped wait. The Unix path
is proved on a pseudo-terminal pair in the Linux guest; the calls to Windows
are proved to compile and to refuse a port no box has, and on a device they
are C's to prove too.*

*The same day the CAN bus followed, into the SDK as `sdk::broadcast`, a
medium every node hears: every other node gets each frame, the sender does
not, and a frame nobody hears is not acknowledged. The CAN riders had faked one
bus with two one-way queues per exchange; each party is a node on one bus now.
What it showed at once: ISO-TP takes any frame that arrives, and so UDS and
OBD-II above it would read another node's traffic on a bus that carried any.
CANopen filters by identifier and J1939 parses it. ISO-TP filtering by the
peer's identifier is open.*

The owner, 2026-09-20: *I guess Xmip is missing a serial bus simulator to test
serial transport protocols.* He is right, and the shape of what is missing is
sharper than the guess.

**What exists.** `SerialTransport::loopback()` is a line, not a bus. Its
`round` is `round_in_order` — write the frame, then read it back, one thread,
no second party. It proves framing: delimited frames end at the delimiter, a
fixed frame is exactly its length, a partial match inside a payload is not a
frame boundary. That is real and it is all of it. The `serialport` crate is
behind the `port` feature and nothing in any test opens a port.

**What rides on it.** Four technologies declare `xmip-core-transport-serial`:
`dnp3`, `m-bus`, `hart` and `wireless-hart` through `hart`. Each stood up its
own device stand-in on top of that line — `m-bus/src/loopback.rs` has a
loopback meter, `hart/src/loopback.rs` a loopback field device. This is the
same duplication `transport/.src/loopback.rs` was written to end one level up,
where the dance had been written in the System Tests *forty-two times over*
(ADR-0051). It has reappeared below, per protocol, unremarked.

**What none of them can prove.** A serial bus is multi-drop: several devices
on one pair of wires, each with an address, a master that polls one of them,
and turnaround between the two directions. M-Bus addresses a primary; HART
addresses a polling address; DNP3 carries a link-layer source and destination.
Against a line that echoes, every one of those is written and none is
exercised — nothing can show that a device at the wrong address stays silent,
that a second device does not answer over the first, or that a master that
polls before turnaround reads its own frame back. The line cannot lose a
character, hold a break condition or run at the wrong baud either, so the
error paths a field bus exists to survive are unreached.

**The shape already exists in the estate.** `can-bus` did this properly:
`Loopback` there is an in-process *bus* held behind `Arc<dyn Bus>`, with
`CanTransport` a participant on it and the bus a thing in its own right. Three
technologies — `j1939`, `obd-ii` and `uds` through `iso-tp` — sit on it. A
serial bus would be the same object: an addressed multi-drop line in
`xmip-core-transport-serial`, with `SerialTransport` a party on it and the
present echo kept as the one-party case.

| option | effect |
|---|---|
| **A. A multi-drop bus in `serial`, modeled on `can-bus`'s** | the four riders drop their own stand-ins and gain addressing, silence and turnaround; the pattern is proved and the parallel is exact |
| **B. Leave the per-protocol stand-ins and add addressing to each** | four places to keep true, which is the duplication ADR-0051 named |
| **C. A real port behind `com0com` or a pty** | proves the driver, needs a machine set up for it, and cannot run in the gate — a later addition, not the first one |

**Lean: A**, with C named as what it does not replace: a bus in process proves
the protocol, never the port. Filed 2026-09-20 on the owner's observation,
verified the same hour.

---

*Option C in part, 2026-11-25:* a real port is driven through a pseudo-terminal, serial's `terminal::Terminal`, and serial, M-Bus, HART and IO-Link Send Locations are proven through a node on Linux; com0com on Windows stays open. On 2026-11-27 wireless M-Bus joined them: its air is a receiver stick on a serial port, framed by SLIP (`Framing::Slip`), and a node's Send Location is proven through the stick its crate stands on the pair (ADR-0015, amendment 2026-11-27; open problem 218).

# Consolidation

## 25. The estate still says one thing in several places

**At GA:** required. A team that watches BizTalk through SCOM or Mule through
Anypoint Monitoring finds xmip-service links neither the OTLP nor the
Prometheus exporter; the other open rows can wait.

The owner, 2026-09-23: *Let's consolidate, refactor and re-engineer if needed.
Look at competition, what do we need for Xmip.* Four read-only audits that day,
each finding checked in the code before it was written here. The 2026-09-22
list of homes was **a third done**: of its 32 items, 7 done, 10 partial, 15 not
started, and every adapter written that day to save call-site edits still in
place. `xmip-core-library-codec` is described in the manifest as holding hex,
base64, checksums, cursors, varints, civil dates and lexers; it holds XML
escaping and nothing else.

**Copies that behave differently — bugs, first:**

| # | Concept | Where it diverges | One home |
|---|---|---|---|
| a | A Journey across a restart | `persist::DurableJourneyState` dropped `previous_journey_id`, `cause`, `depth` and entries, so a recovered Journey restarted its chain depth at zero and loop protection was off | **Resolved 2026-09-24:** persist stores `journey::Journey` whole, and a test writes and reads one two links deep |
| b | A node's configuration | modeled four times: two trees in `configure`, a subset in `runtime/execution_tree.rs`, and the editor's own in C#, which defaults a location's `start` and `transport` where the runtime requires them, never unescapes, and matches keys by prefix | **Resolved 2026-09-24:** `configure::XmipConfigurationDocument` is the one model; the runtime's execution tree is built from it and the second tree and the runtime's startup types are gone; the desktop editor edits the document's syntax tree through `TomlDocument`, keeping comments and layout, matching keys whole, adding no `start` or `transport`, and takes its only verdict from `xmip_validate_v1`; a Work Process's lists default to empty (ADR-0031, amendment 2026-09-24) |
| c | Protocol Buffers wire rules | contract refused groups and checked only field 0; message accepted groups and capped the field number | **Resolved 2026-09-24:** one walk, `message::protobuf`, with the encoders beside it; the contract checks the schema over it, tag before value |
| d | CSV | contract split on lines, refused a quoted line break and took a quote anywhere as opening one; message follows RFC 4180 | **Resolved 2026-09-24:** the contract reads `message::record`, and refuses a NUL byte as the shape does |
| e | A path lexer | FHIRPath and the predicate language consume whitespace as one byte and panic on U+00A0 | **Resolved 2026-09-24:** `codec::char_reader::CharReader` is the one character reader, every position on a character boundary; the FHIRPath, predicate, JSONPath, GraphQL, SQL-contract, proto and SQL-archive lexers read through it, each tested with U+00A0, U+3000 and non-ASCII names and strings |
| f | TOML string quoting | the node declaration escapes three characters; archive's copy escapes all | **Resolved 2026-09-24:** `codec::toml::{quote, unquote}` is the one TOML basic string, every control character escaped; the node's declaration and the file archive's sidecar use it, and the archive now reads a quoted key holding `=` |
| g | msmq over https | always writes `http://`; its `tls` feature does nothing | **Resolved 2026-09-24:** msmq sends through `http::endpoint` as as2, as4 and webdav do; `msmqs://`, `https://` and `DIRECT=HTTPS://` queues go over the one TLS behind `tls`, are refused rather than sent in the clear without it, and a test holds both |
| h | A null context value | route's `X` reads null as present, `context:X` as absent | **Resolved 2026-09-24:** `route::routable`, beside `text_of`, is the one reading; `X`, `context:X`, `header:`, `party:`, `regex:` and `content:` read a missing value and a Null as absent and refuse bytes, a test holds both spellings, and ADR-0046 records the owner's ruling |
| i | A node's capability | parsed three ways: System Tests and PowerShell refuse an unknown word, the surface drops it silently and is case-sensitive | **Resolved 2026-09-24:** `node::Stage::declared` is the one parse and `Stage::WORDS` the one word list, exact lowercase only (the owner, 2026-09-24); the runtime's library forwards both (`xmip_stage_words_v1`, `xmip_stage_declared_v1`, `xmip_operate.h` section 7), `Xmip.Surface` and the script module call them through the operator module, and no copy is kept anywhere (ADR-0056, amendment 2026-09-24, corrected the same day; ADR-0052). Since 2026-10-01 a node declares its roles instead, `node::NodeRole::declared` the one parse, forwarded as `xmip_role_declared_v1` (ADR-0056, amendment 2026-10-01). |
| j | A health color | `SegmentRender.Traffic` maps Paused yellow and Holding red, the prompt grey and orange | **Resolved 2026-09-24:** the prompt paints `English.Color`'s name in posh-git's palette (`SegmentRender.Paint`); `Traffic` holds no table of its own and `PromptMonitor.Paint` is gone (ADR-0041, clarified) |
| k | Scope containment | `observe` compares text, `ScopeTree` strips scheme and authority first | **Resolved 2026-09-24:** `observe::Scope` is the one implementation of containment and a scope's parts; the runtime's library forwards it (`xmip_scope_contains_v1`, `xmip_scope_parts_v1`) and `ScopeTree` calls it, so the snapshot and every surface answer by one rule; the two-writer ruling and `scope-vector.xmip` are struck by the owner (ADR-0052, amendments 2026-09-24) |
| l | Landing a pin | `Publish-XmipPin` checked only the push, so a failed commit followed by an empty push reported success | **Resolved 2026-09-23:** `Invoke-XmipGit` is the one way the module runs git, and a test refuses any other |
| m | Reading TOML in PowerShell | three readers assume one of the two shapes PSToml has returned | **Resolved 2026-09-24:** every reader goes through `Get-TomlValue`, `Get-XmipDeclaredText` is gone, and `test/Toml.Test.ps1` holds the readers on both shapes and refuses a reader that asks for one |
| n | Promotion at arrival | `runtime/src/arrival.rs` routes with `Promoted::from_context` rather than `route::promote`, so in a running node bytes under a bare `X` decline as nothing promoted instead of being refused, and no prefixed property (`header:`, `party:`, ...) is read at arrival | **Resolved 2026-09-25:** arrival promotes every name its Subscriptions' filters use through `route::Gathering`, compiled once with the Runtime, before the Journey opens; a Null is absent, and bytes under a bare `X` or a prefix no loaded technology provides refuse the Message (`Refused::Promotion`), and the runtime's tests hold a bare `X` of bytes, a Null and `party:sender` read at arrival (ADR-0046) |
| p | The operator surfaces' rules | the CLI and `Xmip.PowerShell` each wrote which surface to read, the runtime override, wildcard selection, the acts, the validation verdict, status meaning, the ABI boundaries, probe conformance and the mood, figure and nothing-at wording; five of them disagreed (the cmdlets took scopes literally, never used the discovery rule, reported one boundary, never judged a probe, and said `Unknown` where the CLI said `unknown`) | **Resolved 2026-09-24** (the owner: *CLI and PowerShell shall share*; *code shall be uniquely placed*): each rule is written once — in its Rust crate where the runtime owns it (scope, stage, mood word and color, worst-first order, called through `xmip_operate.h` section 7), else in `Xmip.Abi` or `Xmip.Surface` — and tested there; the cmdlets take `-Remote`, `-Snapshot`, an optional `-Library` and wildcard scopes as the executable does, and the script module loads the operator module and keeps no capability words, snapshot reader or mood ranking of its own (ADR-0052, amendments 2026-09-24) |
| q | Where a node sits in a scope | `ScopeTree.Node` takes segment 0, so the Monitor's rows name the cluster as a record's node, and the prompt's `SegmentRender.At` reads the literal `node` segment itself: the scope's shape known in two surfaces (found 2026-09-25) | **Resolved 2026-09-25:** `observe::Scope::node` and `Scope::stage` are the one reading — the node the segment after the `node` marker beneath the cluster, never the cluster, the stage the first stage word beneath it — forwarded as `xmip_scope_node_v1` (`xmip_operate.h` section 7) and bound once in `RuntimeRules.Node`; `ScopeTree.Node`, `ScopeTree.Stage`, `ScopeIndex` and the prompt's `SegmentRender.At` call it, and a Monitor row names the node, not the cluster (ADR-0027, ADR-0052, amendments 2026-09-25) |
| r | Headers into the Message Context | `<protocol>.header.<name>` is one name (`context::property::header`, case folded per protocol), but `transport::Arrived` carries only an origin and bytes, so no header reaches a Message | **Resolved 2026-10-08:** a transport hands the headers it received with `transport::Arrived` (`transport::Headers`, under the protocol's word) and writes into no context; the runtime writes each into the Message Context once, at arrival, as `<protocol>.header.<name>` through `context::property::header`, case folded where the protocol folds it (`arrival::identity_context`; ADR-0046, amendment 2026-09-25, later) |
| s | Tests that fail under load | google-pub-sub's brim (10 MiB in a debug build against a 2 s loopback timeout), the System Tests' `cluster::a_silent_node_is_restarted_and_the_restart_is_a_yellow` and `low_latency::spikes_push_a_pair_over_its_budget` fail when the machine is busy and pass alone; they stopped two landings on 2026-09-25 | a test judges what it tests, not the machine's speed: a deadline scaled to the payload or measured from the work itself, never a wall-clock guess |
| t | Slow where it should not be | Xmip's own, the Rust: a brutal node's first round far past 10 s (the millisecond rule, CONTRIBUTING). The estate's tooling: the estate suite takes 11 minutes idle, `EstateMap.Test.ps1` 104 s idle and 1,170 s under load, `Dependency.Test.ps1` 104 s, `Start-XmipTest` 2.5 to 4.8 s to return, importing the module seconds (PSToml); `transport::socket::accept_tcp` with a timeout sleeps 2 ms between polls, adding up to 2 ms to every bounded accept (found 2026-09-26) | the Rust measured and fixed to the millisecond rule; the tooling made quick enough that a developer does not wait on it — the owner, 2026-09-26: *CLI, PowerShell and Web operation tools are built on .NET for the tooling and ease of development* |
| u | Xmip's tools not using Xmip | the .NET surfaces use the platform's TLS (problem 29 step 6); the .NET side reads TOML with Tomlyn and the PowerShell module with PSToml, where `configure` and `codec` are Xmip's; the web host serves HTTP with Kestrel where `net::http` and `net::http2` are Xmip's | the owner, 2026-09-26: *Xmip shall use its own tool chain, dogfooding as much as possible* (CONTRIBUTING) — each moved onto Xmip's own implementation through the runtime's library, or its reason recorded. **TOML resolved 2026-11-17:** every TOML read or write .NET makes crosses `xmip_operate.h` section 27 to `configure::document`, the runtime's one reader, and Tomlyn is deleted (`TomlDocument`, `TomlConfigurationSource`; ADR-0052 and ADR-0031, amendments 2026-11-17); the estate's PowerShell reads and writes a configuration Xmip runs — a cluster's `cluster.xmip`, a node's document — the same way over the operator module (`Read-XmipConfiguration`). **PSToml stays, by decision** (the placement plan of 2026-11-13): for the estate's own files alone — its manifests (`architecture.toml`, `allocation.toml`, `prerequisite.toml`), its run and build records, its profiles, sites and deployment environments, through `Read-XmipToml` — since the tool that builds the runtime reads them and cannot need the runtime to. TLS and Kestrel remain open. |
| v | Observation lags, or never arrives | what a node observes reaches the surfaces as a TOML publication written once per round, re-read and re-parsed; and in the runtime itself `start_published` (`runtime/src/start.rs`) publishes once, at start, while Receive, Work Process and Send never call `record_count` (outside tests it is called only in `ffi/operate.rs`'s fixtures) — so nothing a node does after it starts reaches an operator, a surface or an exporter (found 2026-09-26 building OTLP and Prometheus) | the owner, 2026-09-26: *everything — stream, message, receive, process, send, observe, event — has to be near, very near real time* (CONTRIBUTING) — every Receive, Work Process and Send outcome records its figure as it happens, the runtime publishes on change to the surfaces' change feed and to observe's exporters (`offer(Arc<Snapshot>)`, measured at a lock and a handle), and a file written per round becomes a record, not the channel |

**One concept, several copies, the same behavior.** Loopback rigs in 51
transports over a parent that shares only the traits; `rabbitmq` rewriting
`amqp`; three SQL archives that are one type; Kerberos AP-REQ and SPNEGO read
twice; NTLM type 3 twice; two JOSE key types; a clock in ten authenticate
crates; evidence names declared on both sides of the identity gate; dns and
mdns message codecs; CANopen and EtherCAT SDO; webdav's own HTTP codec; three
MIME writers; seven lexers; three hand-written HTTP clients; SQL quoting five
times; hex twelve times, base64 three, SHA-1 two, CRC four, byte readers
fourteen, civil dates six — one of them inside `library/asn1`; SigV4, AWS Query
and Azure SAS still in `transport/http`, where the owner ruled on 2026-09-22
they leave for `xmip-core-transport-aws` and `-azure`, neither yet created;
four time types; record-then-sink written four ways with three error
contracts; three models of a location; two predicate languages; two resilience
models; two host-type rules and two module registries in the runtime; three
transport traits for one concept, two of them with no implementation outside
a test.

**Done 2026-09-24, phase B's first wave.** `xmip-core-library-codec` holds the one hex, base64 and base64url, SHA-1, parameterised CRC, byte cursor and writer, varint with zig-zag, civil calendar, character reader, TOML string and SQL delimiter, and every copy is gone (transport's cursor, hex and CRC among them). `xmip-core-transport-aws` and `xmip-core-transport-azure` exist and hold SigV4, the Query API, JSON 1.1, SAS and Shared Key; http holds HTTP (ADR-0044, amendment 2026-09-24). `rabbitmq` rides the one AMQP 0-9-1 in `amqp`; the three SQL row archives are one `archive::sql::SqlArchive<D>`. Identity reads Kerberos, NTLM type 3, JOSE keys, the clock and window, and the names crossing the gates each in one place, and the 2026-09-22 `ber`/`der` shims are gone (ADR-0050, amendment 2026-09-24). Found by it and fixed: hex took a sign, AS2's base64 a `=` anywhere, SAML and asn1 30 February, the MariaDB and PostgreSQL far ends a doubled delimiter as an end, and jwt, oidc and oauth2 a token at its `exp`.

**Done 2026-09-24, phase B's second wave.** The transport capability holds the one far-end rig (`Listening`, `Bound`, `Held`, `Standing`, `both_ends`, `poke`, `ceiling::within`), and 84 technologies keep only what their far end does (ADR-0051, amendment). `xmip-core-library-ntlm` is the NTLM layout for identify, both gates and SMB; `context::property` holds every name one layer writes and another reads; `authenticate::secret` is the one secret store (ADR-0050, ADR-0019, amendments). `xmip-core-library-net` holds the authority, the minimal HTTP/1.1 client, MAC notation, percent-encoding and a path as a URI; codec gained MIME and UTF-16. dns owns the DNS codec, canopen the SDO, http the message webdav writes; `archive/sqlite` is `SqlArchive<Sqlite>`. The rollup, counted words, stage facts, capability evidence, topology, run header and the publication, history and activity formats are each written once in `observe` or `node`, and the surfaces read them through `xmip_operate.h` sections 7 and 8 (ADR-0052, ADR-0027). Found and fixed: percent-decoders took a sign, the snapshot reader counted an unknown kind as streams, msmq split MIME mid-line, EtherCAT cut an SDO to four bytes, the topology drew parents in a leaf's mood.

**Done 2026-09-27 and 2026-09-28:** one body ceiling `net::MAX_BODY` and one refusal `net::ceiling::within`; one TCP connect `net::connect`; one target reading `net::Target`, technologies declaring their `Schemes` (no `as_http`, websocket and `msmq::queue_url` read through it); one form and query reader `net::percent::decode_pairs`, which `aws::query` calls; redpanda through `http::endpoint::Connections` and `http::status::judge`; as2 and as4 answering through `http::server::serve_one_from`, which hands them the peer; Receive Locations keep their listener (`transport::kept`, `transport::serving`) and connected sessions share one pool (`transport::pool`).

**Done 2026-09-25:** the `Loopback` trait learned `exchanges_in_order` and `FarEnd::datagram`, and 16 `round` and 26 `unblock` overrides are gone (ADR-0051); HTTP/1.1 is one codec, `net::http`, with `net::Endpoint` and `net::head`, and http keeps TLS, serving and status (ADR-0044); the CAN pair is one `can_bus::loopback::Session`; `xmip-core-library-ssh` holds RFC 4251's types (ADR-0050); a header is `<protocol>.header.<name>` with case folded per protocol (ADR-0046).

**Owned by the wrong crate.** The System Tests hold the snapshot format the
surfaces read, the topology and run header they draw, retention's policy,
node capability and placement, and a claim by rename it documents elsewhere
as unsafe; the runtime holds Message treatment presets `message` owns.

**Wired, 2026-09-28** (the owner: *The runtime starts on a node, loading all
modules needed to work according to dependencies and configuration. […] No
code should be duplicated*). `running::Running::start` runs ADR-0018's nine
phases and serves the message path: `host.rs` plans the Host Services by one
host-type rule, `capability_registry.rs` registers each capability once,
`library.rs` opens each started library through `ffi/loaded_module.rs` and
`ffi/loaded_contract.rs`, `catalogue::carry` is called as each technology
loads, the `Runtime` is built once and every Receive Location runs
`arrival::arrive` and `departure::depart` through `message_path::carry`.
Deleted as second copies: the runtime's `ModuleRegistry`,
`plan_host_services`, `RuntimeDispatcher` and `RuntimeNode` (with `abi`'s
`HandlerInvocation`, `HandlerResult` and `HandlerStatus`, which served only
that dispatcher), the host-type rule in `HostService::from_manifest`,
`host::dynamic::verify_dynamic_module` and `compatibility.rs` (one check,
`abi::accepts` beside `abi::validate_module_abi`), `service.rs`'s phases-1-3
plan, `receive`'s `ReceiveLocation`, `ReceiveTransport` and
`ReceivePublisher` and `send`'s `SendLocation` and `SendTransport` (the
Location is `configure`'s `ConfiguredLocation`, the transport trait is
`transport::Transport`), and `promote`'s code (route's `Gathering` is the one
promotion; whether `xmip-core-promote` stays mounted is the owner's).
`assign` reads a missing or `Null` source as absent (ADR-0046). Still
unwired, each waiting on something not built: `registration.rs` (the
installer, problem 28), `generation.rs`'s assignment and transformation and
the `assign`, `demote`, `prepare`, `process` and `transform` traits (a
Work Process or a transform compiled at design time, ADR-0066 clause 4), and the
`xmip-service` executable that would start a node outside a test (ADR-0018,
amendment 2026-09-26).

| option | effect |
|---|---|
| **A. Divergences first, then one home per concern, then the runtime** | what is wrong stops being wrong before anything is built on it; the order the owner set on 2026-09-22 |
| **B. The runtime first, consolidating what it touches** | a node runs sooner, over copies that disagree |

**Lean: A**, because (a) and (b) sit on the runtime's own path: a node
started on today's configuration model and recovered by today's persist would
inherit both. Every row was checked in the code on 2026-09-23; the change that
resolves a row names the paths it touched, and the row moves to Resolved with
it.

## 26. A provider other than core cannot plug in

**At GA:** required. A BizTalk user with a custom adapter, or a Mule user with
a connector built on the Mule SDK, finds no transport a third party can load
through the C ABI and no versioned SDK to build one on.

The owner, 2026-09-24: *Put yourself in a provider's position — would you be
pleased with the documentation, tools and opportunities?* No, and in this
order of how soon a provider would stop:

1. **Nothing to plug into.** No node runs a technology; only contracts can be
   loaded through the ABI, and nothing loads them.
2. **Nothing stable to build against.** Every crate `publish = false`, every
   dependency `branch = "main"`; the ABI's `trait_minor` rule reads one way in
   ADR-0012 and the other in `specification.md`.
3. **The license boundary was unclear**: *the boundary is the trait*, while a
   Rust technology links the AGPL trait crates into itself.
4. **Documentation written for the estate's maintainer**: the provider guide
   was twenty lines of pointers into records.
5. **Tooling for one owner**: the templates on one account, and nothing that
   starts a provider's module.
6. **No route to a customer**: nothing packages, signs or distributes a
   provider's module, or says which node it works with.

**Decided 2026-09-24, ADR-0061 and its amendment the same day:** a provider
builds against the capability its module belongs to, as core does — every
trait stays in the repository it belongs to; the SDK, `xmip-core-sdk` at the
estate root, `sdk/`, holds only simulators, emulators and the test ACME
server; the ABI is the license boundary; a provider declares its modules in
core's manifest. Whether anything is taken at a versioned tag is open again.

**The work, in order** — each step one change, and each moves every copy:

| step | what | closes |
|---|---|---|
| 1 | the SDK repository created and mounted at the root; ADR-0061; CONTRIBUTING's boundary sentence — **done 2026-09-24** | 3 |
| 2 | the export that wraps a Rust contract in its table, in the contract capability — **done 2026-09-24**: `contract/rust` is the worked example, and the runtime's loader opens it (the trait moved into the SDK that morning and back the same day) | 2, first trait |
| 3 | an export for each other table the header declares — transport, message, path — in the capability each belongs to; the transport trait's shape and the table's differ, and neither gives: ADR-0057 clause 9, accepted 2026-09-20, keeps the published tables and the ergonomic Rust traits, and the export absorbs the difference | 2 |
| 4 | the runtime loads every table the header declares, from the library a node's configuration names — **the contract table since 2026-09-28**: a node opens each `[[modules]]` library it starts and drives its lifecycle; transport, message and path wait on step 3 | 1 |
| 5 | the tag: a test holding `sdk-v…` to the traits it describes, and the landing tagging the SDK when it changes | 2 |
| 6 | a provider quick start in the SDK's README, and a module of provider `example` built outside core's crates, loaded by a node | 4, 5 |
| 7 | packaging a provider's module with its declaration of which SDK it was built against | 6 |

The `trait_minor` disagreement is settled (the owner, 2026-09-26): a node
refuses a module newer in `trait_minor` than itself, as ADR-0012 and now
`specification.md` say (ADR-0057, amendment of 2026-09-19).

## 27. A running node obtains no certificate yet, and identity is tested once

**At GA:** after GA. BizTalk and Mule use certificates that IT installs, and
Xmip's cluster authority already issues, revokes and warns before renewal; a
node's own ACME client and Let's Encrypt can follow.

The owner, 2026-09-24: *The identity test has to be split into two. One local,
on-prem version and one using ACME when a node is online* — and then *ACME has
to be incorporated both locally and internetwise for Xmip* — an online node uses
Let's Encrypt, any other the CA its end user chooses, and step-ca is for tests
only. Decided the same day, ADR-0034 amendment 2026-09-24: provisioning is a
capability, `xmip-core-provision`, ACME one of its technologies for both
reaches, and two tests, `identity-local` and `identity-online`.

What exists: certificate **usage** — mutual TLS on Receive and Send, a stand-in
certificate authority, the certificate authenticators — and, since 2026-10-13,
the sources that **obtain** one, proved in their own tests. What does not: a
running node using them, and the System Tests' two identity tests; identity is
still a stage inside `round-trip`.

| step | what | state |
|---|---|---|
| 1 | `xmip-core-provision` declared and created, its trait in the capability (a provider may ship a certificate source) | done 2026-10-13 |
| 2 | `xmip-core-provision-acme`: RFC 8555 — directory, nonce, an account key and JWS, order, challenge, a CSR finalized, the chain fetched, renewal before expiry — against any directory a node's configuration names | done 2026-10-13: http-01 on any port, dns-01 through a provider's `DnsWriter`; tls-alpn-01 not built |
| 3 | `self-signed` and `internal-ca` beside it, so an offline node has a source without ACME | done 2026-10-13; `internal-ca` also serves ACME to the cluster |
| 4 | `identity-local`: a node not online provisions by ACME and presents the result on mutual TLS | proved 2026-10-13 in `internal-ca`'s tests against its own ACME server, offline, nothing installed; the System Tests test is not built, and whether it runs step-ca (the SDK, `prerequisite.toml`) is the owner's |
| 5 | `identity-online` on nodes that declare online, against Let's Encrypt, and relayed for nodes without internet by any one node that is online (ADR-0034, amendments 2026-11-22 and 2026-12-05) | configuration only; the relay decided, not built; open below |

The owner, 2026-10-13: Let's Encrypt for Receive Locations and between nodes
*as an option* — never required, never a default — and the validation *on any
port*. Let's Encrypt has issued no client authentication since 2026-07-08, so
between nodes the cluster's authority issues (ADR-0033, amendment
2026-10-13). Not built yet: `xmip-service` starts no provisioner or
authority — since 2026-10-19 it reads `[provision.receive]` from an
operator's own files as it starts, for the TLS a tcp Receive Location
terminates (problem 33), refuses that table naming a `source`, renews
nothing while running and reads no other purpose's table; a provisioned key is a PEM file, not
sealed under the key home; no DNS writer or lookup ships. A person's
certificate, purpose `operator`, is requested and signed since 2026-10-15
(ADR-0034, amendment 2026-10-15) over the folder `internal-ca` keeps its
authority in; since the same day the phone's and the desktop's key is made
in the platform's keeper and never leaves it — the Android Keystore, the iOS
keychain's Secure Enclave, Windows CNG and the TPM — the request signed
there in two halves the runtime writes, and every handshake signed there
(`Identity::from_signer`, `xmip_remote_open_kept_v1`). The Android keeper is
built and not run on a phone; the iOS keeper is written and not built.
Revocation of an operator's certificate is not decided. Until a node
provisions its own, a node an environment template puts on a machine of its
own is issued its key and certificate on the operator's machine, from the
cluster's authority kept in a folder (`provision::node::issue_into`,
`xmip_operate.h` section 22, `New-XmipCertificate -Node`; ADR-0015,
amendment 2026-10-21), and given them by the template: a key made away from
the node it is for, which a node's own provisioner ends.

**Offline, both ways, since 2026-10-22** (ADR-0034, amendment 2026-10-22;
the owner: *There has to be tools, aid, to support 'Let's Encrypt', ACME
when being offline* — both cases). The premises' own ACME service: the node
whose `[provision.node]` names `internal-ca` and `serve` answers ACME in
`xmip-service`, with ACME Renewal Information (RFC 9773) and revocation, its
accounts kept, its revocation list and certificate published over plain
HTTP at the address every certificate it signs names; a standard client,
lego 5.5.2, obtains, is told when to renew, revokes and renews against it,
nothing installed; dns-01 is checked against a DNS server on the premises.
The authority keeps a register of everything it signed, and every surface
sets it up, inspects, revokes from, exports and backs up (`xmip
certificate`, `New-` and `Get-XmipCertificate`, the desktop's Authority
page; `xmip_operate.h` section 23). Across an air gap: a node writes its
request to a file, the authority signs it where it is kept, the node imports
the chain, each step checking the file it is given, and the node's health
says when the next request is due (`<node>/certificate/<use>`). Node
certificates last ninety days (the owner, 2026-10-22), and a node's always
comes from the cluster's authority: Let's Encrypt serves the public server
side alone. Still open here: Xmip's own provisioner does not ask renewal
information, and `xmip-service` starts no provisioner for its own
certificates; win-acme and certbot are not tested.

**Open for the owner before step 5:** Let's Encrypt validates that the node
controls a name — `http-01` needs the name's public port 80 reaching the
node's answer, which may listen on any port behind forwarding; `dns-01` needs
write access to the name's DNS, through a DNS provider's `DnsWriter`, and no
port. A laptop has neither. `identity-online` needs one of them named: a
domain and the way its DNS is written, or a public host and its port 80 the
System Tests may use. Its configuration is `[provision.receive]` with `source =
"xmip-core-provision-acme"`, `directory` Let's Encrypt's, `names` that domain,
`agree_terms = true` and the challenge chosen (`node-configuration.md`).

**Decided 2026-11-22** (ADR-0034, amendment 2026-11-22): a node with
internet obtains public certificates for nodes without, through the
premises' own ACME service, each key made on its own node and never
moved, the name proved by dns-01, across an air gap by the file route;
proved first against the cluster's own authority standing in for Let's
Encrypt. Built in the round after problems 92 to 98; the domain and its DNS
provider stay open.

## 28. A node cannot run under a group Managed Service Account

**At GA:** required. BizTalk Server 2020 runs host instances under a group
Managed Service Account that reaches SQL Server and shares with its Kerberos
ticket; an Xmip node installs under no gMSA.

The owner, 2026-09-25: *where it exists it should be supported* (ADR-0019,
amendment 2026-09-25). A node installs as a service — the Windows service
control manager, systemd or launchd (`runtime::registration`) — as the
platform's default account or a named one, and none of them as a gMSA.

| step | what |
|---|---|
| 1 | the node installs as a Windows service under a gMSA (`DOMAIN\name$`, no password), refusing in words when the host cannot retrieve the account's password |
| 2 | the technologies that reach a counterparty as the node — mssql integrated security, smb, ldap, http's Negotiate — authenticate with the service's own Kerberos ticket, and a test proves each on a domain |
| 3 | Windows containers and Kubernetes Windows pods: the credential spec a deployment names |
| 4 | Linux: an AD-joined host with a gMSA ticket fetched by a daemon (e.g. `credentials-fetcher`), verified on AlmaLinux before it is claimed |

**Open for the owner before step 2 can be proven:** a test domain — a domain
controller Xmip's tests may use, or one the System Tests stand up.

## 30. HTTP/3 is declared and not built

**At GA:** after GA. A moving user's Parties are reached over HTTP/1.1 and
HTTP/2, both built, and HTTP/3 adds speed on lossy links, not reach.

`architecture.toml` declares the http technology over *IETF RFC 9110, with
the applicable HTTP/1.1, HTTP/2 and HTTP/3 documents*. HTTP/1.1 is
`net::http` and HTTP/2 `net::http2` since 2026-09-25 (ADR-0043 and ADR-0044,
amendments 2026-09-25), the version chosen per connection by ALPN or prior
knowledge. HTTP/3 is not: it does not ride TCP at all.

| step | what |
|---|---|
| 1 | QUIC, RFC 9000, over UDP: packets and their numbers, connection IDs, streams and their flow control, loss detection and congestion control (RFC 9002) — a transport in its own right, and where it lives decided first (a library beside `net`, or a transport technology) |
| 2 | QUIC's TLS, RFC 9001: the TLS 1.3 handshake carried in CRYPTO frames and packet protection, through `xmip-core-library-tls`, hybrid key exchange kept (ADR-0063) |
| 3 | HTTP/3, RFC 9114: its frames on QUIC streams, the control and unidirectional streams, and `Alt-Svc` or HTTPS records to discover it |
| 4 | QPACK, RFC 9204: the header compression HTTP/3 uses in place of HPACK, with its encoder and decoder streams |
| 5 | the http transport offers `h3` where a service advertises it, and falls back to HTTP/2 or HTTP/1.1 over TCP where UDP is blocked |

**Decided 2026-09-26, the owner, from three (hand-written, quinn with tokio,
not now): QUIC is hand-written** — synchronous, like the rest of the estate,
tested against RFC 9000, 9001 and 9002, with no async runtime brought in.

**Where it lives, decided 2026-09-28 (the owner: *do what you think is best;
the developer, the end user, should not need to write code unless they really
need to*): a library, `xmip-core-library-quic` under `module/core/library`,
beside `tls` and `ssh`** — not a transport technology. QUIC is a layer other
technologies ride, as TLS and SSH are: the http transport takes `h3` from it,
and a later technology on QUIC does the same. An operator never sees it as a
thing to pick; they configure the http transport, and `h3` is offered where a
service advertises it (step 5). No one writes code to get HTTP/3.

## 31. No Xmip path places a node's slice on a remote node

**At GA:** required. BizTalk's Administration Console and Mule's Runtime
Manager apply a change to every server, while the Operation Desktop saves and
slices a cluster and ships a slice to its own node alone.

The owner, 2026-10-05 (ADR-0031, amendment): *When editing is done, the
cluster TOML file is sliced into node TOML files and shipped to each node on
save.* The Operation Desktop slices on save through `xmip_cluster_slices_v1`
and writes each slice to `<SliceDirectory>/<node>/node.xmip`; only its
own node, `gui.toml`'s `Node`, counts as shipped, and every other node
shows *sliced, not shipped*. Desired state slices on the node itself
(`xmip-service --slice --cluster`; the environment templates of ADR-0015,
amendment 2026-10-21). Missing: an operate-plane act that places a
node's configuration through the node's listener over Xmip's TLS,
authorized by role and audited — the operate listener it would ride is
built (ADR-0067, built 2026-10-12: reads, a follow and the operator's acts;
no act places a configuration yet) — and each node's address known to the
desktop.

**Decided 2026-10-05** (ADR-0031, amendment): the Xmip Service on the
editor's machine pushes each slice to the node's Xmip Service over gRPC on
TCP; the node validates and answers.

## 32. Every dependency is a trait, handed in — where the estate breaks it

**At GA:** after GA. How code takes its dependencies is internal structure;
nothing a moving user's Messages or operators meet changes with it.

ADR-0068 (the owner, 2026-10-05). The audit of 2026-10-05 found, outside the
one composition root (the root crate's features and `.src/service/built.rs`):

| wave | what | size |
|---|---|---|
| A | traits that lack a method a consumer needs: `Transport` cannot say what it holds; `IOperatorSurface` has no liveness, forcing `is ListenerOperator` and `is SnapshotOperator`; observe has no exporter trait; `ProgramAudit` cannot be handed an `AuditSink`; CAN `Bus` and Ethernet `Link` live in technology crates | 6 |
| B | Rust singletons and names in place of injection: `ProgramAudit`'s fixed file sink and `XMIP_AUDIT_DIRECTORY`; `Hub::process()`; `catalogue::CARRIED`; `send_step`/`pickup` registries, `operator::PUBLISHED`; technology names in `configure::store` and `runtime::storage`; persist's closed `Server` enum where a dialect trait belongs; bus and link factories inside technologies; a mechanism matched by name in authorize-transport | ~25 sites |
| C | technology-to-technology Cargo edges: observe, archive backends and every HTTP-shaped, cloud and field-bus technology on a sibling technology, and across capabilities (mllp on hl7-v2, http-api on openapi, route-regex on path-regex, toon on json-schema, ubl on message-xml); shared parts belong in a library or the capability, behavior handed in as a trait. Since 2026-11-15 a Capability's or Foundation module's technology on another module's is refused but a contract's on the shape of its own standard (ADR-0044, amendment 2026-11-15), and the eight such edges standing are listed in `test/Layer.Test.ps1`, which may only shrink | 62 edges |
| D | .NET: one interface in the estate; `RuntimeLibrary.Rules` static (61 sites), `new ConfigurationRuntime` in three hosts, `SurfaceChoice`'s closed switch, concrete `RoleContext`, `ProgramAudit`, `RuntimeCommands` registered and injected; PowerShell and CLI statics | ~30 classes |
| E | tests reaching implementations by path, name or environment variable: runtime dev-dependencies on concrete technologies, the contract library by sibling path, fixtures by relative path, assertions keyed on technology names | ~30 |

Kept as they are: the composition root, `Linked`, the core traits
(`Transport`, `Engine`, `XmipStorage`, `KeyStore`, the gates), canopen's
handed-in `Bus`, archive's `Dialect`, audit's `AuditSink`, the cluster's
`Membership` (event's until 2026-11-13, when it moved to
`xmip-core-cluster`, ADR-0058, amendment of that date), event's `Wire`,
`IOperatorSurface` and the hosts' DI containers.

## 33. The assembled service authenticates by two mechanisms alone, and keeps no credentials

**At GA:** required. A user whose HTTP receives take Basic, an API key or a
bearer token, whose sends present a client certificate or sign SMB, or whose
state lives on a database server finds none of them at GA.

Found 2026-10-06 while documenting what is built: `xmip-service`
(`.src/service/built.rs`) links no authenticator and no authorization policy,
so every Receive Location refuses every Stream at authentication; it serves no
Storage node and refuses a configuration listing `[storage] nodes`; and no
PostgreSQL or SQL Server client exists. The message path is built and tested
inside the runtime's tests, which hand it stand-in gates; the program an
operator installs runs none of it. Needed: the identity technologies of
ADR-0050 linked into the service and chosen by configuration (ADR-0068: handed
in), a Storage node in the service, and the first database server client.
`architecture.toml` `[implementation]` says the same per capability.

*Narrowed the same day.* The owner: *The first stream will come from
somewhere, it will carry its identity via transport or on its message*, and
*that goes for all streams*. The runtime drops nothing a transport hands
over: what it observed of the sender, under `context::property`'s names, and
its headers reach the first gate, and the headers the Message Context
(`receiving/received.rs`); every receiving technology says what its arrival
carries (`transport::ArrivalIdentity`), held by its own loopback rounds. The
service links the identify technologies that need no configuration — `ip`,
`jwt`, `api-key`, `username` — so a Stream's transport claim reaches the
gate, and a refused attempt is audited with the claim, its layer and how it
was established (ADR-0013 clause 1). What remains of the first part:
`accept.party` — the Parties themselves are configuration since 2026-10-13,
`[[parties]]` (ADR-0028, amendment 2026-10-13) — the `location` policy, an
authenticator the configuration sets up with its credential store, and a
receiving transport that terminates TLS so `mutual-tls` has a peer
certificate to verify. A message identity — an X12 `ISA06` — reaches the
gate only after transport authentication passes and a contract or the
`message` identifier is configured, so the service cannot show one yet; the
runtime's tests do (`arrival.rs`).

*Repaired 2026-10-19: the service receives from a configured Party.*
`accept.party` is read (`configure::Accept`), each name a `[[parties]]`
Party, and a name none declares is a problem the binding reports; a
verified identity resolves to the Party holding it (the runtime's
`Parties`; ADR-0019, amendment 2026-11-06), and a Location naming Parties
refuses at authentication one resolving to another or to none
(`Refusal::NoParty`, new; clause 1 of ADR-0019, amendment 2026-10-19). The
`location` policy is set up from the Receive Locations a node starts
(`Linked::receive_policies`) and admits at each what its `accept` takes.
`xmip-service` links `identify/certificate`, `authenticate/mutual-tls` and
`authorize/location`, and its tcp terminates TLS where a Receive Location
says `tls = true`: the node's `[provision.receive]` certificate, read from
the operator's files as it starts, presented, and a client's verified
against the anchors given there before a byte of content is read
(`transport::Guard`, `tls::peer`; ADR-0033, amendment 2026-10-19). Proved in
the assembled service by `.src/test/service/accepted.rs`: a configured
Party's Stream received over TLS with `mutual-tls`, another Party's refused
at authentication and audited with its claim, a stranger's certificate
refused in the handshake; and in each module changed.

*Repaired 2026-10-20: one node carries a file in to a file out.* The
owner's rulings of 2026-10-19, each built and recorded:

- *The `location` policy also admits each Send Location the node starts,
  as it admits Receive Locations* — set up from every Location the node
  starts (`Linked::location_policies`, `linked::Started`; ADR-0050 and
  ADR-0068, amendments 2026-10-20), so a Message routed onward is sent.
- *Each `[[parties]]` entry gets an `id` key holding a UUIDv7 written once
  with the Party* — `configure::PartyConfiguration::id`, minted by
  `PartyConfiguration::new` and by the designer's `AddEntry`; a Party
  without one is refused in words; `configure::party::id`, the place, is
  deleted (ADR-0019, amendment 2026-10-20).
- *Identities state their mechanism and purpose* — `{ mechanism, purpose,
  value }`, `purpose` `receive` or `send`; a verified identity resolves by
  the mechanism that verified it, for `receive` (the same amendment).
- *A file Send Location's address names a directory*, each Message written
  under the name it was received under, `file.name` in its context
  (`context::property::FILE_NAME`, kept by the runtime at arrival); the
  `out/out` of a relative address is gone; the atomic write and the
  node-named temporary file are kept (ADR-0024, amendment 2026-10-20).
- *A drop folder's implied identity is linked into the service and chosen
  by configuration* — `xmip-core-authenticate`'s `Circumstance`, in every
  build (`authenticate` is a required feature of `xmip-service`), taken
  where a Receive Location's `accept.mechanism` names `circumstance`
  (ADR-0019, amendment 2026-10-20).

Beside them: the TLS handshake a Receive Location terminates is read under
its own bound, `[tuning] receive_handshake`, apart from the Location's
wait, and the service test is back to the Location's tenth of a second,
passing at `RUST_TEST_THREADS=4` across six runs (ADR-0033, amendment
2026-10-20); and every one-machine example site declares `storage`
(ADR-0056 and ADR-0015, the amendments of 2026-10-20). Proved in the
assembled service by `.src/test/measured/carried.rs`: one node, roles
executing and storage, a file Receive Location accepting by circumstance,
the Loopback Application's Subscription, a file Send Port; ten files
dropped one after another each arrive whole in the send directory under
their names, counted in the node's audit.

**Measured against the millisecond rule.** From the node's claim of a
dropped file to the file whole in the send directory — read, the three
gates, the Ledger's write, the route, the Journey, the send step and the
sent file — took 6.2 ms, the fastest of five, on 2026-10-20, of which the
sent file's own write, sync and rename took 2.8 ms; and a file waited 64 to
77 ms for its claim at a 50 ms poll, about 1.7 s at the default. Repaired
the same day: the drop directory tells the Location of a file the moment it
lands, a file is finished once no writer holds it, and the poll is a
recovery sweep (`[tuning] receive_sweep`; ADR-0024, amendment 2026-10-20);
a Publication is answered before its sync, its sends prepared meanwhile and
let out only once it is durable (ADR-0018, amendment 2026-10-20). After:
the claim waits 1.57 to 1.79 ms; the carry takes 3.68 to 3.87 ms, the sent
file's own work 2.06 to 2.08 ms and the Ledger's durable copy of the payload
0.98 to 1.06 ms beside it, so Xmip's own share is 0.60 to 0.83 ms, held
under a millisecond beside the machine's own wake for each of its five
hand-offs between threads by `.src/test/measured/carried.rs`, run alone in
the root's timing program, `measured` (2026-10-31).

*Counted by the node itself, 2026-11-01.* The share above was a total less
I/O timed apart, beside it, and noise decided it: alone on a quiet machine
it read 928 µs, 0, 0, 2.07 ms and 910 µs. The owner, 2026-11-01: Xmip's own
share is *the processor time its threads spent working for the Message*,
and the millisecond is measured on the optimized build (`.cargo/config.toml`
builds every crate under the estate root at opt-level 3; `rust-style.md`
section 5b). Each Message has an account (`xcore::spent`), opened as its
transport hands it over; each thread that works for it — the carrying
thread, the send thread — counts its processor time into it
(`xcore::processor_time`: `QueryThreadCycleTime` on Windows, its rate
measured once as the node starts, `CLOCK_THREAD_CPUTIME_ID` elsewhere),
except inside the payload's I/O: its Stream read from its transport, the
Ledger's appends and syncs, its send, the Message read back from the
Ledger as it is sent among it. The Storage node's writer counts each batch
on an account of its own and shares it equally among the batch's writes
(`persist::storage::Durable::worked`). The node keeps the fastest of five
(`xcore::fastest`) as `Outcomes::own_share` and says it as its stop
record's `own_share_ns`; both `carried.rs` and the runtime's loopback node
test hold it under a millisecond, with no allowance for a wake, since a
thread waiting runs nothing, and print the time end to end beside it. The
waits for a storage device to sync among that I/O are the disk's time
(ADR-0018, amendment 2026-11-09): counted through `xcore::spent::on_sync`,
the Ledger's shared like the writer's work (`Durable::synced`), kept as
`Outcomes::disk_sync`, said as the stop record's `disk_sync_ns` and
printed beside the share, never held to it.
Two things are not counted: the scheduler's and an interrupt's time the
operating system charges to a thread it wakes, a few microseconds at a
time, and whatever a transport does before it hands a Message over — its
listing, its claim, its accept.

On the way, the Storage node's writer was found to wait on nothing — no
timer, no gather window, no lock; its time is the batch's own work: about
seventeen point reads, each a keyed hash, a `RocksDB` read and an
authenticated open, the Publication's SHA-1 digest, sealing, and two index
ranges per queue that each queue's first is found again with
(`persist::storage::due::settle`). Those ranges are now read only where
they can change the first: every entry of a part is at or after where its
first was, so a first the batch wrote at or before it is the first, and a
part that held no retry still holds none — a lone Message published to an
empty queue reads no range (about 70 µs fewer). Counted so, built optimized
(2026-11-01): the runtime's loopback test 0.85, 0.93 and 0.80 ms alone and
0.56 ms beside its suite; `carried.rs` 0.89, 1.12 (over) and 0.93 ms alone
and 0.98 ms after the service's other tests. Of a loopback Message's share
about 0.26 to 0.39 ms is its part of the Storage node's batch and 0.30 to
0.43 ms the carrying and send threads. Still open: a file's share sits at
the millisecond, and what of it is Xmip's work to take off the path.

*Measured again, 2026-11-01, where the share grew under load.* `carried.rs`
read 0.89 to 1.12 ms alone and 1.98 ms in a landing. Three errors in the
measurement, each repaired:

- **The far end's telling was counted by a race.** A drop folder's
  acknowledgement — the claimed file deleted, 0.38 to 0.73 ms of the
  operating system's time on the carrying thread — runs once the
  Publication is durable, beside the send. It landed in the share only
  where the carrying thread finished before the send thread read the
  share, which a loaded machine made the rule. It is the transport's I/O
  with its far end, as its Stream's read is, and is timed apart now
  (`receiving::telling`).
- **The Stream's closing was counted.** The transport's file let go of after
  its last read, 40 to 60 µs, is part of that read's I/O
  (`xcore::spent::ReadOnIo`, which closes inside `on_io`).
- **The rate was read low.** A thread's cycles against the clock, the most of
  five spins of a millisecond, read up to 0.8 % low under a parallel build
  and 0.2 % low idle — a thread's cycles leave out its preemptions and the
  interrupts it took — and every duration read at it was that much too
  long. On x86-64 a thread's cycles are the time-stamp counter's
  (`QueryThreadCycleTime` against `RDTSC` over a 5 ms spin: 0.998), so the
  rate is that counter against the clock, the median of five, which
  neither moves (`xcore::processor_time`).

Not an error, and not taken out: the same work runs longer under load. A
fixed piece of work measured 393 µs on an idle machine, 560 to 720 µs under
a parallel build, and 615 to 642 µs on the same machine an hour later with
only a browser beside it — the processor's clock falls as its cores are busy
or it is hot, another thread shares the core, and a system call costs more
(`QueryThreadCycleTime` itself 0.86 µs beside the browser, 2.1 to 3.8 µs
under a build).

Work taken off the path, each measured by phase on the threads before it
was changed: a Stream's first chunk is read into eight kilobytes of room,
not grown from thirty-two bytes nor a whole chunk set aside (a 64 KiB block of
the operating system's heap cost 3.6 to 10 µs to take and give back, eight
kilobytes 0.2 µs); the Storage node's writer reads each record once a batch
(`persist::storage::commit::Batch::before`: three of a Publication's sixteen
reads were the same record read again to lay out its columns and to find
its queue's first); a record found is opened without first spelling the
words a refusal of it would say; a sealed value is sealed after its layout
byte in one allocation (`secret::DataKey::seal_after`); SHA-1 reads each
whole block where the message is, never copying it to pad it; and an audit
record's TOML quotes each value where it is written (`codec::toml::quote_into`).

Measured after, built optimized, each run beside the fixed work above as
the machine's speed then: alone 0.84, 0.42, 0.77, 0.36 and 0.43 ms (the
fixed work 1249, 509, 441, 397 and 384 µs); while the runtime's suite runs
its tests 0.73, 0.49 and 0.52 ms; while it compiles 1.25, 0.99 and 1.08 ms
(the fixed work 807 to 1285 µs). Built without debug assertions and
overflow checks, alone, 0.34 to 0.64 ms: no difference the machine's own
spread lets be seen. Still open: under a parallel build the share is over
the millisecond in two runs of three, because the work itself runs two to
three times longer there. What would take off more is the owner's to
decide: a Publication writes some fourteen sealed records and reads
thirteen (about 10 to 20 µs each, a keyed hash, a `RocksDB` read and an
authenticated open), and the operating system's heap costs 0.1 to 0.4 µs
for each of the path's several hundred allocations, where a faster
allocator is another external party.

*Taken off again, 2026-11-01: the Storage batch on the caller's thread.*
`carried.rs` read 1.15 ms alone on a machine hot from 20 minutes of builds.
Measured by phase, a lone Message's Publication batch, about half its
share, ran three to five times slower than the same work on a thread that
had just run: each write woke the writer's own thread on a processor whose
caches had gone cold. Now no thread of its own decides a batch. The caller
that finds none being decided leads it on its own thread, and the writes
that arrive meanwhile are the next batch (`persist::storage::commit::Waiting`;
ADR-0018, amendment 2026-11-01). Also taken off: the Publication is handed
over by value, never copied; SHA-1 runs its rounds without asking which
round it is in (23 to 6 µs); and `RocksDB` keeps a whole-key Bloom filter,
so a read of a record that is not there searches neither the memory table
nor a table file. After, alone: 0.44, 0.29, 0.24, 0.27 and 0.25 ms on a
quiet machine, and 0.34 to 0.48 ms with it 36 to 43 percent busy with other
programs, against 0.68 ms before on a quiet machine; the runtime's loopback
node test 0.24, 0.28 and 0.28 ms, against 0.71 to 0.87 ms. Still open: under
a parallel build the work itself
runs two to three times longer.

*Counted whole, 2026-11-15: a Message's hand-on in its own share.* Until
then the share was read once the far end had the Message, so the send
thread's work on its hand-on and its share of the Storage node's batch
that writes it — some 150 to 250 µs, measured by phase the same day — were
in no one's share. Now the send thread works for the Message until its
hand-on is answered, and Xmip Storage answers a hand-on with what its
batch worked for it (`XmipStorage::hand_on`, `Durable::worked`), counted
beside its Publication's share (ADR-0018, amendment 2026-11-15). Paid for
in the same change: the Storage node's writer keeps the records it wrote
(`persist::storage::commit::kept`, `[tuning] storage_writer_kept`), so a
hand-on reads none of the nine records its Publication wrote from the
store; a Journey or a queue's entry it replaces is laid out once over
what the batch read of it; a batch finds each place by its bytes; and the
send thread moves the Journey out and back rather than copy it. Held
under the millisecond on a quiet machine, as before: the owner's run
before the landing.

*Cut at its sources, 2026-11-17.* `carried.rs` held a file's own share at
520 to 590 µs at full clock and went over the millisecond as the laptop's
clock fell toward its base. Measured by phase, the Storage node's writer
was about half the share and the operating system's heap a fifth to a
quarter of it, 863 allocations a file. Each cut where the work is made,
nothing written, read, sealed or synced otherwise: a sequence's head read
at its place, never a range of the queue's index; the writer's maps keyed
by places kept inline; an index entry's key written once; a queue's due
places settled from each entry's standing; a record written in the room
its form says; a TOML string escaped by runs; a thread's processor time
read once at a change of account (ADR-0018, amendment 2026-11-17). After:
577 allocations a file, the share 15 to 28 % less on a shared machine.
Still open: the aim of 350 µs at full clock; what remains is the writer's
sealing and laying out of each record, each batch's wake of the sync
thread, and the receiving thread's digest and wakes. A faster allocator is
not adopted: the owner's decision, 2026-11-17.

*Repaired again 2026-10-20, under load.* The runtime's loopback node test
(`running.rs`, `a_node_carries_every_message_…`) went 0.8 to 1.2 ms over
its load alone and up to 2.8 ms beside the rest of the suite: each
Message's Stream chunk, written unsynced, waited out the previous
Message's Journey hand-on sync, since on Windows a write to the
write-ahead log's file waits while another thread flushes it. `RocksDB`
now writes its log at a sync alone (`manual_wal_flush`), a write not yet
synced going with its process; beside four processor-bound jobs the
Message took 0.23 ms less to 0.02 ms more than its load in six runs. The
same day a stop's one wake connection, lost with the machine's ports in
use, held the library tests 41 minutes; every listener's stop now knocks
until its accept has heard (`net::accepting`; ADR-0018, amendment
2026-10-20, *one kept from its processor*).

*Repaired 2026-10-21, run after run.* The machine ran out of ports after
many runs: one run of the runtime's library tests left 1,259 connections
waiting to close, every one a raw TCP Stream's sender, which closes first
since the connection frames the Stream. *Repaired again the same day, as
the owner ruled:* a tcp arrival closes normally again, the reset drafted
for it deleted; the runtime's eight senders carry their Messages over HTTP
on kept connections, the Xmip technologies whose protocol carries many
Messages on one connection keep theirs at both ends, and a connection
freed while a receive waits is waited on at once (`serving::Freed`). A run
of the runtime suite leaves 522 to 526 waiting to close where it left
1,306 (ADR-0018, amendment 2026-10-21); the loopback node test, still on
raw TCP, leaves 480 of them. A test process now holds its block of ports
(`net::fixture`), so
two test programs never share one, the plane test's race; a passed local
deadline cancels until its call has ended (`plane::deadline`), and the
local-endpoint tests join their stand-in's accept by knocking, two hangs
beside eight jobs. The loopback node's Message is held back by Xmip's own
processor time on the path, not its hand-offs: a plain wake beside it took
17 to 19 µs at the median, the path some 0.5 ms of processor time more
than its load in the test build. Beside four jobs it passed five runs in
five, 0.16 to 0.92 ms over its load; beside eight, six in ten (ADR-0018,
amendment 2026-10-21).

*Repaired again 2026-10-21, where the processor time went.* Sampled thread
by thread, the Storage node's writer took about 40 percent of the node
test's processor time: two batches a Message, its Publication and its
Journey's hand-on, each deciding (the due places half of it), sealing and
writing, and syncing. The test build was not the cause — built whole at
`opt-level = 3` a Message took 2.96 ms of processor time against 3.1 to 3.5
— so no profile changed. The defect was a wait: the writer synced each
batch before taking the next, so a Message's Publication waited out the
previous Message's hand-on sync, answered in 1.2 ms back to back against
0.53 ms apart. The sync is a thread of its own now, one sync for every
batch written meanwhile (`persist::storage::commit::Syncer`), and a data
key sets its cipher and keyed hash up once (`secret::DataKey`), where it
did so some sixty times a Message (ADR-0018, amendment 2026-10-21). The
node test beside four jobs and the suite, five runs: 0.47 ms less to 0.32
ms more than its load; beside eight, five runs in five, 0.52 ms less to
0.23 ms more. And the file-drop test's claim, 14 ms once beside a build:
on Windows a dropped file's turn is now the file held open, one open where
a turn file took four changes to the directory and an open more (ADR-0024,
amendment 2026-10-21); the claim takes 1.60 to 1.99 ms beside four jobs,
1.90 to 2.72 ms beside eight, from about 3 ms idle and 5 ms beside jobs and
a busy disk before.

What remains of it, the owner's to decide:

- **The path's processor time.** The writer's own work stands: about
  0.25 ms deciding and 0.24 ms sealing and writing per batch, two batches a
  Message, a fifth of it the heap; the due places found again
  (`due::settle`) are the largest single part. The test process still
  spends 2.8 to 2.9 times its load's processor time on a Message. Over
  kept HTTP connections, its load down to what the path's two requests
  cost, the loopback node's receive cycle took 1.0 to 1.3 ms over its load
  in three runs in four, the Publication's write through the writer 0.65 to
  1.1 ms of it (2026-10-21), so that test stays on raw TCP and its 480
  connections a run (ADR-0018, amendment 2026-10-21). On Linux, in the
  AlmaLinux guest, the node test fails by about 4 ms; the eight senders,
  over HTTP now, and the deadline test, with `/run/xmip` made, pass — and
  since 2026-11-15 the deadline test passes there as the user, without
  root, the run naming `XMIP_RUNTIME_DIRECTORY=$XDG_RUNTIME_DIR/xmip`
  (ADR-0014, amendment 2026-11-15).
- **Seen under load the same day, not this problem's** — and repaired on
  2026-10-21, both of the plane's: a surface connected to the local
  endpoint twice through the pipe library, which the runtime no longer
  uses (ADR-0014, amendment 2026-10-21). The named pipe transport
  (`xmip-core-transport-named-pipe`) accepted and read through that
  library too; closed the same day: the runtime's calls moved down to
  `net::pipe`, which the runtime's local endpoint and the transport both
  make their pipes through, one client one connection and an accept
  returning only with a client, on Windows and as a FIFO on Unix, and
  `interprocess` is deleted from the estate (ADR-0014, amendment
  2026-10-21, *the named pipe is placed once*). Beside four or
  eight jobs, `plane`'s
  `a_connection_on_this_machine_is_proven_and_answered_within_the_millisecond`
  took 1.24 to 1.60 ms of processor time and failed one or two runs in five
  beside four, four in five beside eight (problem 35's); the library's
  `a_caller_lends_its_account_for_identification_alone` read nothing from
  its client three times in some twenty runs beside four; and the paced
  fan-out read 277 and
  304 chunks for 132 twice in 23 runs of the Ledger tests beside four
  (none in eight runs before the sync's thread, at most 221).

- **Decided by the owner, 2026-10-21:** the Ledger's disk sync counts as
  load for the millisecond rule, as `carried.rs` counts it; the bounded
  fan-out wait (ADR-0018, amendment 2026-10-20, *one kept from its
  processor*); unsynced writes are lost with the process; the defaults —
  `[tuning] receive_sweep` 1 s, five kept chunks per other departure. Not
  decided, still drafted: the Storage node's sync on a thread of its own,
  and on Windows a dropped file's claim held open (ADR-0018 and ADR-0024,
  amendments 2026-10-21).
- **Linux and macOS take a file at the second listing**, at the next change
  or the sweep, since the system does not say whether a writer holds it;
  the watch hears a close after writing there, and telling it by name
  would let the claim take that file at once.

What remains of the first part:

- **The secrets a Location presents are kept, repaired 2026-10-29.** A
  Location names its proof with `secret = "<name>"` and the secret is kept
  in the Administration Database's own `secret` table, its value sealed by
  Xmip whatever store keeps it, read as the Location connects, set with
  `Set-XmipSecret` and never read back out (ADR-0019, ADR-0015, ADR-0063,
  ADR-0064 and ADR-0014, amendments 2026-10-29); SFTP presents a password
  or a key, FTP, FTPS, HTTP and HTTPS a password, IMAP and MQTT a password
  with the Location's user (ADR-0019, amendment 2026-11-10), AMQP,
  RabbitMQ, ActiveMQ and POP3 a password with the Location's user, and SMB
  the NTLMv2 response its password makes, computed once in
  `xmip-core-library-ntlm` (ADR-0019, amendment 2026-11-25), the four AWS
  technologies a secret access key with the Location's `access_key_id`,
  Azure Blob an account key, Event Grid a topic key, Event Hubs and Service
  Bus a shared access policy's key with its `key_name`, and Google Cloud
  Storage and Pub/Sub a bearer token (ADR-0015, amendment 2026-11-25), and
  SQL Server, PostgreSQL, MySQL, MariaDB, Oracle Database and IBM DB2 the
  login's password. Built in pieces by the owner's order of 2026-10-29, the command
  line's `xmip secret` with them, and the GUI's Secrets page and the VS Code
  extension's `secret` on 2026-10-30 (ADR-0014, amendment 2026-10-30): the
  extension reaches no node, so it suggests the key and not a node's secret
  names. Not built: a `certificate`
  secret presented by any technology (a client certificate over HTTPS or
  FTPS); SMB's message signing, so a server that requires it, as Windows
  11 24H2 and Windows Server 2025 do by default, refuses the session; and
  one key the Storage nodes in
  front of one database server share, so a value one seals another opens:
  each seals under its own administration data key today, and no server
  backend is built (ADR-0063, amendment 2026-10-29). An authenticator a store of verifiers
  sets up on receive (`password`, `basic`, `digest`, `scram`, against
  `authenticate::store`; `api-key` and `bearer` against
  `authenticate::secret`) is still not linked, so a Location accepting one
  is refused as the node starts. What the owner agreed on 2026-10-28 and is
  not built: a probe asking the far end which proof it takes; Xmip issuing
  a key pair or a client certificate from the cluster's authority, `accept`
  defaulting from the Party's identity (step 4); and a hand-out per Receive
  Location telling a Party the address to use and how to trust Xmip, on
  every surface (step 5).
- **Decided by the owner, 2026-10-21:** the `location` policy admits
  whoever the Location's mechanisms authenticated, at a Receive and at a
  Send Location; a TLS handshake read waits five seconds by default; a
  drop folder's circumstance value stays the whole file path — the folder
  was considered and declined (ADR-0019, amendment 2026-10-21); a Message
  without `file.name` is named from a pattern configured on the file Send
  Location, falling back to the Message's identifier — built the same day,
  the Location's `name` setting, `{message}` in it the identifier (ADR-0024,
  amendment 2026-10-21). Still drafted: the certificate a TLS handshake
  verified is the first claim the first gate takes, and the circumstance's
  verifier lives in the authenticate capability, not a repository of its
  own (ADR-0050, amendment 2026-10-20).
- **Not reported or not published:** the peer's chain (`tls.peer.chain`),
  so `certificate` over a terminated handshake has nothing to walk; a
  failed handshake, which no audit records; which Parties a Location takes,
  which the node's publication and the Topology do not show (one Party per
  node and side, `TX-Party n` and `RX-Party n`); renewal of the `receive`
  certificate while a node runs (problem 27).

The second part, a Storage node in the service: a node declaring the
`storage` role is its own embedded Storage node in the assembled service
(ADR-0056, amendment 2026-10-20) — RocksDB and SQLite under its data
directory, sealed under the key store `[store]` names (`embedded-storage`,
assembled) — and since 2026-10-22 it serves the others at `[storage]
listen`, and a node whose `[storage] nodes` lists Storage nodes reaches them
with the identity `[storage]` names (`storage-nodes` and `storage-standby`,
assembled; ADR-0056, amendment 2026-10-22). The third part, the first
database server client, is not built: each data domain's table is read and
checked, and a node naming a server is refused as it starts
(`database-server`, decided).

## 36. A green root CI run is not evidence for the composed estate

**At GA:** after GA. A moving user never runs Xmip's root CI or its landing
tool, so the evidence each landing publishes is the estate's own record.

Raised by the outside review of 2026-10-08. The root workflow
(`.github/workflows/rust.yml`) resolved the dependencies from the branches
ADR-0005 tracked, not the module revisions the root pins; since 2026-11-28
it builds each estate crate by path from the submodules it checks out, the
revisions the root pins (ADR-0005, amendment 2026-11-28). The .NET
operator surfaces' workflows (`module/foundation/abi/.github/workflows/verify.yml`)
run only by hand. A green root run therefore does not show that Desktop,
Web, CLI and PowerShell work together at the estate's recorded revisions;
`xgit` verifies that locally before it pushes, and leaves no record of it.
The review asks that each landing publish an identifiable verification
result beside root CI: the revisions it resolved and the surface checks it
ran.

## 37. A configuration has no revision a node accepts or runs

**At GA:** after GA. A node already says which signed revision it runs and why
it refused another; the saved revision shown beside it on every surface can
follow the delivery of slices.

Raised by the outside review of 2026-10-12. Repaired the same day: a
save's write and its slices' delivery are one step under the cluster
file's lock, a delivery whose cluster text a newer save replaced delivers
nothing, and every slice is written through a file of its own and renamed
into place. What remains is a design question, the owner's: no
configuration carries a revision, so no surface can say which revision is
saved, which each node accepted, and which is running, and saved,
delivered and applied are told apart only in each screen's own words
(*takes effect when the node starts again*). The review asks for an
immutable revision carried from save through validation, slicing,
delivery and the node's acceptance (problem 31's push), a node refusing
one older than it holds, and the four surfaces answering the same four
questions: saved, accepted, running, and what resolves the failure.

## 38. Admission bounds Journeys, not bytes

**At GA:** after GA. Messages larger than memory stream, take the large lane or
are refused in words at a node's ceiling; what is left trims memory peaks and
wording and loses nothing.

Raised by the outside review of 2026-10-12. The send pool admits a bounded
number of Journeys, and each reads its Message whole before its transport
sends it, since `Transport::send` takes a byte slice
(`transport/.src/protocol.rs`), so resident memory grows with the sizes
of what is in flight. The audit file reader kept every record it had read
(repaired for audit 2026-10-16, below); problem 34's backlog, which grew with the
failures, is kept by Xmip Storage since 2026-10-16, the node holding a
bounded window of it. Needed: a send that streams through the transport capability,
taking the Message a chunk at a time as `runtime-model.md` section 10
already allows; a byte budget beside the pool's count; audit queries read
a page at a time from Storage.

Widened by the performance review of 2026-10-12. A fan-out's departures
each read the same Stream whole. Receive takes every arrival a transport's
`receive` returns before it waits for room (`receiving.rs`), and the file
transport claims a whole directory listing at once, so what waits in memory
grows with the batch; excess should stay at its durable source. Each
Receive Location has a pool of its own, at most twice the hardware threads
by default, so a node of many Locations has no ceiling of its own: needed
is a node-wide execution and memory budget beside each Location's
isolation. The audit file reader filtered, grouped and sorted the whole
history it kept for every query, whatever page it returned, and the
keeper's inbox was unbounded.

Repaired for audit 2026-10-16. The reader keeps no record: `audit_store::ask`
keeps an index of each audit file (`audit_index`) — blocks of 64 records by
their bytes, each with its earliest and latest time and its count of each
kind, a kind being what a query asks by but time and identifier — extended
by what was appended since. The counts, groups and actions come from it;
the page from the few blocks it can be in, walked from the page's own end
and stopped where the page is found, read from the file and kept parsed
while they fit (`audit_cache`). What a process keeps of its audit is
bounded in bytes by `audit_store::BUDGET`, 16 MiB, half the indexes, half
the blocks read lately: an index over its half merges its older blocks, so
the newest stay short. A surface reads no node's configuration, so the
budget is a constant, not `[tuning]`. A verification and a page sorted by
the summary read the file through a piece at a time, holding the page
(`audit_scan`). The keeper's inbox holds at most 4,096 hand-overs and, full,
makes the writer wait: an audit record is evidence and is never dropped or
sent to the operating system's log for being late (ADR-0062 clause 3,
ADR-0070 clause 5; ADR-0062, amendment 2026-10-16). The pages are those a
whole read gives, held equal over every column, order, filter and time
window, and a page took 3.1 ms over 2,048 records and 3.5 ms over 204,800
on a machine at 96% load (`audit_store`'s tests). What remains: a deep
page into an old history reads a merged block, longer the longer the
history; a page sorted by the summary and a verification read the whole
file; a query naming a time counts the blocks within it; looking up a
record that is not there reads every block; and audit is read from the
program's file, not yet from Xmip Storage, where ADR-0062's amendment of
2026-10-01 puts it.

Repaired for sending and receiving 2026-10-19 (`runtime-model.md` sections
3, 5 and 10, corrected 2026-10-19; ADR-0018, ADR-0024 and ADR-0057,
amendments 2026-10-19; ADR-0031's `[tuning]` list).

- **A send streams through the transport capability.** `Transport::send`
  and `send_keyed` took a byte slice and are gone from what a technology
  implements: it implements `send_from`, handed an `Outgoing`
  (`transport/.src/outgoing.rs`) — the Message read from the Ledger a chunk
  at a time, its length known before its first byte, opened from its start
  by every read so a kept session's resend reads it again, held to its
  length, and its key — written once in the capability with what every
  technology needs of it: `write_to`, `pieces` in requests of a protocol's
  own size, `gather`, and `checked`, which keeps a send whose claim was lost
  while a large Message was read from starting. `send(target, bytes)` is
  `send_from` over bytes in memory, for a test or a tool. Every technology
  says whether it streams or gathers, and why (`Transport::sending`, no
  default). Ten stream: file, TCP, a Unix domain socket, a named pipe, MLLP,
  WebSocket, FTP, SFTP, SMB and NFS (eighteen since 2026-12-02, below).
  The rest gather, most because their
  protocol needs the whole body first — a datagram, a frame, a record with
  its CRC, a signed or encrypted message, an INSERT's literal.
- **A byte budget beside the Send pool's count.** A send holds what its
  transport holds of the Message from the node's byte budget for sends
  (`runtime`'s `budget`, `[tuning] send_chunks_per_thread`), waiting for
  room before the transport's I/O: the whole Message where its transport
  gathers, six chunks of reading where it streams, as measured.
- **A fan-out's departures share their reads.** The departures of one
  Stream in flight on a node take each chunk from one read of it, lent,
  while they keep up (`runtime`'s `stream_share`, over
  `persist::storage::ChunkReader::shared_from` and `next_chunk`); one
  further behind reads on from Xmip Storage itself. *Repaired 2026-10-20* (the owner: *a departure that falls
  behind starts reading at the chunk it reached, catches up from Storage
  over only the chunks it missed, and rejoins the shared read; never from
  chunk 0 or the whole Stream*): the read kept two chunks, less than a
  millisecond of a far end's pace, and one behind read the Stream again
  from its first chunk and never came back, so on a loaded machine four
  paced departures read 264 or 528 chunks for 132. It now keeps one chunk
  for a departure alone and five for each other
  (`stream_share::KEPT_PER_READER`, the room each one's own read would
  have held), one behind reads from the chunk it reached
  (`ChunkReader::shared_from`) and rejoins once among the kept chunks;
  under the full runtime suite in parallel the same test read 132 to 176
  (ADR-0018, amendment 2026-10-20). *Repaired again 2026-10-20*: on the
  landing it read 425, since departures paced alike never close a gap a
  stall opened, and one behind came back only where the kept chunks came
  back to it. Now one about to be left behind holds the one ahead back for
  as long as it keeps taking, what is kept counted in chunks, and one that
  took nothing for `[tuning] stream_stall` is left behind, so a stalled
  Send Port holds the others back for that, once (ADR-0018, amendment
  2026-10-27); and
  one behind reads from a read of its Stream that reaches its place, or one
  of its own the next behind shares, the reads coming together as their
  places meet. Under the full suite in parallel beside four
  processor-bound jobs, six runs, it read 132 to 196 (ADR-0018, amendment
  2026-10-20, *one kept from its processor*). Left, the owner's: whether a
  bounded hold-back is the bulkhead he wants.
- **Receive takes no more than it has room for.** A receive asks its
  transport for at most as many arrivals as its Location's pool has threads
  free and the node has places (`Transport::receive_up_to`); the rest stay
  at the far end. The file family claims no more of a listing than that,
  the rest left as dropped for the next listing (`claim::Claiming::take`);
  an object store's listing, a SQL query's rows, a kept subscription, SMB,
  NFS, WebDAV, IMAP and POP3 listings, Kinesis, SQS, Pub/Sub, Service Bus,
  Kafka, Redpanda, Redis Streams and JetStream hand over no more.
- **A node-wide execution and memory budget.** Beside each Receive
  Location's own pool the node bounds the arrivals it carries at once
  across all its Locations (`node_receive_threads_per_hardware_thread`)
  and the bytes those carries hold (`receive_chunks_per_thread`), every one
  a default only in `[tuning]`, the defaults the assistant's drafting.

Measured (`runtime`'s `tests/ledger/send_streamed.rs` and `roomed.rs`, what
the test program allocated counted): a 64 MiB Message carried in and sent
to four Send Ports held 1.1 MB at most; four departures at a far end's pace
read an 8 MiB Stream's 132 chunks 132 times; sends that gather a Message as
large as the byte budget went one after the other; two Locations of 32
threads on a node of 16 places never had more than 16 arrivals taken and
untold at once; 32 Streams of 4 MiB, 128 MiB whole, held 2.3 MB at most
under a receive byte budget of 4.1 MB.

Repaired for the technologies that could stream 2026-12-02 (the owner,
2026-12-02: *Yes, go ahead*, and *I thought we solved larger messages than
available memory. Streams, read in chunks and storage*; ADR-0018,
amendment 2026-12-02; `runtime-model.md` section 10, widened). Until then
the HTTP ones gathered, because the HTTP client (`net::http`) wrote a
request whole, its length counted from it; SMTP, to dot-stuff its `DATA`
whole; Bluetooth, which wrote a Stream's UIH frames once it was gathered.
Each now streams its send through `transport::Outgoing` and says
`Streamed` in its `sending`, so the byte budget charges it six chunks, not
the Message (`departure.rs` reads `sending` for the charge, unchanged):

- **`net::http` writes a body as it is read.** A request is framed by its
  body's length before its first byte, and the body written on from what
  it is read from (`net::http::Streamed`, held to its length): on HTTP/1.1
  (`exchange_kept`) and in HTTP/2's `DATA` as the windows allow
  (`http2::Client::send_from`), each piece released as it is written. A
  body in memory is the same path over its bytes. The http technology's
  `endpoint::Connections::exchange_from` sends an `endpoint::Body` — a
  `transport::Outgoing`, read from its start by every attempt — over it,
  and http, WebDAV, Azure Blob (Shared Key signs the length, not the
  bytes: `Signer::sign_sized`), Google Cloud Storage, S3 and MSMQ (the
  SRMP envelope before the attachment and the closing delimiter after it,
  `codec::mime::leading` and `closing`) stream.
- **S3 reads its Message twice.** Signature Version 4 signs the payload's
  SHA-256 before the request goes: the Message is read from Xmip Storage
  once to hash it (`aws::sigv4::payload_hash`, over `codec::digest::Sha256`
  written as a sink) and once as it is sent (`Signer::sign_hashed`),
  never held.
- **SMTP stuffs as it reads.** `transport::stuffed::Stuffing` dot-stuffs a
  piece at a time, a line straddling two pieces carried across them, and
  `stuff` is the same writer over bytes in memory. A Message that could not
  be read whole cuts its session off before the terminator, so the relay
  keeps nothing of it and reads no `QUIT` as part of it.
- **Bluetooth frames as it reads.** Each UIH frame carries the next N1
  bytes as the Stream is read (`Outgoing::pieces`); a Stream that could not
  be read whole leaves its data link undisconnected, and nothing is taken.

Proved in each technology's `tests/bounded.rs`, a program of one test, what
the process allocated counted (`xcore::held`), its Message made as it is
read (`transport::made`) and its far end in the process digesting what
arrives as it comes (`http::fixture::drained`): on pluto a 16 MiB Message
held 25.8 KB to 32.9 KB at most through http, WebDAV, Azure Blob, Google
Cloud Storage, S3 and SMTP, and 0.9 KB through Bluetooth, MSMQ's four
mebibytes 28.5 KB (ADR-0018, amendment 2026-12-02). Still gathering, each saying why
in its `sending`: AS2, AS4 and Peppol, whose message is signed — and AS2's
encrypted — whole; and the messaging services over HTTP — Kinesis, SNS,
SQS, Event Grid, Event Hubs, Service Bus and Pub/Sub — whose body travels
inside an envelope the service bounds, at ten mebibytes at most
(Pub/Sub's) and a mebibyte or less for the rest.

What remains:

- **A message signed or encrypted whole is gathered.** AS2, AS4 and
  Peppol hold the whole Message while they sign, encrypt and send it, and
  the runtime's byte budget charges them all of it: streaming them is
  S/MIME's and WS-Security's signature and encryption over a stream, which
  Xmip does not compute (decided 2026-12-02: a technology that signs or
  encrypts the whole message keeps gathering where streaming it would mean
  writing a signature over a stream).
- **Two gather before they refuse a Message over their ceiling.**
  Pub/Sub (`google-pub-sub/src/lib.rs`, `send_from`) and Service Bus
  (`azure-service-bus/src/lib.rs`, `send_from` and `send_under`) gather
  the Message and only then hold it to the service's ceiling, where
  Kinesis, SNS, SQS, Event Grid and Event Hubs refuse by its length before
  it is read; found 2026-12-02, not built.
- **Departures started apart read apart.** Four departures of a 64 MiB
  Message to far ends faster than Xmip Storage's read took 4,184 chunk
  reads for 1,045 chunks: a departure more than two chunks behind reads on
  by itself. Holding a fan-out's departures together would make one read
  of each chunk certain and would couple their far ends' pace, which the
  bulkhead forbids today; that is the owner's to decide.
- **A carry holds seven chunks, not two.** A carry of a 64 MiB Stream held
  seven chunks at most where section 3 designs for two, the chunk written
  and the one read ahead: Xmip Storage encodes and seals each chunk written
  in copies of its own. The budget counts what was measured, eight; the
  copies are not removed.
- **Some receives still take what they are handed.** A query's rows are
  all read before the bound is applied (the query itself is not bounded);
  a Kafka or Redpanda fetch brings more records than are taken, read again
  later; a technology that hands over a whole message holds it before its
  carry, bounded by the room it was asked for, not by bytes; and a
  connection whose far end let go of what it sent — COTP, SECS/GEM, syslog
  over TCP — is taken whole.
- **The C ABI's transport table** has no place for `sending` or for a
  receive's bound (ADR-0057, amendment 2026-10-19).
- **A budget is no ceiling for one Message over it, nor for what is
  parsed** (a review of the estate, 2026-11-22, its finding 7, confirmed in
  the source). A charge above the budget's most was held as the most, alone
  (`budget::Budget::hold`), so a large Message took more than the budget
  said; and a bound JSON Schema's validation loads the whole Stream and
  parses it into a document beside it (the `json-schema` contract
  capability), as other validators and path languages keep whole
  documents. *Repaired 2026-12-02* (the owner, 2026-12-02: *I thought we
  solved larger messages than available memory. Streams, read in chunks
  and storage*; *Yes, go ahead*; `runtime-model.md` section 3, *Nothing
  above the ceiling is held whole*; ADR-0018, amendment 2026-12-02): what a
  Message over the allowance meets is a refusal in words. A step that must
  hold a Message whole takes it only up to the node's ceiling, `[tuning]
  whole_chunks`, by default the smaller of its byte budgets
  (`budget::Ceiling`). At a Receive Location the kept Stream is read whole
  to its ceiling and no further (`ReceiveGate::ceiling`,
  `stream::Stream::whole_within`), so the first step asking for more is
  refused, and the arrival with it, before its sender is told, audited as a
  refusal; a send whose transport gathers fails in words for good, its
  Journey Failed for Retry or Dismiss (`NodeBudget::hold_send`); and
  `Budget::hold` refuses a charge above the ceiling it answers to, holding
  one up to it alone and whole, never counted as less
  (`tests/ledger/held_whole.rs`, `budget`'s tests). What remains:
  a Work Process's turn reads a Message from the Ledger with no ceiling, so a unit
  reading it whole holds it whole; the Messages held whole at once by
  concurrent receives are each bounded by the ceiling, not together by the
  receive budget, which holds a carry's chunks — a whole read held from it
  would wait on the carries that hold it — and that peak is not measured;
  a contract's `identify` still reads a Stream whole; and the far end of a
  refused arrival is told the content is refused, not that it is too large
  (`transport::Refusal` has no such word).

## 42. The setup packages are written and not yet built

**At GA:** required. A BizTalk user installs from Microsoft's signed setup,
while Xmip has no MSI or winget package, no macOS package, a .deb installed
nowhere and nothing signed.

The owner, 2026-10-13: *Leave it as a quest for later, but it has to be
done.* `xmip-service --install` and the portable archive are built and run on
Windows (ADR-0015, amendment 2026-10-13). What remains, each needed before a
release:

- **The Windows MSI and its winget manifest.** WiX 7 builds nothing until its
  Open Source Maintenance Fee terms are accepted — the owner's decision.
- **The Linux `.deb` and the macOS `.pkg`**: the `.rpm` is built on Linux
  and was installed on AlmaLinux 10.2 by both environment templates on
  2026-11-11, the systemd branch of `install.rs` compiled for the first time
  (ADR-0015, amendment 2026-11-11); the `.deb`, from the same definition, is
  installed nowhere yet, and the `.pkg` and the launchd branch need a macOS
  build, which waits on the owner. No Linux package is built by the CI or
  the landing, which build Windows alone.
- **Signing**: Authenticode, Apple Developer ID with notarization, Linux
  package signing, of the package and its three programs, `xmip-service`,
  the runtime library and `xmip` (ADR-0015, amendment 2026-11-19).
- **The service account** (open problem 28) and whether the starter grants
  local tools more than Observer (ADR-0014, amendment 2026-10-13).

## 45. Embedded Storage nodes have no witness, and a standby behind is copied whole

**At GA:** required. Where BizTalk's MessageBox fails over with SQL Server's
clustering, embedded Storage never promotes a standby when its primary is gone,
and a restarted primary can lose what it had not handed on.

Built 2026-10-22, drafted (ADR-0056, amendment 2026-10-22): embedded
Storage nodes are a primary and its standbys, settled among themselves.
Three things are left:

- **No witness, so no automatic failover.** The owner's design of
  2026-10-01 had *a witness holding the claim on which node is primary*,
  and IT's infrastructure calling a promote. Without one, two sides of a
  network partition could each promote a primary, so on 2026-11-08 the
  owner accepted turning automatic standby promotion off until there is a
  witness (ADR-0056, amendment 2026-11-08). One is promoted only where
  every Storage node listed answers and none is a primary; a primary that
  is gone — stopped, killed or cut off — is waited for, and the nodes that
  cannot reach it store nothing until it is back. Open: the witness or a
  quorum that lets a standby replace a gone primary without a second one
  serving beside it. Proposed: a witness of the cluster's own — any node,
  asked like a Storage node — whose word a standby needs before it is
  promoted; or the promote kept a command, with an Operator's act on every
  surface.
- **A standby behind is copied whole.** A standby that restarts after its
  primary did, or falls further behind than `[tuning] storage_kept`, is
  wiped and copied whole, every record read once over the wire; a primary
  restarting starts a history of its own, so every standby is copied whole
  then too. And a primary that comes back holds no position — it gave its
  up when promoted — so it counts as holding nothing: a standby that copied
  anything is promoted over it, and what it had not handed on is lost.
  Proposed: the primary's numbering kept in each database, so a restarted
  primary goes on and a standby takes on from where it is.
- **The loss window of a kill.** The owner accepted it on 2026-10-01; it is
  unmeasured. Proposed: a kill test that says how many writes a killed
  primary had not handed on, under load.

## 46. A delivery across nodes is 1.2 ms behind one node's in the System Tests

**At GA:** after GA. A delivery across nodes 1.2 ms behind one node's loses
nothing, where BizTalk's MessageBox is polled every 500 ms by default.

One defect by the millisecond rule, open. What is built (2026-11-12;
ADR-0018, ADR-0066, ADR-0027, ADR-0028 and ADR-0067, amendments of that
date): a node waits on its queues in Xmip Storage (`XmipStorage::
wait_queues`), and its send step, and its Work Process step, read a queue
the moment another node's Publication, hand-on, turn or Replay puts a
Journey in it, from what is due in it as the wait's answer carried it, with
no read of their own first; a Journey behind another Stream of its
sequence, and a turn its Instance did not take, wait through the same wait
on the sequence's head, the Instance as read and each key no Instance holds,
and are taken up the moment any node moves one; a Message's place, Journey
and Message are read under its claim as one request
(`XmipStorage::read_claimed`); and each sending node times every send step
by step, each Send Port's record saying the median of each step
(`send_step::Steps`). `[tuning] send_scan` and `work_scan` are only the
bound on one wait. The node-to-node sync plane (ADR-0067) is not built for
any of it. **And the claim a send scan takes is answered once readable**
(`XmipStorage::claim_ahead`; over the wire one request and two frames, wire
operation 40, answers 4 and 28), the send prepared while it syncs and its
far end letting it out only once it is durable — a technology that holds
its last step at that step, every other before its first byte — and a send
whose claim never is abandoned unseen (the owner, 2026-11-12: *Do as you
recommend*, *Go ahead*; ADR-0018, third amendment of that date).

**Where it stands.** In the System Tests, twelve rounds on C1, the median
from drop to arrival: 10.9 ms on one node, 14.8 to 19.8 ms across nodes;
like for like, one Send Port sent by L1, 14.8 ms from R1 against 10.9 ms
from L1 itself, 3.9 ms apart where it was 6.1 ms that morning (ADR-0028,
second amendment 2026-11-12, the rolls of 09:01 and 10:31). Over the wire on
its own, the runtime's timing program sends a Message another node
published 0.17 ms after one the sending node published itself (`woken.rs`;
ADR-0018, second amendment 2026-11-12).

**What is left, on the sending node, per Send Port** (the roll of 10:31):

- **The claim, 0.37 to 0.58 ms**, the readable round trip, where it was
  3.4 to 5.8 ms with its sync on the path; like for like, one Send Port sent
  by the executing node, a delivery from another node is 1.2 ms behind one
  the node received itself, where it was 3.9 ms (ADR-0028, third amendment
  2026-11-12, the record roll of 18:54). What is left of the 1.2 ms is the
  send of a Stream another node received, 1.36 ms longer than one handed in
  memory, its chunks read over the wire, below. **A technology that cannot hold its last
  step waits for the claim's sync before its first byte**, the read and the
  sequences overlapping it only: on machines of their own the System Tests'
  Send Ports are SFTP, which holds next, then FTP and FTPS, then the SQL
  family through one helper, each in a piece of its own; SFTP and FTP write
  their target in place until then, so a reader listing the far end can
  take a file half written.
- **Its place, Journey and Message, 0.28 to 0.40 ms**, one round trip,
  needed under the claim: the page that found it may be older than the
  claim (0.77 to 0.96 ms as three reads until that day); under a claim
  answered once readable it overlaps the claim's sync.
- **Its Stream's chunks over the wire**, about 0.64 ms on the one Port sent
  both ways: the send taken from its queue 10.10 ms against 9.46 ms handed
  in memory, which reads what its receive held. Not timed apart from the
  send yet.
- **The wake 0.02 to 0.05 ms and a send thread 0.03 to 0.05 ms**, under
  the rule; its sequences, 0.18 to 0.28 ms, are the same on one node.

## 47. Debatching on receive is decided, not built

**At GA:** required. A BizTalk user whose XML or flat file disassembler splits
an interchange, or a Mule user's For Each, finds no debatching a running node
does, on receive or in a Work Process.

Decided 2026-10-22 and 2026-10-27 (ADR-0031, amendments of both dates;
ADR-0066, amendment 2026-10-27): debatching runs on receive and in an Xmip
Work Process, one splitting implementation called from both, a splitting
unit of the capability `debatch`; batching runs only in a Work Process
(the owner: *It is not stream friendly.*). A debatch is all or nothing,
its records in their inbound order, each written as soon as it is
complete and routed only once every record is split and validated, each
then a Journey of its own carrying three values that keep the records
together (drafted `debatch.message`, `debatch.position`, `debatch.count`).

**Built**: a Batch (`xmip:batch`) runs from the Ledger in a node's
Work Process (`xmip-core-runtime`'s `work_step`), needing no unit; a Debatch
(`xmip:debatch`) runs from the Ledger only in tests
(`tests/ledger/work_debatch.rs`, on the fixture's `LinesUnits`), since a
node hands its Work Processes no unit (`work_step/opened.rs`, `NoUnits`)
and a Debatch there throws `no-unit` (corrected 2026-12-03, found by the
register's audit: this said both ran); the splitting placed once,
`xmip-core-runtime`'s `split`; a refused record throwing `record-refused`
with its position; the `debatch` capability, `[[debatches]]`, the
`debatch` attachment on a Receive Location or Port and their refusals
(`configure::step`).

**Open**, the receive's half: `arrival` calling `split::Splitting` after
Message creation, which needs three things not built — the Contract run on
receive, so each record is validated before any is routed; one write
routing several Messages, a Publication of many where Xmip Storage's
Publication holds one Message today; and removing the records written when
one fails, an Xmip Storage operation it does not have. And a splitting unit
loaded through the C ABI, which waits for compiled units to run (a node
gives a Work Process no unit yet, so a Debatch throws `no-unit`). Until
then a node refuses to start a Location or Port attaching a Debatch.

## 48. The surfaces' library carries no technology's declaration

**At GA:** after GA. Every transport's settings are already offered and checked
on every surface; the contracts' settings there too is editing comfort a moving
user can wait for.

Decided by the owner, 2026-10-22 (ADR-0064, amendment 2026-10-22): the
runtime library the surfaces load carries every technology's declaration —
names, settings, kinds and words, not the technologies' code — so every
Location's settings are suggested and checked on every surface. Not built:
today the library carries what a node in its process loaded, which for a
surface is nothing, so no transport, contract or setting — the file Send
Location's `name` among them — is suggested in VS Code or on the desktop.
Each declaration is a `const` in its technology's crate, beside the code.
The owner chose the way the same day, from two (the other a catalogue
generated at build time): a `declaration` feature in each technology
crate, its code and its dependencies behind the default feature, so the
declaration stays placed once. The plan, its own work after the current:

1. A test that a technology built with its declaration alone pulls in no
   heavy dependency.
2. The crates in batches, each landed in its own repository.
3. A gathering crate last, which the surfaces' runtime build links every
   declaration through, since a platform service depends on no technology
   (`architecture.toml`).

Steps 1 and 2 begun 2026-11-26 (ADR-0064, amendment 2026-11-26):
`test/Declaration.Test.ps1` holds that a technology built with its
`declaration` feature alone compiles nothing beyond its capability's own
build and other technologies' declarations, and refuses a transport or
contract without one; every transport crate, the 86 transports and the
vendor crates aws and azure, and the 20 contracts have the feature, each
declaration in `src/declaration.rs`. Step 3 built the same day: the
gathering crate `xmip-core-declaration`, linked by xmip-core-operate's node
build, gathers every transport, so the language server, the desktop and
`xmip validate` suggest and check every transport's settings. Open: the
contracts' carrying (problem 217), and whether the other capabilities'
technologies carry a declaration to the surfaces at all.

## 50. Validation and the path languages hold a Stream whole

**At GA:** after GA. Every Contract validates a Message up to the node's
ceiling, which `[tuning] whole_chunks` raises, so a moving user's sizes
validate; streaming the other formats lowers memory alone.

The standard units stream (ADR-0066, amendment 2026-10-22), and the
contract technologies Validate calls, and the path languages Promote and
Demote call, mostly do not: they read `Stream::text` or `Stream::load`, so
what one holds grows with the payload. Recorded as the owner's rule asks
(*streamed, bounded in memory*), each with its bound and why:

| Technology | Holds | Why |
| --- | --- | --- |
| `json-schema`, bare | a piece and one string | streamed since 2026-10-22: well-formedness read through `serde_json`'s reader and discarded |
| `json-schema`, bound | the document | the schema's keywords look across it (`required`, `oneOf`); a streamed evaluation is a validator of its own |
| `xml-schema`, bare | a piece, and the namespaces the open elements declare | streamed since 2026-12-02: well-formedness read through the reader streamed (`codec::xml::streamed`) by `codec::xml::well_formed`, which refuses what the tree refuses in the same words at the same byte, the namespace rules in one place for both (`codec::xml::namespaces`); a refusal placed by line and column read again from the Stream's start |
| `xml-schema`, bound, `schematron`, `wsdl` | the document, as the estate's one XML reader's tree (`codec::xml::tree`); a bound `schematron` also as `sxd-document`'s model, filled from it for the `XPath` engine (2026-11-13) | the XML Schema subset and Schematron's XPath read a tree |
| `csv` | a piece and the record that straddles it | streamed since 2026-12-02: the records read through `message::record`'s streamed walk, each placed by the line it opens on; its piece cut now reads a quote as the walk does, where every quote toggled and a quote inside a field cut a later quoted field in two |
| `fixed-width` | the text | the record walk takes a slice; `message::record`'s streamed walk is what a streamed check reads through |
| `edi-edifact`, `edi-x12`, `hl7-v2` | the text and its segments | the envelope checks count segments across the interchange; a streamed reader keeps the counts and one segment |
| `yaml`, `toml`, `avro`, `protobuf`, `fhir`, `openapi`, `asyncapi`, `graphql-schema`, `sql`, `toon`, `regex` | the text or the bytes | each parser reads a slice |
| path languages (`xpath`, `jsonpath`, `dot`, `json-pointer`, `fhirpath`, `index`, `regex`) | the form they parse, once per Message | a path reads a parsed form shared by every path of the Message; a promotion that stops early (a Content Selector's `stream-prefix`) is a reader of its own |
| `edi` and `hl7-v2` paths | the text, and one segment as a read walks it; a write the whole interchange or message | a read walks the whole text by the one segment walk (`message::segment`, 2026-11-15) through its syntax and cuts only the segment it points at, so a malformed one is refused as before (`edi` 2026-11-14, `hl7-v2` 2026-11-15); a write edits the tree it writes back |

Each holds it once however many gates read it (`Stream::load`,
`path::Content`). CSV and bare XML stream since 2026-12-02, the cheapest
first, as the owner decided that day (*Yes, go ahead*), each held in
bounded memory over a Stream of 1,200,000 records (`xmip-core-unit`'s
`tests/bounded.rs`, what the test program allocated counted). Every row
that holds the document is bounded since by the node's ceiling, not by
the payload: at a Receive Location its Stream is read whole only up to
the Location's ceiling, `[tuning] whole_chunks`, and a step asking for
more is refused in words before the sender is told (problem 38,
*Repaired 2026-12-02*; `runtime-model.md` section 3). What remains: the
other rows read their payload whole up to it; a contract's `identify`
reads it whole, CSV's and XML's too; and the order of the rest is the
owner's to decide.

## 51. A module is updated only on the end user's request, and no surface asks yet

**At GA:** after GA. An operator updates a module by saving its new version in
the configuration, much as a BizTalk or Mule user redeploys to update; an
update act on every surface can follow.

Decided by the owner, 2026-10-22 (ADR-0045, amendment 2026-10-22): *The
offline units may be updated, but on the end user's request, after a
review.* A module's version is pinned by the configuration
(`[modules.manifest.identity] version`) and nothing updates it by itself;
updating is an operator's act on every surface — showing what changes (the
version, the manifest, the dependencies, the offline declaration), taking the
end user's approval, audited (ADR-0062). Not built: no surface offers the
act, and no review is shown.

## 52. CMS and JOSE have no engine

**At GA:** required. A BizTalk user who signs or encrypts with the MIME/SMIME
Encoder outside AS2 finds no CMS engine at GA; the JOSE engine can follow.

Encryption and Signature take `format = "cms"` and `format = "jose"`
(ADR-0066, amendment 2026-10-22), and no engine implements either: a step
naming one is refused when it is opened, in words. OpenPGP's engine, `rpgp`,
is built. Neither format streams as its common forms are written — CMS in
DER needs its lengths before its content, so a streamed CMS is BER with
indefinite lengths, which `xmip-core-library-asn1` refuses; a JWS or JWE in
compact form spells its whole payload in one token — so each is a design of
its own, and the dependency (the estate's `aws-lc-rs` and asn1 reader, or a
third party's) is the owner's to choose. A key protected by a passphrase is
not opened by any engine yet: where a passphrase is kept is the secret
capability's (problem 29). Since 2026-11-16 the JWS format itself — read
compact or flattened, signed flattened, its keys over aws-lc-rs — is
`xmip-core-library-jose`'s (ADR-0050, amendment 2026-11-16), which a JOSE
engine would build on; JWE is not built.

## 53. The XSLT engine pulls in url's DNS lookup

**At GA:** required. BizTalk maps are XSLT 1.0, and no node links an XSLT
engine, so a moving BizTalk user runs none of their maps.

Stylesheet's first engine was `xrust` (XSLT 1.0, Apache-2.0), built as
`xmip-core-transform-xrust`. It depends on `url`, not optionally, and
`url`'s `Url::socket_addrs` resolves a host name through the standard
library's `ToSocketAddrs`: a name lookup over the network. The offline gate
(`test/Offline.Test.ps1`, ADR-0045, amendment 2026-10-22) admits no crate
that can reach a network, even where nothing calls it, so the engine is not
linked and Stylesheet has none: a step naming one is refused when it is
opened. The repository `xmip-core-transform-xrust` is mounted at
`module/core/capability/transform/xrust` since 2026-11-28 (the owner, that
day: *Mount the rest, they should have code*), a member of the estate's
workspace that no unit and no node build links, so the gate, which reads
only what the standard units compile, still holds. Open: an XSLT engine
whose dependencies reach no network — `xrust` without `url`, upstream or by
its fetcher taking a path, or another engine — and, for `xrust`, the XML it
reads with its own parser (problem 237).

---

## 54. Human tasks and waiting on people

**At GA:** after GA. Neither BizTalk nor Mule 4 runs human tasks itself,
BizTalk users adding SharePoint or another product, so a moving user keeps that
work outside Xmip at first.

The owner, 2026-10-22, of the Work Process's BPMN 2.0 subset: *Human tasks,
waiting for an email, text or a phone call can wait.* A BPMN `userTask` or
`manualTask` is refused in words today (`xmip-core-process-bpmn`'s
`refused.rs`; ADR-0066, amendment 2026-10-22): Xmip runs no human workflow,
and a Work Process is not one unless that workflow is represented by Xmip
configuration and runtime state (`runtime-model.md` section 22). Later: what a
task for a person is in the Ledger, who may complete it and on which surface,
and how a reply by email, text or phone reaches the waiting Instance — most
likely a Receive Location whose Messages correlate to it like any other.

Beside it, recorded the same day: **other design formats come later**, each a
technology behind `process::DesignFormat`. WS-BPEL 2.0 is one. The Open
Workflow Specification is another only where a technology for it can be built
that explicitly works offline: its catalogs, `use` resources and endpoints may
name remote documents, and such a technology resolves locally only and
refuses a remote reference at design and compile time (the owner,
2026-10-22: *We can only use standards, code and compiled units that
explicitly work offline!*).

## 55. Failures are accumulated and reported as a summary with details

**At GA:** after GA. BizTalk stops a pipeline at its first failure, so
gathering every failure of a step into one report goes beyond what a moving
user has today.

Decided by the owner, 2026-10-27 (ADR-0013, amendment 2026-10-27):
*Failures during processing (Receive, Promote, Transform, Processing,
Demote, Send) shall be accumulated. The caller shall get a summary and
detailed information of what failed. Each failure would be tedious to
handle*, and *The same goes for Prepare, summarize failures, then report
back.* So in Prepare, Receive, Promote, Transform, Processing, Demote and
Send, a stage goes on past an item that fails, gathers every failure, and
fails once. And the same day: *All failures in each stage through Xmip
shall report what, where and if possible why. Like a compiler, just
batched per stage.* Each failure says what (a code and a message), where
(the stage, the artifact, the place inside the data) and why where known;
a stage's report is a summary line, then a block per failure.

**Built**: the shape, `xcore::Outcomes`, `xcore::Succeeded`, `xcore::Failed`
and `xcore::Place` (the field names decided with the owner's leave: `stage`,
`item`, `total`, `succeeded`, `failed`; `position`, `artifact`; `code`, `message`, `stage`, `artifact`, `at`, `cause`;
`position`, `offset`, `line`, `column`, `path`), and debatching reporting
through it (`xmip-core-runtime`'s `split`: code `record-refused`, the
unit as the artifact, the record's position). A splitting unit says only
a reason today, so a record's finer place and cause wait for the unit
trait to carry them.

Also decided the same day: *Receive, stop with accumulated errors.*
*Process, stop with accumulated errors. Send, stop with accumulated errors.
Sometimes the error has to burst out, that is fine. But it is preferred to
get accumulated errors per stage.* A stage collects every error it can;
where it has any, the path stops at the end of that stage and reports
them, and no later stage runs, not even as a trial. A failure that cannot
go on may stop the stage at once, reported in the same form.

**Open**: every other stage. Which items a stage counts — a Preparation's
steps, a receive's Streams, a send's Locations — is each stage's to say.

## 56. A store capability has no module ABI section

**At GA:** after GA. A store section in the module ABI removes duplicated store
code and opens a seam for third parties; a moving user does not meet its
absence.

Decided by the owner, 2026-10-27, resolving problem 7: *Why not use the
ABI, there shall not be any duplication of code unless it is modulewise.*
A store is a capability with a section of its own in `xmip_module.h`; each
store technology — postgres, aws-s3, elasticsearch, otlp and the rest — is one
loadable module behind it, written once; audit, report, observe, retain
and archive stay five modules, each with its own policy and tables, and
each reaches its store through that section. Not built: the section, its
Rust mirror in `xmip-core-abi`, and the five moved onto it.

## 58. Resilience and exclusiveness are not pluggable

**At GA:** after GA. Xmip's own resilience and exclusiveness serve a moving
user as BizTalk's and Mule's built-in ones do; making them pluggable can
follow.

Decided by the owner, 2026-10-27, resolving problem 9: *I thought we left
exclusiveness behind us* (ADR-0024), and *There might be someone else who wants
to do better on 'resilience' and 'exclusiveness'.* Resilience and
exclusiveness — the Correlations and the claim through Xmip Storage —
become pluggable capabilities, each with a section in `xmip_module.h`, Xmip's
own the built-in default. Not built: both sections, and Xmip's own
resilience guards and Sequence behind them.

## 59. A claim no authenticator checked

**At GA:** after GA. Every claim is checked before authorization on receive, on
the operate plane and at Xmip's SSH and FTP servers; hardening against a
compromised web host goes beyond either platform.

The owner, 2026-10-29: *First you present your identity, then you get
identified. Then we look to authentication, does your identification hold
up. When authenticated we look for Authorization, then you may enter your
load, stream.* No claim may reach authorization, or be recorded as proven,
without an authenticator having checked it (ADR-0019, amendment
2026-10-30). The receive spine already was so. Landed 2026-10-30: the
Message Context's `proven` read from the gate's verdict, not the
mechanism's catalog; every claim beyond one a layer recorded as claimed
(`IdentityFacts::unchecked`). Landed 2026-10-31 (ADR-0019, amendment
2026-10-31): a fourth verdict, `vouched`; each Receive Location's minimum
per layer, `accept.transport` and `accept.message`, `proven` where absent,
checked in `authorize::authorize` before any policy is asked; and the
broker's word, `broker`, vouched where the transport's own connection
proved the broker and claimed otherwise — `aws-sqs` over `https://` the
one transport that proves it today.

Landed 2026-11-01 (ADR-0009, amendment 2026-11-01):

- **The operate plane's caller, through the one gate.** The plane's claim
  is run through `authenticate::authenticate` (`plane::caller`): a
  certificate's subject as `mutual-tls`, verified by
  `authenticate::Handshake`, the handshake's rule moved down from the
  technology, and the local endpoint's account as `peer-credentials`,
  verified by `authenticate::PeerCredentials`, both beside `Circumstance`;
  `plane::role::admitted` takes the authenticated identity, only a proven
  one anyone; `xmip_caller_proven_v1` answers the proven caller of a
  secure session (section 21) and `xmip_act_admitted_v1`'s `proven` byte
  is deleted; `GatedOperator.Proven` is deleted, `ProvenCaller` reading
  the runtime's answer alone (`ProvenConnection`). Today's rule stays: a
  caller nothing proved acts on nothing. Closed the same day: the screen's
  gate takes an opaque handle the runtime handed out for a caller it
  proved (`plane::held`; `xmip_caller_proven_v1`, `xmip_caller_hold_v1`,
  `xmip_caller_release_v1`, `xmip_caller_named_v1`,
  `xmip_caller_process_v1`), never a name; a handle released, revoked
  with its listener, past its certificate or forged is no one; and the
  desktop's caller is the account the runtime reads from the operating
  system, `GatedOperator.HostUser` deleted. Then the node decides for a
  caller a web host relays (ADR-0009, the amendment after): an identity
  `[operate] relay` names hands the node the browser's certificate
  (`Vouch`), which the node verifies against its own anchors and gate
  before it answers a handle of its own (`plane::vouched`); every call for
  the caller names it (`xmip-caller`), the act admitted by the caller's own
  role, never the relay's, and audited `through` the relay; the host lets
  it go (`Unvouch`); `xmip_remote_act_v1`, `xmip_secret_v1` and
  `xmip_secrets_v1` take the caller. Then the browser's handshake is bound
  to the node (ADR-0009, amendment 2026-11-02): the node issues its relays
  fresh nonces (`Nonces`, `plane::fresh`), the host binds them into the
  `ServerHello` random and hands each node the recorded transcript
  (`tls::possession`), and the node vouches only once the browser's
  CertificateVerify verifies with its certificate's key, the random holds
  its own unspent nonce, and the server certificate is the relay's own
  listener (`plane::possessed`); TLS 1.3 and 1.2 alike, no session resumed.
  Open, for the owner: a compromised host can act only for a browser that
  made a fresh handshake with it, and for as long as it keeps the node's
  handle; ending the browser's TLS in the node itself takes even that away.

Landed 2026-11-01 (ADR-0019, amendment 2026-11-01):

- **The SSH and FTP servers check the password.** Xmip's server sides
  for the loopbacks and the System Tests' far ends are handed the check
  rather than linking an authenticator, since identity presentation is
  not a transport's (`architecture.toml`): `net::login::Offered` (user,
  secret) asked of a `net::login::Check`. `ssh::userauth::serve` admits a
  password only where the check admits it and lets a client go after six
  requests; the FTP session answers `PASS` 230 only where the check
  admits the user `USER` named, refuses `anonymous` and `ftp` before any
  check is asked, and answers every command but the login's 530 until
  then; the SFTP far end chooses a directory only by a name the check
  admitted, or a verified key signed for. The check is
  `authenticate/password`'s (`PasswordAuthenticator::admits`); the
  loopbacks check the one login their near end presents
  (`net::login::only`); the System Tests' drop box mints each Party's
  password per server, and the real nodes' far end mints each
  Location's, sets it on the Location's node through its operate
  listener (`far-end.<user>`, named by `configure::placed`) and keeps
  only the verifier. The built-in SFTP login `xmip`/`xmip` and the FTP
  client's anonymous login are deleted: a Location that names no secret
  presents nothing, and Xmip's servers refuse it.
- **The SSH server checks the key.** A key offered is
  `net::login::OfferedKey` (user, public key blob) beside `Offered`, and
  the server is handed one check for both (`net::login::Offer`):
  `ssh::userauth::serve` verifies the signature, then admits the key only
  where the check admits it for the user it names. The check is the
  `ssh-key` gate's (`Verifier::admits`, the lookup and narrowing its
  `verify` uses); a loopback admits the one key its near end presents
  (`net::login::only_key`, through `sftp::Credential::admitted_as`), and
  the System Tests' drop box and real nodes' far end enroll no key. The
  SFTP far end chooses a directory only by a name the check admitted,
  with its password or its key.

## 60. What each transport does with what it refuses, and where it resumes

**At GA:** required. A Mule user's Kafka listener resumes at its committed
offset, while Xmip's Kafka and Kinesis Locations read again after a restart,
and a refused IBM MQ message never reaches its backout queue.

Follow-ups queued while transports were built in October, written down on
2026-11-05 from working notes that never reached a record. None is the
owner's ruling; each is a gap in a built transport.

- **Where a reader resumes:** Kafka's and Kinesis's cursors kept through Xmip
  Storage; a lease for SQLite; a polled read remembering the last value it
  refused.
- **What a refused Message becomes at its source:** IBM MQ's to the queue's
  backout queue (`BOQNAME`); Service Bus's dead-letter over AMQP; IMAP's
  moved to a folder.
- **The wire:** library-net streaming bodies rather than holding them; an SSH
  channel of Xmip's own; a 401 answered with the challenge of the
  Location's authenticator.
- **To check:** the clause numbers cited for DNP3, Zigbee, LoRaWAN, J1939
  and BACnet.

## 61. No test holds an FTPS data connection to resuming its login's session

**At GA:** after GA. FTPS data connections already resume their login's TLS
session; only the test against a server that insists on it is missing.

Found 2026-11-10, when TLS session resumption was turned off in
`xmip-core-library-tls` (ADR-0033, amendment 2026-11-10). The ftp
transport builds a client configuration for each login
(`tls::ClientSettings::login`), so a login's data connections resume its control
connection's session, which a server insisting on reuse checks (vsftpd's
`require_ssl_reuse`, on by default). Xmip's own FTP server insists on
nothing, so no test fails if they stop resuming. Left: a test against a
far end that refuses a data connection that is not `Resumed`.

## 62. A Party per Location

**At GA:** after GA. Traffic is drawn from and to the Party facing each node;
drawing it at the Party each Location takes is a finer view a moving user can
wait for.

Found 2026-11-11, building motion that follows traffic (ADR-0052,
amendment 2026-11-10). The traffic between real nodes is drawn since the
same day, measured where it passes: each Storage node counts, from their
answers, the Publications each node of the cluster wrote into it and the
Journeys each took on from it, and draws them; the roll merges what each
node it reads drew of itself, so RX → DS1 → TX moves at the rate measured.
From and to is said on every observation since the same day, once in
observe, and each Subscription publishes the Send Ports it reaches
(ADR-0052, amendments 2026-11-11). What a primary ships to its standby is
counted per standby, by the node its certificate names, and drawn DS1 →
DS2, *copies to*, at the rate measured, since 2026-11-13 (ADR-0052 and
ADR-0056, amendments 2026-11-13); every node is related by its roles, and
a Party faces each node on each side, *TX-Party n* and *RX-Party n*, since
the same day (ADR-0052, amendment 2026-11-13, the cluster's nodes related
and stood by role). Who acted is answered since 2026-11-13: an act asked
at a node's door is written to Xmip Storage with who asked, the relay they
came through and the door, and audited so at the node that takes it, and
the roll carries no act (ADR-0014, amendment 2026-11-13). Left: a Party per
Location, named by what its configuration says it takes (problem 33), so
from and to start and end at that Party and not at the one facing the
node.

## 63. The board and the Topology measure a rate in two places

**At GA:** after GA. The board and the Topology state one traffic over
different windows; nothing is lost or misplaced, and stating one rate is a
refinement.

Found 2026-11-11, in the review of motion that follows traffic. The
Monitor board and the prompt read a rate of Streams, Journeys and Messages
from `FigureFlow.Between` in `Xmip.Surface`: the rise between the two
publications a reader saw, one round, a fall read as unknown. The Topology
reads what `observe::topology::window` stated at the publisher: over thirty
seconds, a fall measured from the new start. For one node the board can say
`0/s` in a quiet round while the Topology says `0.5/s through it`, and a
burst reads far higher on the board than on the line. One rule is wanted:
the publication carries the window's figures per scope, `FigureFlow.Between`
is deleted, and every reader takes what was stated — the ABI, the CLI,
PowerShell, the prompt and the GUIs alike.

## 64. The configuration groups routes in Xmip Applications, not integrations

**At GA:** required. The owner chose the integration in place of the Xmip
Application with no alias, so every cluster file a moving user writes at GA
would break if the change came after it.

Decided by the owner, 2026-11-11 (ADR-0064, amendment 2026-11-11), shown
BizTalk's Applications: *I do not like the BizTalk way, I do not like
applications for integration*; and, asked whether an integration is one
path from a Receive Location through its Subscriptions and Work Processes
to a Send Location, and so the unit in place of the Xmip Application group:
*Yes it is, it never goes backwards, but there is replay.* An integration is
Receive Location, Receive Port, Publication, Subscription, a Work Process
where the route has one, Send Port or Send Port Group, Send Location; a
replay re-enters it forward as a new Journey with lineage
(`doc/architecture/integration-path.svg`). Not built: the code reads the
cluster's `[[xmip_applications]]` section. To build, the integration in its
place, with no alias:

- **configure**: the section and its one reading, `XmipApplication` and
  `parse_application` (`module/platform/configure/src/application.rs`,
  `section.rs`), the binding (`binding.rs`, `configure::bind`,
  `binding_problems`) and `module/platform/configure/doc/application.md`
  and `node-configuration.md`;
- **slicing**: `configure::slice` gives a node what it runs of each
  integration;
- **the runtime**: the execution tree takes those steps, and what a node
  publishes of a Subscription (`observe::Subscription`) names its
  integrations where it names its Application (ADR-0013, amendment
  2026-11-11);
- **the VS Code designer**: the views and references
  (`views.rs`, `references.rs`) and the Route view draw integrations, each
  one path, and *Put together* in the designer writes one;
- **the System Tests**: the RoundTrip Application of
  `test/core/system-test/configuration/Xmip-reference-environment.xmip` becomes its
  integrations;
- **every surface**, in order: the ABI (`xmip_operate.h` section 10's
  views, edits and slices), the CLI, PowerShell and the GUI (the Operation
  Desktop's Configure page);
- **the records**: `terminology.md`'s Xmip Application row deleted, and
  every document that names an Application follows.

For the owner before it is built: whether a binding names integrations or
the Locations they hold; and how a response is drawn on a path that never
runs backwards — a Work Process's answer carried back by the Receive
Location that took the request, or a far end's response Message on the
same Journey (`runtime-model.md` section 11).

## 65. Nothing shows how things are connected, integration by integration

**At GA:** after GA. The VS Code designer draws each Application's routes and
the Topology its traffic meanwhile; a Quest naming every gap per integration
waits on the integration itself.

Decided by the owner, 2026-11-11 (ADR-0072, amendment 2026-11-11): *What I
would like is a dependency tree, a Quest, to tell me how things are
connected within Xmip*; and *There is no such thing as a working
installation. There is only working integrations, hence a gap is a gap,
report it.* The Dependency Quest, on ADR-0072's seam, probes and changes
nothing, at three levels: the cluster with a tally of integrations, things,
connections and gaps; a row per integration, which works or has its gaps;
one integration in full, each step with what it needs (node, transport
module, secret, certificate, Party; a Subscription's filter and the
properties it reads; a Work Process's module) and what needs it, each link
live or not, the replay entry points with their lineage, and the audit
events each step writes. Every gap is reported, every time, with the action
that closes it, which the operator applies. What counts as a gap is the
assistant's draft, which the owner has not confirmed (the amendment lists
it). To build:

- **the Quest** in `xmip-core-report`
  (`module/core/operation/report/src/quest.rs`), listed in
  `Reports::standard()` (`catalog.rs`) as one that takes longer, not yet
  available until it is built; it reads the cluster's `cluster.xmip`
  whole, where the Regulation Quest reads one node's slice, and what a
  configuration cannot answer — whether a node runs, holds the secret,
  certificate or Party a Location names and carries the module a step
  needs, and what the Dead Message Queue holds — needs the probe of a
  running node, ADR-0072's *Left open* 4;
- **every surface**, in order, through the one answer every Quest has: the
  ABI (`xmip_report_v1`, `xmip_operate.h` section 25), the CLI (`xmip
  report`), PowerShell (`Get-XmipReport`) and the GUI (the Reports view),
  its row an integration, with no command of its own.

It waits on problem 64 for the integration it reports by.

## 66. No binding's draining, call back or latency is tested

**At GA:** after GA. Subscribing to Events from a C, .NET, Java or Python
program of its own goes beyond what BizTalk or MuleSoft give; its tests return
once a test can serve a node in its own process.

Since 2026-11-11 a program subscribing to Events names no Party: it is the
Party the account its process runs as proves to be, resolved through the
Parties of a node serving in that process (ADR-0019 and ADR-0065,
amendments 2026-11-11). No export lets a node serve in a binding's process
— `xmip_start_v1` validates and plans and runs nothing (problem 20) — so a
standalone C, C++, .NET, Java or Python program is always refused, and
each binding's tests prove that refusal alone. Untested since: each
binding's drain, listen and call back marshalling — .NET's
`RuntimeEvents.Subscription` and `EventFeed.Follow`, C++'s
`xmip_event.hpp` trampoline, Java's `Library.called`, Python's
`_CALLBACK` and `_copied` — and the near real time of ADR-0065 clause 2
through a binding: the .NET latency test was deleted, and the figures for
.NET, Java and Python are not measured again. The runtime's Rust tests
reach the C exports, never a binding's marshalling. To build: an export,
or the System Tests' test node, that serves a node in a test's process, so
the drain, call back and latency tests return in every binding.

## 67. A node hands its process's hub no policy, and an act names its own actor

**At GA:** after GA. The process's hub admits nobody until it is handed a
policy and is reached only from inside the node's own process; tying it to the
node's policy and proven caller can follow.

Found by the trust path's review, 2026-11-11, and outside its piece.
Nothing in the runtime calls `Hub::process().authorize_by` as a node
starts, so the only policy an in-process subscriber is judged by is the
one the same program hands through `xmip_event_authorize_v1`: a program
grants itself what it may see (every binding's test and the C example hand
one that allows all). And `xmip_event_subscription_act_v1` audits the
`who` its caller passes as the actor of a pause, resume or remove. To
build: a serving node hands the process's hub its configured policy, which
`xmip_event_authorize_v1` cannot replace while it serves, and an act's
actor is the proven caller (`plane::caller::local_of`), never an argument.

## 68. A receive riding on HTTP terminates no TLS

**At GA:** required. BizTalk's HTTP and AS2 receives run over HTTPS in IIS and
Mule's HTTP Listener takes TLS, while Xmip's HTTP, AS2, AS4, Peppol and MSMQ
Receive Locations listen in the clear alone.

Found by the design review of 2026-11-10; the owner wants every protocol
to come directly into the node and to be safe on an open network. HTTP,
AS2, AS4, Peppol and MSMQ Receive Locations, and WebDAV's far end, listen
in the clear only: one entered `https://`, `as2s://`, `as4s://`,
`msmqs://` or `webdavs://` is refused as it binds (`http::server::listen`;
ADR-0033, amendment 2026-11-13), whether or not the node has a `receive`
certificate. So none of them can be received over TLS, and a Peppol access
point cannot be received on the network, whose AS4 profile requires TLS.
tcp already terminates TLS through the node's guard (ADR-0033, amendment
2026-10-19). Not built:

- **The connection read through the guard.** `http::inbound` (and the
  `transport::serving` it keeps callers on) generic over the stream
  `transport::Guard` answers, `tls::GuardedServer`, rather than a bare
  `TcpStream`, the handshake's peer written on the arrival as tcp's is.
- **Each technology keeping its guard.** `Configured::guarded_by`
  overridden by HTTP, AS2, AS4, Peppol and MSMQ: kept where the address's
  scheme asks for TLS, refused to be built without one, as tcp does.
- **One place deciding.** `http::server::listen` serving TLS where a guard
  is given and refusing a secure scheme only where none is.
- **Peppol's own address.** A Peppol Location is entered `peppol://`, and
  its access point binds through AS4, which reads the address under AS4's
  schemes; `peppol://` is not one of them, and there is no secure Peppol
  scheme.

Tests: a secure-scheme Location on a node with a `receive` certificate
serves a TLS client and refuses a plain one; on a node without, it is
refused at bind as now.

## 72. An S3-compatible endpoint that ignores `If-Match` receives an object twice

**At GA:** after GA. Only an S3-compatible store that ignores the `If-Match` S3
documents is affected, for an object rewritten during its pickup; a conforming
store avoids it.

*Narrowed 2026-11-20 (ADR-0024, amendment 2026-11-20): two nodes listing
one bucket never both receive one object. A listing claims each object it
hands over by writing `<name>.xmip-claim` only where none lies (S3 and
Azure Blob `If-None-Match: *`, Google Cloud Storage `ifGenerationMatch=0`);
a node lets go of its own claims as it starts again, and one gone for good
leaves its objects claimed and in place, the cluster's half of the
recovery open as for the file family.*

Found 2026-11-19 with the conditional get and delete (ADR-0024, amendment
2026-11-19), which hold an object store's read and delete to the version
listed (`If-Match`, `ifGenerationMatch`). What stays open: an
S3-compatible endpoint that ignores `If-Match` on DELETE deletes by the
name, so an object written again between the read and the acceptance is
deleted unread there; one that ignores it on GET hands over the
replacement's bytes under the old stamp, the conditional delete then
answers Changed, and the replacement is received again at the next
listing: twice, never lost. The azure-blob and google-cloud-storage
receives are checked only against their test sessions, which honor the
conditions as Microsoft and Google document them; whether Azurite or
another compatible endpoint honors them is not checked yet.

## 75. An S3-compatible endpoint that ignores `If-None-Match: *` writes an archived item over

**At GA:** after GA. Only a store that ignores `If-None-Match: *` is affected,
where an archived item can be written over and an object received twice; a
conforming store avoids it.

ADR-0040, amendment 2026-11-19, never writes an archived item over; the
aws-s3 archive holds that only where the endpoint honors
`If-None-Match: *` on PUT. An S3-compatible endpoint that ignores it
writes an archived object over, and the archive cannot tell. The same
endpoint takes every receive claim (ADR-0024, amendment 2026-11-20), one
node's over another's, so two nodes may both receive one object there:
twice, never lost.

## 77. The file and Parquet archives need hard links

**At GA:** after GA. The archive is beyond what BizTalk or MuleSoft ship, and
it refuses in words on a volume without hard links, while NTFS, ext4 and XFS
take it.

An item is created whole by linking it to its name (`link(2)`,
`CreateHardLinkW`; ADR-0040, amendment 2026-11-19). On FAT, exFAT or a
share without hard links an archive is refused, not written.

## 82. A carried file's own share rises with the machine's load faster than its bound

**At GA:** after GA. Xmip's sub-millisecond share of a carried file grows with
the machine's load, while every file still arrives whole and in order.

Found 2026-11-20 when the root's `measured` program failed once at
landing on Windows: `carried 50 files: 22.6763ms fastest of five, Xmip's
own share 1.140289ms`, `the process's processor time for a plain wake: the
fastest of five 123.32µs`. On a quiet machine the same test passed four
runs at 411 to 725 µs, a carried file taking 3.5 to 5.2 ms end to end;
the failing run was made with the machine as a whole slow (22.7 ms end to
end). The file transport's file system time is not in the share: its
claim runs before the Message's account opens, and its read, close,
removal and whole send run inside `xcore::spent::on_io` (ADR-0018). The
share still rises with load while the bound moves only with the plain
wake. Measured per file on a quiet machine, in means: the receiving thread
341 µs, the Storage writer 375 µs (two batches of about 188, 167 of each
before its index write), the send thread 166 µs. Cutting the Storage
writer's batches is where the room is.

*Cut at the writer, 2026-11-20 (ADR-0018, amendment 2026-11-20).* A
varint is written from the stack, every record and boxed value in the room
its form says, a claim from itself, a lone stage taken whole into its
batch, a queue's hold as it came, and a batch is sealed into one buffer of
keys and one of values, handed to the engine borrowed. A file's two
batches take 187 allocations where they took 337 and about 248 µs where
they took 270 to 280; Xmip's own share of a carried file reads 487 µs at
the median where it read 535 (525 where 553 routed by content; forty
alternated rounds, a quiet machine). Still open: one build's own runs
spread 350 to 650 µs on a quiet machine, wider than the cut; the receiving
thread (about 341 µs a file) and the send thread (about 166 µs) are not
yet probed; each Publication still reads its own record from RocksDB
(9 µs) and each batch wakes the sync thread (9 µs).

## 83. How long a start takes to become a member is not measured

**At GA:** after GA. How soon a started node becomes a member is unmeasured,
but the node serves meanwhile, so no Message waits on it.

Found 2026-11-20 when the runtime's stop test failed at a landing on
Windows under load: `a_node_stops_cleanly_and_lets_its_listener_go`
panicked at `tests/running/main.rs` reading the node's membership record
as `Working`, "not a member yet: its row is not in Xmip Storage: writing
it". Since ADR-0056, amendment 2026-11-20, a start's number is kept and its
membership row written after serving begins, so a node serves before its
start is a member. The test now waits for the outcome, as rust-style.md 5c
allows a test that is not a timing program, but nothing holds the delay
itself to the millisecond rule: `Running` exposes no signal for the
membership, only its published health. To do: a wait on the membership's
own revision (no poll), and the runtime's timing program holding the delay
from serving to member, fastest of five.

## 84. Two root service tests fail when the machine is heavily loaded

**At GA:** after GA. What is left is a directory watch the operating system
refuses on a loaded machine: the node polls instead and a file arrives a poll
late, never lost; the failover test's part is problem 161's.

Found 2026-11-20 on the Linux build machine, the whole workspace's tests
run with 20 threads beside two other test runs (load average 30 on 20
hardware threads): `routed::an_edifact_document_goes_to_the_send_port_its_message_type_and_recipient_name`
(`.src/test/service/started.rs:283`) and
`failover::every_file_dropped_arrives_once_when_the_primary_storage_node_stops_mid_run_and_returns`
(`.src/test/service/failover.rs:270`) failed. Run alone on the same tree
they passed three times in three, the failover test taking 12 to 39 s. The
failover test had failed the same way on Windows a week earlier, while a
System Tests cluster ran beside it, and passed alone. Whether a node's own
deadline or the test's bound gives way under load is not yet known; the
millisecond rule says which must not.

Two more failed together twice on 2026-11-22, in a landing's runs of every
changed crate's tests on the Linux build machine, the second beside another
build (load average 21 on 20 hardware threads):
`stop::a_stop_drains_the_node_and_the_service_exits_zero`
(`.src/test/service/stop.rs:47`) and
`activation::a_signed_slice_the_node_cannot_start_leaves_its_active_configuration_running_and_recoverable`
(`.src/test/service/activation.rs:46`). Each node, stopped just after its
test delivered over TCP, drained in some 60 ms saying *received 0*. Their
binary run again alone passed three times in three. Whether a stop that
comes before a Location's first receive leaves callers queued at its
listener untaken is not looked into. In a third run that day, the machine
near idle (load average 3), the failover test failed at the same line as
above: the ten files dropped just before the primary's stop, `order-20` to
`order-29`, had not arrived 30 s after its return, while the ten dropped
after the stop had; it passed in the other runs. Then, the machine quiet,
stop and activation passed five runs of the whole binary in five, and the
failover test 14 of 15: four of the five, the same ten missing in the
fifth, and ten of ten run alone. Whether those ten are lost or late is not
looked into.

*Narrowed 2026-12-05.* Stop and activation lost what they delivered: a
Receive Location listens from its node's start (*Bind at open*), so
callers queue in its backlog before its first receive, and the drain
learned that a far end lets go only from what a receive had handed over,
so a stop raised before that first receive closed the backlog away
unreceived. A waiting Location that has handed over nothing yet now
drains too (ADR-0018, amendment 2026-12-05; the runtime's
`receiving/drain.rs`, and `tests/ledger/drained.rs`, which fills the
backlog and raises the stop before the first receive). Routed lost no
file: `started.rs:283` was the test's own `watched`, its
`expect("watched")`, so the operating system refused the test's watch on
a Send Port's folder before anything was dropped. The Linux test computer
allows 128 inotify instances per user (`fs.inotify.max_user_instances`);
each `DirectoryWatch` takes one, a node one per file Receive Location's
drop directory, so whole-workspace runs side by side share them, and a
node whose watch is refused polls instead without saying so. Failover
then stopped the primary mid-run and waited for its return; since
2026-11-23 it stops it in order and its standby succeeds at once, and
that form's failure is problem 161's. Left: a watch the operating system
refuses — one inotify instance a process rather than one a watch, and a
refused watch said rather than polled unsaid.

## 85. On Linux a dropped file is claimed by the receive poll, never by the directory's notice

**At GA:** after GA. On Linux a dropped file waits for the one-second poll
instead of the file system's notice, so it arrives under a second late and is
never lost.

Found 2026-11-20 on the Linux build machine in the root's `measured`
program, and measured again on 2026-11-21 in three runs of three:
`carried::a_file_dropped_in_arrives_whole_in_the_send_directory_under_its_name`
and
`carried::an_edifact_order_routed_by_its_content_keeps_xmip_s_own_share_under_its_bound`
(`.src/test/measured/carried.rs:259`) fail their claim bound of 10 ms:
`a dropped file to its claim, told by the file system: the fastest of five
1.000669357s; median 1.000885423s, p99 1.00106294s, worst 1.001083894s over
50`. One second is the runtime's `receive_poll` (`tuning.rs`, `"1s"`): the
file is claimed when the Receive Location next lists its folder, so on Linux
the directory watch's notice of the drop never reaches the receive. Xmip's
own share of the same files holds its bound (313.938µs and 345.261µs), and
on Windows both tests pass.

*The cause, found 2026-12-05* on another Linux laptop, both tests failing
alike in seven runs of eight: the notice does reach the receive, and the
listing it wakes finds the file, but on Linux and macOS a file Location
cannot ask whether a writer still holds the file (`finished` is Windows'
alone, `module/core/capability/transport/file/src/directory.rs`), so it
takes the file only once two listings find the same stamp (ADR-0024 clause
5, the stability check). A lone file's second listing is the one-second
sweep. A burst of 2,000 renamed in at once was claimed from its first file
in 7 to 40 ms, its own notices waking the second listing. Needed: a file
that inotify says was closed after writing or renamed in whole taken by the
listing it wakes, as Windows takes one whose open no writer refuses, and
kqueue's equivalent on macOS.

## 86. A post among eight senders is answered in 14 ms on Linux, beside a bound of 5 ms

**At GA:** after GA. The bound of 5 ms includes the disk's own sync; whether
Xmip's share stays under it is a question of what is measured, and nothing is
lost or misplaced.

Found 2026-11-20 on the Linux build machine in the runtime's `measured`
program, and measured again on 2026-11-21 in two runs of two:
`side_by_side::eight_senders_at_once_are_carried_side_by_side`
(`module/platform/runtime/tests/measured/side_by_side.rs:237`) fails
`answered.fastest_of_five < 5 ms`: `a Message of eight senders at once, its
post answered: the fastest of five 13.919526ms; median 14.535945ms, p99
15.34154ms, worst 22.031374ms over 400` (14.349411ms in the other run). On
Windows the same test passed the same day with 4.8023ms, a thin margin. A
post is answered once its Message is durable, so the bound holds the disk's
sync as well as Xmip's work: that machine's disk took 7.5 ms for each
synced write of 4 KiB (200 written with `dd oflag=dsync` in 1.504 s). The
disk's time is never Xmip's and never held to a bound (ADR-0018, amendment
2026-11-09); whether this bound measures Xmip's share apart from the disk's,
as the carried file's does, is open.

## 89. A unit test of the System Tests wait twenty seconds for timeouts

**At GA:** after GA. A unit test of the System Tests waits instead of working,
and no BizTalk or MuleSoft user runs the System Tests.

Found 2026-11-21, when it stopped a landing: the System Tests'
`round_trip::tests::harsh_sizes_are_carried_or_refused_with_a_reason` ran
past the minute a landing gives one test, beside the landing's other parts.
Alone it passes in 25.4 s on Windows and 22.5 s on Linux, of which 0.3 s is
the processor's: it waits, not works. Not yet measured is on what: its
twelve rounds carry file, TCP and UDP at sizes up to 65,537 bytes, the UDP
round trip declares the datagram ceiling but does not pass the refusal it
gives above it on, and the file transport claims at its receive poll on
Linux (problem 85). A test that waits measures nothing it asserts and is the
first to fail under load. A second landing the same day stopped on it in
another way: its TCP rounds connected fast enough beside the landing's
other parts to exhaust Windows's ports (*Only one usage of each socket
address*, os error 10048). It now runs for the runner, `#[ignore]` as the
brutal sizes are, and `Start-XmipTest -Stress Harsh` drives the same sizes;
what it waits on and why it exhausts ports are still open.

## 90. On Linux the System Tests' roll ends as it starts, saying nothing

**At GA:** after GA. The System Tests' roll on a Linux developer's computer is
the estate's own; no user runs it.

Found 2026-11-21, once the roll could be started on Linux at all (problem 88):
`Start-XmipTest -Suite Core.System` built, started the roll,
and the roll ended within its first second, its standard output and error
empty and its run record unchanged. Not looked into.

## 91. Windows blocks a program the System Tests start, its firewall prompt unanswered

**At GA:** after GA. Only the System Tests' own programs on one Windows
computer meet the firewall prompt; a deployed node's ports are opened from what
it reports listening.

Found 2026-11-21 driving the Hyper-V environment's real nodes: the roll's
Parties' far end listened on `0.0.0.0:7422`, the machines timed out
reaching it (os error 10060), and Windows Firewall held inbound *block*
rules for `xmip-system-test-c1-roll` and `Xmip.Gui.Web` on the Public
profile, which Windows makes itself when a new program listens and its
prompt is not answered. A block rule wins over the port rule that allows
7422, and every new name a build gives the roll, one per cluster, is a new
program to Windows. Removing them takes an elevated console; how the
System Tests should stand with Windows Firewall on one computer, a rule of
its own made once by the elevated install or none needed, is open.

## 93. A backlog behind a Receive Location's sequence drains through a Work Process one Message a pass

**At GA:** required. After an outage an operator sees no figure for what waits
behind a sequence's head in a Work Process's queue, and the repaired drain is
unmeasured on a real cluster.

Found 2026-11-22 on the Hyper-V environment's real cluster. The System Tests'
Parties dropped files for five and a half hours while Windows Firewall kept
EX1 from them (problem 91). Once let through, every direct route drained its
backlog of about 5,000 at about four a second, and the sales orders bound
for the Work Process "Order approval", 10,777 in its queue, went through at
two to four a minute, in bursts about 45 s apart: some 50 hours to drain.
Restarting EX1 changed nothing.

Read from Xmip Storage as EX1 reads it, every entry was due, unclaimed and
not failed, its Journey, Message and identity facts readable, no Instance
written. The first entry of each Receive Location heads its end-to-end
sequence (the owner, 2026-10-22: *one stream, message, journey at a time*);
every other waits behind it. The Work Process step takes a turn of each
entry its pass reads: the claim, the Journey and Message read,
`sequence::heading` asking the Ledger, *behind*, the claim given back. A
pass over 10,000 is some 40,000 requests, 25 to 50 s on two hardware
threads, and completes the one Message of each sequence that heads. The
head is read again only once the pass is through, since `dispatch::quantum`
reads the pass first and its head with the places left. In memory and over
loopback (a probe of `tests/ledger`, not kept) 2,000 drained in half a
second, every client a sequence of its own.

The send step takes a Message up the same way (`sequence::may_go` after its
claim); why its queues drained a thousand times faster is not looked into.
A turn that waits says so nowhere, no figure and no audit, and a node's
Work Process step publishes no figures beside its Journeys: this was found
by reading Storage by hand. Not built: the step learning that a Message
waits behind its Stream's head before it claims it, or reading a
sequence's head rather than every entry behind it, belongs with ADR-0066's
step and the owner's sequences of 2026-10-22 together.

Built 2026-11-22 (the owner: "Do them all"; ADR-0066, amendment
2026-11-22): a Work Process's queue is read once and on from where its
reads went, each entry naming the places its Stream holds, and what waits
behind a sequence's head is kept by the head, unclaimed and unread, its
next handed over as the head moves: 1,000 Messages over four sequences are
claimed once each, and 2,000 behind four over loopback go at 0.71 ms a
sequence's next. The send step drained faster since it remembers what it
found behind a head (`send_step::behind`). Still open: the send step on the
same implementation (open problem 101), and the Work Process step's
figures beside its Journeys — a turn that waits is said nowhere yet.

Proved 2026-11-22 on the Hyper-V environment not to drain a queue written
before the upgrade: the new step does not read an entry the earlier build
wrote (open problem 103), so every Receive Location's sequence is headed by
an entry its turn releases unread, and Order approval drained none in 28
minutes, where the earlier build drained some four a minute. A queue
written by the new build alone is still to be measured there.

## 100. On Windows a standby Storage node's stop waits for its read's 50 ms watch

**At GA:** after GA. On Windows a standby's stop takes up to 50 ms longer than
on Linux; no Message is lost or delayed.

Found 2026-11-22 by the round's workers, building problem 94: a stop ends a
standby's following by shutting the socket it reads its primary on, at
once on Linux and macOS. Windows leaves a receive blocked on a socket
waiting, so there the read looks at the stop each 50 ms (`server::WATCH`,
as the Storage server's connections do; `standby::follow`), and a
standby's stop ends within the watch, not at once. By the millisecond rule
that wait is a defect. Needed: a receive in the net library that a stop
can cancel on Windows too.

## 101. The send step reads its queue whole and claims again what waits behind a head

**At GA:** required. After a Party's outage a Send Port's backlog is read whole
and claimed again at every scan, so the catch-up a BizTalk user expects as
routine drains slowly.

Found 2026-11-22 by the round's workers, building problem 93 (ADR-0066,
amendment 2026-11-22): the send step does not keep what waits behind a
sequence's head as the Work Process step now does (`sequence::Heads`). Its
scan reads its queue whole for its figures, the retries waiting and what
failed; at each `send_scan` it claims again every Message it found behind a
head (`send_step::behind`); and it takes a page Xmip Storage read short, an
entry let go of between the range of the queue's index and its own read,
for its queue's end, reading on only at its next scan. Putting it on
`Heads` replaces `send_step::behind` and its take-up with the hand-over,
keeping the next of a sequence taken up beside the send ahead of it
(ADR-0018, amendment 2026-11-15), against some thirty send tests.

## 102. A standby says its primary went silent when the primary closed the connection

**At GA:** after GA. Failover still proceeds; only the reason a standby gives
when its primary closes the connection points an operator at a network fault
that is not there.

Found 2026-11-22 by the round's workers, building problem 92: a standby
following its primary opens every receive that failed with *heard nothing
for* its silence bound (`standby::follow`; 1 s by default, 400 ms in the
tests where it was seen), the receive's own error after it, so a primary
that closed the connection, stopping or restarting, is said first to have
gone silent, and an operator reading it looks for a network fault that is
not there.

## 103. A Work Process's queue entry the step cannot read heads its sequence, released unread and unaudited

**At GA:** after GA. At GA no queue of an earlier release exists, so nothing
unreadable heads a sequence; it must be settled before the first upgrade
between releases.

Found 2026-11-22 on the Hyper-V environment, proving problem 93. Building
93 changed a Work Process queue entry's body from the identity facts to the
places its Stream holds (`sequence::Kept`), and the new step reads an entry
the earlier build wrote as holding no place: its turn's read finds it
unreadable and releases it, "it is not one to take a turn of"
(`work_step::turning`), with no audit record. The first such entry of each
Receive Location heads its sequence, so every Message behind it waits, and
nothing anywhere says why. Pre-GA an earlier body need not be read (the
owner's rule: delete, don't keep compatibility), but an entry the step
cannot read must never hold its sequence in silence. Whether it is audited
and moved to the Dead Message Queue, its sequence going on, or audited and
the sequence held for an operator, is the owner's to choose.

Decided for now 2026-11-23 (the owner: "The queues can be dropped for now,
we are developing"): before the first release a queue an earlier build
wrote is dropped with its Storage, not read, so neither choice is built yet.

## 105. A node started with `--console` panics after its stop once nobody reads its output

**At GA:** after GA. Only a node started with `--console` whose reader has gone
records a false panic after its stop; a service manager keeps the output open.

Found 2026-11-22 in the served rolls of the System Tests' cluster: a node
started as `xmip-service --console` panics once its stop is recorded, if
the program that read its output has gone: "failed printing to stdout: The
pipe is being closed. (os error 232)". 9 of 11 nodes recorded it as
`unhandled` right after their stop, when `Stop-XmipTest` ended the roll.
The service prints with `println!` (`.src/service/activation.rs`), which
panics on a closed pipe, where a node should say nothing more once nobody
reads it.

## 106. A standby cannot finish a whole copy from a primary of an earlier build

**At GA:** after GA. At GA every Storage node runs one release, so mixed builds
first meet at the first upgrade, which must settle this before it ships.

Found 2026-11-22 on the Hyper-V environment, its two Storage nodes upgraded
one after the other: DS1, on the new build, came back a standby of DS2, the
primary on the earlier build, and alternated every 2 to 10 s between
copying and finding its primary for nearly four minutes, never finishing
its whole copy, until DS2 was upgraded too. Every upgrade of a cluster runs two builds side by side for a while; what a
Storage node says to one of another build, and whether a standby refuses
it plainly rather than trying again, is not decided.

## 107. A node calls a standby copied whole "following", and a cluster one standby short "fine"

**At GA:** required. An operator sees a cluster built for high availability as
fine while a Storage standby is stopped and no copy of its writes exists, and a
standby still copying is called following.

Found 2026-11-22 on the Hyper-V environment, proving problem 95: a node
shows a standby being copied whole as "a standby following the primary",
the words it shows a ready standby by, and its record's mood stays fine
while a Storage node's standby is stopped and the cluster has no copy of
its writes. A standby copying is not yet a copy, and an operator should
see both apart.

## 108. A Storage node's stop drains for 150 to 264 ms

**At GA:** after GA. A planned Storage node stop drains for a quarter of a
second, a timing refinement that loses or misplaces nothing.

Found 2026-11-22 on the Hyper-V environment, proving problem 94: each stop
of a Storage node, standby or primary, ended in 0.41 to 0.61 s, its drain
alone 150 to 264 ms, with little load. By the millisecond rule anything
over a millisecond beyond load is a defect; what the drain waits for is not
looked into.

## 109. A roll's stop counts what was carried before it judges the last round

**At GA:** after GA. The System Tests' roll counts before it judges its last
round; the verdict is the estate's own, never a user's.

Found 2026-11-22 in the served rolls of the System Tests' cluster: a roll's
stop says *N of M carried* before it judges the last round's arrivals, so a
run whose every file arrived reads as some not carried: 953 of 960 on
2026-11-22, all 960 received. A count an operator reads must be the
verdict, not a count taken while the last round is still in flight.

## 110. A served roll under load publishes a fastest delivery of 0 ns

**At GA:** after GA. A figure of the System Tests' roll under load; no user's
delivery reads it.

Found 2026-11-22 in a served roll of the System Tests' cluster, the host at 0
to 2 % headroom: two Receive Locations published "0ns the fastest" from
drop to arrival, a time no whole file can take. The far end stamps its own
drop since the same day, which ended the 0 ns an earlier roll showed when
it timed a drop on hearing of it; what gives 0 ns under load is not
diagnosed.

## 111. From a Linux host no Windows machine is made

**At GA:** after GA. Making Windows machines from a Linux host goes beyond what
BizTalk or MuleSoft deploy; a user makes Windows nodes from Windows meanwhile.

Found 2026-11-22, bringing the libvirt example to the owner's node plan:
from a Linux host neither technology makes a Windows machine yet. Its
Administrator secret is read on Windows alone (`MachineSecret.ps1`),
PowerShell on Linux has no WinRM client for msdsc's session, and Ansible
writes no domain controller and no far end. The plan's Windows machines,
the standby Storage node among them, therefore wait. How a Linux host holds
the secret (suggested: `systemd-creds`, the platform's own encryption) and
reaches Windows (suggested: PowerShell remoting over SSH to Windows' own
OpenSSH server, where the alternative is a third party's WinRM library) is
the owner's choice.

## 112. On libvirt a Windows 11 machine's installation is never seen done

**At GA:** after GA. Windows 11 machines on libvirt are test machines, while
nodes run Windows Server, whose installation libvirt sees done.

Found 2026-11-22, bringing the libvirt example to the owner's node plan: on
libvirt a machine counts as installed once WinRM answers on port 5985.
Windows Server runs WinRM; Windows 11 does not by default, so the
developer's and operator's Windows 11 machines would never be seen
installed.

## 113. A libvirt machine is never compared with its environment file once made

**At GA:** after GA. A libvirt machine's later changes are applied by hand
meanwhile; Hyper-V machines are already kept to their environment file.

Found 2026-11-22, bringing the libvirt example to the owner's node plan: a
libvirt machine's domain is defined once, at installation, and never
compared with the environment file afterwards, so a changed memory,
processor count or TPM does not reach a machine already made, where the
Hyper-V machine resource finds and fixes a machine that differs.

## 114. A deploy from a module loaded before its templates changed fails in dsc's words

**At GA:** after GA. Only a console holding an older Xmip module after an
upgrade meets dsc's words; reloading the module clears it, and a clearer
refusal can follow.

Found 2026-11-23, the owner's first run of the node plan on Hyper-V: his
console had held the Xmip module since before the machine template took
`dynamicMemory`, and `Import-Module` without `-Force` keeps a loaded module,
so the run wrote no such parameter and dsc refused the machine step with
*Parser: Parameter 'dynamicMemory' not found in context*. Reloaded with
`-Force`, the same run went on. `Invoke-XmipDeployStep` passes the
parameters a document declares that its step gives, and leaves the rest to
dsc; a declared parameter with no default that the step does not give could
be refused before dsc runs, naming the document, the parameter and the
module's load as its likely cause.

## 116. A failed deploy step's log keeps dsc's words and not its resource's

**At GA:** after GA. A failed deploy step still refuses and names its step, and
the resource's own words are found by running it again by hand; keeping them in
the log can follow.

Found 2026-11-23 with problem 115: `run.log` keeps dsc's own error, *JSON:
expected value at line 1 column 1*, and none of what the resource itself
wrote, so the cause was not in the log and was found only by running the
resource again with its errors captured.

## 117. A Systems Tests result is labeled Core.System

**At GA:** after GA. A label in the estate's own test results; no user runs the
Systems Tests.

Found 2026-11-23 with the split of the System Tests and the Systems Tests
(ADR-0028, amendment 2026-11-23): `Get-XmipTestResult` labels every result
of a snapshot `Core.System`, a Systems Tests run's too, since the snapshot
does not say which suite rolled it.

## 119. Every mutual-TLS connection to a Storage node is a full handshake

**At GA:** after GA. A node reconnecting at failover spends a few milliseconds
on a full TLS handshake, and nothing is lost.

Found 2026-11-23 building problem 92: Xmip's TLS client keeps no session
(`configuration.rs` keeps no TLS 1.3 ticket), so each new connection to a
Storage node costs a full handshake, 1.8 ms on Linux and 4 to 8 ms on
Windows. It is most of a writing node's wait across a primary's stop in
order, 4.2 to 4.8 ms where the successor is promoted in 0.2 to 0.5 ms. By
the millisecond rule that wait is a defect. Needed: resumption, or a
handshake under a millisecond.

## 120. A successor reads its primary's stop late while a new connection to it opens

**At GA:** after GA. A successor reads its primary's stop 3 ms late on Linux, a
timing refinement that loses or misplaces nothing.

Found 2026-11-23 building problem 92: on Linux, while a writing node opens
a new connection to the successor, the successor reads its primary's
`Stopped` frame 3.1 to 3.4 ms late, where it reads it in 9 µs otherwise.
Not diagnosed.

## 121. A Message whose hand-on was refused at a primary's stop waits for its claim to lapse

**At GA:** required. A send refused as its Storage primary stops, a planned
switchover routine for patching, waits 30 s for its claim to lapse and arrives
twice at the far end.

Found 2026-11-23 building problem 92, and older than it: a send whose
hand-on Xmip Storage refused as its primary stopped is sent again only
once its claim lapses, `send_lease`, 30 s by default, and arrives twice at
the far end, though its claim, the same token and fence, is still valid at
the successor. The service's failover test sets `send_lease = "5s"` in its
cluster so that its files in flight arrive within the test; the lease
stands in until the claim is carried on.

## 122. On Windows a timing test of a whole copy exceeds its bound before any change

**At GA:** after GA. On Windows a timing test of a whole copy runs a
millisecond over its bound before any change, and the copy completes.

Found 2026-11-23 building problem 92: persist's timing test
`stopped::a_primary_handing_on_a_whole_copy…` takes 1.75 to 2.40 ms on
Windows against its 1.07 ms bound, built from the commit before the change
as well; on Linux it takes 0.38 ms. A Windows run of persist's timing
program fails it.

## 123. With three or more Storage nodes a standby not named can race the named successor

**At GA:** required. With three or more Storage nodes a planned switchover can
promote no one, so Messages wait until the stopped primary returns, the outage
high availability exists to prevent.

Found 2026-11-23 building problem 92: a primary stopped in order names the
first standby handed every write its successor. With three or more Storage
nodes another standby can ask for the same epoch at the same moment;
neither is then promoted, and the cluster waits for the former primary to
return, as it did before the switchover.

## 124. On Windows a Storage node's console stop takes seconds

**At GA:** after GA. A Storage node's console stop takes seconds on Windows, a
timing refinement that loses or misplaces nothing.

Found 2026-11-23 building problem 92: in the service's failover test a
Storage node run in a console took 4.5 s to stop on Windows and 0.2 to
0.3 s on Linux. No earlier figure exists to compare with.

## 125. On Linux and macOS a detached run's log is empty once the pwsh that started it exits

**At GA:** after GA. Logs of the estate's detached test and build runs on Linux
and macOS; development tooling only.

Found 2026-11-23 running the internal tests on another computer: there
`Start-Process` copies a redirected stream through the process that
started it, so once that pwsh exits the log stays at 0 bytes. Every run on
another computer leaves an empty log, its record's verdict and failures
whole. The cause is the estate's one starter of background processes
(`Start-XmipHiddenProcess`), so the System Tests' rolls, the builds and the
demo lose their logs on Linux and macOS too. A start through
`sh -c 'exec "$@" >log 2>err'` there is one way.

## 126. Two callers of ssh

**At GA:** after GA. Two callers of ssh, in the deploy resources and the test
tooling, both work; making them one is consolidation.

Found 2026-11-23 the same day: the Microsoft DSC resources reach a machine
through `deploy/dsc/msdsc/environment/EnvironmentSsh.ps1` and the Xmip
module reaches a test computer through `Invoke-XmipTestComputerShell`. One
concern, two homes.

## 127. A run of the internal tests beside a landing overwrites the landing's logs

**At GA:** after GA. The internal tests and a landing on one computer share a
log folder; development tooling only.

Found 2026-11-23 the same day: `Core.Internal` and a landing on the same
computer both write their part logs and the runtime copy under
`.local-work/landing`, so running both at once overwrites the landing's.

## 128. A topology test of the operator GUI fails under full parallelism

**At GA:** after GA. An operator GUI unit test times out under full parallelism
in the estate's own run, which users never run.

Found 2026-11-24 building Node capabilities: on Windows
`TopologySelectionTest.ASelectedLinkIsReadAgainFromEachPublicationAndClearedOnlyWhenItIsGone`
fails when xUnit runs every test at once, *Expected: "now: 6 handoffs…"
Actual: "6 handoffs…"*, a bUnit wait timing out before the republished
file is read. It passes alone and with two threads. Not proven to be load
alone.

## 129. The oauth2 and OPA technologies' reach off the machine is wired to nothing

**At GA:** after GA. Neither the oauth2 nor the OPA technology is linked into a
running node yet, so their unwired reach off the machine meets no user until
they are.

Found 2026-11-24 the same day: both technologies' builders carry an online
setting that nothing in production sets, before Node capabilities and
after. Their READMEs say they reach off the machine only where the node
declares the Node capability `online`; nothing passes it to them yet.

## 130. A `requires` word in the designer has no definition to go to

**At GA:** after GA. Going to a `requires` word's definition in the VS Code
designer is a convenience a moving user can do without at GA.

Found 2026-11-24 the same day: the VS Code designer offers `requires` on
work and `capabilities` on a node, but a required word has no
go-to-definition and no choices drawn from the words the nodes declare.

## 132. PowerShell lists a cluster's nodes in their names' order

**At GA:** after GA. The order a tester sees in the estate's PowerShell test
tooling, on which placement no longer depends.

Found 2026-11-24 the same day: `Get-XmipClusterNodeRole` sorts the nodes
by name, so a run's cluster file and the default `-Nodes` list come in
names' order, not the file's. Placement no longer depends on it (open
problem 104), but what the tester sees differs from the file.

## 133. The operator GUI's module cannot be verified on Linux

**At GA:** after GA. Verifying the operator GUI's module on a Linux developer's
computer; users install built packages.

Found 2026-11-24 running the internal tests on Linux: `Xmip.Operations`
targets Windows and phones through MAUI, and its build there stops at
NETSDK1147, the `maui-tizen` workload not installed, so `Core.Internal`
of `module/core/operation/gui` cannot pass on a Linux computer and the
module's other projects go unverified there.

## 144. A Storage handover leaves no record an operator can find

**At GA:** required. After a Storage failover no audit record, Event or surface
tells an operator it happened, where BizTalk operators read a failover in
Windows' event log and their monitoring.

Found 2026-11-24 by the same review: neither a hand-over nor a promotion
writes an audit record or raises an Event; one in-memory sentence, written
over by the next, and the epoch are all that say it happened. Readiness and
the switchover reach no ABI, CLI, PowerShell or GUI surface, and the
Resilience Report is not built.

## 150. A node opens no Promote unit a module library holds

**At GA:** required. A BizTalk user's custom C# pipeline component, rebuilt
from the .NET module template as a Promote unit, is refused by every node that
loads it.

Found 2026-11-24 building the packages for developers (ADR-0075): a
library holding a Promote unit is opened by the runtime's loader in a test
(`ffi/loaded_promotion.rs`), but a node refuses a `promote` claim
(`Libraries::open`) and runs no step entry (`configure::step::unrun`). A
loaded Promote unit is to become a unit a node opens beside the linked
standard units, its settings read from the module's declaration.

## 151. Only the Promote unit and the Work Process have a table across the module boundary

**At GA:** required. The custom C# decoders, disassemblers, encoders and map
helpers a BizTalk estate holds have no unit to cross the module boundary as;
only Promote and Work Process do.

Found 2026-11-24 the same day: Prepare, Demote, Transform, Validate as a
unit and Debatch have no table in `xmip_module.h` and no class in
`Xmip.Module`; a .NET Work Process unit needs the process's turn form
across the boundary; Rust has no export macro for a Promote unit.

## 152. No landing builds a .NET module or the template's content

**At GA:** after GA. Landing coverage of the .NET module template; its proof
runs on purpose and can gate the release a developer installs.

Found 2026-11-24 the same day: the proof that a module made from
`dotnet new xmip-module` promotes through the C ABI runs only on purpose
(an ignored test reading a library path from the environment), and no
landing builds the template's projects, so either can break unseen.

## 153. The PowerShell module and the GUIs reach a remote node through the native library

**At GA:** after GA. An operator's machine installs the native library with the
PowerShell module or Operation Desktop, as BizTalk's administration tools need
their own installation.

Found 2026-11-24 the same day: they reach another machine's node through
`xmip_operate.h`'s remote operator, so a machine with no installation
needs Xmip's native library, where ADR-0075 says code on another machine
reaches Xmip only over the operator API on HTTP/2 with no native library.

## 155. A Rust provider's module still compiles AGPL code into itself

**At GA:** after GA. Moving users write custom code in C#, whose module
boundary is Apache-2.0 already; the Rust route matters to Rust module authors
alone.

Found 2026-11-24 making the module boundary Apache-2.0 (ADR-0061,
amendment 2026-11-24): a Rust provider's contract compiles
`contract::export_contract!` from `xmip-core-contract`, which stays
AGPL-3.0-or-later, so a Rust module is not yet its author's to license as
a .NET one now is. Its permissive route is the crates.io `xmip-module`
crate ADR-0075 names, not built.

## 156. Eclipse and Visual Studio have no Xmip extension

**At GA:** after GA. Xmip's designer lives in VS Code, on which MuleSoft's own
Anypoint Code Builder is built, and a BizTalk developer runs it beside Visual
Studio.

The owner, 2026-11-24: *if possible include Eclipse and Visual Studio ...
If it is easy, do it.* It is not easy: Xmip's configuration rules live in
its language server, which speaks the Language Server Protocol, but each
editor needs a client extension of its own (Eclipse through LSP4E, in
Java; Visual Studio through a VSIX language client, in C#), and the
graphical designer is a VS Code webview with no counterpart in either.
Their text support is the cheaper half: one thin client each over the
same server.

## 157. A deployed switchover still spends milliseconds on a handshake and the key stores

**At GA:** after GA. A planned switchover spends milliseconds on a handshake
and on opening key stores; Messages wait that long and none is lost.

Found 2026-11-24 building open problems 134 to 143: a deployed-like
switchover on Windows (three Storage nodes, on-disk engines, the platform
key store, four writers) serves again 10.6 to 16.1 ms after the stop. Two
parts of that are not load: the third node's handshake, 2.7 to 4.5 ms
(open problem 119), and opening the key stores through DPAPI, 1.4 to
2.9 ms and 22 ms the first time. By the millisecond rule both are
defects.

## 158. A stop just after a node is told it follows still costs a handshake

**At GA:** after GA. A stop in the narrow window after a node is told it
follows costs a few milliseconds of handshake, a timing refinement.

Found 2026-11-24 the same day: a node opens its further connections to a
standby a few milliseconds after it learns the standby follows, so a stop
in that window costs a handshake, 6.0 ms in memory.

## 159. Giving up positions sometimes waits for a SQLite checkpoint

**At GA:** after GA. Giving up positions waits some 5 ms when SQLite
checkpoints during a primary's stop; timing only, nothing lost.

Found 2026-11-24 the same day: an unsynced SQLite commit can checkpoint
for 2.3 to 3.1 ms, so a stopping primary's giving up of its positions
takes about 5 ms where it takes 0.2 ms otherwise.

## 161. A failover test lost files once under the whole parallel run on Linux

**At GA:** required. Under load a Storage primary stopped in order can leave
the cluster without a primary until it returns, where a BizTalk user patches
SQL Server nodes one at a time and expects no outage.

Found 2026-11-24 the same day: `failover::every_file_dropped_arrives_once…`
missed files 20 to 23 and 25 to 39 once in a full Linux run of the
internal tests and passed in every rerun, alone and whole.

*Narrowed 2026-12-05.* Late, not lost, and by the switchover's design. A
primary stopped in order waits for its successor's answer, that it kept
the next epoch, only within the silence (`[tuning] storage_silence`, 500
ms in this test, a second by default; `standby/succession.rs`,
`hand_over`, and `StorageNode::stop`), and the successor answers only
once it has synced what it took and kept that epoch durable, disk syncs a
loaded machine stalls past it. The primary then ends without
acknowledging the epoch, and a successor not acknowledged is promoted
only where every Storage node listed answers again, the stopped primary
among them (`standby/finding.rs`, `unrivalled`; ADR-0056, amendment
2026-11-24, open problem 134), so the cluster has no primary until the
former one returns; the test starts it again only after its 30 s. Every
write waits meanwhile, so everything after file 24 waited. persist's
`standby/tests/handover.rs`,
`a_successor_keeping_its_epoch_past_the_silence_leaves_one_primary_of_the_epoch`,
shows the same on purpose. The failover test now says, when files are
missing, what lies in the drop directory, what each node still running
publishes — a successor not promoted says why — and what each node
audited. Needed: the owner's word on whether the primary waits for its
successor's answer for as long as it hears the successor, which says it
is there while its disk syncs, so a slow disk lengthens the stop rather
than leaving the cluster without a primary; the disk's time is never held
to a bound (ADR-0018, amendment 2026-11-09).

## 162. A test computer's folder can make a socket path too long

**At GA:** after GA. A socket path's length in the estate's test computer
tooling, which no user runs.

Found 2026-11-24 the same day: a test computer's folder named in its
computer file becomes part of a Unix socket path, and `w/switchover2`
pushed one past 107 bytes, so a run failed without saying why. The
tooling is to refuse or shorten such a path in words.

## 163. A test computer's answer is rebuilt by PowerShell's CLIXML reader

**At GA:** after GA. How the estate's test tooling reads a test computer's
answer; development tooling only.

Found 2026-11-24 building open problems 145 to 149: what a test computer
answers is still deserialized here as CLIXML, which rebuilds objects from
what the other computer wrote. Answering as JSON would leave nothing to
rehydrate.

## 164. The internal tests with every feature still unify features across crates

**At GA:** after GA. A check of crate features in the estate's internal tests;
users install built releases.

Found 2026-11-24 the same day: only the default build is checked for each
crate alone; the test run with every feature unifies the features of all
the crates named, so a crate that builds with every feature only through
another's is not caught.

## 165. A send to a test computer takes 11 to 25 seconds on a busy machine

**At GA:** after GA. How fast the estate is sent to a test computer;
development tooling only.

Found 2026-11-24 the same day: the walk takes 1.9 s idle and some 200
`git check-ignore` processes add about 2 s; under load the whole send
takes 11 to 25 s. The ssh sessions, the module import per remote command,
the walk itself and the 5 s slot poll are untouched.

## 166. A send runs whichever `tar` comes first on the path

**At GA:** after GA. Which `tar` the estate's test tooling runs; development
tooling only.

Found 2026-11-24 the same day, older than it: started from Git Bash, GNU
tar read `D:` in the archive's path as a host and the send failed.

## 167. A Pester failure of the internal tests is named only in its part's log

**At GA:** after GA. Where the estate's internal test record names a Pester
failure; development tooling only.

Found 2026-11-24 the same day: cargo and dotnet failures are recorded one
per crate or project and test, but a Pester failure, the root's or a
module's, is named only in the part's log, the run's record carrying its
last lines.

## 182. The domain controller as the network's way out has not run on a machine

**At GA:** after GA. Users put nodes on networks they already route; the domain
controller as the network's way out serves an isolated environment Xmip's
templates build.

Found 2026-11-24 building it (ADR-0015, amendment 2026-11-24): the
templates make the gateway machine's second adapter, its NAT and what
keeps that adapter out of DNS, NetBIOS and inbound traffic, tested with
mocks alone. Unknown until the first Hyper-V run: whether Netlogon
registers the uplink's address again every hour (`DnsAvoidRegisterRecords`
is not set; each later run finds and removes such a record), whether
`netsh routing ip nat` and its dump on Windows Server 2025 match the
2008 R2 reference the template reads, and whether answers coming back
through the NAT pass the uplink's inbound block rule. Needed: a run on
the Hyper-V environment with the machine of a node that declares `online` reaching
past the network, each of the three observed and recorded.

## 183. A deploy step's refusal is buried in terminal color codes

**At GA:** after GA. A deploy step's refusal already carries its reason, buried
among terminal color codes; an operator can find it, and plain text can follow.

Found 2026-11-25 in the owner's redeploy of the Hyper-V environment:
`Invoke-XmipDeployStep` refused EXTTX1 with *dsc set exit 2* followed by
what dsc and both pwsh hosts wrote to standard error, every PowerShell
error formatted for a terminal, so the words that said why, *Job for
xmip-EXTTX1.service failed because a timeout was exceeded*, sat between
hundreds of `\x1b[31;1m` and `\x1b[36;1m` escapes, each twice. Needed:
the resource scripts and the remote pwsh write plain text
(`$PSStyle.OutputRendering = 'PlainText'` where they start), the refusal
says each distinct line once, and a test that a refusal carries no escape.

## 184. Two Storage succession tests fail under a full parallel run and pass alone

**At GA:** after GA. Two Storage succession tests fail only under a loaded
parallel run, where the failure was the intended refusal to promote a standby
still copying.

Found 2026-11-25 by two workers' full runs: the runtime's
`storage::tests::a_node_reaches_the_storage_nodes_listed_and_reads_on_as_the_primary_stops_in_order`
failed once with *a Storage node finding its primary … copying, not
promoted until ready*, and a persist Storage succession test failed once;
each passed alone, the first 3 of 3 in 0.35 to 0.43 s. Needed: what each
waits on found, and the wait bounded by the event, never by more time
(the millisecond rule), so a loaded machine changes nothing.
## 185. Core.System and Core.Systems run the same roll

**At GA:** after GA. The two System Tests suites are the estate's own rig; no
moving user runs a roll.

Found 2026-11-25 building the switch: the owner, *System Tests tests the
internals, Systems Tests tests how nodes interacts*, and both suites stay,
each taking `-Process`, `-VirtualMachine` or `-Container`; but nothing yet
differs in what the roll runs, only the suite's name in records and status.
Needed: the Systems Tests' own tests of how the nodes interact, and the
System Tests' of the internals, each the suite's alone.

## 186. A far end's SFTP port and `--slice --bind` to one far end are reached by no run

**At GA:** after GA. Code no run reaches and no user configures; whether to
delete or keep it can wait.

Found 2026-11-25: with every far end on a machine of its own or a process of
its own, the far end the rig served on the host is deleted, so
`configure::placed::FAR_END_PORT` and `xmip-service --slice --bind` to one
far end are left without a caller. Needed: the owner's choice, delete or
keep.

## 187. Ansible makes no far end's machine

**At GA:** after GA. A far end's machine is System Tests scaffolding that msdsc
already makes; a user's nodes are deployed by templates of their own.

Found 2026-11-25: `deploy/dsc/ansible` has no role for a System Tests far
end, where msdsc places and starts one. Needed: the role, or a refusal
naming msdsc.

## 189. How a run runs is not shown beyond PowerShell

**At GA:** after GA. Whether a test run ran as processes, machines or
containers matters to the estate's testers, not to an operator watching
Messages.

Found 2026-11-25: `[run] runs_as`, `Process`, `VirtualMachine` or `Container`, is
in the run's record and `Get-XmipTestStatus`, but not in operate's
`RunHeader`, the ABI or the operator views. Needed: the run line says it.

## 190. The account's own Xmip folder is found twice

**At GA:** after GA. Two spellings of where an account keeps its Xmip folder is
duplication inside the estate; nothing a user configures or sees changes.

Found 2026-11-25: `runtime::signed::own_folder` (Rust) and
`Get-XmipAccountFolder` (PowerShell) each spell where an account keeps its
Xmip state. Needed: one, the other asking it through the ABI.

## 196. No network Stream without TLS is received by the assembled service

**At GA:** required. A plain TCP, MLLP or UDP Receive Location refuses every
sender without a TLS client certificate, where BizTalk's MLLP adapter takes
such HL7 senders daily.

Found 2026-11-25 linking far ends: a node built with the `ip` identifier
refuses every Stream over a network transport not mutually authenticated by
TLS, because no authenticator verifies `ip`, so no UDP or plain TCP Receive
Location of xmip-service is proven receiving; only POP3 is. Needed: an
authenticator for `ip`, or the refusal said in words at the Location.

## 197. The serial technology opens every port 8N1

**At GA:** after GA. Serial parity matters for HART modems and M-Bus level
converters, lines neither BizTalk nor MuleSoft drives, and 8N1 serves every
other serial device.

Found 2026-11-25 with the pseudo-terminal far ends: a HART modem speaks odd
parity and an M-Bus level converter even, so neither works on a real line
until a Location can set parity. Needed: parity, data and stop bits on a
serial Location, each protocol's default its own.

## 200. A Journey retried after its turn failed on a timer is written Active

**At GA:** required. An operator who retries a Journey that failed on its timer
sees it Active and queued, not waiting on its timer where it stood.

Found 2026-11-25 building Retry and Dismiss of a Work Process Journey: a
Journey whose turn failed while it waited for its timer, without failing its
Instance, is written Active when retried, where it waits. Needed: it goes
back to waiting, as a retried deadline turn of a failed Instance does.

## 201. A retried Journey goes to the end of its Work Process's queue

**At GA:** required. A retried Journey goes to the back of its Work Process's
queue, so a later Message of the same key overtakes it, breaking the order a
BizTalk sequential convoy keeps.

Found 2026-11-25 with 200: unless its Instance failed or a Correlation
blocks, a later Message of the same key can be turned before the retried
one. Needed: a retried Journey turned in its own order.

## 202. A node's published Instances are current only for what it turned

**At GA:** required. In a cluster of several nodes the live view shows an
Instance another node turned as it was, a stale Waiting or Failed, where
BizTalk's console reads one MessageBox.

Found 2026-11-25 with 192: a node publishes the newest 20 Instances of each
Work Process, but only for Instances it read at start or turned itself, so
one turned by another node of the cluster is shown as it was. Needed: the
window read from the Ledger, or each node's turns published to the others.

## 203. The VS Code designer is not checked with data objects

**At GA:** after GA. The process and BPMN crates already read and test BPMN
data objects, so only a test in the VS Code designer is missing.

Found 2026-11-25 with 191: a Work Process design keeps an Instance's values
in BPMN data objects, which the process and bpmn crates read and test, but
no test opens such a design in the VS Code designer. Needed: that test.

## 205. A writer's first audit record still reads the file back to its chain

**At GA:** after GA. A writer's first audit record takes a read that grows with
the audit file; nothing is lost or misplaced, and the cost is paid once per
writer.

Found 2026-11-25 resolving 180: a writer's first record in a process finds
its chain's last record by searching the audit file back from its end, now
at the disk's reading speed but growing with the file. Needed: each
writer's chain head kept beside the file, so a first record costs the same
in any file.

## 206. A newly built program's first start on Windows waits before its first line

**At GA:** after GA. A wait of up to four seconds at the first start of a newly
built program on Windows is paid once per build, never per Message.

Found 2026-11-25 resolving 180: the first start of a newly built image took
0.4 to 4 s on Windows before its first line, the operating system's, paid
once per build, since each far end's image is a hard link to it. Needed:
what Windows does in that time measured and named, and whether a signed or
excluded image is spared it.
## 207. An Ethernet Receive Location takes every frame its interface carries

**At GA:** after GA. Raw Ethernet frames are neither a BizTalk adapter nor a
MuleSoft connector, and until a Location filters by EtherType it suits a
dedicated interface.

Found 2026-11-25 linking Ethernet on a kernel link: the raw socket is bound
to every EtherType (`ETH_P_ALL`, the only one nix's `SockProtocol` names for
it) and the transport takes whatever its link hands it, IP among it, each a
Stream; and the transport says a read of its link returns at once, which a
kernel link's does not. Needed: the Location's EtherType filtered, and the
waiting said per link.

## 209. Windows nodes run in Linux containers

**At GA:** after GA. Only the System Tests' container runs give Windows nodes
the Linux build, and BizTalk runs in no container, so a moving user loses
nothing.

Found 2026-11-25 resolving 188: a run in containers gives every node and
far end the Linux build; the Windows Server Core containers on containerd of
ADR-0015's amendment of 2026-11-23, with the isolation the owner chose on
2026-11-25, are not built. Needed: containerd and the Windows Containers
feature, Windows builds given to them, and a network where a Linux and a
Windows container find each other by name.

## 210. A roll in containers that ends on its own leaves its containers

**At GA:** after GA. Containers left after a roll that ends on its own belong
to the estate's test rig, which no user runs.

Found 2026-11-25 resolving 188: a roll that ends by `-Rounds` or `-Duration`
leaves its containers running until the cluster's next start, since
`Stop-XmipTest` refuses a run that has ended. Needed: the end of the run
takes them away.

## 211. Runs in containers are unproven on Podman

**At GA:** after GA. Proving runs in Podman's containers is work on the
estate's rig; how a user runs a node is the user's choice.

Found 2026-11-25 resolving 188: `-Container` ran in WSL containers on
Windows; the Linux test computer has no Podman, and installing it takes
root. Needed: Podman there, and a run in its containers.

## 212. WSL containers are made one after another

**At GA:** after GA. Making the test containers one after another costs minutes
before a roll, and only the estate's testers wait for it.

Found 2026-11-25 resolving 188: `wslc` makes, fills and starts one
container in about 12 s, so seventeen take some 3.5 minutes before the roll
starts. Needed: made side by side.

## 213. A Google Location's bearer token expires within the hour

**At GA:** required. A Google Location stops working within the hour as its
bearer token expires, until an operator sets the secret again by hand.

Found 2026-11-25 linking google-cloud-storage and google-pub-sub: they
present the bearer token the Location's secret holds, and a token Google
issues lives an hour at most, so an operator sets it again before then.
Needed: a service account's key exchanged for a token as the Location
connects (a signed JWT, RFC 7523).

## 215. A test computer's copy fails the Offline test until fetched

**At GA:** after GA. A test computer's offline check needs one fetch first; the
estate's rig alone.

Found 2026-11-26 on a newly made test computer folder: Cargo.lock is not
tracked, each start's copy removes it, and nothing fetches every
platform's packages there, so `cargo metadata --offline` fails until one
`cargo fetch` is run in the copy. Needed: the test computer's setup
(`Install-XmipTestComputerLibrary`) fetches.

## 216. A declaration's documentation links to code it is built without

**At GA:** after GA. Developer documentation that does not build without the
implementation is the estate's documentation gate; no Message or operator meets
it.

Found 2026-11-26 with the transports' and contracts' declarations: a
crate's root documentation names items behind its default feature, so
`cargo doc --no-default-features --features declaration` reports
unresolved links in declaring crates — file and http among the
transports, nine of the twenty contracts — and stops with an error on
http. No gate builds the documentation that way. Needed: a crate's root
documentation whole in either build, and a gate that builds it.

## 217. The runtime's catalogue carries no contract

**At GA:** after GA. The editors cannot list the contracts a Validate step may
name, so an author types `xml-schema` or `csv` by hand meanwhile.

Found 2026-11-26 giving the contracts their declarations: a Validate
step names a contract by its `format`, the contract's
`declaration::NAME`, and the catalogue's `Carried` holds settings and
schemes alone, so no surface can offer a step's `format`; and no process
carries a contract at all — a node's start carries transports only, since
it refuses a Location naming a contract (arrival validation is decided,
not built), so a Location's contract settings are held to no
declaration. Needed: whether `Carried` takes the name or `format` names
the module, and the gathering crate's `CONTRACTS` carried as
`Capability::Contract`.

## 218. Wireless M-Bus is proven on no receiver stick

**At GA:** after GA. Wireless M-Bus receiver sticks are no BizTalk adapter or
MuleSoft connector, and proving one on real hardware can follow.

Found 2026-11-27 giving wireless M-Bus a receiver stick on a serial port
(ADR-0015, amendment 2026-11-27): the stick's protocol, IMST's Wireless
M-Bus Gateway host controller interface, is written from its document,
version 2.4, and proven only against Xmip's own stand-in, `stick::Stick`,
on a port in process and on a pseudo-terminal pair. What the document
leaves open is open here too: its table gives the send request as the
radio modules' alone, where its section names the iU891A-XL too; the
sticks' power range is "TBD"; and its document state is "wip". Not built:
the stick's encryption and decryption, its device list and keys, which an
encrypting meter's telegrams need. Needed: one iU891A-XL or iU893A-XL on
the test computer, and the transport driven through it.

## 219. A LoRaWAN Send Location reaches only a Class C device

**At GA:** after GA. LoRaWAN is neither platform's, and a Send Location that
reaches Class C devices alone can grow to Class A later.

Found 2026-11-27 giving LoRaWAN the packet forwarder protocol (ADR-0051,
amendment 2026-11-27): a Send Location sends each frame down at once, on
its `frequency` at its `data_rate`, where a Class C device listens between
its uplinks. A Class A device, most battery devices, listens only in the
two receive windows just after its own uplink, so a Stream sent to one is
transmitted when it hears nothing. Needed: a Send Location holding a
Stream for a Class A device until its next uplink, and sending it in that
uplink's first window, timed from its `tmst`, as a confirmed uplink's
answer already is; and a device's class a setting.

## 220. macOS's own git is below the estate's floor

**At GA:** after GA. Git below the floor on macOS touches only the estate's own
macOS test computer; a node needs no git.

Found 2026-11-27 running Core.Estate on a macOS 15 test computer (ADR-0028,
amendment 2026-11-27): its git is Apple's, 2.39.5 of the Xcode command-line
tools, where `prerequisite.toml` sets 2.56 and the estate needs 2.41's
`for-each-ref --format=%(ahead-behind:HEAD)`, which `Get-XmipStatus` counts
commits ahead and behind with. Five tests fail there on it, one of
`test/Invoke-XmipGit.Test.ps1` and four of `test/Publish-XmipChange.Test.ps1`,
each with git's *fatal: unknown field name: ahead-behind:HEAD*.
`prerequisite.toml` installs git on macOS through Homebrew, which that
computer has not, and which an administrator installs. Needed: a git at the
floor on a macOS test computer, for its account alone, or the probe refusing
a git below it.

2026-12-03: XMIP-MAC01 has git 2.56.1 for its account, built from
kernel.org's release under `~/.local` and first on its `PATH`, its digest
checked against kernel.org's list, with no administrator (the device-local
`install-user-git.sh` beside its other scripts). Left: `prerequisite.toml`
still installs git on macOS through Homebrew alone, and the probe does not
refuse a git below the floor.

## 221. The deployment's tests fail on macOS before what they test

**At GA:** after GA. Deployment tests failing on a macOS test computer before
what they test are the estate's rig's matter; no user runs them.

Found 2026-11-27 running Core.Estate on a macOS 15 test computer: five tests
of `test/DeployEnvironment.Test.ps1` — a second run of the environment
refused, twice, and three of msdsc's — reach `Get-XmipDeployHypervisor`,
which refuses a host making no virtual machine Xmip deploys, as macOS makes
none (ADR-0015, amendment 2026-11-25), before the lock and the steps they
test. Needed: those tests given a host's hypervisor, or said SKIPPED where
the host makes none.

## 222. The System Tests do not run on a test computer

**At GA:** after GA. Starting the System Tests on a test computer is the
estate's rig, which users never run.

Found 2026-11-27 starting one node of every role on a macOS 15 test
computer: `Start-XmipTest -Suite Core.System` with `-Cluster`, `-Nodes` and
`-ComputerName xmip-mac01` is REFUSED before anything is sent, *-ComputerName
belong to Core.Estate and Core.Internal, not Core.System*, as
`Get-XmipSuiteSwitchRefusal`'s table gives it to the `pester` and `internal`
kinds alone (and its sentence says belong for belongs). So the node was
started by hand: the estate sent by a Core.Estate run, then, over ssh,
`pwsh` in the copy, the module imported and `Start-XmipTest -Suite
Core.System` run there, with the environment the copy's runs are given and
outside the copy's lock, which the next send does not wait on. Needed: the
rolls taking `-ComputerName` as the internal tests do, sent, started,
observed and stopped by `Get-XmipTestStatus`, `Get-XmipTestResult` and
`Stop-XmipTest -ComputerName`.

## 223. A run's placement is refused only after its build

**At GA:** after GA. A run refused only after its build costs the estate's
testers time, never a user's Messages.

Found 2026-11-27 starting the System Tests with one node of every role on a
macOS 15 test computer: one node in `-Nodes`, its `-NodeRole`
'operational,monitoring,executing,development,storage', and no
`-NodeCapability`, passed every check `Start-XmipTest` makes, built for 22
minutes, and the roll ended before its first snapshot: *REFUSED: no node
satisfies work requiring serving Receive, firewall-party-e; considered* the
one node, *(operational,monitoring,executing,development,storage; declares
none)*, and
the same for firewall-party-d, erp-direct and order-approval-module, the
Node capabilities the Reference Environment's work is placed by. A node's
roles are refused before anything starts (`Get-XmipNodeRoleRefusal`,
ADR-0055); the placement of the cluster's work on its nodes' capabilities
is refused by the roll, after the build. Neither
`test/core/system-test/README.md` nor `Start-XmipTest`'s help names the capabilities a run of named nodes needs.
Needed: the placement asked before the build, as the roles are, and those
capabilities said where `-NodeCapability` is.

## 224. A System Tests node is its own Storage only under a Storage name the Reference Environment gives

**At GA:** after GA. The test roll's node file keeps the Reference
Environment's Storage names, while a user's own cluster file names its own
Storage nodes.

Found 2026-11-27 starting one node of every role on a macOS 15 test
computer. Each served node's file is sliced from the Reference Environment
compiled into the roll (`reference_environment::CLUSTER`, `include_str!`
of `configuration/Xmip-reference-environment.xmip`), whose `[storage]
nodes` names its two Storage nodes; `served::given::cluster_text`
rewrites an entry to a loopback
address only where a run's Storage node has that name, and never reads the
`[storage]` `Write-XmipTestCluster` writes into the run's own file. So a node
of the tester's own naming with the storage role refused at accept-work,
*no Storage node answered*, each of the two named, *resolving the peer:
failed to lookup address information*; and a run of the first Storage node
alone still lists the second, so its one Storage node is one of several, stays *a standby Storage node,
epoch 0, ready*, and refuses the same way, where a node whose `[storage]`
lists none is the only one, embedded (`runtime/src/storage.rs`). Not
macOS's: it is in the code every system runs. Needed: the served file's
`[storage] nodes` taken from the run's nodes by their role, and none where
one node is the cluster's only Storage node.

## 225. A roll dies at its first line once the pwsh that started it ends

**At GA:** after GA. A roll or a web monitor the module starts dies off Windows
once its starting pwsh ends; nodes run by systemd or launchd are untouched.

Found 2026-11-27 on a macOS 15 test computer: the roll ended seconds after
it started, its log and errors empty, and the audit holds *panicked at
.../std/src/io/stdio.rs:1209:9: failed printing to stderr: Broken pipe (os
error 32)*. `Start-XmipSystemTestRollProcess` starts the roll through
`Start-XmipHiddenProcess`, `Start-Process` with `-RedirectStandardOutput`
and `-RedirectStandardError`, from the detached build's pwsh, which then
ends. Off Windows, PowerShell gives the child pipes, not the files (`lsof`
lists its descriptors 0 to 2 as PIPE), and copies them into the files while
it lives: a probe started that way wrote both lines while its starter
lived, and once its starter had ended each write failed with exit code 1.
So the roll's first line after its build has ended ends it, and what it
was about to say is lost; started from a pwsh that waited on it, its
refusal reached its log. Tried on macOS; Linux's PowerShell starts
processes the same way. The same holds for whatever else
`Start-XmipHiddenProcess` starts with its output redirected and outliving
its starter. Needed: a process that outlives its starter given the files
themselves, on every system.

Seen on Linux 2026-12-04, on the Linux test computer: a roll of the
Reference Environment started every node, each *accepts work*, and ended a second later, its log and
errors empty, whether the ssh session that started it had ended or not; a
probe started by `Start-Process -RedirectStandardOutput` from a pwsh that
then ended failed its first `echo` with *I/O error*.

## 226. A node's own Storage does not open on macOS outside a login session

**At GA:** after GA. BizTalk never ran on macOS, and a macOS node started as a
daemon already refuses in words and can start with the file key store
meanwhile.

Found 2026-11-27 on a macOS 15 test computer, over ssh, with nobody logged
in at its screen: a node of every role, its own Storage node, refused at
accept-work, *did not open: the store's data key: key store: keychain: User
interaction is not allowed.* A `[store]` naming no key store takes the
platform's, on macOS `xmip-core-secret-keychain`, whose key-encryption key
is an item of the login keychain, locked until its owner logs in at the
screen; `security show-keychain-info` over the same ssh is refused the
same way. With `[store] key_store = "xmip-core-secret-file"` the same node
started: its signed slice activated, RocksDB and SQLite opened, Storage
served over mutual TLS, *accepts work*, and stopped when its input ended,
drained in 21 ms. A node started by a test computer, over ssh or as a
launchd daemon has no login session; one started inside a developer's
login session was not tried. The keychain crate's README still says *Not
run on macOS*. Needed: the key store a macOS node takes by default opening
without a login session, or the node refusing it in words before it
starts; and the keychain crate's tests run on macOS.

## 229. Bluetooth is proven on no radio and against no other RFCOMM stack

**At GA:** after GA. Bluetooth to phones and scanners is no BizTalk adapter or
MuleSoft connector; Xmip to Xmip on Linux works, and real radios and pairing
can follow.

Found 2026-11-27 giving Bluetooth the kernel's L2CAP sockets (ADR-0015,
amendment 2026-11-27): a Location reaches a controller through them on a
dynamic PSM, 4097 unless it names another, with Xmip's own RFCOMM above,
and it is proven only between two virtual controllers the crate makes over
`/dev/vhci`, Xmip at both ends. A phone, a barcode scanner or a laptop
serves RFCOMM on PSM 3 and names its server channels in SDP; on Linux PSM 3
is the kernel's RFCOMM's, so Xmip's never meets theirs, and no SDP record
is read or offered. The channel opens at the kernel's default security,
low, with no pairing and no encryption, and the virtual controllers have
no Secure Simple Pairing, so what a real controller with it asks of such a
channel is unproven. Needed: Xmip's RFCOMM reaching PSM 3 — through the
kernel's RFCOMM sockets, or PSM 3 itself with a privilege the owner grants
— and SDP; a Location's security and pairing through `bluetoothd`'s agent;
and a Stream carried both ways with an independent stack on a real radio:
Windows' on the owner's laptop, and a phone's, against the Linux test
computer's own controller.

## 230. A Bluetooth Location reaches a controller on Linux alone

**At GA:** after GA. Bluetooth on Windows and macOS extends what neither
platform offers, and Linux nodes carry it today.

Found 2026-11-27 with problem 229: off Linux a Location's device address
is refused as its transport is opened, saying so, and `xmip-service` links
bluetooth on Linux alone. Windows gives a program no L2CAP socket, only
RFCOMM's (Winsock's `AF_BTH`), and macOS reaches a controller through its
IOBluetooth framework, which the crate does not call. Needed: for each
target, whether Xmip's RFCOMM rides what the system gives or the target
speaks the system's RFCOMM, and the transport linked where it reaches a
controller.

## 231. Two Bluetooth Receive Locations on one controller need two PSMs

**At GA:** after GA. Until they share one listener, two Bluetooth Receive
Locations on one controller each take a PSM of their own, and no moving user
relies on Bluetooth.

Found 2026-11-27 with problem 229: each Receive Location binds a listener
of its own at its controller and PSM, and serves whichever server channel
a peer opens on it, so a second Location at the same controller and PSM is
refused as the node starts, the PSM taken. RFCOMM serves every server
channel on one channel to its PSM. Needed: the Locations of a node at one
controller and PSM sharing one listener through `transport::Sharing`, as a
serial port's do (ADR-0064, amendment 2026-11-15), each taking the data
links of its own server channel.

## 232. Thread, Zigbee and WirelessHART are proven on no radio but Linux's virtual pair

**At GA:** after GA. Thread, Zigbee and WirelessHART devices are no BizTalk or
MuleSoft integration, and proving them on real radios can follow.

Found 2026-11-27 giving the three an IEEE 802.15.4 interface of Linux's
kernel (ADR-0051, amendment 2026-11-27): each is proven only through the
two radios `mac802154_hwsim` makes, whose air loses nothing, between ends
that are both Xmip's own. A device of another maker is not reached: Thread
here is uncompressed IPv6 over 6LoWPAN with no header compression, no Mesh
Link Establishment, no commissioning and no MAC security, all of which a
Thread device requires; Zigbee has no network formation or joining, no
network or APS security and no route past one hop; WirelessHART's MICs
are zero, with no network or session key and no join. Needed: an 802.15.4
transceiver Linux's MAC drives on the test computer, and a device of each
technology on its air.

## 233. WirelessHART's time slots are not kept on an 802.15.4 interface

**At GA:** after GA. WirelessHART's time slots matter only for a mesh neither
platform reaches, and a gateway's own interface is the likelier way in.

Found 2026-11-27 (ADR-0051, amendment 2026-11-27): IEC 62591 is a
time-slotted, channel-hopping mesh — ten-millisecond slots on a clock the
network shares, each link in its slot on its channel — and the kernel's
MAC sends at once on one channel once the air is clear. The slots are the
device's own count (`tdma::Superframe`), stamped on its answers and shared
with no gateway, so a device that transmits and listens in its slots alone
is not reached and the timing is unproven. Needed: a MAC that keeps a
network's slots and channels, which an 802.15.4 interface's does not, or a
WirelessHART gateway's own interface to the mesh.

## 234. A node's Locations on one 802.15.4 interface each hear every frame

**At GA:** after GA. Several 802.15.4 Locations on one interface hear each
other's frames only on radios neither platform offers; one Location per
interface works meanwhile.

Found 2026-11-27 proving the three on one pair of radios (ADR-0015,
amendment 2026-11-27): the kernel hands every frame sent to an interface
to every socket bound to it, and each Location opens a socket of its own.
So a frame meant for one Location is read by every other too: a Thread
Receive Location takes a datagram for another port as a protocol error,
and a Zigbee Send Location waiting for its acknowledgement takes another's
frame as an acknowledgement of something else, so two Locations of a node
on one interface fail each other, and the service test carries the three
one at a time. Needed: the Locations of a node naming one interface
sharing its one socket, each taking its own frames and keeping the others'
for them, as LoRaWAN's Locations share the gateways' socket
(`transport::Sharing`; ADR-0051, amendment 2026-11-27).

## 235. A test computer's copy in a longer folder puts the service tests' endpoints past a Unix socket's path

**At GA:** after GA. A test computer's copy folder too long for a Unix socket
path affects the estate's rig; a deployed node keeps its sockets in its own
folder.

Found 2026-11-27 running the root's tests on a Linux test computer from a
copy in `w/xmiptest-reference`, the `folder` its
`.local-work/test-computer/<name>.toml` names: `door` and `failover`
refused their node at accept-work, since its local operate endpoint,
named for the test's folder and the node, would be a Unix domain socket at
a 115-byte path in the run folder beside the copy, where such a path holds
107. From `w/xmiptest`, ten bytes shorter, it is 105, and both tests pass
from the longer copy with `XMIP_RUNTIME_DIRECTORY` naming a shorter folder
only its owner writes. So the folder a test computer's copy takes has a
limit nobody is told of. Needed: the tests' endpoints named short enough
for any folder `Start-XmipTest -ComputerName` takes, or the folder refused
in words before a run.

## 236. The examples are built and tested by nothing

**At GA:** after GA. The C, Go, Java and Python examples are unproven, not
known broken, and the loader they show is tested in the runtime.

Found 2026-11-28 mounting them at `example/` (ADR-0016, amendment
2026-11-28; the owner, that day: *Mount them all*). The C and C++, Go, Java
and Python contracts were written against `xmip_module.h` as it stood in
September, and since their gate went on 2026-10-05 (ADR-0042, amendment
2026-10-05) nothing has compiled one, run its own tests (`go test`, the
plain Java checks, the standard-library Python checks) or opened its library
as a node would, so whether each still answers today's header is unproven
and an example can drift from the boundary it shows. C and C++ build with
the compiler Rust already requires; Java and Python are optional
prerequisites for the Event bindings; Go is in `prerequisite.toml` no more.
Needed: on a test computer, each example built as a shared library against
`module/foundation/abi/include`, its own tests run and its library opened
through the runtime's loader, SKIPPED in words where a toolchain is absent,
Go back as an optional prerequisite; and the owner's word on whether that
is the estate's work, since an external module handles its own compilation
(ADR-0042, amendment 2026-11-05).

## 237. The xrust engine reads XML with a parser of its own

**At GA:** after GA. Which XML reader the XSLT engine parses with is the
estate's rule of one reader per format, settled once the engine runs a moving
user's maps.

Found 2026-11-28 mounting `xmip-core-transform-xrust`: `xrust` parses the
stylesheet and the document it transforms with `xrust::parser::xml`, a
second reader beside the estate's one, `codec::xml` over `quick-xml`
(ADR-0044, amendment 2026-11-13). `sxd-document` is the one precedent, kept
as the XPath engine's evaluation model and filled from codec's reader.
`test/ThirdParty.Test.ps1` names no `xrust`, so it passes; adding it as the
technology's own backend would admit the second reader the gate exists to
keep out, so it was not added. Needed, with problem 53: `xrust`'s tree
filled from codec's reader, or the owner's word that an XSLT engine reads
XML its own way as the XPath engine evaluates its own model.

## 238. Diagnosis and migration have their homes and no code

**At GA:** required. Without BizTalk's bindings, schemas and maps read into
Xmip, a moving BizTalk estate is rebuilt by hand, where Microsoft ships a
migration tool toward Logic Apps; diagnosis can follow.

Found 2026-11-28 mounting `xmip-core-diagnose` and `xmip-core-migrate`
again (ADR-0058, amendment 2026-11-28): searched that day, nothing in the
estate is plainly either. Nearest to diagnosis, each left where it is:
observe's advice on a step past its millisecond and on a backed-up Receive
Location (`.src/advice.rs`, `.src/advice/backlog.rs`), which says a cause
from published figures; the worst leaf and its evidence beneath a scope,
on every surface; the monitoring role's record of a node that did not
answer (`runtime::plane::gather`). Nearest to migration: nothing reads
another product's configuration. Migration mounts as a Capability, where
ADR-0058 had it, though no Message waits for it, the test that clause 4
asks first. Needed: the owner's word on whether observe's advice is
diagnosis, the first piece of each (BizTalk's bindings read into an Xmip
Application, in the Suggested order's phase D, for migration), and
migration's domain.

Narrowed 2026-12-03: ADR-0076, proposed, makes the capacity advice
diagnosis's first code and moves observe's advice with it (problem 275);
the owner's word on that record answers the first question.

## 241. The VS Code extension falls short of the UI rules

**At GA:** after GA. Developers design in the VS Code extension as they did in
Visual Studio or Anypoint Studio, and its missing tooltips, keyboard canvas and
help links can follow.

Found 2026-11-28 holding every surface with a user interface against
`doc/governance/ui-style.md`: its section 1, the tooltips, and the items of
its section 2, which the four problems 241 to 244 cite by number. The
extension's colors are VS Code's own tokens, so its themes follow the
editor's, high contrast included; its
edits undo with Ctrl+Z; its commands stand in the Command Palette; and the
language server's hover and completion explain each key. What is missing,
in `module/core/operation/gui/vscode/extension`:

- **Tooltips** (section 1): no button of either webview has one, the
  designer's kinds, Set, Remove and Add and the process designer's Connect
  and Compile among them (`webview/designer.ts`, `webview/process.ts`).
  Small.
- **Keyboard and names** (item 1): the Work Process canvas is mouse only,
  no shape or flow taking focus or a key (`webview/process.ts`), medium;
  the routes canvas is an `svg` of `role="img"`, so the nodes inside it
  never reach a screen reader (`webview/routes.ts`), small; a value input
  has no name of its own and every row's Set and Remove share one
  (`webview/designer.ts`), small; a focused route node loses its outline
  (`media/designer.css`), small.
- **200 % zoom** (item 3): fixed widths do not reflow in a narrow pane
  (`media/designer.css`, `media/process.css`). Small.
- **States, progress** (items 4 and 5): no loading state until the server
  answers, and *xmip-lsp is not running* says why but not what to set
  (`src/asking.ts`); Compile and Validate show no progress
  (`src/process.ts`). Small.
- **Confirming** (item 6): Delete, the designer's Remove and the process
  designer's Remove act at once, naming nothing (`src/commands.ts`). Small.
- **Lists** (item 7): the designer's kinds and entries have no filter,
  search or sort. Small.
- **Help, shortcuts** (items 8 and 9): no link to the documentation from
  either webview or command, no walkthrough, no keybinding
  (`package.json`). Small.
- **Resources, last view** (items 10 and 11): every word is a literal in the
  TypeScript and the manifest, with no `package.nls.json`; the chosen view
  and entry are not kept by the webview's state. Small.

Size: medium altogether, the process canvas's keyboard the largest part.

## 242. The Operation Desktop's own pages fall short of the UI rules

**At GA:** required. In the Operation Desktop, Revoke ends a certificate for
good on one click and Discard changes and both Keeps overwrite unasked, where
an operator's console confirms such acts first.

Found 2026-11-28 by the same audit, on what the Desktop draws beside the
shared views (problem 243): Configure, Authority and Certificate, in
`module/core/operation/gui/src/Xmip.Operations`. Its editing controls carry
accessible names, leaving with edits asks first, and it is aware of each
monitor's DPI. What is missing:

- **Tooltips** (section 1): Save, Discard changes, Validate and Reload from
  disk (`Components/Pages/Configure.razor`), Inspect, Set up, Revoke,
  Export, Back up and Sign (`Components/Pages/Authority.razor`), Make the
  request, Share, Keep the chain and Keep the authority
  (`Components/Pages/Certificate.razor`). Small.
- **Names** (item 1): the export format's select and the request's text
  have no label, and every Revoke is named *Revoke* alone. Small.
- **Brand green** (item 2): Configure's OK is
  painted in the brand's deep green, a state in the accent (`xmip.css`).
  Small.
- **States** (item 4): a file that cannot be read leaves Configure empty,
  the error in the status line alone with no next step; Authority opens on
  a bare form that says nothing of what to do first. Small.
- **Progress** (item 5): the Authority's and the Certificate's acts only
  disable their buttons, and Save, slicing and Plan run with no progress.
  Small.
- **Confirming** (item 6): Revoke acts at once, for good, naming no serial
  or subject; Discard changes drops every edit unasked; Keep the chain and
  Keep the authority overwrite their files unasked. Small.
- **Lists** (item 7): Configure's nodes and artifacts have no search; the
  Authority's issued certificates no sort, filter or copy of a serial or
  fingerprint. Medium.
- **Shortcuts and a palette** (item 9): no keyboard accelerator, no menu
  and no command palette anywhere (`App.xaml.cs`). Large.
- **The window** (item 10): its size and place are not kept, and it opens
  on the first view, never the last. Small.

Size: large altogether, the command palette the largest part.

## 243. The web surface and the views it shares with the Desktop and the phone fall short of the UI rules

**At GA:** required. An operator watching a cluster that does not answer sees
it empty, and Replay, Remove and a secret's replacement act unconfirmed, unlike
the console a moving operator knows.

Found 2026-11-28 by the same audit, in the component library both hosts
render, `module/core/operation/gui/src/Xmip.Gui`, and the web host
`Xmip.Gui.Web`; every gap here is the Desktop's and the phone's too. Its
dark theme's text passes contrast throughout, reduced motion stills the
pulses, moods are said in words on the rows, Audit and the Subscriptions
lists sort and filter, and the bar's order and the theme are kept. The
cluster's short name and its tooltip are shown (ADR-0028, amendment
2026-11-28). What is missing:

- **Tooltips** (section 1): the view tabs (`Components/TopNav.razor`), the
  Monitor's acts and figures and their abbreviations
  (`Pages/Cluster.razor`), the Event subscriptions' acts, the filter box,
  the audit filters, the sort heads and the pager
  (`Components/SortHead.razor`), and every status bar fact but the role and
  the cluster. Medium.
- **WCAG 2.2 AA** (item 1): in the light theme `--muted`, `--brand-deep` (every
  link), the mood words and the hover text stand below 4.5:1, and several
  focus borders below 3:1 (`wwwroot/xmip.css`); the Topology is an `svg`
  of `role="img"`, so its links and lines never reach a screen reader
  (`Components/TopologyGraph.razor`); no skip link, no `<main>` and no
  view's `h1`, so focus never moves on navigation
  (`Components/Frame.razor`); a row's link and a sort head lose their role
  to `row` and `columnheader` (`Components/AuditTable.razor`); a needs
  attention row's mood, a topology node's state and three link patterns
  are said by color alone; each row's act is named by its verb alone; the
  error banner's close takes no focus and has no name
  (`Xmip.Gui.Web/Components/Layout/MainLayout.razor`). Medium.
- **The theme** (item 2): no high contrast, the system's,
  light and dark alone (`Surface/Theme.cs`), the mood dots vanishing in a
  contrast theme; the web's reconnecting panel wears the brand green.
  Medium.
- **200 % zoom** (item 3): the audit, Subscription, Event subscription and
  Dead Message Queue rows are fixed grids of 50 to 72 rem with no narrow
  layout and no box to scroll in, so they run past the window
  (`wwwroot/xmip.css`). Medium.
- **States** (item 4): no view has a loading state, a cluster not yet
  answered reading as one with nothing; Instances has no empty state
  (`Pages/Instances.razor`); *No … here matches* stands where no filter is
  set and says neither why nor what next; the error banner says *An
  unhandled error has occurred* alone. Medium.
- **Progress** (item 5): a Quest probes inside the view's read, and
  *verify chains* likewise, with no progress, though the last probe's time
  would give the ETA (`Pages/Reports.razor`). Medium.
- **Confirming** (item 6): an Event subscription's Remove
  (`Components/EventSubscriptionTable.razor`), a Dead Message's Replay
  (`Components/DeadMessageReplay.razor`) and setting a secret over one of
  its name (`Components/SecretSet.razor`) act at once. Small.
- **Lists** (item 7): no value can be copied anywhere, ids, scopes or
  fingerprints; Instances, Secrets and Reports neither sort nor filter;
  Audit searches its locations alone. Medium.
- **Help** (item 8): no view has F1 or a link to its documentation.
  Medium.
- **Shortcuts** (item 9): none beyond Escape in Settings and Enter on a
  topology line. Medium.
- **The last view, resources, dates** (items 10 and 11): the bare address
  opens the first view, never the last, and Pause movement is not kept
  (`Pages/Start.razor`, `Surface/IPreferenceStore.cs`; ADR-0052, amendment
  2026-11-28), small; every word is a literal in the Razor or the C#, with
  no resources, large; dates follow four rules, the invariant UTC form,
  the machine's culture and zone (`Surface/PersonTime.cs`), Audit's own
  and the Authority's, and some counts are raw where the rest are the
  runtime's figures, small.

Size: large altogether, the resources the largest part.

## 244. The phone app falls short of the UI rules

**At GA:** after GA. Neither BizTalk nor MuleSoft gives operators a phone app,
so the phone's polish can follow.

Found 2026-11-28 by the same audit, on the Android build of
`module/core/operation/gui/src/Xmip.Operations`: an Observer following one
node, the shared views (problem 243) and the Certificate page. Its targets
are 44 pixels on the nav, the cog, the acts and the crumbs, its rows fall
to one column, and an Observer is offered no act. What is missing:

- **Zoom** (item 3): its page blocks pinch zoom, `user-scalable=no`
  (`wwwroot/index.html`); the shared wide rows (problem 243) hit it
  hardest. Small.
- **Targets** (item 1): Arrange's arrows and Reset, the audit's selects
  and times, the sort heads, the pager and the secrets' node links stand
  below 44 pixels. Small.
- **States** (item 4): a `gui.toml` missing or not saying the remote
  surface stops it at start or at the first render with the generic banner
  or nothing, never the reason (`MauiProgram.Phone.cs`); until the node
  answers it says *Loading...* and then an empty Monitor. Small.
- **Progress** (item 5): the Keystore request and the two Keeps only
  disable themselves, though the Keystore may take time
  (`Platforms/Android/AndroidKeeper.cs`). Small.
- **Copying** (item 7): the request can be shared and not copied, and its
  text has no label (`Components/Pages/Certificate.razor`). Small.
- Not yet held: whether the WebView follows the system's font scale and
  its dark theme, which needs a phone.

Size: small altogether.

## 245. One estate crate goes by up to four local names

**At GA:** after GA. Which local name an estate crate goes by in the workspace
is build hygiene nobody running Xmip sees.

Found 2026-11-28 giving the estate's crates their dependencies by path
(ADR-0005, amendment 2026-11-28): the root's `[workspace.dependencies]`
holds a key for every local name a member gives an estate crate, 483 keys
for 209 packages, and 161 packages are named under more than one, Kafka as
`kafka`, `transport-kafka`, `transport_kafka` and `xmip-transport-kafka`.
Each key is held to one package, and the two that named two (`shape`,
`sql`) were renamed, but which name a crate is used by is still each
member's choice, and a third party's crate of the same name cannot take a
key an estate crate holds (`toml`, `regex`, `csv`, `yaml` are contracts').
Needed: one local name per estate crate across the estate, its `use` sites
following, and the workspace's plan (`Get-XmipWorkspacePlan`) refusing a
second.

## 247. A crate published to crates.io cannot take an estate crate by path alone

**At GA:** after GA. A moving user's transports are Xmip's own at GA, and a
crates.io package for writing third-party modules can follow.

Found 2026-11-28 with problem 245: `cargo publish` refuses a dependency
with no version (*all dependencies must have a version requirement
specified when publishing*), and the root's `[workspace.dependencies]`
gives an estate crate a path alone. `xmip-core-abi`, the boundary, takes no
estate crate and packs (`cargo publish --dry-run -p xmip-core-abi`, exit
0); crates.io's `xmip-module` (ADR-0075 clause 2) is not built. Needed,
when it is: a `version` beside the path for every estate crate a published
crate depends on, written by the workspace's tooling from the crate's own,
and each of those crates published first, or `xmip-module` depending on
none but the boundary.

## 248. A Work Process unit compiled from a design names its crate by a git URL that does not resolve

**At GA:** required. A Work Process designed in VS Code, a moving user's
orchestration or flow, generates a crate that fails at cargo's first step, so
the design never becomes a running unit.

Found 2026-11-28 with problem 245: the crate the process capability
generates for a design, which the VS Code extension writes into a
developer's folder (`process::generate`, `extension/src/process.ts`), has a
workspace of its own and depends on `xmip-core-process` by its git URL on
`main`. Since every estate crate inherits from the estate's root (ADR-0016,
amendment 2026-11-27) that manifest does not resolve alone, so the
developer's build fails at cargo's first step; no test builds the
generated crate. Needed: a dependency a developer's crate can resolve
outside the estate, a published crate (problem 247) or the estate's
working tree named by path where the developer has one, and a test that
builds what is generated.

## 249. A roll rolls the Reference Environment alone, so two clusters at once cannot be rolled

**At GA:** after GA. Rolling two clusters at once is the System Tests rig's
need; a user's cluster runs from its own Cluster TOML.

Found 2026-11-28 with the owner's ruling that a cluster's file names the
cluster (*CT should not exist*; ADR-0028, amendment 2026-11-28). Until that
day two rolls under two names typed to `-Cluster` were two clusters side by
side, each with its own web view. Now a second
cluster is a second file, and the roll cannot take one: it compiles the
Reference Environment in (`reference_environment::CLUSTER`, `include_str!`),
its Parties, Xmip Applications, far ends and the text each served node is
sliced from, and the run's own file supplies only the nodes; a second file
naming another cluster is refused at the first slice, since the compiled
file names the cluster its own way (`configure::slice_named`). So
`Start-XmipTest` rolls the Reference Environment and takes no cluster file,
and `Stop-XmipTest` and `Get-XmipTestStatus` have no cluster to choose
among. Needed: the roll reading its run's cluster file whole where it reads
the compiled text today (problem 224 is the same gap for `[storage]`);
`Start-XmipTest` taking a cluster file's path, the Reference Environment
where none is given; and `Stop-XmipTest` and `Get-XmipTestStatus` choosing
among runs by that path, never by a typed name.

## 250. The Reference Environment's drawing runs its operation node's lines past nodes they do not join

**At GA:** after GA. A drawing whose operation lines pass nodes they do not
join misleads the eye in one cluster shape, but changes no route, state or
Message.

Found 2026-11-28 when the Reference Environment became the test cluster
(ADR-0028, amendment 2026-11-28): observe's
`no_line_runs_through_a_node_it_does_not_join`, which the nine nodes of the
old test cluster's file passed, fails on its eleven. With three receiving
and three sending nodes a column and the processing node between the
operation band and the path, the operation node's line to the first
receiving node passes the processing node, and its line to the last
sending node passes the middle one, each at 0.044 against the clearance
(`topology::layout::grid::search`), at every shift the search tries: the
drawing the owner's web view shows of the Reference Environment has done
so since its nodes were laid out on 2026-11-22. The test is ignored naming
this problem. Needed: a layout that runs every line of a cluster of that
shape clear — the processing band or the operation band placed where no
line from the one to a column passes the other, or a line routed round
what it does not join — and the test running again.

## 252. Identifying a Stream's format reads the whole Stream

**At GA:** after GA. Nothing in production identifies a Stream's format yet, so
no Message pays for the whole read; the bounded look lands before the first
caller.

Found 2026-11-28 from an outside review checked against the code: where no
media type decides it, `Contract::identify` in csv, hl7-v2, json-schema and
xml-schema loads the whole Stream (`Stream::load`) to look at its first
bytes, and fixed-width, regex, toml, toon and yaml decode all of it as text.
Nothing in production calls `identify` yet, so no Message pays for it
today; the first caller that does pays a large Message's whole size in
memory. `Stream` offers `reader()` and `load()` alone. Needed: a bounded
look at a Stream's start, used by every `identify`.

## 253. A landing leaves PowerShell's runtime library stale

**At GA:** after GA. A stale runtime library trips the estate's own PowerShell
checks in a developer's tree, never an operator's installed Xmip.

Found 2026-11-28 after the round landed as `a734bb3d`: rebuilding the
surfaces in the owner's tree rebuilt the language server, the extension,
Desktop, Android and the .NET GUI, but not `xmip_core_operate`, whose
library the PowerShell module loads (`Import-XmipOperatorModule` copies
`target/debug/xmip_core_operate.dll` under `.local-work/operator`). The one
there was from 2026-11-25, so `Start-XmipTest -Suite Core.System` failed:
the library *does not export xmip_cluster_said_v1*. Needed: the library
PowerShell loads built by every landing with the surfaces, or the module
refusing a library older than its source in words, naming the command that
rebuilds it.

## 254. A web host's secure listener takes every connection, its handshake bounded read by read

**At GA:** required. Anyone reaching a web host's secure port can tie up a
thread per silent or trickling connection, a denial of service a moving user's
security review rejects.

Found 2026-12-02 while every other listener of Xmip's own parts was bounded
(the outside review of 2026-11-28, on unbounded accepts; ADR-0031, amendment
2026-12-02): `SecureListener` (`runtime/src/secure_listener.rs`,
`accept_all`) starts a thread for every connection's handshake with no
count, and `secured::proven` bounds that handshake by a read timeout of
`HANDSHAKE_WITHIN`, ten seconds, on each read, so a browser-facing host
holds a thread for every peer that connects and says nothing, for ten
seconds each, and for good for one sending a byte inside each read's wait
(ADR-0009, amendment 2026-11-07: *not built*). Its accept pauses after a
failure since 2026-11-07 (`net::accepting::each` since 2026-12-02). The
operate listener's, Xmip Storage's and the sync listener's mechanics fit
(`net::accepting::Counts`, `tls::bounded`), and two things more are needed:
counts the host hands its listener — a web host has no `[tuning]`, so
`xmip_operate.h` section 21's listen and `Xmip.Abi` take them, with
defaults — and the handshake bounded in all over the recording
`tls::possession::handshaken` makes of it, which reads the socket itself.

## 255. A probe does not judge a table that disagrees with its descriptor

**At GA:** after GA. A node still refuses at start, in words, a module whose
table disagrees with its descriptor; the probe's early "fine" misleads only a
module author's check.

Found 2026-12-02 while a node came to refuse such a module as it opens it,
before any call on its table, whatever its trait (the outside review of
2026-11-28, on table versions; ADR-0057, amendment 2026-12-02):
`runtime/src/ffi/probed.rs` says a module's trait and version without
judging them, as a probe has no capability asking, so a library whose
table's `trait_major` or `trait_minor` differs from its descriptor's is
said to be fine by every surface and refused by the node that loads it.
The judgment is `ffi::lifecycle::head`; it refuses a missing table too,
which a probe cannot (the ABI's conforming example carries none). Needed:
the probe judging the table's version against its descriptor wherever the
module carries a table, in the node's words.

## 256. A Location or Port says whether it takes large Messages

**At GA:** after GA. The switch is built and explained on every surface; the
owner's word on routing that reads content, and design acts beyond VS Code, can
follow.

Decided 2026-12-02, built once the rounds before it have landed (the owner,
2026-12-02: *What if we would have a switch, like Allow Large Message. Such
a switch would allow large messages*; *Put that change, with your
recommendations in the work queue. Do not forget to update all related
tools, operations, VS Code extension or what not*). Problems 38 and 50
leave a Message larger than the memory budget meeting a ceiling where a
step needs it whole — built 2026-12-02: the node's `[tuning]
whole_chunks`, each Receive Location's own as it starts
(`ReceiveGate::ceiling`), which this switch lifts for a Location, and a
gathering send's at the node's budget for sends (`NodeBudget::hold_send`).
A switch, `allow_large_message`, off by default, on a
Receive Location, a Receive Port and a Send Port, a Send Location taking its
Port's:

- **Off**: a Message over the node's ceiling is refused in words before its
  sender is acknowledged (problems 38 and 50).
- **On**: the Location or Port is refused at start unless every step it
  configures streams, its transport, Preparation Steps, Contract and paths,
  as `runtime-model.md` section 10 already asks of an outgoing Contract;
  Transfer and Light depth (section 7) fit as they are, Context only with
  streaming steps.
- **A lane of its own**: large Messages take a byte budget and a pool of
  their own on a node, so one never waits ahead of the small ones; each a
  `[tuning]` default, per cluster and per node.
- **Routing by capability**: a Message over the ceiling matches only a
  destination that takes large Messages, a Send Port with the switch, a
  Send Port Group whose every Port has it; otherwise it is a Dead Message
  saying why, never a send that fails halfway.
- **No latency switch**: latency stays the Executing role (ADR-0018 clause
  10a, amendment 2026-10-01), so a node doing all three on one computer
  still takes large Messages; the LowLatency System Test runs with large
  traffic beside it and holds its budget.
- **Every surface, with a tooltip**: the Cluster TOML's schema and the
  language server, the C ABI, the CLI, PowerShell, Desktop, Mobile and the
  web view, the VS Code extension's designers, the operator views
  showing which endpoints take large Messages; the System Tests: a large
  Message through a switched Location, a start refused, a Dead Message.

Built 2026-12-03, its Rust (ADR-0018 and ADR-0031, amendments
2026-12-03). The switch is configure's (`port.rs`, `binding.rs`;
`configure::takes_large`, the one rule every reader asks): a Receive
Location takes large Messages where it and its Port both say so, a Location
switched at a Port that is not being the Application's problem; a Group
where every Port it holds does; a Work Process never. Off, a Location reads
no more than its ceiling and a byte and refuses in words before its sender
is told (`Ceiling::refused_by`). On, the ceiling is lifted: a large Message
is promoted without reading its content (`route::Gathering::promote_large`),
a path into it left unread and saying why, so a Subscription filtering on
it declines in those words; a step that still holds one whole, a message
identifier reading its envelope, refuses it in the ceiling's words; and a
node refuses to start a Location, Port, Group or Send Location that takes
large Messages where a Correlation it names keys on content, or a Send
Location under a switched Port whose transport gathers
(`startup::large`). Depth asks nothing more: the runtime holds it and no gate reads by it yet, and a
Location naming a Contract is refused at start whatever its switch. Every
Message of a switched Location or Port takes the node's large lane
(`budget::Lane`; `[tuning] large_threads` and `large_chunks_per_thread`).
A large Message matches only a destination that takes it
(`sending::large_only`), at arrival, a Work Process's publication and a
Replay. The C ABI's route graph says `large` for each node
(`xmip_cluster_views_v1`), the design keys offer and explain the switch to
the language server and the designer, and health evidence says a Location
"takes large Messages", shown by the command line as it is. The timing
program holds LowLatency within budget beside a HeavyLoad of 16 MiB loads.
Departed from the decision, for the owner: a switched Location is not
refused at start for routing that reads content — every switched Location
of a node whose routing reads content anywhere, the Reference Environment's
EDI routing among them, would be — and a large Message declines that
routing instead, a Dead Message where nothing else matches. Left: problems
266 to 269.

Its surfaces built 2026-12-03. Every key a designer offers or a file
writes carries its meaning as its tooltip, from the declaration its offer
reads (`operate::design::field::Field::meaning`; `Xmip.Surface`'s
`ArtifactField.Meaning` and `OfferedKey.Meaning`): the switch, offered
where a Receive Port, Receive Location or Send Port does not write it, and
the large lane's `large_threads` and `large_chunks_per_thread`, in the VS
Code designer and the Operation Desktop's and phone's Configure page. The
designer's route graph says *takes large Messages* on a node that takes
them, with a heavier edge, and on a destination where a Subscription's is
chosen, the switch's meaning its tooltip (`Routes::large_meaning`). The
web, the Desktop and the phone show a Location's evidence as the node
published it, as the CLI and `Get-XmipHealth` do; each is proved by a test.
Not built, each for the owner: no PowerShell cmdlet designs a Location or
a Port, so none takes the switch as a parameter; *Put together* in the
designers is decided and not built (ADR-0064, amendment 2026-12-04); no
surface but VS Code
draws an Application's routes; and the live topology says it in the
evidence's words alone, with no mark of its own a view can draw.

## 257. A standby is said ready only at the frame after its last write

**At GA:** after GA. A standby just caught up from a whole copy says catching
up until its primary's next beat; nothing is lost, and the beat sets it right.

Found 2026-12-02 bounding Xmip Storage's follows (problem 160): a standby
syncs what it took, and is said ready where that caught it up, only as a
later frame arrives at least `SYNC`, 10 ms, after its last sync
(`persist/.src/storage/standby/follow.rs`, `take`). A primary that wrote
once and then fell quiet leaves its standby *catching up, 0 writes to go*
until its next beat, ten seconds where `costs.rs` sets the beat so, and
`costs::a_standby_following_an_idle_primary_on_is_handed_a_frame_at_once`
failed once under load on pluto for it. Needed: what a standby took synced
once no frame has come for `SYNC`, not on the next frame's arrival.

## 258. An SMB Send Location refuses Windows' forbidden characters only at the server

**At GA:** after GA. An SMB name with a character Windows forbids still fails
its send, in the server's words rather than Xmip's; nothing is lost or
misplaced.

Found 2026-12-02 resolving 172: `transport::file_name` holds a name to one
file of its place — not empty, `.` or `..`, and no `/`, `\` or `:` — and an
SMB Send Location carries the name as it is (`smb/src/lib.rs`,
`SmbTransport::send_from`), so a name with a character Windows forbids in a
file name, `*`, `?`, `"`, `<`, `>` or `|`, reaches the server once a
session is set up, and the server refuses it in its own status, not in
Xmip's words. The estate has no check of a Windows file name. Needed: an
SMB name held to what a share takes and refused in words before anything
is sent, written once where a second technology writing to a Windows file
system can call it.

## 259. The System Tests roll no Message to a Send Location that names what it writes beyond SFTP

**At GA:** after GA. Far ends for the object store and file share Send
Locations are System Tests coverage; the service's own test holds each
technology's naming.

Found 2026-12-02 resolving 172: the System Test package stands far ends for
Send Ports over SFTP alone (`test/core/system-test/src/far_end.rs`), and
its rounds of aws-s3, azure-blob, google-cloud-storage, smb, nfs and webdav
(`src/exchange.rs`, `Looped`) send bytes they hold, named by the round
itself, so no roll carries a Message through a node to one of those Send
Locations and holds the name it lands under. The root's service test
(`.src/test/service/linked.rs`) does, one file per technology, which is
what holds the naming today. Needed: far ends for those Send Ports in the
System Tests, each Message judged by the name it lands under beside its
bytes.

## 260. A run on another computer builds the operator library on this one first

**At GA:** after GA. Where a run on another computer builds is the estate's
test tooling, which no user meets.

Found 2026-12-02 verifying 172 on pluto: `Start-XmipTest -Suite
Core.Internal -ComputerName pluto`, from a clone that had built nothing,
ran `cargo build --lib` of `xmip-core-operate` here, the library the
PowerShell module loads (open problem 253), for 5 min 39 s at normal
priority, before it sent the difference to pluto, which builds everything
again. A run on another computer should build nothing on this one: the
owner works on it meanwhile. Needed: a remote run that builds nothing
here — what it needs of the operator library taken without a build on
this computer, or built on the test computer — and a test that a remote
run starts no cargo here.

## 261. Two clones sending to one folder of a test computer overwrite each other without a word

**At GA:** after GA. Two clones sending to one test computer's folder is the
estate's rig's hazard, touching no user's cluster.

Found 2026-12-02 verifying 172 on pluto: two clones whose test-computer
files (`.local-work/test-computer/pluto.toml`) name one `folder` share the
copy there. Each keeps its own list of what it last sent (`sent.tsv`) and
sends the difference against it (`Send-XmipTestComputerEstate`), so the
second clone's send overwrites the first's copy, and the first clone's
next send is taken against a base that is no longer there: a run built a
mix of the two, and failed on code neither clone had changed (a module
naming files the copy did not hold). Nothing said a send had found
another clone's copy. Needed: a send noticing a copy last sent by another
clone — the copy naming the clone that sent it — and sending whole, or
refusing in words.

## 263. A module's .gitignore says why no lock is committed in words no longer true

**At GA:** after GA. A stale comment in each module's .gitignore misleads only
those building the estate, and the lock is kept out either way.

Found 2026-12-02 resolving problem 246: 288 repositories' `.gitignore`, a
copy GitHub wrote from the Rust template as each was made (284 of them
still byte for byte), keep `Cargo.lock` out because *dependencies track
`branch = "main"` under ADR-0005* and say it is *reversed at first
release*. Neither holds: estate crates depend on each other by path, and
the root commits the workspace's lock (ADR-0016, amendment 2026-12-02).
The template's copy now points to the root's `.gitignore`; nothing writes a
module's again, as `Sync-XmipEstate -Workflow` writes its workflow from
the template (`Write-XmipWorkflow`). Needed: the owner's word on a writer
that keeps each Rust module's `.gitignore` its template's, a commit in
each of 288 repositories when it first runs, or on leaving the copies as
they are.

## 264. A test computer runs on a changed lock without the crates it names

**At GA:** after GA. A test computer missing crates after a lock change is the
estate's rig's chore, never met by a user running Xmip.

Found 2026-12-02 landing the committed workspace lock (problem 246): the
send to a test computer carries `Cargo.lock`, and a build there fetches
only what its own platform builds, so `test/Offline.Test.ps1`'s `cargo
metadata --offline` failed on pluto until `cargo fetch` was run there by
hand, every platform's crates of the new versions missing. Each landing's
`cargo update` changes the lock again. Needed: a send whose lock changed
fetching on the test computer before the suite starts, as it builds the
runtime library there (`Install-XmipTestComputerLibrary`).

## 265. A file sent to a test computer keeps a time older than the build there

**At GA:** after GA. Stale outputs on a test computer mislead the estate's own
checks; a user installs a built Xmip and never meets a send's file times.

Found 2026-12-02 streaming the HTTP technologies' sends (problem 38): a
file edited here while a run on a test computer was building is sent with
its own modification time, earlier than the end of that build, so cargo
there takes the crate as unchanged and repeats the old build's verdict,
clippy warnings already fixed among them, until the file is touched again.
The same holds for files copied between clones. Found again 2026-12-03
building problem 256: a file touched on the test computer is given its old
time back by the next send, so only a touch where it is edited mends it;
the workspace's tests saw the change while each crate checked alone
(`cargo check -p`) kept an output from before it, and failed.
Needed: a send giving each file it changes
the test computer's time of arrival, so a build there never trusts an older
output.

## 266. The System Tests' rolling run carries no large Message

**At GA:** after GA. The runtime's own tests carry a large Message through a
switched Location, a refused start and a Dead Message; the rolling run adding
them is rig coverage.

Found 2026-12-03 building problem 256: what the switch does is proved by the
runtime's own tests — a large Message through a switched Location
(`tests/ledger/large.rs`, `bounded.rs`), a start refused
(`startup::large`), a Dead Message saying why (`large.rs`) — and
LowLatency beside large traffic by the System Tests' timing program, but
no scenario of the
Reference Environment's rolling run sends a Message over a node's ceiling
through a Location that takes large Messages, starts a node whose switched
Location keys on content, or reads back the Dead Message a large one
becomes. The rig's route model decides what a Message reaches from its
content, read whole, which a large Message never is. Needed: the three as
rolling-run flows, the route model told which destinations take large
Messages and reading a large Message's routing as the node does.

## 267. A Receive Location's transport does not say whether it takes a Message whole

**At GA:** required. A user who switches large Messages on at an HTTP, AS2 or
queue Receive Location still has each held whole in memory, HTTP's up to 64
MiB, unwarned at start.

Found 2026-12-03 building problem 256: a send says whether its transport
gathers a Message (`transport::Sending::gathered`), and a node refuses to
start a Send Location that does under a Port that takes large Messages; a
receive says nothing of the kind. A technology that takes a message or frame
whole by its protocol — a datagram, a queue's message, a request read before
it is handed over — at a Location that takes large Messages is found only by
the memory it holds. Needed: a receive-side declaration beside `gathered`,
and the start refusal reading it.

## 268. A message identifier does not say whether it reads a Message whole

**At GA:** after GA. A large EDI interchange at a switched Location is refused
in the ceiling's words as it arrives, nothing lost; refusing the configuration
at start can follow.

Found 2026-12-03 building problem 256: a message identifier that reads a
Message's envelope through its whole Stream, as an interchange's does, at a
Location that takes large Messages refuses each large Message in the
ceiling's words as it arrives, and is not refused as the node starts, since
no identifier says what it reads. Needed: an identifier's declaration of
whether it reads a Message whole, and the start refusal reading it, as a
route technology's `Source::holds_whole` is read for a Correlation's keys.

## 269. A Replay of a large Message declines in other words than its arrival

**At GA:** after GA. A replayed large Dead Message still declines and stays in
its queue; only the reason's words differ from its arrival's.

Found 2026-12-03 building problem 256: a large Message's promoted set says
why each path into its content was left unread, and a Subscription filtering
on one declines in those words; the Dead Message Queue keeps the promoted
values alone, so a Replay of it declines the same Subscription as "nothing
promoted", the reason lost. It is a Dead Message still. Needed: the
unread reasons kept with the Dead Message and read back by a Replay.

## 270. Xmip has no manual for the people who run it

**At GA:** required. BizTalk documents its administration and development on
Microsoft Learn and MuleSoft on its documentation site, while a moving user's
operators have no manual to learn Xmip from.

Found 2026-12-03, the owner asking what a large Message is: *Get that
noted, we have to make a manual at one point.* The estate explains itself
to those who build it (`terminology.md`, the architecture, the ADRs, each
module's README) and to a cmdlet's caller through its help, but no one
document tells an operator or an Application's designer what Xmip does and
how to use it. What a manual must cover, as found:

- What a large Message is and when to switch `allow_large_message`: a
  Message over the node's ceiling (`[tuning] whole_chunks`) is refused at
  the Receive Location unless the Location and its Receive Port both say
  they take large Messages; one taken streams a chunk at a time in the
  node's large lane (`large_threads`, `large_chunks_per_thread`), is routed
  on what it carries beside its content, and becomes a Dead Message saying
  why where no Send Port, Send Port Group or Work Process takes it
  (`terminology.md`; ADR-0018, amendment 2026-12-03).

Needed: the manual's form and audience settled with the owner, then a
manual; until then each term an operator meets is added to the list above.

## 271. A test computer without TypeScript's compiler passes the VS Code extension uncompiled

**At GA:** after GA. Whether a test computer compiles the VS Code extension is
the estate's landing check, unseen by a user installing the built extension.

Found 2026-12-03 verifying problem 256's surfaces: Core.Internal of
`module/core/operation/gui/vscode` on pluto said *SKIPPED: extension not
compiled: TypeScript's native compiler is absent* and passed the module, so
no run there had ever compiled the extension's shell or webview; a change to
either reached a landing checked by nothing. The compiler is an optional
developer tool (`prerequisite.toml`, `[archive.typescript]`), kept per
folder under `.local-work/tool`, and was fetched into pluto's `w/st` and
`w/xmiptest` by hand that day. Needed: a run on a test computer fetching the
archive as it fetches the RocksDB library, and a module whose part cannot be
checked failing its run rather than passing it.

## 272. A quick landing checks the modules it changes and not those that use them

**At GA:** after GA. Which modules a quick landing checks is the estate's
landing tool, and the daily full landing still builds every dependent.

Found 2026-12-03 by the first full Core.Internal after e03837fe: 1269b455
made the HTTP technologies take a request's body as `endpoint::Body`, read
a piece at a time, and checked the modules it changed;
`archive/azure-blob`, whose tests put bytes through the Azure Blob
technology's client, was not among them and no longer compiled, landed so.
Fixed the same day (its tests store through `Client::put_new`, which takes
bytes). Needed: a quick landing's check naming, beside each changed module,
every module that depends on one, as `architecture.toml` lists them.

## 273. RoundTrip on the Mac's one node faults every leaf on a contract

**At GA:** after GA. A moving user runs nodes on Windows Server or Linux, as
BizTalk and Mule run in production, and RoundTrip passes there; the macOS fault
can follow.

Found 2026-11-27 running one node with all roles on XMIP-MAC01 by hand,
recorded 2026-12-03: after one round every RoundTrip leaf was done with a
contract fault there, where the same scenarios pass on Linux and Windows. Not
investigated. The Mac has not run a check since that day: 1269b455,
e03837fe and this round landed verified on pluto alone. Needed: the fault's
cause found, and a check on the Mac in a landing's round.

Narrowed 2026-12-03: not every leaf faulted. The line read so was the
worst leaf's, an injected fault; what failed every time was the unix-socket
technology's receive, 20 of 20 leaves, each `setting the read timeout:
Invalid argument`. Its sender writes and closes before the accept, and
macOS refuses every option on a socket whose peer has gone (`EINVAL`, which
POSIX allows for a socket shut down), where Linux and Windows set it. The
one place a connection's reads are bounded, `transport::socket::settle`,
takes that refusal as no failure where the system says the peer has hung
up, for TCP and Unix domain sockets alike; held by its tests and
unix-socket's, which bind on macOS now too: a test's name in their folder's
label had made a socket's path longer than the 104 bytes macOS gives it.
The Mac's one node then rolled 127 rounds of RoundTrip, started from a
shell that waited on the roll (problem 225), and every unix-socket leaf
was fine. What failed there beside the injected faults is not known to be
macOS's: serial's sends, *what was taken back differs*, as on 2026-11-27,
and the ftps drop box's files never taken, still growing at the end.
Still needed: a check on the Mac in a landing's round.

## 274. Where Xmip lives at GA, its issues as issues and its changes as pull requests

**At GA:** required. BizTalk users report defects to Microsoft support and Mule
users to MuleSoft's help center, while Xmip names no public place to report
defects and vulnerabilities and get fixes.

Discussed 2026-12-03, nothing agreed. The owner: *When Xmip goes GA,
Released, where should it be? Issues should be handled as Issues, PR as
PR's*; and *We do not have any Issues or PR's yet*. Recommended: GitHub,
under an organization of Xmip's own rather than a person's account, a pull
request landing only when the test computers (pluto, the Mac, a Windows
computer) pass it as self-hosted runners, private vulnerability reporting
and security advisories for the Cyber Resilience Act's reporting, live for
manufacturers since 2026-09-11. Weighed: Codeberg (EU, its hosted CI limited),
GitLab, a self-hosted Forgejo. Open: the estate is some 300 nested
repositories, so one change is a pull request in each and its parents' pins,
unless `Publish-XmipChange` opens and merges the chain or the estate becomes
one repository; and one tracker for the product, on the root, with this file
moved into it.

Narrowed 2026-12-04: the organization is
[xmip-io](https://github.com/xmip-io), every Xmip repository moved there and
said once as `architecture.toml`'s `owner`, `xmip-local` staying private with
the owner (ADR-0016, amendment 2026-12-04; the owner: *Xmip has found its
new home*). Still open: the self-hosted runners, private vulnerability
reporting and advisories, the pull request chain, and the one tracker.

## 275. Stressed and Exhausted are said from no load, and nothing explains or requests capacity

**At GA:** required. BizTalk shows host throttling in performance counters and
Anypoint Monitoring alerts on load, while Xmip says Stressed or Exhausted from
no measured load; the capacity request Event can follow.

Found 2026-12-03, on the owner's requirement: *Xmip should actively
identify when it needs more nodes or resources and request them*, the
organization keeping control of what is added. No mood comes from load: a
node publishes counts, and Stressed and Exhausted only for configuration,
certificates and reach. Nothing publishes pressure, observe's advice is
shown nowhere, `xmip-core-diagnose` holds no code, and there is no capacity
Event. ADR-0076, proposed the same day, is the design, landing in its
order: pressure figures, moods from sustained pressure, whether capacity
helps, the capacity advice in diagnose, every surface, the capacity
request. Its first step landed the same day: a member that does not answer
is Done, not Exhausted (ADR-0041, amendment 2026-12-03). Needed: the
owner's word on ADR-0076, then its defaults and the advice's form on each
surface.

*Narrowed 2026-12-03.* ADR-0076 accepted (the owner: *For the rest do as
you recommend*), its clauses 1 and 2 built: every resource a node bounds
publishes its pressure at `<node>/pressure/<resource>` as ten figures of
observe, exported and kept in history, and Working, Stressed and
Exhausted are said from pressure sustained across `[tuning]
pressure_window` (a minute), Exhausted at `exhausted_share` (ninety
percent), on every surface. Left: clauses 3 to 6 — whether capacity
helps, the capacity advice in `xmip-core-diagnose` and its form on each
surface, shown to the owner first, and the capacity request's Event —
and whether a node reads its machine's memory left.

## 277. A Kafka Location speaks no consumer groups, compression or idempotent producer

**At GA:** required. A Mule user's Kafka connector joins a consumer group,
reads a compressed batch and produces idempotently, where Xmip's Kafka
Location does none of that; its SASL and TLS are problem 278's.

Found 2026-12-03 marking the register for GA, and checked in the code. The
Kafka transport speaks Metadata v1, Produce v3 acknowledged by every
in-sync replica and Fetch v4, on the one partition a Location names
(`kafka://broker/orders/0`), and says so: *Consumer groups, SASL, TLS,
compression and idempotent producers are the next layers*
(`transport/kafka/src/lib.rs`). What that leaves:

- **no consumer group**: no broker shares a topic's partitions among nodes
  or keeps a committed offset for them; where a reader resumes, kept through
  Xmip Storage, is problem 60's (what each transport does with what it
  refuses, and where it resumes);
- **no SASL and no TLS**: moved to problem 278 on 2026-12-03, which holds
  every transport's wire and what it presents, Kafka's and Redpanda's
  among them;
- **no compression**: a batch is read as uncompressed (`records.rs`,
  `decode_batches`), so one a producer compressed with gzip, Snappy, LZ4 or
  zstd is not read; what Xmip writes is uncompressed, which every broker
  takes;
- **no idempotent producer**: a produce retried after a lost answer can
  append twice.

| option | effect |
|---|---|
| **A. Each layer written, after problem 278's TLS and SASL** | each proved on a broker |
| **B. A Kafka client library behind the transport** | every layer at once; a third party |

B puts a third party in the message path and brings an asynchronous runtime
the estate does not bring in (problem 30's QUIC was written by hand for
that reason).

**Lean: A, decompression first**, since a batch a producer compressed is
not read without it; TLS and SASL come before all of it, as problem 278
orders them. Whether partitions are shared by Kafka's group protocol or by
Xmip's own claims, with problem 60's offsets in Xmip Storage, is the
owner's.

## 278. Which transports protect their wire and present who they are

**At GA:** required. A user moving to Xmip meets far ends that demand what
their protocol's own standard defines, in both directions: the wire
protected, by TLS or the protocol's own means, and proof of who Xmip is;
51 of Xmip's 86 transports lack some of it, where BizTalk's adapters and
MuleSoft's connectors speak TLS and their far end's authentication.

Found 2026-12-03 marking the register for GA, when the owner asked whether
every transport has some kind of security, and checked in the code
transport by transport. The owner, 2026-12-03: *Xmip can offer its
credentials or a safe configured credential, aka Party*; *Hybrid TLS for
one*; *We can offer more than BizTalk and MuleSoft. Do not cut this project
short*. Recorded first the same day for IBM MQ alone, whose TLS and user are
its row below now; Kafka's SASL and TLS moved here from problem 277.

**What every transport has already: the three gates.** Every Stream any
transport hands over passes the same three gates before it is a Message,
whatever its transport (ADR-0019 clause 2): who is claimed, whether the
claim holds, and whether that proven identity may use this Receive
Location. A Receive Location takes a closed set of mechanisms and Parties
(`accept.mechanism`, `accept.party`; clause 1) and refuses the rest at
authentication, audited with the claim (ADR-0013 clause 1); each transport
says what its arrival carries to the first gate (`transport::ArrivalIdentity`,
problem 33); and every send is authorized again as it leaves
(`runtime/src/departure.rs`, `depart_one`). In the assembled service a
network receive that mutual TLS did not prove is refused today, since no
authenticator verifies `ip` (problem 196). The gates decide who may; they
neither keep a wire private nor prove Xmip to the far end. The table is
about those two.

**How to read the table.**

- **receive**: the wire a Receive Location takes a Stream over. One that
  polls or subscribes connects as a client, as a Send Location does; one
  that listens terminates the wire.
- **send**: the wire a Send Location connects over.
- `Xmip TLS`: `xmip-core-library-tls`, where the address's scheme or
  `tls = true` asks, the far end's certificate checked; its key exchange
  offers the hybrid X25519MLKEM768 first, then X25519, P-256 and P-384
  (`tls/src/lib.rs`, `KEY_EXCHANGE`). `Xmip mTLS`: the same, terminated with
  the node's `receive` certificate, a client's verified against the anchors
  the node was given before a byte of content is read
  (`transport/.src/guard.rs`). `Xmip SSH`: `xmip-core-library-ssh`.
  `LoRaWAN AES`: the frame's own encryption and integrity code, AES-128
  under the device's session keys. `unpaired`: a radio link no pairing
  encrypts. `clear`: nothing protects it. `host`: a local
  object, a line or a bus, protected by the host: its file permissions and
  accounts, or the line or bus it is wired to; *none in its standard* in
  the last column where its standard defines no protection. `—`: the
  transport does not take that side.
- **presents**: what a Location presents to the far end, on a send and on
  a receive that polls: the identity clause 3 of ADR-0019 resolves, the
  Location's own `secret` or the Party its `party` names, read as it
  connects (`transport/.src/secured.rs`), beside the user its address or
  settings name, said by that mechanism's own module (amendment 2026-12-04).
- **not spoken yet**: what the protocol's standard defines for protecting
  the wire or proving who Xmip is, and the transport does not speak. A
  number in parentheses is a problem here.

Each row is read from the transport's own account
(`transport/<name>/src/lib.rs`), its `Cargo.toml`, and the feature the
root's `Cargo.toml` links it into the service with (`transport-<name>`);
rows that needed more name their files below the table. `aws` and `azure`
are not transports: they hold the vendors' signing their technologies
share.

**No transport speaks another TLS.** None depends on `native-tls`,
OpenSSL, a vendor's SDK or the platform's TLS, and none builds a `rustls`
configuration of its own: every TLS in the table is `xmip-core-library-tls`,
so each brings the hybrid key exchange with it (each transport's
`Cargo.toml`; `rustls::` appears in no transport's source). SSH is Xmip's
own too, and classical (below).

| transport | receive | send | presents | not spoken yet |
|---|---|---|---|---|
| activemq | clear | clear | a user's password | STOMP over TLS |
| amqp | clear | clear | a user's password | TLS |
| as2 | clear | Xmip TLS | nothing | TLS on receive (68); S/MIME (52) |
| as4 | clear | Xmip TLS | nothing | TLS on receive (68); WS-Security |
| aws-kinesis | Xmip TLS | Xmip TLS | secret access key | — |
| aws-s3 | Xmip TLS | Xmip TLS | secret access key | — |
| aws-sns | clear | Xmip TLS | secret access key | TLS on its delivery endpoint |
| aws-sqs | Xmip TLS | Xmip TLS | secret access key | — |
| azure-blob | Xmip TLS | Xmip TLS | account key | — |
| azure-event-grid | clear | Xmip TLS | topic key | an HTTPS webhook, as Event Grid requires |
| azure-event-hubs | — | Xmip TLS | policy key, `key_name` | — |
| azure-service-bus | Xmip TLS | Xmip TLS | policy key, `key_name` | — |
| bacnet | clear | clear | nothing | BACnet Secure Connect |
| bluetooth | unpaired | unpaired | nothing | pairing and link encryption |
| can-bus | host | host | nothing | none in its standard |
| canopen | host | host | nothing | none in its standard |
| coap | clear | clear | nothing | DTLS (RFC 7252 section 9) |
| cotp | clear | clear | nothing | none in its standard |
| db2 | Xmip TLS | Xmip TLS | a user's password, a certificate | — |
| dds | clear | clear | nothing | DDS Security |
| dhcp | clear | clear | nothing | RFC 3118's authentication |
| dicom | clear | clear | AE titles, no secret | TLS (PS3.15 Annex B) |
| dnp3 | clear | clear | nothing | Secure Authentication (IEEE 1815-2012) |
| dns | clear | clear | nothing | TSIG (RFC 8945) |
| ethercat | host | host | nothing | none in its standard |
| ethernet | host | host | nothing | none in its standard |
| ethernet-ip | clear | clear | nothing | CIP Security |
| file | host | host | nothing | none in its standard |
| ftp | Xmip TLS | Xmip TLS | a user's password, a certificate | — |
| google-cloud-storage | Xmip TLS | Xmip TLS | bearer token | — |
| google-pub-sub | Xmip TLS | Xmip TLS | bearer token | — |
| hart | host | host | nothing | none in its standard |
| http | clear | Xmip TLS | a user's password, Basic | TLS on receive (68) |
| ibm-mq | Xmip TLS | Xmip TLS | a certificate, the channel name as SNI; a user's password (MQCSP) | SSLPEER; AMS (52); channel exits |
| iec-60870-5-104 | clear | clear | nothing | IEC 62351 |
| iec-61850 | clear | clear | nothing | IEC 62351 |
| imap | clear | clear | a user's password | TLS, implicit or STARTTLS |
| io-link | host | host | nothing | none in its standard |
| iso-tp | host | host | nothing | none in its standard |
| j1939 | host | host | nothing | none in J1939-21 |
| kafka | Xmip TLS | Xmip TLS | a certificate; SASL PLAIN, SCRAM-SHA-256 and SCRAM-SHA-512 | SASL OAUTHBEARER and AWS_MSK_IAM, waiting for the owner |
| knx | clear | clear | nothing | KNX IP Secure; KNX Data Secure |
| lorawan | LoRaWAN AES | LoRaWAN AES | session keys | joining over the air |
| m-bus | host | host | nothing | EN 13757-7's security modes |
| mariadb | Xmip TLS | Xmip TLS | a user's password, a certificate | — |
| mdns | clear | clear | nothing | none in its standard |
| mllp | clear | clear | nothing | none in its standard |
| modbus | clear | clear | nothing | Modbus/TCP Security |
| mqtt | clear | clear | a user's password | TLS |
| msmq | clear | Xmip TLS | nothing | TLS on receive (68) |
| mssql | clear | clear | a user's password | TLS, refused where required; Windows login |
| mysql | Xmip TLS | Xmip TLS | a user's password (caching_sha2 or native), a certificate | — |
| named-pipe | host | host | nothing | none in its standard |
| nats | clear | clear | nothing | TLS; a token, a user's password or an NKey |
| nats-jetstream | clear | clear | nothing | TLS; a token, a user's password or an NKey |
| nfs | clear | clear | `AUTH_UNIX` ids, no secret | RPCSEC_GSS |
| obd-ii | host | host | nothing | none in its standard |
| opc-ua | clear | clear | anonymous | Sign, SignAndEncrypt; a user's token |
| oracle | clear | clear | a user's password | Oracle Net itself; TCPS |
| peppol | clear | Xmip TLS | nothing | TLS on receive (68); WS-Security |
| pop3 | clear | — | a user's password | TLS, implicit or STLS |
| postgresql | clear | clear | a user's password, in the clear | TLS; SCRAM-SHA-256 |
| profinet | host | host | nothing | PROFINET's Security Classes |
| rabbitmq | clear | clear | a user's password | TLS |
| redis-streams | clear | clear | nothing | TLS; AUTH |
| redpanda | Xmip TLS | Xmip TLS | a certificate; SASL PLAIN, SCRAM-SHA-256 and SCRAM-SHA-512 | SASL OAUTHBEARER, waiting for the owner |
| s7comm | clear | clear | nothing | none in its standard |
| secs-gem | clear | clear | nothing | none in its standard |
| serial | host | host | nothing | none in its standard |
| sftp | Xmip SSH | Xmip SSH | a user's password; a key, Ed25519, ECDSA P-256 or RSA | hybrid key exchange; a second cipher; the unsigned key query (291) |
| smb | clear | clear | NTLMv2 of a user's password, its MIC where the server says its time | signing; SMB 3 encryption; Kerberos; the target name and channel binding (292) |
| smtp | clear | clear | nothing | STARTTLS; AUTH |
| snmp | clear | clear | a community, a setting | USM authentication and privacy |
| sqlite | host | host | nothing | none in its standard |
| ssdp | clear | clear | nothing | none in its standard |
| syslog | clear | clear | nothing | TLS (RFC 5425) |
| tcp | Xmip mTLS | clear | nothing | TLS on send |
| thread | clear | clear | nothing | 802.15.4 frame security |
| udp | clear | clear | nothing | none in its standard |
| uds | host | host | nothing | SecurityAccess; Authentication |
| unix-socket | host | host | nothing | none in its standard |
| webdav | Xmip TLS | Xmip TLS | nothing | HTTP authentication |
| websocket | clear | clear | nothing | `wss://`, TLS |
| wireless-hart | clear | clear | nothing | its network and session keys |
| wireless-m-bus | clear | clear | nothing | EN 13757-7's security modes |
| zigbee | clear | clear | nothing | network security |

Read from more than the transport's own account:

- **activemq, mqtt, nats-jetstream**: their accounts say TLS is
  `xmip-core-library-tls`'s; none links it (each `Cargo.toml`), so none
  speaks it.
- **aws-sns, azure-event-grid**: a Receive Location binds in the clear
  (`socket::bind_tcp`, each crate's `bind`); Event Grid delivers only to an
  HTTPS webhook (Microsoft, *Webhook event handlers*,
  learn.microsoft.com/azure/event-grid/handler-webhooks), so no
  subscription of Azure's reaches one.
- **http, as2, as4, peppol, msmq**: refuse a secure scheme as they bind
  (`http/src/server.rs`, `listen`), its refusal citing problem 61 for what
  is problem 68.
- **as2, as4, peppol**: the one `Signer` is `Unsigned`
  (`as2/src/signer.rs`, `as4/src/signer.rs`; Peppol's wraps AS4's), and
  nothing in the runtime hands another; CMS has no engine (problem 52).
- **bluetooth**: its L2CAP sockets ask for no security level
  (`bluetooth/src/socket.rs`), so a channel opens at L2CAP's low security,
  unpaired and unencrypted, as `controller/hci.rs` says of its virtual
  controllers.
- **db2**: TLS from the first byte is in the crate, behind its `tls`
  feature (`db2/src/secured.rs`), and the root's `transport-db2` leaves the
  feature out, so the service refuses `tls = true` in words
  (`db2/src/configured.rs`): *TLS needs the db2 transport built with its tls
  feature*. Its security mechanism 3 sends the password as it is.
- **ibm-mq**: *No channel exit, no user identification record and no TLS
  are spoken; a queue manager that demands them refuses the connection with
  its reason* (`ibm-mq/src/lib.rs`). TLS from the first segment would take
  the CipherSpec its
  server-connection channel names, `SYSTEM.DEF.SVRCONN` by default
  (`ibm-mq/src/declaration.rs`).
- **mssql**: its pre-login says `ENCRYPT_NOT_SUP`, and it refuses a server
  that requires encryption (`mssql/src/prelogin.rs`, `client.rs`); its
  login's password is *obscured, not encrypted* (`mssql/src/login.rs`).
- **nats, nats-jetstream**: `CONNECT` names no user, token or key
  (`nats/src/client.rs`).
- **nfs**: `AUTH_UNIX` is the one flavor (`nfs/src/rpc.rs`): a user and a
  group id a Location sets, no secret.
- **postgresql**: trust or a cleartext password; a server asking for MD5
  or SCRAM is told they are not spoken (`postgresql/src/lib.rs`).
- **sftp**: its key exchange is `curve25519-sha256` alone
  (`ssh/src/kex.rs`), where OpenSSH has used the hybrid
  `mlkem768x25519-sha256` by default since 10.0 (openssh.org,
  `txt/release-10.0`); `aes256-ctr` is its one cipher.
- **snmp**: v3 at noAuthNoPriv alone (`snmp/src/v3.rs`); a v2c community
  is a setting, not a secret.
- **tcp**: a Send Location takes no `tls` (`tcp/src/lib.rs`,
  `tls_is_a_receive_setting_off_unless_said`).
- **websocket**: refuses `wss://` both ways, *this transport speaking no
  TLS* (`websocket/src/lib.rs`, `SCHEMES`).
- **wireless-hart**: carries the DLPDU's and the session's MICs and leaves
  them zero, holding no key (`wireless-hart/src/dlpdu.rs`, `npdu.rs`).
- **wireless-m-bus**: sends a telegram unencrypted and sets no key on its
  stick (`wireless-m-bus/src/hci.rs`, `SEND`).
- **thread, zigbee**: neither crate holds a key or writes a security
  header (their `src`, `transport/.src/ieee802154.rs`).

Counted: 14 protect their receive, 12 of them by Xmip's TLS; 21 their send,
19 by Xmip's TLS; 27 present a secret; 21 have none in their standard; 52
lack some of what their standard defines; the 13 others lack none of it
but a client certificate, which no transport presents, and sftp's hybrid
key exchange. What it comes to:

- **ADR-0019 clause 3 is resolved and applied by nothing.** A Send
  Location presents the first identity found on the Location, its Send
  Port, its Send Port Group, then the Sending Process, Xmip's own, and a
  Party holds its identities per direction and mechanism, a `send` one
  naming the secret Xmip presents (clause 4; `configure/src/party.rs`).
  The runtime builds every Send Location with an empty chain
  (`runtime/src/startup.rs`, `SendChain::default()`), and where a test's
  chain resolves a Party, the departure records the identity and says *the
  transport's `send` takes no identity, so a Location presents what its own
  settings give it* (`runtime/src/departure.rs`, `Departed::Sent`). So the
  27 that present read their own Location's `secret` alone
  (`runtime/src/startup.rs`, `open`), and a Party's `send` identity reaches
  none: a gap against clause 3 in every one. So is every transport that
  presents nothing where its protocol has a way: nats, nats-jetstream,
  kafka, redpanda, redis-streams, ibm-mq, smtp, webdav, opc-ua (anonymous),
  snmp (a community in a setting) and dns (no TSIG). No transport presents
  a certificate (problem 33): no TLS client offers one, and AS2's and AS4's
  signatures are not built.
- **Clients in the clear where their protocol has TLS**: activemq, amqp,
  rabbitmq, mqtt, nats, nats-jetstream, kafka, redpanda, redis-streams,
  ibm-mq, imap, pop3, smtp, mssql, postgresql, oracle, websocket, syslog,
  tcp's send, and db2 as the service links it. The TLS client they need
  is there, `tls::ClientSettings`, and ftp takes it already, as db2,
  mariadb and mysql do, `transport::sql::client_tls` reading their `tls`
  and `tls_name`. A server that demands TLS refuses them, and one that does not
  reads a password off the wire: activemq's, amqp's, rabbitmq's, mqtt's,
  imap's, pop3's and postgresql's go in the clear, mssql's obscured.
- **Receives that listen, in the clear but tcp's.** The node hands its
  guard to every transport it builds, and tcp alone keeps it
  (`Configured::guarded_by`, `transport/.src/configured.rs`;
  `tcp/src/lib.rs`). Every other receive that listens on TCP is in the
  clear: http, as2, as4, peppol and msmq (problem 68's), aws-sns,
  azure-event-grid, websocket, smtp, mllp, syslog, dicom, modbus, dnp3,
  iec-60870-5-104, secs-gem and cotp. Each needs the guard tcp has, and
  problem 196 is what a plain receive meets at the gates.
- **Each protocol's own, its standard's.** TLS under a protocol's own
  profile comes with the two above: BACnet Secure Connect, CIP Security,
  Modbus/TCP Security, DICOM's, syslog's, and IEC 62351 for IEC 104 and
  IEC 61850. The rest are each their protocol's own: DNP3's Secure
  Authentication, OPC UA's signed and encrypted channel and user tokens,
  CoAP's DTLS, SNMP's USM, DNS's TSIG, DDS Security, KNX IP Secure and
  Data Secure, PROFINET's Security Classes, UDS's SecurityAccess and
  Authentication, DHCP's RFC 3118; SASL for Kafka and Redpanda, SCRAM for
  PostgreSQL, Windows login for SQL Server, Redis's AUTH, NATS's tokens,
  RPCSEC_GSS for NFS, and SMB's signing, SMB 3's encryption and Kerberos
  (problem 33). A far end that demands one refuses Xmip until it is spoken.
- **Radios and meters keep their keys.** Zigbee's network security,
  Thread's 802.15.4 frame security, WirelessHART's network and session
  keys, Bluetooth's pairing and link encryption, and EN 13757-7's
  security modes for wired and wireless M-Bus are none of them spoken.
  LoRaWAN's frames are: AES-128 under session keys its Location's secret
  holds (`lorawan/src/configured.rs`), and joining over the air is not.
- **SSH is Xmip's own, and classical**: sftp's key exchange offers no
  hybrid, where Xmip's TLS offers one first; its second cipher is item 2 of
  the 2026-09-05 order below.
- **Another TLS stack: none.** Nothing to replace for the hybrid key
  exchange to reach a transport; it comes with each TLS above as it is
  built.
- **Beyond the wire**: AS2's S/MIME and AS4's and Peppol's WS-Security are
  the message's own (problems 52 and 279).

| option | effect |
|---|---|
| **A. One client and one server guard for every transport, placed once** | Xmip's TLS everywhere |
| **B. Each transport as it is next touched** | the guard written again per transport |
| **C. A TLS proxy beside the node** | a third party in the path, its key exchange not Xmip's |

A: the capability reads a Location's `tls` and `tls_name` once, as
`transport::sql::client_tls` does for the databases, and hands the client
guard to every technology that connects and the node's server guard to
every one that listens on TCP; each protocol keeps only how it starts TLS:
from the first byte, `STARTTLS`, `AUTH TLS`, PostgreSQL's SSLRequest or
TDS's pre-login. The identity clause 3 resolves is handed to the transport
in place of its Location's own `secret`, the Location first in the chain
as the clause has it. C leaves the gates no peer certificate to verify.

**Lean: A**, in this order: db2 linked with its TLS (one line in the root's
`Cargo.toml`); clause 3 applied, so a Party's `send` identity is what a
Location presents; the client guard for the brokers, mail and databases;
the server guard for every receive that listens on TCP, problem 68 its
HTTP part; SASL, SCRAM, Windows login, SMB's signing and IBM MQ's user;
the hybrid SSH key exchange; then each industrial and radio protocol's
own, in the order its users ask. Which first among the last is the
owner's.

Narrowed 2026-12-04 (the owner, 2026-12-03: *So mediate*; 2026-12-04:
*Each authentication should be in its module aka repo*; *outwards we
just have to present an identity. It is no joke*). db2 is linked with its
TLS. Clause 3 is applied: a Send Location presents the identity the chain
resolves, its own `secret` or its Party's. Kafka and Redpanda speak Xmip's
TLS, mutual TLS, SASL PLAIN and SCRAM-SHA-256 and -512 in both directions;
IBM MQ speaks Xmip's TLS with the channel name as SNI and the named
CipherSpec held, mutual TLS and MQCSP. FTPS, MySQL, MariaDB and db2 present
a certificate. Every sign-in mechanism is said by its own module under
`authenticate/` through one `Presenter` trait and proved inward by the same
module: SCRAM and PLAIN left `net::sasl`; AWS Signature Version 4, Azure
Shared Key and Shared Access Signature, and MySQL's native and
caching_sha2 passwords left their transports for modules of their own.
SFTP presents a key through `authenticate/ssh-key`'s presenter, an
`ssh-ed25519`, `ecdsa-sha2-nistp256` or `ssh-rsa` key, where until this day
it signed with an Ed25519 key itself; SMB presents its logon through
`authenticate/ntlm`'s, with the MIC and the key exchange MS-NLMP asks for
where the server says its time, where until this day it computed the
`NTLMv2` response itself; `ntlm` presents a `password` identity, as the
MySQL login plugins do, so a Party logs on over SMB by its `password`
identity as before (ADR-0019, amendment 2026-12-04).
Still not spoken: Kafka's SASL OAUTHBEARER and AWS_MSK_IAM, waiting for the
owner; IBM MQ's SSLPEER, AMS (problem 52) and channel exits; HTTP's client
certificate on send; SSH's unsigned key query (problem 291); NTLM's
workstation, target name and channel binding (problem 292). PostgreSQL's MD5 and
SCRAM logins are not built, and Oracle has no real O5LOGON: a real listener
refuses it.

## 279. EDI is validated, and neither acknowledged nor agreed per Party

**At GA:** required. A BizTalk user's agreements send 997, 999, TA1 and CONTRL
acknowledgements, number interchanges and keep each Party's envelope and
validation settings, where Xmip validates an interchange and does none of
the rest.

Found 2026-12-03 marking the register for GA: named in phase D since
2026-09-23 (`market-position.md` section 8, item 5) and recorded nowhere
until now. Checked in the code. What exists: the X12 and EDIFACT contracts
read an interchange as sound, its control numbers and counts matching from
envelope to set, and hold a set to its identifier and version where a
Location names them (`contract/edi-x12/src/lib.rs`, `contract/edi-edifact`);
both convert (problem 174, resolved). AS2 answers each message it receives
with a synchronous MDN, and refuses a send whose MDN is missing, says
anything but processed, or names another MIC (`transport/as2/src/lib.rs`).
A Party is an identifier and the identities it is recognized by and
presents (`[[parties]]`, `configure/src/party.rs`); `xmip-core-party` is
declared and scaffolded (`architecture.toml`). Not built:

- **acknowledgements**: 997 and 999 for X12's functional groups, TA1 for an
  interchange, CONTRL for EDIFACT, each made on receive and awaited on
  send, an overdue one said;
- **control numbers**: an outgoing interchange, group and set numbered per
  Party and kept in Xmip Storage, and an incoming one received twice found;
- **batching**: sets gathered per Party into one interchange on a schedule
  or a count; a Batch in a Work Process holds Messages together, not X12's
  envelopes;
- **agreements**: per pair of Parties, the envelope's identifiers and
  qualifiers, its separators and version, which acknowledgements, what is
  validated, and for AS2 signing, encryption, compression and whether an MDN
  is asked for synchronously, asynchronously or not at all; an asynchronous
  MDN is not built;
- **the interchange's sender as an identity**: X12's ISA06 and ISA08 and
  EDIFACT's UNB sender and recipient, read as a Party's identity on the
  Message layer; `contract/edi-x12` reads ISA06 and declares no mechanism.
  The `edi-x12-interchange` mechanism foundation/core declared was used by
  tests alone and left the core on 2026-12-04 (ADR-0068: the core holds
  types only); it returns declared by the module that reads it;
- **the MDN and the acknowledgement tied to their Message**: each kept with
  the sent Message's Journey as its proof of delivery, as BizTalk's EDI and
  AS2 status reports show them.

| option | effect |
|---|---|
| **A. Agreements in `xmip-core-party`, read by the EDI contracts and AS2; acknowledgements made by the contracts as Messages routed to the sending Party** | one home for what two Parties agreed, as BizTalk's Party agreements keep it |
| **B. Acknowledgements and numbering as Work Process units the user designs** | no new configuration; every estate builds the same EDI plumbing again, which is what a buyer pays not to do |
| **C. The settings per Location rather than per Party** | small; a Party's settings repeated on every Location it uses |

**Lean: A.** Whether an agreement is configuration in the Cluster TOML or
data in the Administration Database is the owner's.

## 280. No release is signed as a whole or carries an SBOM

**At GA:** required. A buyer's security review asks for a software bill of
materials and a release it can verify, and the Cyber Resilience Act asks a
manufacturer for an SBOM, where no Xmip release carries one or a signature.

Found 2026-12-03 marking the register for GA: named in phase D since
2026-09-23 (`market-position.md` section 8, item 12) and recorded nowhere
until now. Checked in the estate. What exists: an `.rpm` and a Windows
archive built, the MSI and the macOS package written and not built, and no
package or program signed (problem 42, the setup packages); `SECURITY.md`
takes reports privately and supports `main` alone until the first Linear
release, and where reports go at GA is problem 274's (where Xmip lives at
GA). Not found: an SBOM in any form, CycloneDX or SPDX; a checksum or a
signature over a release's files; and a step in a landing or the root
workflow (`.github/workflows/rust.yml`) checking the crates against the
RustSec advisory database. The Cyber Resilience Act asks a manufacturer to
draw up an SBOM in a commonly used, machine-readable format (Regulation
(EU) 2024/2847, Annex I, Part II, point 1); its reporting duties began
2026-09-11 (`market-position.md` section 8).

Needed: an SBOM of every crate, .NET package and native library a release
ships, made by the landing that builds it; the release's files checksummed
and signed, the signature checked offline; the dependencies checked against
published advisories at every landing, a known vulnerability failing it or
recorded with its reason.

| option | effect |
|---|---|
| **A. The landing makes the SBOM and signs a checksum file of the release with a key the owner keeps** | checked offline, as an estate behind an air gap needs; the key is one more to keep |
| **B. A signing service with a public transparency log** | nothing to keep; checking it needs the network, which an air-gapped estate lacks |

**Lean: A.** For the owner: whether Xmip is placed on the market by a
manufacturer or is free software an open-source steward looks after, which
the Act treats differently and which decides its duties.

## 281. A stored record that fails its tag is refused and audited nowhere

**At GA:** required. An operator whose store was altered at rest must see it
in the audit, as a security review and NIS2's incident handling expect; today
the read fails and nothing records why.

Found 2026-12-03 marking the register for GA, when problem 29 (storage,
encryption at rest and a home for keys) was resolved: its step 2 says a
record that fails its tag is audited as a failure. `persist`'s
`EncryptedStore::get` (`.src/encrypted_store.rs`) returns
`PersistError::Refused` for it and its documentation says *the caller audits
it as a failure with that scope and reason (ADR-0062)*; Xmip Storage's
client passes the refusal on (`.src/storage/client/expected.rs`). No caller
in the runtime or the audit capability matches `PersistError::Refused` to
audit it.

| option | effect |
|---|---|
| **A. `persist` audits the refusal where it detects it, through the audit trait handed in** | one place, every caller covered; `persist` takes an audit dependency it has no other use for |
| **B. Each caller audits the refusal it receives** | no new dependency; every caller must remember, which is how it was missed |

**Lean: A**, the rule placed once in the lowest layer that owns it.

## 282. `Start-XmipTest` tests the estate of the folder it is started in

**At GA:** after GA. The estate's own tooling, not what a user of Xmip
meets; it cost a run's result on 2026-12-03 and will again.

Found 2026-12-03: a worker imported the PowerShell module from its clone
(`Import-Module <clone>\Xmip\Xmip.psd1`) and started `Start-XmipTest -Suite
Core.Internal -ComputerName pluto` from another folder. The estate it sent
and tested was the one the current folder lay in, the owner's tree, not the
clone the module came from; the run took over that tree's copy on pluto,
and the log of the full `Core.Internal` run started there at 21:51 was gone
afterwards, its result lost. Importing the module with
`XMIP_AUDIT_DIRECTORY` set also builds `Xmip.PowerShell` with dotnet on the
computer it is imported on, which a machine kept free of builds cannot have.
And on 2026-12-04, without that variable, workers starting runs from their
clones built on the owner's computer, one for about four minutes: every TOML
the module reads, a test computer's file first, goes through the operator
module (`Read-XmipConfiguration`, `Import-XmipOperatorModule`) of the estate
the current folder lies in, and that module is built with dotnet, after the
runtime library with cargo (`Build-XmipRuntimeLibrary`), wherever its inputs
changed since its last build, as a clone's do with every edit.

| option | effect |
|---|---|
| **A. The estate is the one the imported module belongs to; a current folder in another estate is refused in words** | one rule, no silent switch of estate |
| **B. The estate is the current folder's, and a module from another estate is refused in words** | the same safety; a worker must change folder first |

**Lean: A.** Also: a start must never remove an earlier run's log, and the
audit's build of the module and an import's build of the runtime library
run where builds are allowed, or not at all.

## 283. Xmip's TLS offers one of the three hybrid groups, and nothing signs post-quantum

**At GA:** after GA. Every TLS path already offers the hybrid X25519MLKEM768
first; what is missing protects against a later threat or serves a FIPS
estate, and waits until after the demo of 2026-12-18.

Found 2026-12-03 (the owner: *Hybrid TLS for one*). RFC 10024 (Proposed
Standard, August 2026) defines three hybrid key agreements for TLS 1.3:
X25519MLKEM768, SecP256r1MLKEM768 and SecP384r1MLKEM1024. Xmip's TLS offers
the first, then X25519, P-256 and P-384 (`library/tls/src/lib.rs`,
`KEY_EXCHANGE`); in FIPS mode it offers P-256 alone
(`library/tls/src/configuration.rs`). rustls 0.23 with aws-lc-rs provides
`SECP256R1MLKEM768`, not SecP384r1MLKEM1024. Both halves of
SecP256r1MLKEM768 are FIPS-approved (ML-KEM is FIPS 203), so a FIPS estate
could agree a hybrid where aws-lc-rs's FIPS module allows ML-KEM; whether
it does is to be checked against its validation. No certificate Xmip makes
or checks is signed post-quantum (ML-DSA, FIPS 204), and no browser or
public authority accepts one yet. Built for round 6 and taken out again
the same night, so it lands with the owner's agreement and this record.

| option | effect |
|---|---|
| **A. Offer SecP256r1MLKEM768 after X25519MLKEM768, and first in FIPS mode where the module allows; ask rustls for SecP384r1MLKEM1024** | the two groups rustls has, both offered; the third when upstream has it |
| **B. Keep X25519MLKEM768 alone until a peer needs another** | nothing to carry; a FIPS estate stays classical |

**Lean: A**, after the demo. ML-DSA certificates wait for the authorities.

## 284. A test computer's copy keeps the sender's modification times, so cargo builds stale

**At GA:** after GA. The estate's own tooling, not what a user of Xmip
meets; it cost a Mac run on 2026-12-03 and will again.

Found 2026-12-03 on XMIP-MAC01: a roll's build compiled
`xmip-core-transport-unix-socket` against the transport crate as it was
before the send (*expected `&TcpStream`, found `&UnixStream`*), though the
new `socket.rs` lay in the copy. `Receive-XmipTestComputerEstate` unpacks
what changed with `tar -xf`, and `Copy-XmipTestComputerTree` copies the
mirror with `rsync -a`; both keep each file's modification time from the
Windows computer it was edited on, here 22:49. A build begun at 22:23 on
the tree as sent before had compiled the transport crate after 22:49, so
cargo, which takes a crate as fresh where no source it read is newer than
its last build, kept it; a file new to the crate (`socket/connection.rs`)
is not among those it checks. Any change made while a test computer builds
the previous send reaches it older than that build. Touching the three
files built it right.

| option | effect |
|---|---|
| **A. The mirror takes the time a file arrives (`tar -xmf`), and the copy keeps the mirror's** | a changed file is newer than every build before its send; nothing unchanged rebuilds |
| **B. The copy compares content (`rsync --checksum`, no `--times`)** | the same, reading every file at every copy |

**Lean: A.**

## 285. On the Mac, files dropped into the ftps drop box are never taken

**At GA:** required. A Receive Location that leaves a Party's files lying
fails that Party on every system; whether the fault is Xmip's, the Mac's or
the roll's judgment is not known yet, and only Xmip's stays required.

Found 2026-12-04 on XMIP-MAC01, one node of every role but storage rolling
RoundTrip at brutal (problem 273's run) for 127 rounds. The roll judges each
file a Party drops into the drop box the receiving nodes share: taken by
exactly one node within its grace (`drop_box/judged.rs`). Over file, ftp
and sftp, files of the first bursts were never taken and the counts stopped
there: file 24 of 4,265 by round 111, ftp 80 of 880, sftp 7. Over ftps they
kept growing: 79 never taken of 400 by round 50, 114 of 880 by round 111,
MC1 taking the rest once each. No Linux run since 2026-11-25 holds a drop
box to compare. Not looked into: whether the node took them after the grace,
a slow ftps listing or handshake on the Mac, or never, which the node's audit
of the ftps Receive Location's arrivals tells. Needed: that answer, and the
same run on Linux.

## 286. An archive presents no identity a node hands it

**At GA:** required. A BizTalk user's tracking database and a Mule user's
object store ask a secret at sign-in; an archive that cannot present one
archives only where nothing is asked.

Found 2026-12-04 moving every sign-in mechanism into its own module. A node
hands its transports the presenters it links
(`.src/service/built/authenticate.rs`) and its archives none.
`archive/mariadb` logs in with no secret and refuses a configured password
in words, since no login plugin's presenter reaches it (`src/lib.rs`,
`NoSecret`). The S3 and Azure Blob archives sign with the `presenting` their
builder hands them, which the System Test's cabinets do
(`test/core/system-test/src/remote.rs`). Needed: the node hands each archive
the presenters it links and the identity clause 3 of ADR-0019 resolves for
it, as it does a Send Location.

## 288. Xmip cannot act for the sender toward a Kerberos service

**At GA:** after GA. BizTalk carries a Windows sender to its send side by an
Enterprise Single Sign-On ticket mapped to stored secrets, not by Kerberos
delegation; a moving user meets this only where a far end must see the
original user.

The owner, 2026-12-04, asked whether an identity can be carried through
Xmip: *Impersonation via kerberos UPN and SPN is something to look at.*
Today the sender's identity is carried as a record: the message's context
holds the transport and the message identity, each with its evidence and
Party, for the whole Journey (ADR-0019 clause 6), and outward a Send
Location presents its own configured identity (clause 3); the sender's
secret or ticket is never passed on. Inward Kerberos verifies an AP-REQ
with the node's keytab (`authenticate/kerberos`); nothing asks a KDC for a
ticket.

Kerberos defines acting for a user in Microsoft's Service for User
extensions (MS-SFU), which MIT Kerberos and Heimdal also speak: S4U2Self,
where a service asks a ticket to itself for a user named by UPN, without the
user's secret (protocol transition), and S4U2Proxy, where it uses that
ticket to ask one for a target SPN the directory allows (constrained
delegation, or resource-based on the target). To look at:

- the outward side of `authenticate/kerberos`: a TGS exchange of Xmip's own
  with the S4U extensions, presenting through the one `Presenter` trait;
- which identity is the user: the Journey's message identity, its transport
  identity, or a Party's mapping of either (clause 7);
- what may ask it: protocol transition lets a node mint tickets for any user
  to the SPNs it is allowed, so a Send Location asks it only where its
  Party is authorized to, each ticket audited;
- ADR-0022 clause 2: constrained and unconstrained delegation are distinct
  identity contexts and run in distinct host processes.

## 290. The .NET template calls a verification workflow that does not exist

**At GA:** after GA. A BizTalk or Mule user's own .NET Module is checked by
the estate's gate, not by its repository's workflow.

Found 2026-12-04 moving the repositories to the organization:
`template/dotnet/.github/workflows/verify.yml` calls
`xmip-io/.github/.github/workflows/dotnet-verify.yml@v1`, and the `.github`
repository holds only `rust-verify.yml`, so a repository made from the .NET
template fails its manual verification. Needed: a `dotnet-verify.yml` beside
the Rust one, or the template calling what exists.

## 291. The SFTP far end answers a key query with a refusal

**At GA:** after GA. The far end is the loopback's and the System Tests',
never a Location's (`sftp/src/server.rs`); a user moving to Xmip meets it
only signing in to the System Tests' drop box by key from OpenSSH's client.

Found 2026-12-04 moving SSH keys into `authenticate/ssh-key`. RFC 4252
section 7 lets a client ask, unsigned, whether a key would do before it
signs, and the server answers `SSH_MSG_USERAUTH_PK_OK` or a failure. Xmip's
server answers every unsigned request with a failure (`ssh/src/userauth.rs`,
`serve`). OpenSSH's client asks first for a key whose public half it holds,
every key in an agent and every key file beside its `.pub`, and signs only
after `PK_OK`, so it never signs in to the far end by such a key and falls
back to a password. Xmip's client sends its request signed at once
(`userauth::public_key`), which section 7 allows and a server answers as
it answers any signed request; it signs where a query would have said the
key is not taken. Needed: the server answers a query for a key the check
admits for the user with `PK_OK`, admitting nothing by it, with a test that
OpenSSH's order of query, then signature, signs in.

## 292. An NTLM logon names no workstation, no target service and no channel binding

**At GA:** required. A Windows file server set to require the client's
target name refuses the session (Microsoft, *Microsoft network server:
Server SPN target name validation level*, learn.microsoft.com,
`SmbServerNameHardeningLevel` 2), where BizTalk's File adapter logs on
through Windows, which sends it.

Found 2026-12-04 moving the NTLM logon into `authenticate/ntlm`'s
presenter. Its AUTHENTICATE names no workstation, its blob carries the
server's target information and no `MsvAvTargetName` and no
`MsvAvChannelBindings` (MS-NLMP 2.2.2.1, 3.1.5.1.2), since what a presenter
is handed about its channel, `authenticate::present::Channel`, says only
whether TLS protects it. The SMB transport named a `workstation` setting
until that day, and the setting is deleted: a setting of one transport
for what a mechanism's module writes, and SMB2 itself carries no
workstation. SMB2 over TCP has no TLS to
bind to; a binding matters where NTLM rides on TLS, which no transport
presents over yet. Needed: `Channel` carries the far end's service, `cifs/`
and the server's name for SMB, and the TLS channel's `tls-server-end-point`
hash where there is one, set by the transport as it frames the presentation;
`ntlm` writes both into its blob, each with a test against its own gate,
which holds a response to both (ADR-0054); and whether the workstation is
the node's host name or a setting again is the owner's.

## 293. A file an SFTP or FTP send could not remove stays where no Receive Location of its node lists

**At GA:** after GA. Only a send whose connection broke between its write and
its removal leaves a file, under a name a Party's poller can be told to pass
over, and a node that also receives from that directory removes it as it
starts again.

Found 2026-12-05 resolving 276: a send that fails removes the file it wrote
beside its target (`transport::claim::Placing::discard`), but where its
connection broke first the file stays under the mark `.xmip-sending.`. The
file transport's Send Location removes its node's at the node's start
(`FileTransport::on_node`; ADR-0024, amendment 2026-10-19); an SFTP or FTP
Send Location never connects for it, and its node's Receive Location removes
it only in the directory it lists (`Claimant::recover`). Needed: an SFTP or
FTP Send Location removes its node's earlier starts' files beside its target
on its first send that reaches the server, as a receive returns its claims
on its first listing, with a test; or the owner's word that the Receive
Location's removal is enough.

## 294. An SFTP or FTP Send Location cannot write in a folder of its own and move the file in

**At GA:** after GA. A file written beside its target serves every poller told
to pass the mark over; a folder of the Location's own serves a Party whose
poller takes every name it lists.

Found 2026-12-05 resolving 276 by its option A. Its option B: the Location
names a folder on the target's file system, writes there and renames the
file across into the target directory, so a Party's poller sees nothing
until it is whole: one setting more, which every surface carries. Needed:
the owner's word on whether a moving user's Party needs it.

## 295. HTTP/2 takes a field value holding a CR, an LF or a NUL

**At GA:** required. A field value that ends a line is a request smuggled where
an intermediary carries an HTTP/2 request on as HTTP/1.1, a known exploitable
defect a moving user's security review looks for.

Found 2026-12-05 resolving 287: HTTP/2's check of a header list
(`net::http2::message::check`) refuses a name empty or not lowercase and a
pseudo-field after a regular one, and passes every value; what Xmip writes
it writes as the request or the answer holds it
(`message::request_fields`). RFC 9113 section 8.2.1 makes a field value
holding a CR, an LF or a NUL malformed. Needed: both hold a value to the
one check HTTP/1.1's head holds it to (`net::head::field`), a malformed
request a stream error, with a test each way.

## 296. A syslog Receive Location addressed `syslog+tcp://` listens over UDP

**At GA:** after GA. A syslog Receive Location listens over TCP by its
`carrier` setting; only the address's scheme, which a send reads, is passed
over.

Found 2026-12-05 resolving 173: a syslog Send Location reads
`syslog+tcp://` as TCP (`syslog/src/lib.rs`, `send_from`), and a Receive
Location's carrier is its `carrier` setting alone (`syslog/src/settings.rs`,
`configured`), so one addressed `syslog+tcp://` with no setting binds UDP,
and `--listening` says so. Needed: the address's scheme chooses the carrier
on both sides, a `carrier` setting that disagrees with it refused, with a
test.

## 297. An SMB or NFS send writes straight to its target name

**At GA:** required. A Party's own poller can take a file Xmip is still
writing, cut short with nothing to say so, where Xmip's file, SFTP and FTP
Send Locations write beside their target and rename.

Found 2026-12-05 resolving 276, which left them unchecked: an SMB Send
Location creates its target's name and writes the body into it, and an NFS
one creates and writes it (`smb/src/lib.rs` and `nfs/src/lib.rs`,
`send_from`), as the amendment of 2026-10-19 to ADR-0024 says; neither
renames nor says `holds_back`. Needed: both put a sent file in place by the
file family's sequence (`transport::claim::Claimant::place`) in their own
words — SMB2's rename by `SET_INFO` with `FileRenameInformation` and
`ReplaceIfExists`, NFS's `RENAME`, which replaces — with a test each.

## 326. DSC creates no VMware machines

**At GA:** required. The owner, 2026-12-05: *Local processes are the
easiest, Containers, Hyper-V or VMware is the same, container or not.
Environments are created by DSC*; *VMware ... It should be sorted by DSC*.
A VMware machine is the same to Xmip as a Hyper-V one, but
`Deploy-XmipEnvironment` takes `-Hypervisor hyperv` or `libvirt` alone, and
`deploy/dsc/machine` holds `hyperv` and `libvirt` templates, none for VMware.

Found 2026-12-05 bringing the presentations to the estate. Needed: VMware
Workstation Pro (free for every use) on a Windows host, `deploy/dsc/machine/vmware`
beside the other two, driven by its `vmrun` command line, `-Hypervisor vmware`,
and the Systems Tests run once on it. The install is the owner's, with
elevation.

Size: medium, two to three days once VMware Workstation Pro is installed.

## 327. The Desktop's Monitor scrolls itself sideways while it settles

**At GA:** required. A window narrower than the tabs opens the Monitor
scrolled by about a tab's width some seconds after it starts, cutting off
the logo, the filter's label and the health line's left edge.

Found 2026-12-05 taking the overview's screenshot: the Desktop app over the
Reference Environment's roll, its window 1600 pixels wide at 150 percent,
drawn after 8 seconds unscrolled and after 20 or 30 seconds scrolled, twice
by a different amount. Needed: find what scrolls the page (a tab or the
live view brought into view) and keep the page where the operator left it.

Size: small, an hour or two.

## 328. Files waiting their turn behind a Receive Location's sequence burn the processor

**At GA:** required. A Receive Location that names no Correlation carries
one Stream at a time end to end, as the owner's sequence has it (ADR-0024,
amendment 2026-10-22), so a burst of files goes one after another; what is
not by design is the work meanwhile: 39 ms of processor time a file with
Storage on an NVMe disk and 4.8 ms with it in memory, against 1.6 ms and
0.77 ms for the same files side by side.

Found 2026-12-05 measuring Xmip beside other integration platforms on a
Linux laptop (Intel Core i7-12700H, NVMe, ext4): the getting-started node of
`.src/test/measured/carried.rs` (a file Receive Location, the Loopback
Application's Subscription onward, a file Send Port, roles executing and
storage) and 2,000 files of 1 KB renamed into its drop directory at once,
three rounds each. In order they went at 18 a second on the disk and 480 in
memory, whatever their size, while the node held about 0.7 of a core; with
the Location naming a Correlation keyed by `journey:origin` the same burst
went at 446 and 5,794 a second. Problem 93 stopped a Work Process's step
from reading every entry behind a sequence's head and left the send step,
which takes a Message up the same way (`sequence::may_go` after its claim),
not looked into; this flow has no Work Process, so the send step is the
likely place, not yet confirmed. Profiled the same evening (problem 330):
the time is the node's own work, 4.3 ms of user time a file in order
against 0.42 ms side by side, while its kernel time barely moves (0.45 ms
against 0.33) and its system calls rise only from 175 to some 240 a file,
so something loops in Xmip's own code rather than asking the system.
Needed: find the step that spends it, keep
what waits behind a head unread as the Work Process step does since
2026-11-22, and a measured test holding an ordered burst's processor time a
file to a side-by-side one's.

Size: medium, a day or two.

## 329. A larger burst costs more processor a file

**At GA:** required. Dropped at once into a Receive Location going side by
side, 20,000 files of 1 KB cost 1.02 ms of processor time a file with
Storage in memory and 3.06 ms on an NVMe disk, against 0.77 ms and 1.57 ms
for 2,000; in memory the rate halved, 2,427 a second against 5,794, and the
node's peak resident memory rose from about 100 MiB to 260 in memory and 290
on the disk. On the disk the rate held at about 480 a second, which the
disk's own sync of some 10 ms bounds.

Found 2026-12-05 with problem 328, the same node and Correlation, three
rounds each. Something done for each file grows with what waits beside it:
a listing of the drop directory, a Ledger queue read, or the claims and
their turns. Needed: sample the node through a 20,000-file burst, find
what grows, and a measured test holding the processor time a file of the
larger burst near the smaller one's.

Size: medium, a day or two.

## 330. No profile says where a Message's processor time goes, and its payload is copied along its path

**At GA:** required. A 1 KB file carried through the getting-started node
costs 0.77 ms of processor time with Storage in memory and a 100 KB file
1.56 ms, so each byte more costs some 8 ns, about 125 MB a second for a
core: slow enough that the payload is likely copied several times between
its read, its seal into the Ledger and its write. The platforms Xmip was
measured beside on 2026-12-05 spend 0.21 to 0.72 ms on a message, its
transports included.

The owner, 2026-12-05: *Can we make Xmip faster? I'm thinking .NET Span or
what not*; *Not that I want to bring .NET into Xmip core, but the idea*;
*Put it in the todo list, roadmap*. Span's idea in Rust is the slice: one
buffer for a Message's payload, read once, and every step handed a view of
it, never a copy; where a step must own it, a reference-counted buffer
shared rather than copied. The runtime holds 62 `.to_vec()` calls to read
for it.

Needed, as one round once the demo is ready (2026-12-10): a profile of the
node through a burst (`perf` on Linux, which `kernel.perf_event_paranoid`
must allow, a setting the owner makes); problems 85, 328 and 329, the
larger costs measured; then a Message's payload held to one buffer along
its path; and a measured test holding the processor time a byte.

*Profiled 2026-12-05*, the same node on the same laptop, its system calls
counted by `strace -f -c` (no privilege needed) and its processor time
split from `/proc`. With Storage in memory a 1 KB file costs 420 µs of user
time and 325 µs in the kernel, some 175 system calls a file:

- **56 futex calls**, threads waking each other and waiting on locks.
- **42 `getrandom` calls**, 27 of them a 12-byte AES-GCM nonce: each of
  some 27 seals a Message makes asks the kernel for its nonce. A nonce per
  data key from a counter, NIST SP 800-38D's deterministic construction,
  would ask nothing and lift the 2^32 seals a key that random nonces allow.
- **29 `statx` calls**, a file's stamp read again and again.
- **17 `clock_gettime` calls** for the processor clocks Xmip's own share is
  measured by, which the vDSO does not serve.
- **Two syncs a file that nothing shares**: the sent file's data and its
  directory after the rename into place
  (`module/core/capability/transport/file`). The Ledger's syncs are shared,
  six to eight files each; the send directory's could be shared the same
  way, halving a burst's syncs on a disk.
- **Four directory changes to claim a file on Linux**: the turn file
  created, the file renamed to its claimed name, the turn file removed,
  and the claimed file removed once sent. Windows holds the file open.
- **A 100 KB file is written in 14 calls** of about 7 KB.

On the NVMe disk the user time doubles, 855 µs a file side by side,
waiting costing work as in problem 328. A call-level profile (`perf`)
names the functions; it needs `kernel.perf_event_paranoid` at 1 or less.

Size: large, about five days with 85, 328 and 329.

## 331. Speed against resource usage is no choice an operator makes

**At GA:** required. The owner, 2026-12-05: *Speed vs resource usage, put
it in the list, roadmap.* A node trades one for the other in many of its
54 `[tuning]` keys (`module/platform/runtime/src/tuning.rs`): threads per
hardware thread for receive, send and work, chunks per thread, the large
pool, byte budgets, scans and polls. Each is set apart, none says what it
costs, and no one setting says which a node should favor. Measured
2026-12-05 on one laptop: 2,000 files at once went at 5,794 a second with
about 4.4 cores busy and 102 MiB at peak; 20,000 at 2,427 a second with
about 2.5 cores and 260 MiB.

Options: (a) one setting per node and per cluster naming what it favors,
speed or resources, which moves only the defaults of the `[tuning]` keys,
any key set by hand still winning; (b) each key documented with what it
costs and gains, measured, and no setting above them; (c) both.
Recommended: (c), a node's figures under Pressure (ADR-0076) saying which
way the setting would move it. Decided 2026-12-05: (c), both (the owner,
asked which, said *Do it*); both ends measured by the speed round's tests
(330).

Size: medium, two days after 330.

# Suggested order

Rewritten 2026-12-03 (the owner, 2026-12-03: *For the rest do as you
recommend*, to mark each open problem by what a BizTalk or MuleSoft user
needs at GA). The problems marked **At GA:** required come first, in the
phases of 2026-09-23 below; those marked after GA follow, in the order a
round chooses; the one marked not needed, problem 20, an operator session's
host process, waits for the owner to close it.

```text
B. One home each        25   One thing in several places: row v, the
                             OpenTelemetry and Prometheus exporters linked
                             into the service
C. A node runs          26   A provider other than core cannot plug in
                        31   No Xmip path places a node's slice on a
                             remote node
                        33   Two authentication mechanisms, no credentials
                             kept: HTTP receives, client certificates on
                             sends, SMB signing, a database server
                        45   Embedded Storage nodes have no witness
                        47   Debatching on receive is decided, not built
                        60   What a transport does with what it refuses,
                             and where it resumes
                        64   Routes in Xmip Applications, not integrations
                        68   A receive riding on HTTP terminates no TLS
                        84   Two root service tests fail under heavy load:
                             a directory watch the system refuses
                        93   A backlog behind a sequence drains one Message
                             a pass
                        101  The send step reads its queue whole
                        107  A cluster one standby short called fine
                        121  A refused hand-on waits for its claim to lapse
                        123  A standby not named races the named successor
                        144  A Storage handover leaves no record
                        150  A node opens no Promote unit a module holds
                        151  Only Promote and Work Process cross the module
                             boundary
                        161  A switchover under load waits for the
                             stopped primary
                        196  No network Stream without TLS is received
                        200  A Journey retried after its timer failed is
                             written Active
                        201  A retried Journey goes to the end of its queue
                        202  Published Instances current only for a node's
                             own turns
                        213  A Google Location's bearer token expires within
                             the hour
                        248  A designed Work Process names its crate by a
                             git URL
                        254  A web host's secure listener takes every
                             connection
                        267  A Receive Location's transport does not say it
                             holds a Message whole
                        277  A Kafka Location speaks no consumer groups,
                             compression or idempotent producer
                        278  Which transports protect their wire and
                             present who they are: 51 of 86 lack some of
                             their standard's
                        285  On the Mac, files dropped into the ftps
                             drop box are never taken
                        286  An archive presents no identity a node hands
                             it
                        292  An NTLM logon names no workstation, no
                             target service and no channel binding
                        295  HTTP/2 takes a field value holding a CR, an
                             LF or a NUL
                        297  An SMB or NFS send writes straight to its
                             target name
                        328  Files waiting their turn behind a sequence
                             burn the processor
                        329  A larger burst costs more processor a file
                        330  No profile of a Message's processor time;
                             its payload copied along its path
                        331  Speed against resource usage is no choice an
                             operator makes
D. What a buyer checks  19   Tracking and message search
                        21   Packaging for surfaces with native libraries
                        28   No node runs under a group Managed Service
                             Account
                        42   The setup packages are not built or signed
                        52   CMS has no engine (JOSE after GA)
                        53   No node links an XSLT engine
                        238  BizTalk migration has its home and no code
                        242  The Operation Desktop's pages: confirmations
                        243  The web views: an empty cluster, confirmations
                        270  No manual for the people who run Xmip
                        274  Where Xmip lives at GA
                        275  Stressed and Exhausted said from no load
                        279  EDI neither acknowledged nor agreed per Party
                        280  No release signed as a whole or with an SBOM
                        281  A stored record failing its tag is not audited
                        326  DSC creates no VMware machines
                        327  The Desktop's Monitor scrolls itself sideways
                             while it settles
```

After GA, recorded 2026-12-03: 282, `Start-XmipTest` tests the estate of
the folder it is started in; 283, Xmip's TLS offers one of the three hybrid
groups, and nothing signs post-quantum; 284, a test computer's copy keeps
the sender's modification times, so cargo builds stale. Recorded
2026-12-04: 288, Xmip cannot act for the sender toward a Kerberos service;
290, the .NET template calls a verification workflow that does not exist;
291, the SFTP far end answers a key query with a refusal. Recorded
2026-12-05: 293, a file an SFTP or FTP send could not remove stays where no
Receive Location of its node lists; 294, an SFTP or FTP Send Location cannot
write in a folder of its own; 296, a syslog Receive Location addressed
`syslog+tcp://` listens over UDP.

Phase D of 2026-09-23 named two things no problem recorded until
2026-12-03: EDI acknowledgements and Party agreements (problem 279), and an
SBOM with the signed release (problem 280).

Rewritten 2026-09-23, and corrected to what is built on 2026-11-10. The
owner asked what Xmip needs against the competition; the answer, surveyed
that day with sources, is in `market-position.md` section 8. It sorts into
phases, and the phases are the order:

```text
B. One home each        problem 25's list; dead code deleted or wired
C. A node runs          item 1 below: whether a surface may run a node
                        (problem 20)
D. What a buyer checks  transformation (XSLT first: BizTalk maps are XSLT);
                        tracking and message search; EDI acknowledgements
                        and Party agreements; sign, encrypt, compress
                        (prepare); the OpenTelemetry exporter linked into
                        the service; a signed release with an SBOM (the
                        Cyber Resilience Act's reporting duties began
                        2026-09-11); BizTalk artifact import
```

Phase D's transformation and prepare: a node runs none of their standard
units (ADR-0066, amendment 2026-10-22), and CMS, JOSE and XSLT have no
engine (problems 50 to 53).

Phase D's BizTalk import has its home, `xmip-core-migrate`, mounted on
2026-11-28 with no code (problem 238), and a visual mapper none in the
surfaces; the owner decides each.

The 2026-09-05 order follows; its entries sit inside phases C and D.

Rewritten 2026-09-05. The 2026-08-30 list had gone stale the way its own
predecessor did: its first two entries — the .NET verification gate and the
GUI — were both done, and two of the session's largest pieces, the operator
boundary and configuration editing, were nowhere on it. An order nobody
retires entries from stops being an order.

**Done since the last rewrite, and off the list:**

- **The .NET verification gate.** `Test-XmipDotnetModule` builds and tests
  every `.csproj`; `cli`, `powershell` and `gui` land verified, no `-All`.
- **The GUI, both hosts.** One `Xmip.Gui` component library; a Blazor web host
  (monitoring) and the MAUI desktop host Xmip.Operations (monitoring and configuration), ADR-0014.
  Health tree, severity shading, pause and resume.
- **The operator boundary.** `xmip_operate.h`, ADR-0027: health, measurement,
  pause, resume, and the `xmip_start_v1` / `xmip_validate_v1` lifecycle exports.
- **Node configuration read and validated.** `xmip-core-configure` parses it,
  the runtime validates it (startup phases 1–3), `xmip_validate_v1` checks a
  document without applying it — the desktop editor's Validate.
- **The desktop configuration editor.** `Xmip.Operations` opens a node TOML,
  edits cluster, execution style, processes and locations as fields, and has
  Validate, Save and Start node (ADR-0014, amendment 2026-09-05). This entry
  stood as undone until 2026-09-08 while the screen existed; retired then.

```text
1. Run a node for real                 a surface's `xmip_start_v1` validates
                                       and plans a node and runs none
                                       (`runtime::start`); whether a surface
                                       may run one at all is problem 20
2. Protocol implementations            a second SSH cipher suite
                                       (`xmip-core-library-ssh` speaks
                                       `aes256-ctr` alone), `tls-unique`
                                       (ADR-0054: `tls-server-end-point` is
                                       the only channel type built), and
                                       peppol's SMP lookup
3. The three views and the exact scope a role from a real directory: which
                                       directory group means which role, the
                                       callers Kerberos and Active Directory
                                       prove, and the account behind an SSH
                                       key (ADR-0014, Reach) (ADR-0009,
                                       amendment 2026-10-06); the System Tests'
                                       directory is the fake
                                       `TesterDirectory`
4. Tracking and message search         problem 19: finding a Message by a
                                       promoted property, its laid-out
                                       columns waiting on the owner
5. Cluster coordination and placement  problem 19: the consolidation the
                                       owner agreed on 2026-11-07, begun
                                       2026-11-13 — the cluster crate is
                                       Platform and its pure part built,
                                       membership through Xmip Storage
                                       built, persist on its Rotation, the
                                       sync plane moved into it; left:
                                       configure placing by it, [sync]
6. Cross-compilation                   paused by the owner's choice of
                                       2026-11-02, Windows only: the other
                                       targets are written and not run until
                                       he lifts it (compatibility.md)
7. Organization and second owner       problem 15, independent of all the above
```

**The vocabulary is settled** (the owner, 2026-09-26, confirming
`terminology.md` as written): the Xmip Service rules a node and no Message
passes through it; Xmip Host Services do the work; a Work Process is the
integration process a Subscription starts. Phases 4-9 name their code after
it.


---

# Resolved

Kept because a problem and its answer are one document. Each says what resolved
it and when. Nothing below is work.



## 1. Eight orphaned tests hold the build red — **Resolved**

*Resolved by option A before 2026-08-30, recorded here 2026-09-03.*

`test/` holds no `.rs` file. The eight went with the crate move of 2026-08-26
that emptied `src/`, and the Suggested order recorded them gone on 2026-08-30.
This entry did not move with it, so the register went on opening with a red
build for four days after the build was green.


Every `.rs` file in `test/` imports `xmip_linear_kernel`, the crate's pre-narrowing name.
They reference modules `src/lib.rs` does not publish. One, `xmip_message_model`, names a
module that no longer exists in `src/` at all.

| option | effect | cost |
|---|---|---|
| **A. Delete all eight** | build green today | loses nothing that currently runs; git keeps the history |
| **B. Move to `attic/`** | build green, files stay visible | a folder of code that compiles against nothing |
| **C. Restore them** | keeps the coverage | must publish ~40 modules from `lib.rs`; one test is unfixable regardless |

**Lean: A.** Eleven unit tests inside `journey_model`, `transport_technology` and
`vertical_slice` still run and cover the live architecture. B only makes sense if you want to
read the old design without `git log`.

## 2. Roughly forty files in `src/` are published by nothing — **Resolved**

*Resolved 2026-08-26 by neither option, recorded here 2026-09-03.*

`src/` holds one file. The forty went to the repositories that own them rather
than to `attic/`, and `src/lib.rs` names every destination in its own header.
The command this problem opens with cannot be run: `src/main.rs` is deleted,
which answers the question it was meant to ask.


`src/lib.rs` exposes four modules — `contracts`, `journey_model`, `transport_technology`,
`vertical_slice`. `src/` holds about forty-five files.

**First, one command**, because it decides everything:

```powershell
Select-String -Path src\main.rs -Pattern '^\s*(pub )?mod ' | ForEach-Object { $_.Line }
```

| if main.rs... | then | option |
|---|---|---|
| declares them | they are live, owned by the binary | leave, or move the shared ones into the library |
| does not | forty files compile in nothing | **A.** delete · **B.** move to `attic/` · **C.** publish incrementally from `lib.rs`, fixing as you go |

**Lean: B if orphaned.** Deleting forty files of design work outright is harsher than parking
them. Moving them out of `src/` stops them reading as live code, which is the actual harm.

## 3. Edition mismatch — **Resolved**

*Resolved by option B, recorded here 2026-09-03.*

`architecture.toml` and the workspace `Cargo.toml` both say edition 2021. The
manifest key is `[crate]`; `cratePolicy` appears nowhere in its history, so the
name below was already wrong when it was written.

Option A — the migration to 2024 — is undone and unfiled. It is a migration
rather than a mismatch, and it needs its own entry the day someone wants it.


`cratePolicy` says edition 2024. The workspace `Cargo.toml` says 2021. Toolchain is 1.94.1,
so both are available.

| option | effect |
|---|---|
| **A. Move the workspace to 2024** | matches stated policy; a real migration with borrow-checker and prelude changes |
| **B. Change `cratePolicy` to 2021** | one-line honesty fix; policy follows reality |

**Lean: B now, A later.** Do not attempt an edition migration while the build is red. Make
the manifest tell the truth today, migrate deliberately once green.

## 11. `xmip-module-api` and `xmip-module-abi` still exist — **Resolved**

*Resolved by option A, recorded here 2026-09-03.*

`crates/` does not exist. Both crates are gone and `xmip-core-abi` is real —
seven files at `module/foundation/abi`, with the specification beside them.
What remains are citations inside ADR-0012 and ADR-0016, and those are correct
as they stand: a record says what was true when it was written.


`xmip-module-api` re-exports `xmip_core::contracts::*`, which is what pulls implementers into
Rust and into AGPL by linkage. `xmip-module-abi` still carries `ModuleAbiKind`, removed by
clause 5 of ADR-0012. Its package is named `xmip-abi`, disagreeing with its directory and
with `cratePolicy.primaryCrateMatchesRepository`.

| option | effect |
|---|---|
| **A. Consolidate into `xmip-core-abi` now** | one crate, correct name, boundary matches the header |
| **B. Wait for the first real module** | avoids churn, but the contradiction stays in the tree |

**Lean: A, once the build is green.** Blast radius is small — two consumers,
`xmip-handler-file` and `xmip-host`. And you can now verify it with `cargo build`, which you
could not before.

## 6. `logic` has three implementations and an unclear trait — **Resolved**

*Resolved 2026-09-08 by ADR-0043, option B: the sentence was written and it
names process nowhere.*

A Logic technology turns a Stream that arrived on a transport into a named
operation with typed arguments, and an operation's result back into a Stream,
using a contract to type both. `xmip-core-logic` holds the trait, four methods
in both directions; `soap`, `http-api` and `grpc` implement it, each its own
repository under it.

The question as it was recorded: state the trait in one sentence; if it cannot
be stated without describing `process`, fold it into `process`. Options were A,
fold, and B, keep and define. The lean was to run the test first; it was run.

## 18. Where does a Cluster-scope exclusiveness lease live? — **Resolved**

*Resolved 2026-08-27 by ADR-0024, and by dissolving the question rather than
answering it.*

There is no cluster-scope lease to place because there is no lease.
`xmip-core-exclusiveness` is retired and `ResourceClaim` in
`xmip-core-transport` replaces it: the endpoint's own atomic claim is
cluster-wide already, because the endpoint is one thing however many nodes are
asking, and the shared write path it needs is the Party's storage rather than
Xmip's.

All four options recorded here shared one assumption — that Xmip had to keep
the fact. It did not; the fact already had an owner.

What remained was two nodes on a protocol with no claim of its own. ADR-0024's
amendment of 2026-10-13 answers it by the owner's principle — every Receive
Location has one winner per artifact, regardless of protocol — and builds the
file family's: FTP, FTPS and SFTP claim by the turn and the rename, as the
file transport does. The rest is recorded there as the next step: the
brokers' one-consumer delivery declared, the object stores' and databases'
own exclusive steps, SMB, NFS and WebDAV onto the file family's claim, and the
claim through Xmip Storage for IMAP, POP3 and the polled reads.
The four options as they were recorded:

| option | effect |
|---|---|
| **A. One node holds the cluster lease store** | simple; that node is now a single point of failure and a shared write path for exactly the thing that must not have one |
| **B. Consensus among nodes** | correct and honest about the problem. It is also a distributed-consensus implementation, which ADR-0017 spent its entire argument avoiding |
| **C. Cluster scope requires an external store, declared as such** | the five coordinators ADR-0017 removed, readmitted for one narrow purpose and only when Cluster scope is actually used |
| **D. Cluster scope is not offered** | Node scope and resource-native claims cover more than expected — the file case is already handled by claiming the artifact itself |

**Lean: D first, C as the escape hatch.** ADR-0017 clause 2 already says a
transport addressing a discrete claimable artifact claims the artifact, and that
claim is cluster-wide without any lease at all. The remaining need for true
Cluster scope may be small enough to make B's cost absurd. Worth counting the
real cases before building anything.

## 43. A Message waiting for a retry holds a place every Port shares — **Resolved**

*Resolved 2026-10-16 by the owner's decision of that day, built the same
day; recorded here 2026-10-16. What it left is problem 40 and the store
encoding below, which no release carries yet.*


Raised by the outside review of 2026-10-16. Admission counts every Journey
the node owns against one node-wide number of places
(`runtime/src/send_step/admission.rs`), a Message waiting for its retry's
due time included: `dispatch.rs` keeps it owned until its next pass ends.
That holds memory to the pool, as intended, and it lets one failing Send
Port fill every place with Journeys that only wait, so a scan finds no room
and the healthy Ports send nothing until the failing one's retries end.
Decided by the owner, 2026-10-16: a waiting Journey holds no place. Its
claim and place are released, Xmip Storage keeps its due time in its queue,
and a scan takes it again once it is due, so what waits stays in the Ledger
and a far end that fails cannot stop the others.

Built 2026-10-16. The hand-on that writes a Journey Recovering names its
queue and its backoff (`HandOn::waits`), and Xmip Storage keeps its due
time at its place in that queue — the `held` table's `due_at`, on Xmip
Storage's clock — and releases the claim, in that one write; nothing stays
owned, so its place in the Send pool frees with it. A read of a queue
answers with Xmip Storage's clock beside its entries
(`HeldQueue::read_unix_nanos`, `HeldQueue::due_in`), so a node tells how long
one still waits as a duration and never compares two clocks. A scan passes
over an entry not yet due without claiming it — on a Sequential Port
reading it, so its sequence waits behind it — and claims it once due, on
any node, its tries counted on from its `attempts`. The node keeps per
queue only the earliest due time and how many wait (`send_step::due`), as
the queue's last read showed and as each hand-on Xmip Storage took since
that read began noted, and wakes for that time; until that evening a read
of the whole queue that passed a Journey's place before its hand-on landed
dropped the due time the hand-on had noted, and a short backoff waited up
to a `send_scan`, a second by default, past its due time
(`send_step::due`'s tests hold the race); the list of every
waiting Journey in memory is gone, and with it the resume path and its
renewal. A pass whose claim was not surely the node's when it began now
tries nothing and writes nothing (`Ended::Untried`): it had been written
Recovering, a send entry and a backoff for a try never made, which a node
under load showed as one entry too many in
`send::a_retry_due_is_tried_again_on_the_active_location_and_sent`.
`tests/ledger/send_waiting.rs` proves a healthy Port sending all its
Journeys while three times as many as the pool has places wait on a far end
that always fails, no claim held by a waiting Journey, every due time kept
across a restart, and a pass that tried nothing leaving no entry. Releasing
the waiting claim brought in a race, found 2026-10-17 as that test failing
about one run in twelve: a scan that had read the queue before a Journey's
Recovering hand-on landed took the claim nobody held any more and sent it
again at once. Every claim a scan takes now reads the place again under it,
its due time with it (`send_step::scan`, `runtime-model.md` section 10,
corrected 2026-10-17), and
`send_waiting::a_scan_that_read_its_queue_before_a_retry_was_handed_on_never_sends_it_again`
holds the race open with `fixture::Failing::after`. What it left: an embedded store made before it reads no held entry, and before the
first release nothing migrates it; a scan still reads every waiting entry
of a queue at each `send_scan`, as it reads every entry, which is problem
40's, and problem 44's, resolved 2026-10-21.

## 39. A send the process did not finish leaves its file behind — **Resolved**

*Resolved 2026-10-19 by the owner's decision of that day, built the same
day (ADR-0024, amendment 2026-10-19).*

Found 2026-10-12, making the file transport's send atomic: a send wrote
`<target>.xmip-sending.<pid>.<count>.<nanos>` beside its target and
renamed it into place, so a reader sees the old file or the whole new one.
A process that died between the two left that file in the directory for
good. Receive never took it, and nothing removed it. Removing them at a
node's start, as it recovers its claims, needed a decision on whose they
are: the name carried the process, not the node.

Decided by the owner, 2026-10-19: the temporary file's name carries the
node's identity, not the process's, and at its start the node removes its
own leftovers while it recovers its claims. It removes no other node's
file.

Built 2026-10-19. The name is
`<target>.xmip-sending.<the node's location, percent-encoded>.<count>.<nanos>`,
the node's identity as a claimed name carries it, written once in
`xmip-core-transport`'s `claim/unfinished.rs` (`Claimant::sending`) and never
an arrival (`claim::may_arrive`). A starting node's recovery removes the
ones its own name records (`Claimant::remove_unfinished`, from
`Claimant::recover`), never one a send of the same process is still writing
(`claim::Unfinished` holds it in the process's set of sends in flight). The
file transport is the family's one technology that writes beside its
target; a Receive Location removes its node's in its drop directory, a Send
Location, whose address names the file it writes, beside that file — it
learns its side as it is built (`transport::Configured::sided`). Building it
found that a file Send Location's start had read its address as a drop
directory, so a node whose file Send Location had sent once could not start
again; it no longer does.

## 40. A queue's gap between two held entries is read place by place — **Resolved**

*Resolved 2026-10-19 by the owner's agreement that day to the proposal
below, built the same day (ADR-0013, amendment 2026-10-19).*

Found by the performance review of 2026-10-12, and repaired in part the
same day: a queue whose oldest entry is all it holds paged in two reads,
and taking its last entry out read none of the gap. What remained: a gap
with held entries on both sides was read one place at a time, by a page
and by the move of the queue's first place inside the one commit writer,
because an entry's key in the encrypted store is a keyed hash and so has no
order to scan. Proposed, and agreed by the owner on 2026-10-19 as written:
an index on (queue, sequence) in the held and dead-message tables, written
with the record like every other index; a page one ordered index scan from
its place; the first place found when a read asks for it, so no gap is
walked in the commit writer. An embedded store made before it lacks the
index, and before the first release nothing migrates it.

Built 2026-10-19. The schema definition (`persist::storage::schema`)
indexes each kind of queue on `(queue, sequence)`: `held_place`,
`dead_message_place`, and `failed_message_place` — the index of failed
Journeys is numbered and read by the same mechanics, so its gap was the
same (problem 34), and its record now carries its queue. On a database
server each is the table's primary key, so the scripts under
`deploy/database/<server>/` make no second index and are unchanged. The
embedded engines keep it as entries of their own, written and taken out
with each entry by the one writer (`storage/columns.rs`). A page is one
ordered range of the index from its place and a read of each entry found
(`queue::page`, `Columns::find_from`, `EncryptedStore::scan_index_keyed`);
the writer keeps as the first a place no entry is held before, moved only
when the queue empties, and the read finds the first. Over a gap of a
million places (`storage/queue.rs`'s tests, counted and timed in memory, a
debug build, the fastest of five rounds): a page of the two entries either
side of it is three key reads and one range, 16 µs; the writer's part of
taking out the first, three key reads and no range, 20 µs. An index entry's
key is in the clear as every index entry's is: it shows each entry's place,
the order of a queue and the size of its gaps, beyond what `held_time`,
`dead_message_time` and `journey_state` showed already.

What it left: on RocksDB a removed index entry is a tombstone until
compaction, so a range across a gap just emptied steps over its tombstones
inside the engine — no record read, none decrypted — and that was not
measured on RocksDB here; and a scan still reads every entry its queue
holds at each `send_scan`, waiting or not (problem 43's remainder), which
an index does not change. Both are problem 44's, resolved 2026-10-21.

## 41. A released database schema has no way to change — **Resolved**

*Resolved 2026-10-19 by the owner's agreement that day to the proposal
below, built 2026-10-20 (ADR-0015, amendment 2026-10-20).*

The owner, 2026-10-12: *The database creation scripts are very static,
that might be good since we have not published. But when we have they have
to alter databases and schema objects.* Until the first release nothing is
migrated (CONTRIBUTING: deleted, never deprecated), and
`deploy/database/<server>/` created each data domain's database whole from
the one schema definition (`persist::storage::schema`). Once a release is
installed, the next one has to alter what it made. Proposed: each database
records the schema version it was made or last altered to, and a Storage
node refuses one whose version it does not know, naming both; the upgrade
scripts are generated from the one schema definition as the difference
between two releases, `04-<domain>-upgrade-<from>-<to>.sql` for each
server, run in order; an upgrade only adds — a table, a column, an index.
The embedded engines need the same version and step, run by the Storage
node itself. Agreed by the owner on 2026-10-19 as written: *each database
records its schema version, and the upgrade scripts are generated as the
difference between releases, adding only*.

Built 2026-10-20. **Every database records its version** in a table of its
own, `schema_version` — `version` and `recorded_at`, a row for each version
it has held — in the runtime, the administration and the audit databases
alike; it holds the highest. `schema::VERSION` is the build's, 1 until the
first release. **The difference is what was added**: every table, column and
index of the definition says the version that added it (`since`), so the
schema at a version is what was added at or before it, and an upgrade from
one release to a later one makes the tables, adds the columns and makes the
indexes added between them, then records each version reached
(`schema::upgrade`, `schema/upgrade.rs`). The definition has no way to say
a drop or a rename, and what it may say is held by a test: a version from 1
to the build's, nothing older than its table, a column added to a table
already made one that may hold nothing, a key the table's from the first,
and each released schema's fingerprint unchanged (`RELEASED`, empty until
the first release). `03-<domain>-schema.sql` makes `schema_version` and
records the version it made; `scripts` writes one
`04-<domain>-upgrade-<from>-<to>.sql` for each release after the first, and
`cargo test --test database` holds `deploy/database/<server>/` to them.
**The embedded Storage node** reads each database's version as it opens,
records each version after it, and refuses a database newer than its build
in words naming both (`Embedded::over`, `embedded/versioned.rs`,
`PersistError::Schema`); a step needs nothing else there, since a table is a
kind of record and a column a value of the sealed body. **A node publishes**
each database it keeps at `<node>/storage/<domain>`, its evidence `schema
version <n> on <engine>`, so `xmip health`, `Get-XmipHealth`, the GUI's
tree and the publication itself show it, and the service says it as it
starts. **The tool act** is `xmip database <server> --from <version>
[--to <version>] [--out <folder>]` and `Get-XmipDatabaseScript -Server
-From [-To] [-Path]`, over `xmip_database_upgrade_v1` (`xmip_operate.h`
section 20); before the first release every upgrade is none and is refused
in those words.

Drafted 2026-10-20, each marked so in ADR-0015's amendment, and **decided
by the owner, 2026-10-21**, as drafted:
an index added to a table already made is refused by the definition's test
until the embedded engines can write its entries for the records they keep;
a database that recorded no version is recorded at the build's, since
before this every store was made at version 1 and none is released; on a
database server, whose login may not alter the schema, a Storage node will
refuse a database older than its build too, naming the scripts to run, once
that backend is built; and version 1's fingerprint is recorded at the first
release.

## 44. A send scan reads every entry its queue holds — **Resolved**

*Resolved 2026-10-21 by the owner's decision of 2026-10-19, built the
same day (ADR-0013, amendment 2026-10-21).*

What problems 40 and 43 left: at every `[tuning] send_scan` a scan read
every entry its Send Port's queue held to find what was due, so a far end
that failed for an hour made every scan read every Message waiting on it,
and a Journey that failed was read at every scan to be passed over.
Decided by the owner, 2026-10-19: *a send scan reads only what is due*,
through an ordered index on when each entry is due, written and removed
with the entry, as problem 40's index on queue and place is.

Built 2026-10-21. The schema definition (`persist::storage::schema`)
indexes `held` on `(queue, failed, due_at, sequence)`, `held_due`, at
version 1, and `held.due_at` holds a value in every row: a retry's due
time, or the epoch for a Journey due since it was held. What is due now is
one range of it; what waits for a retry and what failed are parts of their
own. Xmip Storage reads a part (`XmipStorage::read_due`, `DuePart`,
`DueQueue`, wire operation 28) and says beside it how many keep a retry's
due time and when the earliest not yet due is, which a table of its own
keeps with where each part's first is (`held_due_places`), so nothing
waiting is read to count it. A Journey marked failed waits for no retry:
its due time goes with the mark. The send step reads only what is due on a
Port that is not Sequential, a page at a time, in the order it fell due
(`send_step/reading.rs`); a Sequential Port's scan reads beside it what
waits for a retry and, where a failure blocks, what failed, since each
holds a sequence behind it, and keeps the queue's order; it reads what is
due first and again last, so a Journey that moves between the parts while
they are read — a send's verdict, an operator's Retry, the clock — is read
in one of them and its sequence never goes on without it (corrected
2026-10-21, `tests/ledger/message_act.rs`). On a database
server `held_due` is an index of its own, in the scripts under
`deploy/database/<server>/`.

Measured, in memory, a debug build, the fastest of five rounds
(`storage::due`'s tests): of 11,003 held — 10,000 waiting an hour, 1,000
failed, three due — a read of what is due reads four keys and two ranges,
finding four index entries, in 91 µs; a read of the whole queue, as a scan
read it, 11,176 keys.

**`RocksDB`'s marks, measured.** Problem 40 left them unmeasured: on
`RocksDB` an entry taken out of an index is a mark the engine steps over
until a compaction drops it, and a queue being sent takes out each entry it
sends, ahead of what it still holds. Measured 2026-10-21 (a release build:
100,000 marks before three entries, 8.5 ms a read in the memory table and
8.3 ms once flushed; `xmip-core-persist-rocksdb`'s test, a debug build:
199,997 marks, 15-20 ms through them, 5-8 µs from the first kept), about
85 ns a mark, which costs. Fixed two ways: a read of what is due starts
where each part's first is, which the one writer keeps — once a batch is
decided, each queue it wrote a held Journey of finds its first again by
one range of the index from where it was, stepping over each mark once
(`storage::due::settle`) — and `RocksDB`'s ranges are bounded at both
ends, so none steps past its end over what was taken out beyond it.

What it leaves: the place index (`held_place`, `dead_message_place`,
`failed_message_place`) still keeps its first only as a place no entry is
held before, moved when the queue empties, as problem 40 decided, so a page
of it from the first steps over the marks of what was taken out ahead of
the oldest entry; the pickup and the window on failed Journeys read it so.
Marks between two entries still held — a Journey slow to send while those
after it are sent — are stepped over until `RocksDB` compacts them. And
the index's keys show, in the clear, whether an entry failed and when its
retry is due, beyond what `held_place` showed.

## 35. Loopback proves where a caller is, not who — **Resolved**

*Resolved 2026-10-21 by the owner's decision of 2026-10-19, built the
same day (ADR-0009 and ADR-0014, amendments 2026-10-21).*

Raised by the outside review of 2026-10-08 as a decision to reconsider:
ADR-0009's exception (the owner's *Go with A* of 2026-10-03) made every
certificate-free caller over this machine's loopback the operating system
user the host runs as (`GatedOperator.Proven`). With a role stated for the
run, or a System Tests host's tester directory, another local user acted as
that account, and a reverse proxy forwarding to loopback extended the same
trust to remote callers; the audit named the host's account. Decided by
the owner, 2026-10-19: *local callers are proven by the operating system*,
through a named pipe or a Unix socket's peer account, and *tcp loopback is
no longer trusted by itself*.

Built 2026-10-21. **The loopback trust is deleted**: `GatedOperator.Proven`
takes a client certificate's subject alone, and a browser or a remote
surface over loopback presents one like any other caller, or is no one.
**Every local surface reaches a node at its local endpoint** — xmip, the
PowerShell module and both GUIs, through the runtime's one connecting end;
the VS Code extension's language server reaches no node. **On Windows**
every surface opens the node's pipe lent for identification alone
(`net::pipe::connect`), and the node reads the caller's account
from its token; the pipe's security descriptor admits the node's account,
`SYSTEM`, the machine's administrators and whom `[operate] admit` names,
the admitted only to read and write it (`plane::local::windows::openers`).
**On Unix** the kernel names the peer (`SO_PEERCRED`, `getpeereid`) and the
node admits its own account, the superuser and whom `admit` names
(`plane::local::unix::Admitted`), in a folder only the node's account or
the superuser may write (`unix::guarded`). The account is what
authorization judges, by the role `[operate] observers`, `operators` or
`developers` lists it with (ADR-0009, amendment 2026-11-07).

Measured, Windows, a debug build: a surface's connection from nothing to
its first answer, the caller proven, about 0.28 to 0.45 ms the fastest of
five and 0.30 to 0.49 ms the median (`tests/plane/local.rs`), after four
costs were taken out on the way: a name Windows took 0.35 ms to give,
now kept by the identifier the token proved; a deadline thread per
surface, now one for the process (`plane::deadline`); a thread started
and ended per connection, now kept for the next (`plane::workers`); and
HTTP/2 compiled unoptimized in the runtime's tests, now asked where `net`
compiled it (`net::http2::BoxedClient`, `BoxedServer`; ADR-0014,
amendment 2026-10-21). On Linux, the AlmaLinux 10 guest under WSL, 0.70
to 0.82 ms the fastest of five and 0.78 to 0.97 ms the median.

Decided by the owner, 2026-10-21, and built the same day: *a Unix socket
0660 with a group, not 0666* — where `admit` names anyone the socket
belongs to `[operate] group`, the node's own group where it is left out,
and is `0660`, the node's peer check staying the second gate
(`plane::local::unix`; proved in the AlmaLinux 10 guest); an account's name
is kept until the node restarts; and *the [System Tests] tester in the web GUI
acts with an operator certificate* — the roll's host serves https on
127.0.0.1 under the roll's authority, in Xmip's own TLS, the tester
presents a certificate from `New-XmipCertificate -Operator`, and the tester
directory knows that certificate's subject (ADR-0009 and ADR-0014,
amendments 2026-10-21). Still drafted: the key `[operate] admit` and its
reach; a surface stating no wait of its own, which lists the node
declarations to learn the node's (`deadline::declared`, 0.4 to 0.6 ms of
processor time on this machine's temporary folder).

## 49. A file kept whole on Windows is refused while another process holds it — **Resolved**

*Resolved 2026-10-23, the day it was found, in the same change.*

Found landing the Parties' far end (ADR-0028, amendment 2026-10-22): the
runtime's
`ffi::certificate::tests::a_request_is_written_for_a_person_and_a_distinguished_name_is_refused`
failed twice in a row under `xgit`, *Access is denied (os error 5)*, at its
second keep of `operator.pem` over the one it had just written, and passed
eight times run alone; `%TEMP%\xmip-ffi-request-43908` held another run's
`.operator.pem.<hex>.new`, left by the same failure. `secret::private_file`
keeps every key, certificate and chain by writing it beside its place and
renaming it over (`replace`, `replace_readable`), and on Windows another
process — a virus scanner reading a file just written — can hold either
file for a moment. A defect on every end user's machine, not only in tests.

The fix: a holder of the target with delete sharing, as a scanner reads,
is no obstacle — where the plain rename is refused, the standard library
renames again with POSIX semantics (`SetFileInformationByHandle`,
`FileRenameInfoEx`, `FILE_RENAME_FLAG_POSIX_SEMANTICS |
FILE_RENAME_FLAG_REPLACE_IF_EXISTS`), so it is not written a second time
here. A holder of the file just written, which no rename gets past, is
waited out: the switch and the removal of what it leaves are tried again a
millisecond apart while Windows says the file is held (`ERROR_ACCESS_DENIED`,
`ERROR_SHARING_VIOLATION`), five times at most, and a switch that fails
still removes the written file (`private_file::held_out`). Unix renames
over a reader and is unchanged. Held by
`a_file_another_process_holds_as_a_scanner_does_is_replaced_whole`,
`a_written_file_held_a_moment_is_waited_out_and_left_nowhere` (which fails
with one try) and `a_switch_that_fails_leaves_nothing_beside_its_target`.

## 69. One caller that stops mid-exchange holds a Receive Location's turn — **Resolved**

*Resolved 2026-11-14 by the owner's decision of the same day, built the
same day (ADR-0018, amendment 2026-11-14).*

Found carrying the review's fix of 2026-11-10 (ADR-0018, amendment
2026-11-13). A Receive Location takes its callers' turns one after another
on one thread (`transport::serving`), and a read in a turn waited as long
as the Location's `timeout`, or for good where it sets none. A caller that
sent half a request head and stopped held the turn, and every other caller
waited behind it; one that sent a byte inside each read's timeout held it
as long as it liked. Decided by the owner, 2026-11-14: a deadline for the
whole turn, its default in `[tuning]`, set per cluster and per node in the
Cluster TOML.

Built the same day. **Every connection a Receive Location serves is read
through `transport::deadline::Within`**: `Serving` hands each one it
accepts to its technology as one, and gives it a deadline before each
turn, the turn's span from then. A read of the turn waits at most what is
left of it where that ends before the Location's own wait would, and a read
past the deadline answers `TimedOut` without reading: the caller is turned
away and audited as any breach is, and the others are served. The
Location's `timeout` still bounds each read; between turns the socket waits
as it says. Every technology that serves through `Serving` reads through
it — HTTP, and AS2, AS4, MSMQ, Peppol, SNS's subscription and Event Grid's
webhook riding on it, MLLP, SMTP, syslog over TCP, WebSocket, Modbus, DNP3,
IEC 60870-5-104 and SECS/GEM — and each hands its `Serving` the node's span
(`Configured::turning_within`). **DICOM, COTP and DNS over TCP moved onto
`Serving`** the same day, decided so that one serving rule bounds every
listening caller: until then each accepted one connection per receive and
read it on the Location's own thread. A DICOM association's opening is its
one turn, its data set read off it outside the turn; a COTP connection is
kept between its messages, its CR one turn and each message one more; a
DNS client's TCP connection is kept between its updates, each one turn,
taking no next message until it is answered. **The span is `[tuning] receive_turn`**,
`transport::serving::TURN` by default: a minute, enough for `net::MAX_BODY`
at ten megabits a second, the assistant's drafting; the span is the
owner's to set.

Held by `transport::serving`'s
`a_caller_that_stops_partway_is_cut_at_its_turn_and_the_next_is_served`
(a hundred bytes twenty milliseconds apart, cut at a turn of 200 ms, the
next caller served) and `a_caller_sending_steadily_within_its_turn_is_served`,
`transport::deadline`'s tests (a read past the turn is cut and reads
nothing; the Location's wait put back between turns, and left alone where
it ends a read first), `http::inbound`'s
`a_head_sent_in_part_is_cut_at_its_turn_and_the_next_caller_served`,
DICOM's, COTP's and DNS's tests of a caller that stops partway (half a
request, a CR or an update sent, cut at a turn of 200 ms and the next
caller served), and
the runtime's `tuning` tests (`receive_turn` read from the Cluster TOML, the
node's own winning, defaulted, refused out of bounds). Measured in
transport's timing program (`tests/measured/serving.rs`): a thousand
exchanges whose every read the turn shortens, one `setsockopt` each, within
a second, as a thousand whose reads it leaves alone are.

Not carried, and still true: a deadline bounds one caller's hold, and many
slow callers still take their turns one after another. Reading a turn only
once its exchange is whole in this side's buffers, as `Open::waiting`
already does for a pipelined one, would hold nobody. And raw TCP and a
Unix domain socket stay outside `Serving`, decided the same day: each
hands its connection to the runtime as the body it reads on a carry
thread, so a slow sender holds that carry, not the Location.

## 70. Two nodes on one machine under different accounts take each other's endpoint folder — **Resolved**

*Resolved 2026-11-15 by the owner's decision of the same day, built the
same day (ADR-0014, amendment 2026-11-15).*

Found by the survey of the local endpoint's folder, 2026-11-14. The systemd
unit `xmip-service --install` wrote (`registration.rs`) made the folder of
the local endpoints with `RuntimeDirectory=xmip`. systemd hands that folder
to the unit's account (`User=`, which `XMIP_ACCOUNT` names), and where it
already belongs to another account, it hands over the folder and
everything in it, recursively (systemd.exec, `RuntimeDirectory=`). So when
two nodes on one machine ran under different accounts, each one's start
took `/run/xmip` and the other node's socket in it, and the other node's
next start refused the folder. On macOS each node's `xmip-<node>.run`
daemon handed `/var/run/xmip` to its own account at boot in the same way.
Not seen: every node so far ran as root. The choice was one account per
machine or a folder per node.

Decided by the owner, 2026-11-15: a folder per node. `/run/xmip` stays the
root-owned parent, each node gets its own folder beneath it, owned by its
account, and its socket moves into it, the folder named as the endpoint
is: `/run/xmip/xmip-<node>/xmip-<node>.sock`. The unit says
`RuntimeDirectory=xmip/<name>`, the endpoint the node's configuration names
at install, which systemd makes the unit's account's, `/run/xmip` above it
the service manager's, so the recursive hand-over reaches the node's own
folder alone; on macOS the daemon makes and hands over
`/var/run/xmip/<name>` alone. Every node binds, every surface connects and
the registration names the folder by the one rule (`plane::local::place`,
`own_folder`), and the node holds both
levels as it binds: its folder its account's, the one above its account's
or the superuser's, neither written by anyone else
(`plane::local::folders::guarded`). Held by `registration`'s
`two_nodes_under_two_accounts_are_given_two_folders` and
`plane::local`'s `two_nodes_are_placed_in_two_folders`. Not proved: two
nodes installed under two accounts in the AlmaLinux 10 guest, which needs
root there.

## 71. A node says it started before its listening Receive Locations listen — **Resolved**

*Resolved 2026-11-16 by the owner's decision of the same day, "Bind at
open", built the same day (ADR-0018, amendment 2026-11-16).*

Found by the timing program on 2026-11-14. A Receive Location whose
receive waits on a listener bound it on its first receive, on the
Location's own thread, after the node had started and been activated —
HTTP through `inbound.next(|| self.bind())` — so a caller that connected
the moment `started()` returned could be refused. Windows had asked a
refused connect again for about two seconds by itself, which hid it, until
`net::connect` answered a refusal at once (ADR-0044, amendment
2026-11-14); the timing program's eight senders were then refused in three
runs of four, and every test that sent to a node it had just started asked
again through `fixture::until_listening`. The choice was binding as the
transport is opened, a taken port refusing the start at phase 9, or
binding as before and saying the Location does not listen until its first
receive.

Decided by the owner, 2026-11-16: bind at open. Each listening Receive
Location binds its listener as phase 9 opens its transport, through the
transport's one seam, `Configured::listening`, which the runtime calls for
Receive Locations alone (`linked::built_on`); a receive takes what it bound
and binds nothing. Thirty technologies listen, and all thirty bound on
their first receive. A port that is taken refuses the start at phase 9,
naming the Location, the address and the port. `fixture::until_listening`
is deleted, and every test that sends to a node it just started connects
once. Held by the runtime's `tests/running/listening.rs` over TCP and HTTP,
on Windows and in the AlmaLinux 10 guest.

## 57. Cloud technologies named without their vendor — **Resolved**

*Resolved 2026-11-17 by the owner's go-ahead of the same day, "Go ahead",
on his decision of 2026-10-27, built the same day (ADR-0011, amendment
2026-11-17).*

Decided by the owner, 2026-10-27, resolving problem 8: option A, always
name the vendor. `s3` and `gcs` named none. Renamed, with every use and no
alias: the repository `xmip-core-transport-s3` to
`xmip-core-transport-aws-s3`, `xmip-core-archive-s3` to
`xmip-core-archive-aws-s3` and `xmip-core-archive-gcs` to
`xmip-core-archive-google-cloud-storage`, named as the transport it rides
on already was, each remounted under its new name in its capability and
its crate's package its repository's name; the reserved `retain.s3` and
`retain.gcs` to `retain.aws-s3` and `retain.google-cloud-storage` in
`architecture.toml`; and what an operator writes: the transport's name and
its scheme, `aws-s3://`, the archives' receipts, `aws-s3://` and
`google-cloud-storage://`, and the System Tests' filing cabinet, `aws-s3`.
Every crate, site, document and test naming the old words was changed with
them. *S3* stays where it names Amazon's service or its interface, and
Signature Version 4's `s3` service scope is unchanged.
On 2026-11-19 the three transport schemes that still named no vendor became their technologies' names, `aws-kinesis://`, `google-cloud-storage://` and `google-pub-sub://`, and Pub/Sub's header namespace `google-pub-sub`, each with every use and no alias (ADR-0011, amendment 2026-11-19).

## 4. `assign`, `promote`, `demote` sit in Capabilities with zero implementations — **Resolved**

Resolved by the owner, 2026-10-27: they are capabilities with units
(ADR-0066, amendments 2026-10-22 and 2026-10-27). Promote runs on receive
only and Demote on send only; Prepare runs at receive, process and send;
and assign is called by a
Work Process. Each is a capability a Module's compiled units declare, called
from the configuration's step entries.

## 5. `transport` carries 44 of the 246 implementations — **Resolved**

Resolved by the owner, 2026-10-27: *each transport should be in its each
repo, in its own loadable module. There might be shared code, so stick that
in a shared repo module. If the shared code is stable.* One repository and
one loadable module per transport; code they share goes to a shared
module of its own once it is stable (ADR-0010, amendment 2026-10-27).

## 7. The Operations tier is five near-identical modules — **Resolved**

Resolved by the owner, 2026-10-27: *Why not use the ABI, there shall not be
any duplication of code unless it is modulewise.* A store capability with
its own module ABI section; each store technology is one loadable module;
audit, report, observe, retain and archive stay five modules with their own
policy and tables. Building the section is open problem 56.

## 8. Cloud vendor prefixes are inconsistent — **Resolved**

Resolved by the owner, 2026-10-27: option A, always name the vendor. The
renaming was problem 57, resolved 2026-11-17 (ADR-0011, amendment
2026-11-17).

## 9. `resilience` and `exclusiveness` are alone in the Platform tier — **Resolved**

Resolved by the owner, 2026-10-27: *I thought we left exclusiveness behind
us* — ADR-0024 replaced it with the claim through Xmip Storage, and the
Correlations are how Xmip does exclusiveness (ADR-0024 and ADR-0066,
amendments 2026-10-27) — and *There might be someone else who wants to do
better on 'resilience' and 'exclusiveness'.* Both become pluggable
capabilities, each with an ABI section and Xmip's own the built-in default;
building them is open problem 58.

## 10. Three modules declared with no repository — **Resolved**

Stale, the owner, 2026-10-27: `xmip-core-abi` and `xmip-core-transport` have
their repositories, and `logic` was resolved under problem 6.

## 79. Signing a person's certificate reads `[provision.operator]` around the trust — **Resolved**

*Resolved 2026-11-19 by the owner's decision of the same day, option A,
"Go with that", built the same day (ADR-0009 and ADR-0031, amendments
2026-11-19).*

Found 2026-11-19. `runtime::operator_certificate::sign` read `node.xmip`
raw, not through the signed-slice check (ADR-0031), so a hand edit changed
the certificate's lifetime (any duration) and which kept authority signed
(any folder, an absolute path included); the names were not affected. The
System Tests' and the deployment environment's `operator.xmip` (ADR-0009,
amendment 2026-10-21) were unsigned. The options were (A)
`[provision.operator]` becomes part of the node's signed slice, or (B)
signing reads no node configuration and each surface names the authority
folder and the lifetime.

Decided by the owner: A, on the reasons that every setting a node acts on
is signed and that the limit stays with the node rather than with each
surface that asks for a certificate. `sign` reads through `start::read`, so
a hand-edited or unsigned slice is refused or the active slice signs;
`signed::sliced_signed` is the one slice-and-sign; the System Tests declare
`[nodes.OP1.provision.operator]` in the cluster file and write
`operator.xmip` as that node's signed slice, finding the node by its table,
never by its name.

## 74. A process a script starts holds the Script runtime's standard error open past the runtime — **Resolved**

*Resolved 2026-11-20 (ADR-0066, amendment 2026-11-20).*

Found 2026-11-19 with the drain of Script's standard error (ADR-0066,
amendment 2026-11-19). A process the script starts inherited the runtime's
standard error. Killing and reaping the runtime left that process running
and the pipe open, so the drain waited until it ended, and so did the
step's last words and its drop.

Script's runtime now runs as the root of a process tree of its own
(`script::process_tree` in `xmip-core-transform`). On Windows it is a job
object the runtime is placed in while still suspended, killing what is left
when it closes and allowing no breakaway, terminated as one. On Unix it is
a process group of its own, killed as one before the root is reaped. A test
holds that the drop and its drain return within 5 s while the script's
child sleeps two minutes, and that the child is gone. What stays open: on
Unix a process that leaves the group for a session of its own (`setsid`)
leaves the tree, and holds the standard error if it keeps it.

## 76. An interrupted file or Parquet archive leaves its unlinked file behind — **Resolved**

*Resolved 2026-11-20 (ADR-0040, amendment 2026-11-20).*

A file or Parquet archive whose process died between writing a file and
linking it to its name (ADR-0040, amendment 2026-11-19) left
`<name>.xmip-archiving.<pid>.<n>` beside it, and nothing removed it.

A file being written is now held by its process from its making until it
is closed (`file::held` in `xmip-core-library-file`: `flock` on Unix,
sharing that refuses its removal on Windows), and a process's first write
into a directory starts a sweep of it on a thread of its own, beside the
write, which removes every file there under the mark that no process
holds: the operating system, not the name, says its writer is dead, so a
file a live archive writes is never removed, and no write waits for the
listing. The archive's `measured` program holds the first write into a
directory of 50,000 items to the own share of any other. What stays: a
leftover in a directory no process writes into again, or on a file system
that takes no lock at all, stays under its mark.

## 78. The Parquet archive's receipt carries no checksum — **Resolved**

*Resolved 2026-11-20 (ADR-0040, amendment 2026-11-20).*

Its receipt was a bare path, unlike the file archive's `file://` URI and
the SHA-256 its sidecar holds (ADR-0040, amendment 2026-11-19). It is now
the file archive's, `file:///<root>/<data_type>/<identifier>.parquet` and
the SHA-256 of the bytes, through `archive::directory::Directory`, moved
there from the file archive; its restore refuses bytes whose checksum is
not the receipt's through `archive::checksum::verify`, which
`named::restore` and the SQL script archive's restore call too.

## 80. An audit record written after a test's folder is dropped makes the folder again — **Resolved**

*Resolved 2026-11-20 (ADR-0065, amendment 2026-11-20).*

Found 2026-11-19 with the one temporary folder a Rust test makes
(`file::temporary::Folder` in `xmip-core-library-file`, under
`test-support`; ADR-0021, amendment 2026-11-19), which is removed when the
test drops it. A record an audit writer appended after that, a cluster
subscription's close record, created the folder and the audit file again,
so the folder outlived its test.

It was the tests' order, not a stop that returns early: no subscription,
listener or sync plane returns before its records are handed over, and a
program's stop settles the keeper. A test whose audit takes records
through the keeper makes its folder with `xmip-core-audit-file`'s
`temporary::Folder`, which wraps the library's and is removed once the
keeper has kept them; a node process a test kills has the cluster's folder
as its temporary directory. The one stop that hands over late is open
problem 81.

## 81. A Listener dropped inside its own callback hands over its close record late — **Resolved**

*Resolved 2026-11-20 (ADR-0065, amendment 2026-11-20, a listener closed in
its own callback).*

Found 2026-11-20 with open problem 80. Every stop handed its records over
before it returned, except one: a `Listener` dropped inside its own
callback is not joined, by design, so its close record was handed over
only when the callback returned, and a program recording its stop at that
moment had the close record land after the stop record.

`Slot::unsubscribe` in `xmip-core-cluster` is now the one place a
subscription is closed and its close record handed to audit's keeper, once,
by whichever drop comes first; a `Listener` dropped inside its own callback
calls it on that thread, so the close record is kept before the drop
returns, a program's stop is kept after it and an exit loses nothing. The
thread calls back nothing more and ends once the callback returns, so no
binding is called through a callback it has released.

## 73. A start whose first write lands after its successor's registration takes the node from it — **Resolved**

*Resolved 2026-11-20 (ADR-0056, amendment 2026-11-20).*

Since 2026-11-19 a process's first `write_member` registers it and every
later write updates its own row alone (ADR-0056, amendment 2026-11-19), so
an earlier start's stop no longer takes its node from its successor. But a
start whose first write reached Xmip Storage only after its successor's
registration (its earlier tries unanswered, or their answers lost) still
registered then: its row became the node's latest, and once it stopped the
members said the node stopped while its successor ran.

Each start of a node is now numbered by the node, above the number it kept
last in `<stem>.start.toml` and never below its clock
(`xcore::clock::serial`, the one rule the slice serial and the revocation
list's number also follow), kept before its first write. Xmip Storage
registers a start only above its node's latest, so a start whose first
write lands after its successor's registration is refused as superseded,
says so at `<node>/membership`, keeps serving and leaves its successor the
member.

Still open: two machines running one node at once with data directories of
their own are ordered by their clocks, and a registration lost with a
killed primary's writes (open problem 45) is a member again only at its
next write.

## 88. The System Tests do not start on Linux: a hidden window is asked for everywhere — **Resolved**

*Resolved 2026-11-21:* `Start-XmipHiddenProcess` is the one way the tooling
starts a process in the background, a hidden window on Windows alone; the
roll, a test's nodes, the web host, the detached shells and the tests that
start a process of their own call it, and nothing else asks for a window.

Found 2026-11-21, the first served System Tests run on the Linux build
machine: `Start-XmipTest -Suite Core.System` built for eight minutes and
then FAILED, *The parameter '-WindowStyle' is not supported for the cmdlet
'Start-Process' on this edition of PowerShell.* Where a process is started
detached, one rule says a hidden window is asked for on Windows alone, and
it is written four times: `Start-XmipDetachedShell` asks only on Windows,
while `Start-XmipSystemTestRollProcess` (the roll), `Start-XmipTestNode` and
`Start-XmipOperationWeb` ask on every system. One way to start a detached
process, used by all four, is the fix; until it is made, no System Tests run,
served or simulated, starts off Windows.

## 94. A standby Storage node does not stop when its service manager asks — **Resolved**

*Resolved 2026-11-22:* a Storage node stopped ends at once — a standby's
stop shuts the socket it follows on (on Windows its read looks at the stop
each 50 ms, open problem 100) and its whole copy's wipe looks at the stop
between pages, each on from the last key removed where each page scanned
again from the first, walking every RocksDB tombstone; a primary's stop
wakes its shipping and cuts a whole copy it hands on short, its standby
copying still; measured on Linux at 36 µs following, 38 µs mid-copy and
370 µs for a primary handing on a copy. Still open: a standby killed while
copied whole is copied whole again; a primary writing to a standby that
does not read waits up to the 30 s write bound.

Found 2026-11-22 on the Hyper-V environment: `systemctl stop` of DS2, a
standby of DS1 copying from it whole, waited systemd's 90 s for the node to
end after SIGTERM, then killed it and the Storage process it had started,
the unit ending `failed` with result `timeout`.
Stopped as the primary a few minutes earlier, the same node stopped at
once. The unit says it "drains it when the service manager stops it";
whether a standby's copy or its following holds the drain, and how long
the drain may take by the millisecond rule, is not looked into. A node
killed while copying is copied whole again once it starts.

## 95. A node shows a stopped standby Storage node as ready — **Resolved**

*Resolved 2026-11-22 (the owner's option a; ADR-0056, amendment
2026-11-22):* every node shows each standby from its primary's list of who
follows it, told through the waits it already asks (`Watched::Standbys`)
and matched by the place each standby says asking to follow, so a standby
stopped is said not following as soon as the primary knows — within a beat
or two of a stop, or up to the 30 s write bound for one gone without a
word.

Found 2026-11-22 stopping DS2 on the Hyper-V environment while it was a
standby: for the whole minute it was down, EX1's `<node>/storage` said
"DS2:7443 a standby Storage node, epoch 6, ready". What a node shows of
each Storage node is what it last came to with it (`client::Reached`), and
a node asks a standby nothing once it knows it is one, so a standby that
stopped stays as it was last seen. An operator reads the wrong standing at
the one moment it matters, the cluster one standby short. How often a
node asks a standby what it is, or whether the primary's own count of its
standbys (`followers`) is what every node should show, is open.

## 96. A Location's first receive deletes another live Location's claims on its node — **Resolved**

*Resolved 2026-11-22 (the owner: "Do them all", option a; ADR-0024,
amendment 2026-11-22):* a claim names its node and that start of it, the
process its membership row is keyed by, handed to every Location of the
start through `Configured::on_node` (`transport::NodeStart`), and a
Location's recovery lets go only of what an earlier start of its node left
(`claim::Claimant::is_earlier_start`), so two Locations of one node over one
prefix or directory, or one built again while its node runs, leave what the
other holds.

Found 2026-11-22 by a review of the estate (its finding 3), confirmed in
the source: an object store's claim names its node alone
(`claim::Claimant::of`), and each transport instance deletes every claim
in its node's name by its first receive (`listed::Claims::recover`;
ADR-0024, amendment 2026-11-20), S3, Azure Blob and Google Cloud Storage
alike. Two Receive Locations of one node over the same or overlapping
prefix, or one Location built again while its node runs, delete claims a
live receive holds, and the object is taken again beside it. The
conditional delete keeps a changed claim; it does not tell a claim of an
earlier start of the node from a live one. Needed: the start of the node
in the claim, or one recovery per node and store. Untested: one
Location's arrival held unacknowledged while another of the same node
starts over the prefix.

## 97. The shared HTTP reader accepts framing two parsers can read apart — **Resolved**

*Resolved 2026-11-22:* the shared reader refuses what two readers can frame
apart before a body is read, a server answering it 400, the writer the only
author of Content-Length and Transfer-Encoding. A chunk's size line is open
problem 99.

Found 2026-11-22 by a review of the estate (its finding 4), confirmed in
the source: `net::head::header` takes the first field of a name, so two
`Content-Length` fields that disagree are not refused; `http::body::read`
takes `Transfer-Encoding: chunked` beside a `Content-Length`; and a field
name is trimmed, so whitespace before its colon passes, where RFC 9112
section 5.1 has a server refuse it with 400 and section 6.3 treats lengths
that disagree as an error. Behind an intermediary that frames a request
otherwise, a connection kept open can carry a request smuggled into the
next. The writer copies framing fields it was given and adds its own. Not
exploited; whether a deployment has such an intermediary decides the
risk. Needed: framing checked once, before a body is read, and the writer
the only author of framing fields.

## 98. An HTTP client takes an interim answer for the final one — **Resolved**

*Resolved 2026-11-22:* an HTTP client reads past interim answers to the
final one, a 101 final, through the one reader a kept connection holds for
its life.

Found 2026-11-22 by a review of the estate (its finding 6), confirmed in
the source: `net::http::read_response` reads one head and returns it, so a
100 Continue or a 103 Early Hints is taken for the exchange's answer, and
the final answer stays unread on the connection. `exchange_kept` reads
each answer through a `BufReader` of its own, dropped with whatever it
read past that answer, so on a kept connection an interim and a final
answer that arrive together lose the final one, and the next exchange
reads what belongs to this one. Needed: interim answers read past until
the final one, 101 apart, and one reader for the connection's life;
tested with the two answers sent together and apart, another exchange
after them on the connection.

## 174. EDIFACT and X12 convert to nothing — **Resolved**

*Resolved 2026-11-24, ADR-0047, amendment 2026-11-24:* no conversion is
needed to work on a format. A Stream is realized beside itself by its
shape, as far as Promote, Work or Demote needs, and the EDIFACT, X12 and
TRADACOMS shapes realize an interchange as segments named by their tag,
which the `edi` path reads; Convert gains no EDIFACT or X12 form.

Found 2026-11-24: Convert does XML to JSON, JSON to XML, CSV to JSON and
JSON to CSV, and no unit turns an EDIFACT or X12 interchange into JSON or
XML or back.

## 176. `Build-XmipService -Remote Android -Package apk` publishes a framework the app no longer targets — **Resolved**

*Resolved 2026-11-24:* `Xmip.Operations.csproj` names `net11.0-android`
again, beside Windows on Windows and iOS on macOS (the owner, 2026-11-24:
*of course Android is a Phone App*), and `Build-XmipService -Remote Android
-Package apk` makes the APK; its texts say a landing builds the phone host
for Android from the libraries `-Remote Android` last made.

Found 2026-11-24 bringing the installed surfaces current: the runtime's
Android build passes, then `dotnet publish` of Xmip.Operations fails
NETSDK1005, its assets having no target for `net11.0-android`, because
`Xmip.Operations.csproj` has named only the Windows framework since
2026-11-02 while `New-XmipApk.ps1` still publishes `--framework
net11.0-android`. The newest phone app built is from 2026-10-19. The gui
README and `Build-XmipService`'s help still say a landing builds Android.
Needed: the owner's word on whether Android is a build target now; then
either the framework back in the project, or the APK route and its texts
saying Android is not built.

## 178. A landing packages the phone app with the last Android libraries built by hand — **Resolved**

*Resolved 2026-11-24:* a landing that verifies the gui module builds the
runtime's Android libraries first, through `Build-XmipRemoteRuntime` as
`Build-XmipService -Remote Android` does, and where the Android NDK is
absent it skips that module, in one line (`Get-XmipLandingSkipReason`).

Found 2026-11-24 putting Android back into the phone app: a landing of the
gui module builds Xmip.Operations for Android, since its build names no
framework, but builds no Android library of the runtime first; it packages
what `Build-XmipService -Remote Android` last made, so an APK can carry a
runtime older than the commit, and the build stops where none was ever
made. Before 2026-11-02 the landing built them first and skipped the phone
host without the NDK (`Test-XmipChangeTree`, taken out by 875c161; the
landing's library builds are `Build-XmipLandingLibrary.ps1` now). On a
Linux test computer the project names Android alone, so the gui module's
internal tests there need the Android workload, a JDK and the libraries.
Needed: the landing builds the Android libraries before the gui module
where the NDK is, and says it skipped them where it is not.

## 179. Eight texts say the estate's CI builds iOS on macOS — **Resolved**

*Resolved 2026-11-24:* each says iOS is built by hand on macOS alone,
`Build-XmipService -Remote iOS` there, and so does a ninth, the comment on
the iOS `MainApplication.cs` in the gui module; no CI job came back.

Found 2026-11-24 the same day: the CI job `phone-ios` was deleted on
2026-11-02, while `Build-XmipService.ps1`, `Build-XmipRemoteRuntime.ps1`
(its help and `Assert-XmipMacOS`'s message), the README, ADR-0014, the
gui README, `test/RemoteRuntime.Test.ps1` and
`Xmip.Operate.Native.props` still say the CI builds the runtime and
Xmip.Operations for iOS on macOS. Needed: each says iOS is built by hand
on macOS alone, or the job back.

## 115. A warning from a Windows machine over PowerShell Remoting breaks the environment resource's answer — **Resolved**

*Resolved 2026-11-24:* every command the Xmip.Environment resource runs on
a Windows machine goes through `Invoke-EnvironmentCommand`, which runs it
there with its warnings, verbose, debug and host streams made output and
writes them back here as its own, so they reach standard error and the
answer stays the JSON alone; a domain join and the Started step run as DSC
runs them against a Windows PowerShell session of the test's computer
prove it (`test/MsdscEnvironment.Test.ps1`).

Found 2026-11-23, the owner's run of the node plan on Hyper-V: a warning
raised on a Windows machine over PowerShell Remoting, PowerShell Direct
too, goes to the console's standard output, which no redirect or
`-WarningAction` catches, so the Xmip.Environment resource answered no JSON
and dsc stopped the run with *JSON: expected value at line 1 column 1*.
`Add-Computer`'s "takes effect after you restart" stopped it at the first
member's domain join although the join had worked, and `Start-Service`'s
"Waiting for service" would stop the Started step the same way. A fix,
every remote call of the resource made through one helper that keeps its
warnings out of the answer, was written and tested on that environment
(three members joined through it) and is not landed: the owner ended the
Hyper-V run the same day before it landed.

## 175. A finished System Tests roll leaves `Get-XmipTestStatus` — **Resolved**

*Resolved 2026-11-24:* a roll whose process is gone is listed from the run
record it left, State ended, Worst its last snapshot's worst result in
words, or Fault that it ended before it published one, a snapshot older
than the roll being an earlier roll's; the record stays until its cluster
is started again, where any start cleared every ended roll's.
`Get-XmipTestResult` given a directory reads the snapshot of the roll
started last there, and refuses between clusters only where no record
names one; `Stop-XmipTest` refuses an ended roll, whose pid may since be
another process's (`test/XmipTest.Test.ps1`).

Found 2026-11-24 running the System Tests: `Get-XmipTestStatus` lists a
roll only while its process lives, so a Core.System run that ended FINE
shows nothing, where a Core.Estate, Core.Internal or Core.Demo run stays
listed with OK or FAILED and its tally. The roll's record is still there,
and the verdict only in its log and its snapshot through
`Get-XmipTestResult -Path`, which refuses without `-Path` while an older
cluster's snapshot shares the folder. Needed: a finished roll listed from
its record, as an estate run is, its state and its worst result in words.

## 181. Slicing without `--authority` writes a private key beside the cluster file — **Resolved**

*Resolved 2026-11-25:* a slice that names no folder for its cluster's
authority signs with the one kept in `authority/<cluster>` of the
account's own Xmip folder on the machine slicing, `%LOCALAPPDATA%\Xmip` on
Windows and `~/.local/state/xmip` elsewhere, made there where none is,
and never beside the cluster's file; a cluster with no name is refused
there. `xmip-service --slice` and `xmip_cluster_signed_slice_v1` reach it
through `runtime::signed::sliced_signed`, which answers the folder that
signed; the entry point and `RuntimeDesign.TrySignedSlice` no longer take
the cluster's path, and `SliceDelivery` takes the folder, which its tests
name so none writes to the account's (ADR-0031, amendment 2026-11-25; the
owner, 2026-11-25: *Yes*). Proven by `runtime::signed`'s tests and
`SliceDeliveryTest`, which finds nothing beside the cluster's file.

Found 2026-11-24 checking that a fresh `xmip-service` slices the System
Tests' cluster file: `--slice` with no `--authority` made a self-signed
authority, its private key among it, in an `authority` folder beside
`test/core/system-test/configuration/Xmip-reference-environment.xmip`, where the file's
`[nodes.OP1.provision.operator] authority = "authority"` points. That
folder is tracked and nothing ignores it, so the next landing would have
committed the key; it was moved out by hand before one ran. Needed: a
slice that makes an authority writes it only to a device-local folder,
or refuses without `--authority`, and a test that slicing leaves the
configuration's folder as it found it.

## 118. A Pester test of hidden runs reads this computer's run area — **Resolved**

*Resolved 2026-11-25:* the hidden runs' Pester file is deleted with the hidden
run itself (ADR-0028 and ADR-0052, amendments 2026-11-25; the owner,
2026-11-25: "So remove your test cluster and the checkbox to show it or
not").

Found 2026-11-23 landing the same split: on Windows `HiddenRun.Test.ps1`
counted a record left in `.local-work/demo` by an earlier run, a CL1 row
the test had not made, and failed; on Linux, with no such record, it
passed. A test that reads the computer's own run area passes or fails by
what ran there before.

## 168. The Systems Tests could take their nodes from the environment file — **Resolved**

*Resolved 2026-11-25:* there is no environment file: the cluster file's `[environment]` says where the plan runs, `Deploy-XmipEnvironment -Path -Cluster` records each node's and far end's virtual machine and address in `deployed.toml`, and `Start-XmipTest -VirtualMachine` runs from it, the Systems Tests taking their node list and operator certificate from it and resolving no name (ADR-0015 and ADR-0028, amendments 2026-11-25; the owner, 2026-11-25: "I still don't get why there is a need for two files?").

Found 2026-11-24 the same day: the Systems Tests resolve the nodes the
System Tests' cluster file names and refuse every unmapped one, where the
environment file already says which nodes its machines run.

## 149. `Core.Systems` without `-Nodes` is refused for both example environments — **Resolved**

*Resolved 2026-11-25:* superseded: there are no example environments; one virtual machine runs each node of the cluster file, OP1 on the plan's operator machine (ADR-0028, amendment 2026-11-25).

Found 2026-11-24 by the same review: the System Tests' cluster file
declares OP1, which no machine of either example environment maps, and
`Core.Systems` refuses a node that does not answer.

Built 2026-11-24 (ADR-0028, amendment 2026-11-24): the rig resolves every
node of the run before it asks any, and refuses every one that does not
resolve in one sentence, naming the `-Nodes` that run those that do
(`real::mapped`). OP1 stays without a machine in both example
environments: the owner's node plan gives the operator's machine no node,
and mapping one is his to choose. Held by `real.rs`'s tests.

## 170. Five transports cannot take a node's single send — **Resolved**

*Resolved 2026-11-25:* CoAP, DHCP and mDNS send to their whole address, CoAP's and BACnet/IP's far ends close on a POST or NPDU shorter than a full one, and mDNS, SSDP and DHCP are proven against a browser, a control point and a client that hear their one datagram (ADR-0015, amendment 2026-11-25).

Found 2026-11-24 the same day: CoAP, DHCP and mDNS lose the scheme their
sends need, and their far ends want more than one send: CoAP waits for an
empty closing POST, DHCP expects a request where a node sends a reply,
mDNS and SSDP query the sender back, and BACnet waits for an empty closing
message.

## 191. A Work Process Instance keeps no values across Messages — **Resolved**

*Resolved 2026-11-25:* an Instance keeps values of its own across every Message it takes, in the Ledger with it: a design declares them as BPMN data objects and sets them in a task whose data output targets one, computed in Xmip's expression language (`path::expression::Computed`, `process::Step::Keep`), and a decision reads a declared name from them and any other from the current Message (ADR-0066, amendment 2026-11-25; the owner, 2026-11-25: *A Work Process is like an Orchestration in BizTalk. So it is aware via subscriptions, even when running or not*).

Found 2026-11-25 drafting the deck's order story: each Message a wait takes
replaces the values its decisions read (`process` `flow/turn.rs`,
`current`), so a Work Process cannot count what is ordered against what is
delivered and accepted, as an orchestration's variables do in BizTalk (the
owner, 2026-11-25: *A Work Process is like an Orchestration in BizTalk*).
Needed: an Instance's own values, kept in the Ledger with it.

## 192. No operator surface shows Work Process Instances — **Resolved**

*Resolved 2026-11-25:* every surface lists each Work Process's Instances — running, waiting for a Message of its key until its deadline, failed with its code and why, dismissed or completed, its values and its history of Messages — and the Messages that failed in its queue: the Ledger's Process Instance table searched by Work Process (`Ask::InstancesOf`), each node publishing the newest it knows, `xmip_operate.h` section 29, `xmip instances`, `Get-XmipInstance` and the Instances view of the Web and the Desktop (ADR-0066, amendment 2026-11-25).

Found 2026-11-25 with 191: no view, command or cmdlet reads the Ledger's
Process Instance table, so an operator cannot see an order's Instance,
whether it runs, waits or failed, its deadline, or its parts. Needed: the
Instances in every surface, as BizTalk's console shows running, dehydrated
and suspended instances.

## 193. A failed Work Process Journey cannot be retried or dismissed — **Resolved**

*Resolved 2026-11-25:* a Message that failed at a Work Process takes the operator's Retry and Dismiss, noun `message`, applied by the node that runs the Work Process (`work_step::message_act`): an error no scope caught now keeps its Instance as it stood before that turn, failed, holding its keys, with nothing the turn made published, Retry takes that turn again from there while every other Message of its key waits, and Dismiss ends the Instance (ADR-0066, amendment 2026-11-25).

Found 2026-11-25 with 191: Retry and Dismiss act only through the node that
sends a Send Port (`runtime` `send_step/message_act.rs`), where
runtime-model section 22, *Process outcome*, says such a Journey is kept in
its Work Process's queue for an operator's Retry or Dismiss. Needed: the
acts on a Work Process Journey.

## 194. No test runs a Work Process that loops back to a wait — **Resolved**

*Resolved 2026-11-25:* an order delivered in parts — Correlation on the order, a deadline on the whole, the client's accept, refuse and return — loops back to its wait until every line is delivered and accepted, in the BPMN technology's `tests/order_in_parts.rs` over `design/order-in-parts.bpmn` and through the Ledger in the runtime's `tests/ledger/work_instances.rs` (ADR-0066, amendment 2026-11-25).

Found 2026-11-25 with 191: a flow leading back to an earlier wait passes the
program check and runs under the engine's loop guard, but no test runs one,
as an order shipped in parts needs. Needed: that test.

## 177. The operator web view renders its head statically under interactive pages — **Resolved**

*Resolved 2026-11-25:* `App.razor` renders `<HeadOutlet
@rendermode="InteractiveServer" />` as it renders `<Routes>`, Blazor's own
render mode, so the head is a component of the one circuit over its SignalR
connection and each view's `PageTitle` sets the tab's title as the operator
moves (the owner, 2026-11-25: "The web view is .NET Blazor. Just use it.
SignalR if you need it."). Proven by `WebHeadTest` in `Xmip.Gui.Test`: the
web host started as ASP.NET Core tests one, its own `Program` over an
in-memory server (`Microsoft.AspNetCore.Mvc.Testing` 11.0.0), serves the
Monitor with the circuit's marker before the title in its head and logs no
section warning, both failing before; and bUnit draws the head beside the
host's routes and finds the title following the Monitor, the Topology and
the Configuration.

Found 2026-11-24 starting the operator web view: its host logs, four times
a start, that a section's outlet renders as static server-side rendering
while its content renders interactive, because `App.razor` gives
`<HeadOutlet />` no render mode where `<Routes>` is `InteractiveServer`. A
tab's title then likely stops following in-page navigation. Needed: the
head rendered as the routes are, and a test that the host starts without
the warning.

## 180. A System Tests far end can take over five seconds to say it is ready — **Resolved**

*Resolved 2026-11-25:* measured, the time went to the far end's first audit
record, not to its declaration: to go on with its writer's audit chain, the
file sink read the audit file back from its end and parsed every window, so
a far end whose writer the file had not met for megabytes, or ever, as no
CL1 far end had in `.local-work/audit`, took 1.5 to 3 s in a 7 MB file, and
longer under load, until the roll killed it before the record was on the
disk. The sink now finds the writer's last record by the line that names
it (`audit_record::writer_line`, the record's own, searched with memchr,
already in every program through quick-xml) and parses that one table: a
first record 4 MB back went from 360 ms to 4.4 ms on Windows and from 133
ms to 7.8 ms on Linux (fastest of five), within a millisecond of the disk's
own reading of the file and durable write, held by the file sink's timing
program. A declaration writes its file and makes the directory only where
the write finds none, one call to the file system for two (0.8 ms on
Windows, 0.05 ms on Linux). The far end says where its start went: what
declaring itself took in its start record (`declared_ms`), and the time
from its first line to its start on the disk in its stop record
(`started_ms`). The roll waits for a far end to say it is ready, or anything
else, or end, never for a time, and a refusal says how the far end ended
and its last words. From launch to ready over a 7 MB audit its writer had
not met, a median of 731 ms before and 53 ms after on Windows under 70%
load, and 161 ms and 18 ms on Linux; over an empty audit 27 and 25 ms, and
10 and 10 ms. What is left is the operating system's: a newly built image's
first start spent 0.4 to 4 s before its first line on Windows, paid once
per build, since each far end's image is a hard link to it. Proven by the
chain's window tests and timing program, `declared`'s test, the readiness
tests in `running.rs`, one of them, a far end ready after five seconds,
failing before, and the spawned far end tests: its audit says where its
start went, and one that ends unready is refused naming its last words.

Found 2026-11-24 when the owner started the System Tests while two builds
ran here: the far end EXTTX1 declared itself and said nothing within the
roll's five seconds, so the roll was refused, "never said it is ready,
said nothing; its audit says why", and no audit of the far end says why.
Run again nine minutes later, it rolled FINE. Alone, the same far end says
ready in 63 ms without a process directory and 200 to 420 ms with one, so
declaring itself costs it hundreds of milliseconds (the millisecond rule).
Needed: the far end's audit of where its start went, its declaration
measured and cut to the millisecond, and the roll's refusal naming what
the far end last did.

## 198. CAN, CANopen, ISO-TP, J1939, OBD-II and UDS have no far end — **Resolved**

*Resolved 2026-11-25:* with no root: the service test runs itself again in a user and network namespace of its own (`unshare --user --map-root-user --net`), makes a virtual CAN interface there for each of CAN, CANopen, ISO-TP, J1939, OBD-II and UDS, and a node's one send reaches each one's far end; all six are linked on Linux (ADR-0015, amendment 2026-11-25).

Found 2026-11-25: each needs a kernel CAN interface, and making one needs
root, so none is proven through a node. ISO-TP, UDS and OBD-II share the
identifiers 0x7e0 and 0x7e8, so each needs an interface of its own. Needed:
six virtual CAN interfaces on the Linux test computer, made by the owner,
then the far ends.

## 199. Ethernet, EtherCAT and PROFINET have no kernel link — **Resolved**

*Resolved 2026-11-25:* ethernet's `packet` link is an `AF_PACKET` socket bound through nix 0.31's safe calls, its address the interface's own from `getifaddrs`, with no `unsafe` and no new dependency; rustix 1.1 and socket2 0.6 reach a link-layer address only through `unsafe`. Ethernet, EtherCAT and PROFINET are proven on veth pairs in the same kind of namespace and linked on Linux (ADR-0015, amendment 2026-11-25).

Found 2026-11-25: no technology of the estate opens a raw link-layer socket,
which needs `unsafe` (ADR-0050) or a new dependency, and `CAP_NET_RAW`.
Needed: the owner's choice of binding, then a veth pair as the far end.

## 208. A suite run on another computer loads the runtime it built before — **Resolved**

*Resolved 2026-11-25:* a start on a test computer builds the runtime library from the copy before the suite, after RocksDB's, cargo deciding whether anything changed (`Install-XmipTestComputerLibrary`, `Build-XmipRuntimeLibrary -Fresh`); held by `TestComputer.Test.ps1` and `OperatorModule.Test.ps1`.

Found 2026-11-25 landing ADR-0015's isolation amendment: `Start-XmipTest
-ComputerName` sends the estate's change but builds no runtime there, so
pluto's Core.Estate loaded the operate library its morning run had built,
without that day's `xmip_publication_instances_v1`, and 391 tests failed
before testing anything; the operator module's key, counting a target that
had not changed, kept the stale copy, and `Get-XmipTestStatus` and
`Stop-XmipTest` failed the same way, so the run could not be stopped by its
own command. Needed: a run on another computer builds the runtime its parts
load, as a landing does, or refuses in words, naming what is stale.

## 188. The tests and the demo do not run in containers — **Resolved**

*Resolved 2026-11-25:* `Start-XmipTest -Container` (`-C`) runs Core.System, Core.Systems and Core.Demo's roll with every node and far end in a Linux container of its own the run makes, WSL containers on Windows and rootless Podman on Linux, and `Stop-XmipTest` takes them away (ADR-0015 and ADR-0028, amendments 2026-11-25); a Core.System run in seventeen WSL containers proved it.

Recorded 2026-11-25 with `Start-XmipTest -Container` (the owner: *We missed a
switch -As Container*, *Aliased as C*), which refuses naming this: WSL
containers or containerd on Windows, Podman on Linux, one container per node
and far end, made from the same cluster file (ADR-0015, amendment
2026-11-24). Needed: that way, built.

## 169. The cloud transports take their key from nothing a Location gives them — **Resolved**

*Resolved 2026-11-25 (ADR-0015, amendment 2026-11-25; the owner: "Go ahead with bigger things"):* each of the ten presents the secret its Location names, a `password` secret read at each request through `transport::secured::presented`, the four AWS technologies beside the Location's `access_key_id` (`aws::access_key`), Event Hubs and Service Bus beside its `key_name` (`azure::key_name`), Blob beside its `account`, a secret named without one refused as the node starts (`transport::secured::without_holder`); all ten are linked into `xmip-service` and carried through a node by the service test `linked.rs`, whose far ends check a value the test draws and sets through the node. The object an S3, Azure Blob or Google Cloud Storage Send Location names after its endpoint is problem 172.

Found 2026-11-24 linking the transports into the assembled service: the
ten cloud transports (AWS Kinesis, S3, SNS and SQS; Azure Blob, Event Grid,
Event Hubs and Service Bus; Google Cloud Storage and Pub/Sub) take their
credential only in code and refuse a Location's `secret`, so none is
linked. Each is to read its key or token from its Location's secret, as
MQTT, IMAP and the SQL transports read a password. An S3, Azure Blob or
Google Cloud Storage Send Location also names its object after its whole
endpoint.

## 195. Root Core.Internal fails its .NET part on the test computer — **Resolved**

*Resolved 2026-11-27:* a module reads the runtime's remote builds of every module it holds as its own (`Get-XmipRemoteBuildRead`, `Test-XmipOwnFolder`), so the root of a test computer's copy has the Desktop and Android builds made before its parts, and where the Android NDK is absent Xmip.Operations' Android target is skipped in one line by the landing's own rule (`Get-XmipProjectFramework`, `Get-XmipLandingSkipReason`); the NDK r30, 30.0.16248370, is on pluto per user (prerequisite.toml, android-ndk.linux), where `Core.Internal -Test .` passed, its .NET part included, Xmip.Operate.Test 108 of 108; held by `RemoteRuntime.Test.ps1`.

Found 2026-11-25: Xmip.Operations' build there stops NETSDK1147, the
maui-android workload not installed. Needed: the workload installed there,
or the Android target skipped in words where it is absent, as the landing
does without the NDK.

Wider 2026-11-25: on a test computer, `Core.Internal -Test .` builds every module's .NET projects, because the copy holds no submodule `.git`; on the Linux test computer Xmip.Operations needs the same workload and Xmip.Operate.Test fails 8 of 106, which stops the root's Rust part.

*Workload installed 2026-11-27 on pluto, per user and without sudo
(prerequisite.toml, maui.linux, android-sdk.linux, android-jdk.linux), and
the root's Rust part passes there.* What is left: the build now stops at
Xmip.Operate.Native.props: the runtime's Android build, which
Build-XmipRemoteRuntime writes, is not there. A
landing builds it only when the phone host's module lands
(Build-XmipLandingLibrary), and skips that module in one line where the
Android NDK is absent; the root's .NET part on a test computer builds
Xmip.Operations with neither. Needed: the root's .NET part builds the Android
library first where the NDK is present and skips Xmip.Operations' Android
target in one line where it is not, and the NDK on pluto.

## 239. An example is AGPL-3.0-or-later, the boundary it shows Apache-2.0 — **Resolved**

*Resolved 2026-11-28:* every repository the manifest's domain names an Example is Apache-2.0, with the license's text and a NOTICE, as the boundary is (ADR-0023, amendment 2026-11-28; the owner, 2026-11-28: *Yes, license the examples Apache-2.0*); held by `test/License.Test.ps1`.

Found 2026-11-28 mounting the examples: each carries the AGPL's text, so a
developer who copies an example's code into a module of their own takes AGPL
code into it, while the boundary the module compiles in is Apache-2.0 so a
module stays its author's (ADR-0075 clause 6; ADR-0061, amendment
2026-11-24). Needed: the owner's word on an example's license.

## 240. xmip-core-contract-cpp is on GitHub and declared nowhere — **Resolved**

*Resolved 2026-12-02:* the repository is deleted from GitHub, its last commit, 4384f297, being in `xmip-core-contract-c_cpp`'s history (the owner, 2026-12-02: *Deleting the emptied xmip-core-contract-cpp from GitHub*).

Found 2026-11-28: its C++ contract and history are merged into
`xmip-core-contract-c_cpp`, and the repository stays on GitHub as it was,
the owner deciding on it later, so `Sync-XmipEstate` reports it unexpected.
Needed: the owner's word, kept or deleted on GitHub.

## 160. A follow from an unknown certificate makes the primary handshake with every listed node — **Resolved**

*Resolved 2026-12-02 (ADR-0056, amendment 2026-12-02; the owner, 2026-12-02: "Yes, go ahead"):* only a caller that proved a node is looked for among the Storage nodes listed (`storage/server/admitted.rs`): a certificate of another authority is refused by its handshake and a person's in words, neither asking anyone; and a node whose leaf none presented has them asked again one round at a time and none within `[tuning] storage_silence` of the last (`standby/proven.rs`, `AskedAgain`), a `follow` refused meanwhile refused as not listed, asking none; held by persist's `standby/tests/admitted.rs`, which counts the rounds.

Found 2026-11-24 the same day: refusing a follow whose certificate matches
no listed Storage node, the primary refreshes what it has seen by a
handshake with each listed node, multiplying a caller's effort by the
number of listed nodes. It is to be bounded.

Wider 2026-11-28, from an outside review checked against the code: the
Storage server asks whether the caller is listed (`listed_as`,
`persist/.src/storage/server/admitted.rs`) before it checks that the caller
is a node at all, so any refused certificate starts the round of handshakes
(`standby/proven.rs`, `standby/finding.rs`), with no bound on how often.
The node check is to come first.

## 172. An SMB, NFS or object store Send Location names every file after its server — **Resolved**

*Resolved 2026-12-02:* aws-s3, google-cloud-storage, azure-blob, SMB, NFS and WebDAV name what they write as the file family does, through the one naming (`transport::file_name::Naming::placed`): the Message's `file.name`, else the Send Location's `name` pattern, the one setting declared in the capability (`transport::file_name::PATTERN`) and taken by file and the six, else the identifier; each Send Location names the empty target, its bucket, container, share, export or collection, the object stores' `prefix` now a Send Location's too, and an object key or a WebDAV member's path is percent-encoded on the wire (`codec::percent`) (ADR-0024, amendment 2026-12-02; the owner, 2026-12-02: *Yes, go ahead*). FTP and SFTP name by the same `Naming` since the same day, taking the same `name` pattern, their own splits deleted and a folder a target names kept, so the file family has one naming and one split. Held by each technology's tests — two Messages to one Location land under their own names, one carrying none under the pattern, and for FTP and SFTP a folder a target names kept — and by the service test `linked.rs`, whose far ends of ftp and the six are held to the name the file was dropped as, not just the bytes. Found beside it and open: 258 to 262.

Found 2026-11-24 the same day: neither uses the name the Message carries,
as file and SFTP do, so each file lands under one name, the server's
address, over the last. Wider 2026-11-25, once aws-s3, azure-blob and
google-cloud-storage were linked: each puts its object under its
endpoint's URL as its key, the same way. Needed: each names it as the file
family does, by the Message's `file.name` or the Location's pattern
(`transport::file_name`); the service test's far ends take the bytes whole
whatever the key, so they do not catch it.

Wider 2026-11-28, from an outside review checked against the code: WebDAV
does the same, so six Send Locations write every Message to one fixed
target (aws-s3, google-cloud-storage, azure-blob, SMB, NFS and WebDAV);
`transport::file_name` (`transport/.src/file_name.rs`) is called by file,
FTP and SFTP alone. Each later Message overwrites the one before.

## 171. No feature turns on TLS for HTTP in the assembled service — **Resolved**

*Resolved 2026-12-02:* ADR-0015, amendment 2026-12-02; the owner, 2026-12-02: *Yes, go ahead*. Each of the sixteen root features for HTTP and what rides on it — http, as2, as4, peppol, msmq, webdav and the ten vendors' — turns on its crate's `tls`, and through http's `xmip-core-library-tls`, Xmip's own TLS, so `xmip-service` sends to `https://`, `as2s://`, `as4s://`, `msmqs://`, `webdavs://` and a vendor's `https://` endpoint, each Location choosing by its address; a Receive Location riding on HTTP still terminates none (ADR-0033, amendment 2026-11-13). Held by the root's service test `encrypted.rs`: an `https://` Send Location carries a file through a node to a far end speaking HTTP inside Xmip's TLS with the test authority's certificate, which the node trusts alone.

Found 2026-11-24 the same day: HTTP and what rides on it (AS2, AS4, Peppol,
MSMQ, WebDAV) are linked without TLS, as HTTP was, and turning TLS on for
one turns it on for all, so https, as2s, as4s, msmqs and webdavs are
refused in the service. Real AS4 and Peppol access points use HTTPS.
Since 2026-11-25 the ten vendors' transports ride on HTTP too and are
linked without TLS, so an `https://` endpoint, which every vendor's own
service is, is refused until this is solved (ADR-0015, amendment
2026-11-25).

## 246. The reason the estate commits no Cargo.lock is retired — **Resolved**

*Resolved 2026-12-02:* ADR-0016, amendment 2026-12-02; the owner, 2026-12-02: *Yes, go ahead*. The root commits the workspace's `Cargo.lock`, its `.gitignore` saying why once and the Rust template's pointing there; every landing that verifies moves it to the latest releases (`cargo update`, `Update-XmipGeneratedDocument -Lock`) before it reads what changed, so its checks build the lock the pin commits with the root, and `-Pin` and `-NoVerify` leave it; the root's workflow builds it with `--locked`; the workspace's lock is no build output to the landing (`Test-XmipBuildOutput`), and a test computer is sent it as Git holds it. Held by `test/WorkspaceLock.Test.ps1`, `test/Publish-XmipChange.Test.ps1` and `test/TestComputer.Test.ps1`. The modules' copies of the old reason are problem 263.

Found 2026-11-28 with problem 245: the root's `.gitignore` and the copy of
it in 285 module repositories keep `Cargo.lock` out because *dependencies
track `branch = "main"` under ADR-0005*, which no longer holds: estate
crates depend on each other by path. The other reason given, that a
library's lock is read by nothing that depends on it, holds for a module,
which builds only in the estate, and not for the root, whose workspace has
one lock. Measured the same day on a copy of the tree with no lock and an
empty `CARGO_HOME`: it resolves (60 s) and checks (8 min), RocksDB at the
version `.cargo/config.toml` keeps, 11.8.1, so `test/NativeLibrary.Test.ps1`
holds; and 68 third parties at versions the landed lock does not hold, 2
packages it does not hold at all. Needed: the owner's word on committing
the workspace's lock, and the reason written once, in the root's
`.gitignore`, the modules' copies following it.

## 251. A Work Process unit generated from a design writes names into TOML and Rust unescaped — **Resolved**

*Resolved 2026-12-02:* the owner, 2026-12-02: *Yes, go ahead*. `process::generate` writes every value of `Cargo.toml` and the module entry through the TOML codec's basic string (`codec::toml::quote`), the unit's name into its Rust literal by Rust's debug quoting, and a value in a comment of either the same way, a backtick in the library's doc comment as `\u{60}`, so no character a developer typed ends a string or a comment; a crate is named by the module's ASCII letters and digits, lowercase, each run of anything else between them one hyphen and none at either end (`generate::crate_name`: `Order "flow"` is `order-flow`); `generate::unit` refuses, in words and before anything is generated, a module name whose crate `cargo new` refuses (`generate::refusal`: blank, holding no letter or digit, beginning with a digit, a Rust keyword, `test`, or a name Windows keeps for a device, measured against cargo 1.100), and the language server and the VS Code extension rely on it, checking nothing of their own. Held by the generator's tests, which read every TOML file back through `toml` and the design's file through the codec from names with spaces, quotes, backslashes, line breaks, controls, a direction override and characters beyond ASCII; by the runtime's example unit `approval_unit`, generated from a design, file and module so named and built by cargo; and by `process_design.rs`'s and `process.test.ts`'s refusals.

Found 2026-11-28 from an outside review checked against the code:
`process::generate` (`process/.src/generate.rs`) writes the module name
into `Cargo.toml` and the unit's TOML as typed, the BPMN process id into a
Rust string literal, the TOML and a doc comment, and the design's file name
into a comment, each unescaped. The only check is that the name is not
blank (`gui/vscode/.src/process_design.rs`, `extension/src/process.ts`), so
a quote or a newline in a name breaks the generated crate or changes what
it says, and a name cargo refuses passes. Needed: every value written
through the TOML codec's quoting and Rust's debug quoting, a name cargo
refuses refused in words before anything is written, and a test that
generates from such names.

## 87. No test a landing runs carries a Message through a loaded unit in a running node — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* built by d6c74fbb (*open problem 87 is built*): `.src/test/service/approved.rs` and the root's `order_approval_unit` carry a Message through a loaded unit in a running node.

Found 2026-11-21, making a Work Process run in the System Tests (ADR-0066,
amendment 2026-11-21). A unit generated from a design is opened through the
C ABI and turned in the runtime's own test, and the Ledger's tests run a
Work Process compiled in memory, but no test a landing runs starts a node,
gives it a Receive Location, a Work Process whose unit is a library, and a
Send Port, and sees a Message through all three. The System Tests do so in
a served run (`Start-XmipTest -Suite Core.System`), which a landing
does not run. The root's service tests start `xmip-service` but have no unit
library to give it: a root example would be a second copy of a generated
unit, and the runtime's `approval_unit` waits for a second Message of its
Instance, which no Correlation keys. Which test it is, and where its unit
comes from, is open.

Built 2026-11-24 (the owner: "go through each item and sort it or ask me";
ADR-0066, amendment 2026-11-24): the root builds the System Tests' unit from
their one source as its example `order_approval_unit`, a wrapper and no
second generated copy, and its service test `approved.rs` starts
`xmip-service` with a file Receive Location, the Work Process *Order
approval* and a file Send Port to the ERP, the module, the Work Process and
its Subscriptions read from the System Tests' cluster file: a sales order
dropped in passes the unit and reaches the ERP's folder whole, as every
landing now sees.

## 92. Two Storage nodes restarted one after the other end as standbys of each other — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* the owner's *both*, built (ADR-0056, amendment 2026-11-23): a stop in order names its successor (persist `standby/follow.rs`, `Shipped::Stopped`), and both deploys wait for readiness (`NodeService.ps1`, `Wait-NodeReadiness`; Ansible's `xmip_ready_window`); the double restart went with 138.

Found 2026-11-21 on the Hyper-V environment, its two AlmaLinux Storage
nodes upgraded by the deploy one after the other (rpm's upgrade restarts
the node). DS1 restarted first and came back "a standby Storage node of the
primary at DS2:7443, epoch 4, copying, not promoted until ready"; DS2
restarted a minute later and came back "a standby Storage node of the
primary at DS1:7443, epoch 5". Neither was primary, and every node's
writes failed: "no Storage node answered". Stopping DS2, restarting DS1
alone and then starting DS2 settled it, DS2 the primary at epoch 6. A
rolling restart, the way every upgrade goes, must never leave a cluster
without its primary; how the two decide while one of them restarts is not
looked into, and whether the deploy should restart Storage nodes one at a
time and wait for each to settle is a question for the cluster design
(ADR-0056, amendment 2026-10-22).

Looked into 2026-11-22: the Storage nodes' election ends a rolling restart
with one primary in either order, whatever the first node is doing when the
second restarts (persist's `standby/tests/rolling.rs`, passing before any
change), and the two quoted states were never current together, one an old
view as open problem 95 describes; the one gap the restart met in the
election, two nodes promoted in one epoch as one turns ready while the
other comes back, is closed (ADR-0056, amendment 2026-11-22). What held
this cluster without a primary is outside the election and still open: a
start whose two attempts are refused exiting with a status systemd does
not restart (not yet confirmed on the environment), and the deploy
restarting each node twice, the second time while it is copied whole. A
primary's stop that lasted as long as the whole copy it handed on, a third,
ends at once since open problem 94. Closing it waits on the owner's choice:
a switchover on a stop in order, which reverses ADR-0056's amendment of
2026-11-08, the deploy waiting for each Storage node to be ready before it
restarts the next, or both.

Proved 2026-11-22 on the Hyper-V environment: no Storage node's service
exited with status 2 on 2026-11-21, every stop of either that day ending in
order, so the start refused twice is not what held the cluster. The deploy's
rolling restart of 2026-11-22 ended with one primary, never two and never
none beyond a node's own restart, writes failing for 2.5 s and 5.2 s; but
each primary restarted handed over to its standby and was copied whole on
its return, and a standby of the new build could not finish a whole copy
from a primary of the earlier build (open problem 106).

Decided 2026-11-23 (the owner: "That has to be sorted, nothing can be
left"): both. A ready standby takes over when its primary stops in order,
and the deploy restarts the next Storage node only once the one before is
ready.

Built 2026-11-23 (ADR-0056, amendment 2026-11-23): a primary stopped in
order hands every write on, names the first standby handed every one its
successor (`Shipped::Stopped`), and its stop waits for that standby to keep
the next epoch; the standby is promoted at once, the primary that handed
over not asked, and the former primary keeps its positions, so it follows
its successor on, never copied whole. One that vanishes is still waited
for. A standby is following only once its primary has handed it a frame.
`xmip-service --readiness --within <seconds>` says a node ready where it
runs its slice and its Xmip Storage stands Fine, and both deploy
technologies ask it after restarting a node that ran, before the next
(Ansible's handlers, `xmip_ready_window`; Microsoft DSC's
`Wait-NodeReadiness`, the node document's `ready`). Measured in the
optimized build over 25 stops, the fastest of five: the standby serves
0.49 ms after the stop begins on Windows and 0.20 ms on Linux, where the
rolling restart of 2026-11-22 failed writes for 2.5 s and 5.2 s; a node
writing all along waits 4.2 ms on Windows and 4.8 ms on Linux, most of it
a new connection's handshake (open problems 119 and 120). Found and fixed
on the way: a stop waited out a beat when it came between the shipping's
two reads, and each write handed on was written and flushed alone. Found
and recorded: 121 to 124.

## 104. Placement goes round a cluster's nodes in the order of their names, not the file's — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* `configure` reads `[nodes]` in the file's order through `document::keys` (`src/cluster.rs`, its test there), and `placed.rs` places in that order (ADR-0056, amendment 2026-11-24).

Found 2026-11-22, bringing the System Tests' cluster to the owner's node
plan: configure reads `[nodes]` into a TOML table sorted by name, since the
workspace's `toml` keeps no order. Renaming a node can therefore move a
Receive Location or Send Port to another node, though placement says it
follows the file's order and nothing reads a name (`configure::placed`,
`configure::cluster::capabilities`).

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): `configure::cluster`
reads the order of `[nodes]` from the document itself
(`configure::document::keys`, through `toml_edit`), so `cluster::nodes`,
`roles`, `capabilities`, the slices and the observers a slice lists follow
the file, and `placed::placements` goes round the nodes in the file's order
whatever order it is handed them in. The workspace's `toml` keeps no order
still: `preserve_order` would differ by which crates a build holds. The
test fixture keeps its places in the order of their names, which every test
counts by. Held by configure's tests, which failed before the fix with the
nodes in their names' order where the file wrote another.

## 131. A node's service configuration ignores a key it does not know — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* `configure`'s `src/service.rs` refuses a key it does not know, by name (`deny_unknown_fields`, its test there; configure bf85726, 2026-11-28).

Found 2026-11-24 the same day: `ServiceConfiguration` refuses no unknown
key, so a `[service] online = true` left in a file from before Node
capabilities is ignored in silence, where a key Xmip no longer reads should
be refused in words naming it.

## 134. Two Storage nodes can be primaries in one epoch after a stop in order — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* a stopping primary steps down only on its successor's acknowledgement (persist `standby/shipped.rs`, `Acknowledged`; test `standby/tests/handover.rs`), 4fe87824 (ADR-0056, amendment 2026-11-24).

Found 2026-11-24 by the review of the switchover, twice, by two reviewers
apart; not yet proven by a test. A primary stopped in order waits for its
successor's `Kept` only up to the silence bound (1 s) and stops whatever
it heard (`standby/succession.rs`). With two Storage nodes the successor
asks nobody, its former primary excused (`standby/finding.rs`). Where the
successor keeps the next epoch later than that, the former primary can
restart, win the tie and be promoted in that epoch first; the successor is
then promoted in it too, neither steps down, and nodes write to both. A
third frame closes it: the former primary acknowledges `Kept`, and the
successor excuses it only once it has read that, asking as usual
otherwise.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): the stopping primary
answers its successor's `Kept` with `Shipped::Acknowledged(epoch)`, and the
successor excuses it from its question only once it read that; without it
the successor asks it as every other Storage node listed. Held by persist's
`standby/tests/handover.rs`, the successor's durable writes held past the
silence while the former primary came back and was promoted in the epoch:
before, *two primaries of epoch 2*; after, the successor follows the one
back.

## 135. Any node's certificate may follow a Storage primary and be named its successor — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* only a proven Storage node follows a primary and is named its successor (persist `standby/proven.rs`, `server/admitted.rs`; test `standby/tests/handover.rs`), in the same landing.

Found 2026-11-24 by the same review: the Storage plane admits every read
and write to a node's certificate whatever its roles
(`server/admitted.rs`), `Follow` among them, and a stopping primary names
as successor the place a follower says it holds (`standby/succession.rs`).
A node of another role following names itself, every standby defers to
it, and the cluster waits seconds for a primary as before the switchover;
the same admission hands it whole copies. Needed: `follow` admitted only
to a listed Storage node by its proven identity, its place worked out by
the primary, and `place` gone from `Follow`.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): each Storage node keeps
the leaf certificate every one listed presented as it asked it its
standing, its host checked by the TLS client (`standby::proven`); the
Storage plane admits `follow` to a Storage node's standing alone, a caller
whose leaf is one of those, each listed asked again once where none
matches; its place is that one's, worked out by the primary, and `place` is
gone from `Follow`. Held by `handover.rs`: a certificate of the same
authority and host that no Storage node listed presents is refused, *REFUSED
… it is none of the Storage nodes listed, by the certificate it proved*,
where before it was handed frames.

## 136. A stop in order that did not drain still names a successor — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* a stop in order that did not drain closes its copies and names no successor (persist `standby/copies.rs`, `succession.rs`; test `standby/tests/handover.rs`), in the same landing.

Found 2026-11-24 by the same review; not yet proven by a test: an
operation lent longer than the Storage timeout (5 s) can write after
`Stopped` is sent and be acknowledged to its node, while the former
primary keeps no positions and is copied whole on its return, so that
acknowledged write is lost. A primary hands over only where its stop
drained and synced.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): a stop whose bound an
operation outlasted closes its databases to writes, each refused under its
database's lock (`Copies::close`), and names no successor; one that drained
and synced names it as before. Not naming one alone would not have saved
the write: the former primary, keeping no positions, is copied whole on its
return. Held by `handover.rs`: an operation lent past the bound writes
after the stop and is refused, where before it was acknowledged and the
successor named.

## 137. `--readiness` takes a snapshot the previous process left for the running one's — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* `--readiness` reads the publication of the node that runs (runtime `src/running/activation/published.rs`; test `tests/running/ready.rs`).

Found 2026-11-24 by the same review, three reviewers: the runtime's
`readiness` reads the node's last publication with no start number and no
age (`running/activation/readiness.rs`). After a kill, a crash or a forced
stop the old snapshot still says Storage Fine, the deploy restarts the
next Storage node at once, and the outage open problem 92 closed comes
back.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): a start is numbered as
its process's first act, before any attempt can refuse it, and readiness
and activation take a publication only where its records were observed at
or after the start its node's start file keeps (`running::activation`,
`published`). Held by the runtime's `tests/running/ready.rs`: a
publication left before a later start numbered is not ready, *published
before its start now*; before, it was.

## 138. The Microsoft DSC deploy waits for a node before it installs its program — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* the deploy installs before it waits, a pending install marked (`NodeService.ps1`, `deploy.pending`; Ansible's `windows.yml` with `MajorUpgrade`; test `test/MsdscEnvironment.Test.ps1`).

Found 2026-11-24 by the same review: the Slice step restarts a running
node and waits for its readiness (`NodeMachine.ps1`), and it runs before
the Certificate, Key, Anchors and Package steps (`node.dsc.yaml`). A node
on a build from before `--readiness` refuses the argument and the deploy
stops before the step that would upgrade it; a node on the new build is
restarted twice. Ansible on Windows never upgrades an installed node's
package. One restart and one wait per node, after the last step that
changes what it runs.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): Microsoft DSC's Slice
and the certificate's, key's and anchors' File steps only place, leaving a
running node `restart` in `deploy.pending` beside its configuration; the
Package step's install leaves a node that ran `ready`; the Service step,
last, restarts once a node left `restart` and waits once for one this
deploy restarted, on the program the package installed. Ansible's restart
handler skips a node its package's upgrade restarted, and on Windows a
package whose own product code is not installed is installed over the one
there, the MSI's `MajorUpgrade` taking the same version again. Held by
`test/MsdscEnvironment.Test.ps1`.

## 139. A stopping primary refuses every wait while its successor is still a standby — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* a write asked while the primary drains is answered by its successor (test persist `standby/tests/handover.rs`).

Found 2026-11-24 by the same review: the primary refuses waits as its stop
begins (`standby/succession.rs`), so every Send and Work Process step's
watch rests its whole 1 s bound and writes fail through the drain, 150 to
264 ms on Hyper-V (open problem 108). The successor can hold them on its
`settled` signal from its `Kept` until it serves, the refusal naming it.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): the stopping primary
holds an operation until it handed over, then refuses it naming its
successor, and refuses the waits on its queues then, not as its stop
begins; the successor holds operations, and the standing a node asks on a
kept connection, from its `Kept` until it serves; and a node whose every
Storage node refused asks once more those that said they are standbys, so
the order it asked them in never fails it. Held by `handover.rs`: a write
asked while the primary drains is answered, where before *no Storage node
answered*.

## 140. `--readiness` asks again every 250 ms where it could be told — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* `--readiness` waits on the directory watch (runtime `readiness.rs`), and the service publishes at once (`.src/service/opened.rs`, `Told::Storage`; test persist `standby/tests/costs.rs`).

Found 2026-11-24 by the same review: `xmip-service --readiness` sleeps
between looks (`.src/service/ready.rs`), the node publishes every 250 ms,
and an idle primary sends a new follower its first frame after a 100 ms
beat: up to about 600 ms a restarted node, each look admitting and parsing
the configuration again, where the amendment says "never a sleep". A beat
at once to a new follower, a publication at once on a Storage standing
change, and the wait following the node's board.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): a primary hands a new
follower a beat at once; a Storage node tells its node each change of what
it is (`StorageNode::telling`), and `xmip-service` publishes at once
(`Told::Storage`); `--readiness --within` reads the node's file, trust and
place once, and its publication again as the operating system says the
folder it publishes in changed (`running::activation::awaited`,
`directory_watch`), not the node's board, which only a node with
`[operate]` has. Held by `standby/tests/costs.rs`: a standby following an
idle primary on is following, and its node told, within a second of a
ten-second beat, where before it was handed nothing for the beat.

## 141. A successor syncs every database again and writes three times before it serves — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* a successor writes once, durably, before it serves (test persist `standby/tests/costs.rs`).

Found 2026-11-24 by the same review: after it has synced, the successor
syncs all three databases again and makes three durable writes one after
another before serving. One sync and one durable write.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): the successor syncs
each database it wrote once and keeps its epoch in one durable write;
following no longer syncs every database again as it ends, and promotion
gives up the positions by writes not synced on their own, durable in order
with its first sync as the primary. Held by `costs.rs`: one durable write
between the stop and serving, where before four.

## 142. A node keeps one connection to each standby, so a switchover costs others a handshake — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* a node keeps as many connections to a standby as to the primary (test persist `standby/tests/costs.rs`).

Found 2026-11-24 by the same review: every thread of a node but the one
holding the kept connection opens a new one to the successor at a
switchover, a full handshake each (open problem 119).

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): a client keeps as many
connections to each following standby as it held to the primary at once,
those kept asked again and new ones opened on a thread of their own, never
the wait's. TLS session resumption stays off (ADR-0033, amendment
2026-11-10), so open problem 119 stays open. Held by `costs.rs`: three or
more kept where four threads ask the primary, where before one.

## 143. The switchover's figures are of in-memory Storage — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* its figure is of three nodes on storage, with the platform's key store and writers under load (`.src/test/measured/switchover.rs`, 4fe87824; ADR-0056); the milliseconds still left are problem 157.

Found 2026-11-24 by the same review: the 0.49 ms and 0.20 ms were measured
on in-memory engines and key store with two nodes and no load, leaving out
every fsync, every key-encryption key read and a third node's handshake;
the writer's 4.2 to 4.8 ms is the test's own retry pace, where the
runtime's callers rest a second. A figure of a deployed node is needed
before either is quoted.

Built 2026-11-24 (ADR-0056, amendment 2026-11-24): the root's timing
program measures a deployed-like switchover (`.src/test/measured/
switchover.rs`): three Storage nodes, RocksDB and SQLite on disk, the
platform's key store, certificates kept across restarts, four threads of a
node writing all along and one waiting, six stops in order. On Windows,
before the change: the successor served 25.0 ms after the stop began
(median 30.5 ms), the writers waited at most 28.1 ms (32.8 ms), and 733
writes and 180 waits were refused across the six stops; after it, in two
runs, 10.6 to 16.1 ms (14.3 to 19.1 ms), 13.3 to 18.7 ms (17.8 to 20.1 ms),
and none refused. Persist's own program measures the hand-over in memory;
its writer now asks again at once where refused and is never refused, so
its wait is no retry pace: 0.70 to 1.02 ms, where 6.34 ms before. A
technology depends on its parent, never the reverse, so the deployed-like
figure is the root's, where every engine is linked.

## 145. A send to a test computer ignores `.gitignore` — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* `Get-XmipEstateSent` sends what git tracks (`ls-files --recurse-submodules`) and leaves what `.gitignore` ignores (`check-ignore --stdin`), for `Send-XmipTestComputerEstate`.

Found 2026-11-24 by the same review: the walk skips a few folder names and
reads no `.gitignore` (`Send-XmipTestComputerEstate.ps1`,
`Get-XmipSourceFile.ps1`), so what Git ignores, `.claude/` with its local
settings among it today and `.env`, `*.db` or `logs/` where they appear, is
sent and kept there. It sends what Git would hold: tracked files and
untracked ones not ignored.

Built 2026-11-24 (ADR-0028, amendment 2026-11-24): a send lists what Git
would hold (`Get-XmipEstateSent`), every tracked file by one `git ls-files
--recurse-submodules` and every untracked one its repository's `git
check-ignore` does not exclude, asked of the repositories side by side,
and the workspace's own `Cargo.lock`, so the computer builds what this one
resolved; here 413 files are no longer sent, 282 submodules' ignored
`Cargo.lock`, the logs and build output, in 11 s where the walk alone took
2 to 9 s. A receive takes
away what is gone and the folders left empty before it unpacks, a failed
one makes the next send whole, and the folder's lock refuses a second
start and a send while a run holds the copy. `user` and `host` are refused
unless names, ssh and scp read nothing after `--` as an option, the far
lines lose their control characters, and the probe refuses a computer that
is not Linux, naming what it lacks. `test/NativeLibrary.Test.ps1` reads the
workspace's lock, where it read the submodules' ignored ones, which no
longer travel. Held by `test/TestComputer.Test.ps1`, nine of whose tests
failed on the code before.

## 146. A failed run of the internal tests names only its part — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* a failed part names its tool's failure (`Get-XmipToolFailure`, `Xmip.PartFailure`), and `Get-XmipTestResult -ComputerName` reads it from the test computer.

Found 2026-11-24 by the same review: `Core.Internal` records "Rust" or
".NET" failed with 0 passed (`Test-XmipChangeTree.ps1`), never the crate
or the test, and with `-ComputerName` the logs that say it stay on the
other computer with no cmdlet to bring them back.

Built 2026-11-24 (ADR-0028, amendment 2026-11-24): `Invoke-XmipTool` keeps
what cargo or dotnet said and reads what failed in it
(`Get-XmipToolFailure`): a crate that did not compile or warned, with the
first error and its place, each test that failed, with what it panicked
at, a file the formatter would change, a project's error and each failing
test. The parts return each as `Xmip.PartFailure`, read back to the
crate's folder; Core.Internal runs every step and part to its end and
records one failure for each, its module, test and those words, so
`Get-XmipTestResult -ComputerName` brings them back; the modules no failure
names count as passed. The part's log stays on the computer that ran it.

## 147. The internal tests run cargo once for each crate — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* one cargo command per mode over the crates named, then `check --all-targets` per crate (`Test-XmipRustChange.ps1`); whether the per-crate checks stay is the owner's.

Found 2026-11-24 by the same review: `Test-XmipRustChange.ps1` runs test,
clippy and test with every feature for each of 281 members, each call
loading the whole workspace: some 560 to 840 calls, 5 to 14 minutes before
any compiling (not measured). One call for each mode over the members
named.

Built 2026-11-24 (ADR-0028, amendment 2026-11-24): `Test-XmipRustChange`
runs one cargo for each mode over the crates named, the landing's and
Core.Internal's alike, then `cargo check --all-targets` of each crate alone,
which keeps a crate that compiles only through another's features caught; a
crate with a cargo configuration of its own is run in its folder. Measured
on the Linux test computer, Core.Internal of the transports' 89 crates:
before, 673 s on a cold build and 86 s warm; after, 549 s on the first
build with the crates' features unified and 81 s warm, of which the 89
checks alone take some 29 s (52 s without them). One cargo costs about
0.3 s there, so the 5 to 14 minutes were not; the checks are the owner's
to keep or drop.

## 148. The System Tests' retired name is left in 81 tracked files of the submodules — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* `test/Terminology.Test.ps1` reads the submodules too (`--recurse-submodules`); MAUI's package name is the one exception.

Found 2026-11-24 by the same review: the rename to the System Tests did
not reach the transports' and operation's submodules, mostly their
rustdoc and READMEs and once a metadata value of a test's Message source
that still names the rig by its retired name. The terminology test reads
only the root's `doc/`.

Built 2026-11-24 (ADR-0028, amendment 2026-11-24): the prose of 79 files in
the capability and operation submodules says the System Tests, or the
Systems Tests where it spoke of machines of their own, and the fixtures the
rig's own words: the EDI interchanges `SYSTEM-TEST`, the archive metadata
and an MSSQL login's application `system-test`, their assertions with
them. `test/Terminology.Test.ps1` reads every file the estate and its
submodules track (`git grep --recurse-submodules`), ADR-0028's ruling and
MAUI's own package name excepted.

## 154. The template's `Xmip.Module` version is written by hand apart from the package's — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* one version, `XmipPackageVersion` (`abi/dotnet/Directory.Build.props`), written into the template as `XMIP_MODULE_VERSION` (`Xmip.Templates.csproj`) and held by `test/DeveloperPackage.Test.ps1`.

Found 2026-11-24 the same day: the template names `Xmip.Module` 0.1.0 in
another repository than `Xmip.Module.csproj`, and nothing holds the two
equal.

Built 2026-11-24: `Xmip.Templates` moved beside `Xmip.Module` in
xmip-core-abi (`dotnet/Xmip.Templates`), both packages taking one version,
`XmipPackageVersion` in `dotnet/Directory.Build.props`, and the template's
module naming `Xmip.Module` at `XMIP_MODULE_VERSION`, which the pack writes
as that version; `test/DeveloperPackage.Test.ps1` holds it (ADR-0075; the
owner, 2026-11-24: *Ok*).

## 204. Operate's remote build test needs a build made by hand first — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* a run builds the Desktop's remote library before its .NET part (`Build-XmipLandingLibrary.ps1`, `Get-XmipRemoteBuildRead`, 13f30383), and `RemoteBuildTest` says in words where it is absent.

Found 2026-11-25 with 192: `RemoteBuildTest` needs operate's remote native
library built first, `cargo build --lib -p xmip-core-operate
--no-default-features --features remote`, which no test run makes. Needed:
the run builds it, or the test says in words that it is absent.

## 214. A serial test fails under load — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* serial 1c1b9f1, in 1269b455: the cause is named (`shared_port.rs`) and the test waits for an event (`Bench::found_silent`), not longer.

Found 2026-11-26 giving serial its declaration:
`two_receives_waiting_on_one_port_each_read_a_frame` failed once at "then
the other" while the machine built other crates, and passed five reruns.
The code under it did not change. Under the millisecond rule a late frame
is a defect to find, not a wait to lengthen. Needed: what holds the second
receive past its frame.

It failed once more on 2026-11-28, in the full `cargo test --workspace` run of
the merged round, and passed alone and with its crate (25 of 25).

## 17. How does work reach another node? — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* work reaches another node
through Xmip Storage over the wire
(`module/platform/persist/.src/storage/client.rs`); a claim a node no longer
renews lapses and another node takes the work up under a larger fence
(`.src/storage/claim.rs`; `module/platform/runtime/tests/ledger/send_killed.rs`
and `fenced.rs`); and embedded Storage nodes run as a primary and its standbys
(`.src/storage/standby/`). The database server behind Xmip Storage, the one
part not built, is open problem 33's, the assembled service's authentication
and credentials.

**Answered 2026-10-01.** The owner, validated part by part with the
assistant: *There is nothing local about either RocksDB or SQLite, they are
cluster services running on one or more nodes*, and *All DB records have to
be central and clusterable, if one node fails another one should be able to
pick up*. The work store, renamed the Ledger, belongs to the cluster: every
node reaches it through Xmip Storage, the nodes declaring the Storage role,
round robin, and behind them is a database server IT runs (option A, chosen)
or, on a single machine, an embedded Storage node; work moves by a
time-limited claim in that database (`runtime-model.md` section 3,
`deployment-model.md` sections 7 and 9). Of the options below it is nearest
B — a shared write path — with the difference that no node writes the
database directly, only Xmip Storage's operations do. The database server's
failover and the balancing of incoming traffic are IT's. Built since: a
node's work reaching another node through Xmip Storage over the wire in the
assembled service, a Message a receiving node published sent by a sending node, and
embedded Storage nodes as a primary and its standbys (2026-10-22; problems
45 and 46); the database server is not. The question as it
stood before the ruling:

The work store was per node and written only by its owner, which was meant to
remove the shared write path BizTalk's MessageBox never escaped. The cost was
that a Message in node A's store was node A's work, and nothing moved it.

That is fine for an estate where each node owns its own Receive Locations. It is
not fine when a Receive node should hand processing to an Executing node, which
`deployment-model.md` node capabilities explicitly anticipate.

| option | effect |
|---|---|
| **A. Nodes hand off over the Xmip node-to-node protocol** | explicit, auditable, and the Journey records the hop. Needs that protocol to exist — see problem 18 |
| **B. Receive nodes write directly into the target node's store** | fewest moving parts, and it reintroduces the shared write path this design exists to avoid |
| **C. Work stays where it lands; placement decides at receive time** | no movement at all. Requires the receive-side configuration to know the whole topology, and a saturated node cannot shed load |

**Lean: A.** B is the BizTalk shape wearing a different name. C is defensible
for edge estates where the device that receives is the device that processes,
and it is probably right for the purpose-compiled runtime — but it cannot be the
only answer for a server cluster.

2026-09-26: ADR-0067 gives a node one address with operate, sync and alive as
listeners on it; option A's protocol is the sync listener.

2026-09-19: the System Tests hand work R -> P -> S between node processes through
per-node inboxes in the cluster's shared directory, each hop recorded. This is
option A rehearsed in the rig only; it rules nothing for the runtime, which stays
the owner's to decide.

## 23. Recovery is decided but undemonstrated, and unbuilt below the contracts — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* the backends exist,
`module/platform/persist/rocksdb` and `module/platform/persist/sqlite`, and
recovery is shown by kills: a receive killed before its Publication leaves
nothing, and every Message acknowledged before a kill is there after it
(`module/platform/runtime/tests/ledger/killed.rs`); a send killed at each of
its steps is taken up by another node once its claim lapses (`send_killed.rs`,
`fenced.rs`); a node killed mid-process starts again and finishes its Instance
from the Ledger (`work_process.rs`); and a Storage node killed hard keeps every
write it acknowledged and every hand-on whole or not at all (the root's
`.src/test/storage/kill.rs`). What a kill does not prove, a machine losing
power, the test says in its own words; a device mount that vanishes mid-claim
is not shown.

A power cut during a System Tests run on 2026-09-06 asked the plain question: what
survives a shutdown, a network drop, or an attached device going away. The model
is decided and recorded; almost none of it is built, and nothing demonstrates it.

**Decided (recorded, coherent).** *Durability precedes execution*
(`runtime-model.md`): nothing runs on arrival, every Stream, Message and Journey
is written to the Ledger, synced, before anything acts on it, so an accepted
Message cannot be lost to a crash: a write counts only once the database
behind Xmip Storage has it durably (2026-10-01). A Message not yet delivered resumes from its last
checkpoint, position and Message generation together (ADR-0013). Exactly-once is
internal — one runtime owns a unit of work by the durable claim (ADR-0024),
checkpoints bound reprocessing — so delivery is at-least-once and edge effects
must be idempotent (`DeduplicationRecord`). A dropped connection is a transport
error over already-durable state, retried under `resilience`. An inbound claim is
an atomic rename, so a schedule finds an artifact claimed-or-gone and moves on.

**Built (thin).** `xmip-core-persist` is types and a trait only —
`DurableRecordIdentity`, `DurableExecutionCheckpoint`, `DurableJourneyState`,
`RecoveryLease`, `DeduplicationRecord`, the `RuntimeStore` trait — with **no
backend implementing it**. `schedule` was a stub — unmounted 2026-09-19, the
repository kept on GitHub, and mounted again on 2026-11-13 with the
runtime's receive rest and retry due times, its first code (ADR-0058,
amendments of both days); `resilience` is types. So
recovery is not executable today: the contracts exist, the durable store behind
them does not.

**Open (recorded as open).** Cross-node Journey recovery is left open by ADR-0024
— a Journey mid-flight in node A's store is node A's work, and moving it to node B
when A dies ("work does not move by itself", Problem 17) is undesigned.
*Decided 2026-10-01, not built:* the Ledger is the cluster's, and a dead node's
time-limited claims lapse so another node resumes (ADR-0024, amendment
2026-10-01); a kill test at each step and the failover tests are the proofs
owed (`runtime-model.md` section 3). A device
mount that vanishes after a claim-rename but before completion is the same gap in
the attached-device case. Single-node restart recovers; failover does not.

**Undemonstrated.** The System Tests are a harness — in-memory scenario state,
temp dirs rebuilt each run — so a power cut just re-rolls them and they prove
nothing about recovery. A **blackout** scenario (kill a node mid-Journey,
restart, assert resume from checkpoint with no loss and no double-effect) is the
missing proof, and it only becomes real once a `RuntimeStore` backend exists.

| option | effect |
|---|---|
| **A. Build a minimal file-backed `RuntimeStore`, then the blackout scenario** | makes recovery executable and demonstrable at the smallest cost; the file backend is also the on-device default |
| **B. Blackout scenario against an in-memory store first** | proves the resume *logic* now, but not durability across a real process death — the thing the power cut actually tested |
| **C. Leave until the runtime queue reaches persistence** | honest sequencing, but recovery stays prose until then |

**Lean: A**, small and it unblocks the demonstration.

**Disaster & Recovery is a separate, later concern** — this problem is *runtime*
recovery (a node coming back to its own durable state). D&R is *host* recovery:
standing a node's operating system, dependencies and configuration back up on
new hardware, to be done with **DSC and Ansible** as the provisioning surface,
not by anything inside the runtime. Parked deliberately; recorded here so the two
are not conflated when D&R is taken up.

Filed 2026-09-06, prompted by a power cut mid-test.

## 29. Xmip stores nothing, encrypts nothing at rest, and has no home for keys — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* every step is built: the
key home, `module/core/capability/secret` with `dpapi`, `file` and `keychain`;
persist's encryption layer (`module/platform/persist/.src/encrypted_store.rs`);
the RocksDB and SQLite engines (`persist/rocksdb`, `persist/sqlite`); and the
.NET programs' TLS through `xmip-core-library-tls`, the web host's browser
connections over `xmip_listener_open_v1` and the remote surfaces over
`xmip_remote_open_v1`
(`module/core/operation/operate/src/ffi/secure_listener.rs`, `remote.rs`;
`Xmip.Surface.Relay/SecureConnection.cs`). Left as technologies reserved:
`pkcs11`, `vault`, `azure-key-vault` and `aws-kms`; `keychain` is built and not
run on macOS. A record that fails its tag reaches the node as
`PersistError::Refused` (`.src/storage/client/expected.rs`); an audit of it
there, step 2's caller, was not found: recorded as problem 281.

The owner, 2026-09-25, chose RocksDB for the runtime store and SQLite for
management (ADR-0015, amendment) and required Xmip's own traffic and storage
encrypted (ADR-0063). Since 2026-08-20 `xmip-core-persist` has held the types
and no engine.

| step | what |
|---|---|
| 1 | the key home, **decided 2026-09-25** (ADR-0063 clause 4): `xmip-core-secret`, a new capability, created and declared; the platform key store its first technology per platform (DPAPI/CNG, the kernel keyring or a service-only file, the keychain), PKCS#11 and vaults after. **Built 2026-09-25:** `KeyStore`, `DataKey` (the one AES-256-GCM, HKDF and HMAC), `dpapi` tested on Windows, `file` on AlmaLinux, `keychain` built and not run on macOS; `pkcs11`, `vault`, `azure-key-vault`, `aws-kms` reserved; `keyring` reserved, because the kernel keyring forgets a key at a restart — the owner decides what it is for |
| 2 | `persist` gains its encryption layer: AES-256-GCM per record, lookup keys by keyed hash, a record that fails its tag audited as a failure. **Built 2026-09-25:** `EncryptedStore` over the `Engine` trait, and a `RuntimeStore`; a failed tag is `PersistError::Refused` with scope and reason, audited by the caller — wiring that caller to `xmip-core-audit` is open |
| 3 | `persist-rocksdb`, a technology under `persist`, the runtime store; the C++ toolchain and libclang in `prerequisite.toml`; built and tested on the AlmaLinux guest. **Built 2026-09-25**, Windows and AlmaLinux |
| 4 | `persist-sqlite`, the management store. **Built 2026-09-25**, Windows and AlmaLinux |
| 5 | the web host and the remote surfaces over TLS; the node-to-node protocol (problems 17, 18) mutual TLS from its first line. **Web host and remote surfaces built 2026-09-25:** `SecureSurface` in `Xmip.Surface` (PEM certificate, key and anchors; HTTPS always, plain HTTP on loopback only), `SurfaceBinding` in `Xmip.Surface.Relay` (plain HTTP beyond loopback refused before listening, the loopback binding logged and audited, a client certificate checked and required at the hub), `RemoteOperator` presenting and checking; `Start-XmipOperationWeb -Certificate -PrivateKey -TrustAnchor`; proved over mutual TLS on a loopback port, wrong certificates refused. The TLS is the platform's through Kestrel, not `xmip-core-library-tls`; the node-to-node protocol is open |
| 6 | the .NET programs' TLS through `xmip-core-library-tls`, not the platform's (the owner, 2026-09-26; ADR-0063, amendment): the web host's and the remote surface's connections terminate in the Rust library — through the runtime's library as a stream the .NET side reads and writes, or a Rust front in the web host's process — so the hybrid exchange holds on every Xmip connection |

## 34. The failure backlog lives in the node's memory — **Resolved**

*Resolved 2026-12-03, found by the register's audit:* the failed Messages are
indexed in the Ledger beside their queue
(`module/platform/persist/.src/storage/failed.rs`), the node keeps the count
and the oldest `[tuning] failed_window`
(`module/platform/runtime/src/send_step/figures.rs`, `FAILED_WINDOW`), and
`xmip_failed_messages_v1` pages the rest from the index. What it left, a
publication's list paging by the place in the queue where a node's own pages by
the place in the index, is said in words on every surface.

Found by the outside review of 2026-10-08. The send step keeps every
Journey that failed waiting in a queue it sends, with its reason
(`send_step::figures`), so a Port's failed count and its oldest hundred
can be published; admission bounds what is in flight, not this. Repaired the
same day: a Journey read Failed again is found by its Journey at once, not
by looking through all of them, and a whole read of a queue forgets every
place passed over that has left it. What remained: memory still grew with
the number of failed Messages kept. Needed: the count, and an index of
the failed Journeys of each queue, kept by Xmip Storage in the Ledger and
read from it, with the node keeping a bounded window of the oldest.

Repaired 2026-10-16. The hand-on that writes a Journey Failed names its
queue and why (`HandOn::failed`), and Xmip Storage enters it at the end of
that queue's index of failed Messages — the `failed_message` and
`failed_message_places` tables, numbered as every queue is — and marks its
place in the queue failed (`held.failed`), in that one write; an operator's
Retry or Dismiss takes it out in its own (`HandOn::cleared`). How many wait
is one read of the index's places (`XmipStorage::read_failed`). The node
keeps per Send Port that count and the oldest `[tuning] failed_window` (a
hundred by default), read again only where the index's places moved, and
publishes them; `xmip_failed_messages_v1` pages the rest from the index,
each page one read, its `next` a place in the index. A scan passes over a
place marked failed without reading its Journey, except where it blocks a
Sequential Port's sequence (`runtime-model.md` section 10, corrected
2026-10-16; `tests/ledger/send_bounded.rs`). What remains: a Journey
written Failed before this change, or by a writer that does not name its
queue, is in no index — before the first release nothing migrates it; and
a publication's list (`SnapshotOperator`,
`PublicationReading.FailedMessagesWithin`) still pages by the place in the
Send Port's queue while a node's own list pages by the place in the index:
a publication carries no index places. Said so precisely, the same day, in
`IOperatorSurface.FailedMessages`, `xmip message --offset` and
`Get-XmipScope -Offset`; making the two one would mean publishing each
Journey's place in the index.

## 99. A chunk's size line ends at a bare LF, and its extension is passed over unread — **Resolved**

*Resolved 2026-12-05:* a chunk's size line is read by RFC 9112 section 7.1's grammar (`net::http::chunk::size`): ended at its CRLF alone (`net::read::crlf_line`), a bare LF or the connection's end refused; the size its hexadecimal digits with nothing before them; each extension after a `;` a token, with `=` and a token or a quoted string after it or none, and the whitespace the grammar allows around both. Anything else, a bare CR in an extension among it, is refused as the peer's failure, which a server answers `400` (`http::refuse`). Refused, never repaired, as problem 97's framing is; whether to refuse both was open, and refusing both is the assistant's, 2026-12-05, for the owner to strike. Held by `net`'s tests: a size line two readers can end apart — a bare LF, after a size and after an extension, a bare CR in an extension, an unclosed quoted string, a space before the size — refused in a request, a last chunk ended at a bare LF refused, a quoted string holding a `;` read past (`http/body.rs`, `http/chunk.rs`), and a CRLF line ended nowhere else (`read.rs`).

Found 2026-11-22 by the round's workers, building problem 97: the shared
HTTP reader reads a chunked body's size line as any line, ended at a bare
LF (`net::read::line`), and passes over the chunk extension after its `;`
unread, a bare CR in it included (`net::http::body::unchunk`). RFC 9112
section 7.1 ends the size line at CRLF and gives the extension a grammar,
and a stricter reader in front of Xmip ends the line elsewhere: a place two
readers can still frame a body apart now that problem 97 is built. Whether
to refuse both, as such readers do, is open.

## 173. `--listening` reports a UDP Location's port as TCP — **Resolved**

*Resolved 2026-12-05:* each technology says what its Receive Location listens over (`Transport::listens_over`, `transport::Carrier`), TCP unless it says otherwise: UDP, DDS, CoAP, SNMP, BACnet/IP, DHCP, KNX, mDNS, LoRaWAN and SSDP say UDP, and DNS and syslog the carrier their settings chose. `xmip-service --listening` prints `<port>/tcp` or `<port>/udp`, once for each port and protocol, so a TCP and a UDP Location on one port are two lines, and the System Tests' container reader keeps the `/udp` lines and publishes them over UDP (ADR-0015 and ADR-0028, amendments 2026-12-05). Held by the root's `listening.rs` tests (a UDP Location said over UDP beside a TCP one on its port) and `test/SystemTestContainer.Test.ps1` (each port published over TCP or UDP, each once). Found beside it and open: 296.

Found 2026-11-24 the same day, older than it: noted in `listening.rs` and
wider now that DDS, DNS, KNX, SNMP, syslog and UDP are linked, so an
environment opens TCP where they listen on UDP.

Wider 2026-11-25: BACnet/IP, CoAP, DHCP, mDNS and SSDP are linked and listen on UDP too.

Wider 2026-11-28, from an outside review checked against the code:
`listening.rs` also keeps one entry per port number, so a TCP and a UDP
Location on the same port become one, and the System Test's container
reader (`Xmip/New-XmipSystemTestContainer.ps1`) keeps only `/tcp` lines.
The DSC and Ansible templates already read `/udp`.

## 262. An SFTP Location does not follow the directory its address names — **Resolved**

*Resolved 2026-12-05:* an SFTP Location works in the directory its address names, a path from where its login lands (`SftpTransport::directory`): a receive lists it, claims and reads in it, and its arrivals' origins name it, `sftp://host:22/in/order.edi`; a send to its own server puts its file there, as FTP changes to its own, and a folder a target names is a path from it. SFTP has no current directory, so the session joins each name a request carries to it (`Sftp::at`, `subsystem::joined`). Xmip's own far end lists the files directly in the folder a listing opens, each by its name there (ADR-0024, amendment 2026-12-05). Held by SFTP's tests: a Location over `in` takes `in/a.edi` alone, neither the login's own `a.edi` nor `in/old/a.edi`, its origin naming `in`, and puts what it sends, by name and by its server's address, under `in`; and the far end's listing of a folder.

Found 2026-12-02 resolving 172: an SFTP Location's address names a
directory, `sftp://user@host:22/dir`, which its declaration calls where a
Receive Location takes files from and a Send Location puts them, but only
the address's authority is read (`SftpTransport::authority`): a receive
lists `.` and a send opens its name where the login lands
(`sftp/src/subsystem.rs`, `Sftp::list` and `Sftp::put`). The README says
so; nothing else does. Needed: the directory followed on both sides, as
FTP changes to its own (`CWD`), and a test with a directory under the
login's.

## 276. An SFTP or FTP send writes straight to its target name — **Resolved**

*Resolved 2026-12-05 by option A:* an SFTP or FTP send writes its file beside its target under the name no receive takes, `<name>.xmip-sending.<node location, percent-encoded>~<start>.<count>.<nanoseconds>`, and renames it over the target once whole and kept in the Ledger, as the file transport does. The sequence is written once in the transport capability (`transport::claim::Claimant::place`), each technology saying its steps (`claim::Placing`), and the file transport's own is deleted. SFTP opens the file with `EXCL` and renames by OpenSSH's `posix-rename@openssh.com` where the server offers it, else by `RENAME`; FTP stores it and renames by `RNFR` and `RNTO`; a rename refused onto a target lying there removes the target and renames again, a moment with no file under its name. A failed send removes what it wrote, an FTP store reading its completion either way so the control connection stays in step. Both say `holds_back`, so the runtime overlaps their sends with the Ledger's sync. Xmip's far ends hand a sent file up as it is renamed into place, never under the name it was written as: SFTP's tells its owner, FTP's session reports it stored (ADR-0024, amendment 2026-12-05). Held by the capability's test (a send placed whole or not at all, a failure at each step leaving the target), the file transport's, SFTP's (renamed into place over either rename, a file lying there replaced, a short body leaving the target and nothing beside it) and FTP's (the same, the target deleted where the server refuses the rename). Found beside it and open: 293, a file a send could not remove; 294, option B; and 297, SMB's and NFS's sends, which it left unchecked.

Found 2026-12-03 marking the register for GA, and checked in the code. An
SFTP Send Location opens the name it writes and writes the body into it as
it is read (`transport/sftp/src/lib.rs`, `send_from`, `client::put`); an FTP
one `STOR`s it under that name (`transport/ftp/src/lib.rs`, `send_from`,
`client::store`). Since 0d6eaaf7 both name what they write through
`transport::file_name::Naming`: the name the Message was received under, or
the Location's pattern. A Party's poller at the far end can list and take
the file while it grows, and a send that fails midway leaves a part under
the real name. An Xmip receive cannot take it early: it takes a file only
once its stamp is unchanged since the last listing, and still so once its
turn is held (`transport::claim::Claiming::take`), ADR-0024 clause 5's second
way. The file Send Location
does not: it writes beside its target, renames into place once whole and
says so (`Transport::holds_back`, `file/src/lib.rs`), so the runtime also
overlaps its send with the Ledger's sync. ADR-0024 clause 5 already asks it
of a producer: *a producer writes to a temporary name and renames, or a
Location waits for a listing to stop changing*. SMB, NFS and WebDAV sends
were not checked here.

What a temporary name and a rename need:

- **a name no receive takes**: beside the target under a mark the file
  family's receives pass over, as they pass over a claimed name
  (`transport::claim`, `.xmip-claim.`), or in a folder the Location names;
- **the rename**: SFTP's `RENAME`, which version 3 refuses onto a name that
  exists (draft-ietf-secsh-filexfer-02, section 6.5, as `sftp/src/site.rs`
  says), so a target already there is removed first, a moment with no file,
  or replaced at once where the server offers OpenSSH's
  `posix-rename@openssh.com`; FTP's `RNFR` and `RNTO`, whose result onto a
  name that exists each server decides;
- **a part a failed send left** removed by the send, or by the next one to
  that name;
- **`holds_back`** said by both, so the runtime overlaps their sends with the
  sync as it does the file's.

| option | effect |
|---|---|
| **A. A temporary name beside the target, renamed once whole** | no new setting; Xmip's receives pass over the mark, and a Party's poller must be told to by its own mask |
| **B. A temporary folder the Location names, renamed across** | a Party's poller sees nothing until it is whole; the folder must be on the target's file system, one setting more |
| **C. Leave it; a reader waits for a listing to stop changing** | ADR-0024 clause 5's other way, put on every Party; a failed send still leaves a part |

**Lean: A by default, B where a Location names a folder.** A is what the
file Send Location does already; B serves a Party whose poller cannot be
told to pass a name over.

## 287. The HTTP writer takes a CR or LF inside a header — **Resolved**

*Resolved 2026-12-05:* the head's writer refuses, in words and before it writes anything, a field name that is not a token and a value holding a CR, an LF or a NUL (`net::head::write_fields`), by the one check the reader holds a field to (`net::head::field`). HTTP's writer refuses a first line holding one too, so a request, an answer and their trailers, signed or not, and SSDP's messages are written whole or not at all; the refusal is permanent, since saying it again writes the same. Held by `net`'s tests (CR, LF and NUL each in a value, CRLF and a space in a name and an empty name refused and nothing written; a request's header, an answer's trailer and a request line refused with nothing written) and SSDP's (a `LOCATION` that would end its line refused). Found beside it and open: 295, HTTP/2's fields.

Found 2026-12-04 by the round that moved the sign-in mechanisms.
`net::head::write_fields` (`library/net/src/head.rs`) writes each name and
value as handed, and every HTTP request and answer Xmip writes passes
through it (`http/message.rs`, `framed`). The reader refuses a bare CR in a
field already (`http/body.rs`), the writer does not: a value from a
Message's context, a configured header or a secret holding CR, LF or NUL
writes a header of its own. RFC 9110 section 5.5 allows none of the three in
a field value. Needed: the writer refuses such a name or value in words, in
the one place headers are written, with a test for each of the three.

## 289. A runtime test of Messages held whole fails by timing — **Resolved**

*Resolved 2026-12-05:* the order is the runtime's to promise, and it is held.
A receive's ordered arrivals told their far ends in turn, but each sent its
Location's settling, what `Receiving::serve` hands `each`, only once its
turn had passed (`receiving/telling.rs`), so on a loaded machine the second
arrival's settling could come first: the far ends were told in order, the
test's `told` held that, and the Location heard the refused one before the
routed one. Both are now told in the arrival's turn, and `each` hears a
receive's ordered arrivals in the order their far ends were told. The test
is unchanged.

Found 2026-12-04, Core.Internal on the Linux test computer, in a round that
changed no code in the runtime: `tests/ledger/held_whole.rs`, the tests that a
Message over the ceiling is refused before its sender is told
(`…_is_refused_before_it_is_told`), read the over-ceiling Message's record
before the one at the ceiling, and failed; run alone, the module passed.
The test assumes the order two arrivals are recorded in. Needed: the test
waits for what it asserts, or the order is the runtime's to promise and is
held.
