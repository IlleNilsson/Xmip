# ADR-0076: Capacity is explained and requested, never taken

- Status: Accepted
- Date: 2026-12-03
- Related: ADR-0041 (health is a mood; amendment 2026-12-03, a member that
  does not answer is Done), ADR-0029 (observation has history), ADR-0056
  (a node declares what it can do; placement), ADR-0058 (diagnosis lives in
  `xmip-core-diagnose`), ADR-0065 (Events are subscribed from any
  language), ADR-0018 (the bulkhead; `[tuning]`; amendment 2026-12-03,
  what a node bounds says its pressure), ADR-0031 (amendment 2026-12-03,
  pressure: the two `[tuning]` keys), ADR-0017 (exclusiveness),
  ADR-0022 (identity separation in placement), ADR-0034 (provisioning is
  certificates'), open problem 238 (diagnosis and migration have no code)

## In brief

- Theme: Operating Xmip
- Subject: What Xmip does when a node runs short of what its load needs
- Name: Capacity is explained and requested, never taken
- Order: 24
- Concepts: capacity; pressure; sustained pressure; capacity advice; capacity request; whether capacity helps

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

## Context

The owner, 2026-12-03: *Xmip should actively identify when it needs more
nodes or resources and request them. Where authorized provisioning is
available, it should issue a capacity request through that interface.
Otherwise, it should produce an actionable capacity report*, explaining
the bottleneck and evidence of sustained pressure, the node roles,
capabilities or resources required, the expected benefit and placement
constraints, and *whether adding capacity would actually help, rather than
hide a fault or an unavailable dependency. "Stressed" and "Exhausted"
should lead to an explanation and a proposed response. Provisioning
remains under the organization's control.*

What the estate had that day, read before this was drafted:

- **The moods say it already.** ADR-0041: Stressed is *strained — change
  the load*, Exhausted *spent — replace the hardware*. Nothing in the
  runtime said either from load. Stressed meant a refused candidate, a save
  unlike its peers' or a certificate due; Exhausted meant only a member
  that did not answer, which ADR-0041 has as Done (corrected the same day,
  its amendment of 2026-12-03).
- **Counts, not pressure.** A node publishes Streams, Journeys, Messages,
  Failed and Retrying per Location, and rates from one window. Nothing
  publishes a pool at its most, a wait for admission, the oldest waiting
  Message's age, a budget held against its ceiling, the Ledger's sync time
  or the room left in storage. runtime-model.md: *Backpressure is the
  normal state, not an incident. Alerting on queue depth alone reports
  weather.*
- **History exists** (ADR-0029): a bounded series per scope, the one place
  "sustained" can be read from.
- **Advice exists and is shown nowhere.** `observe::advice` has one shape —
  a scope, a sentence, the figures it was read from — and two subjects: a
  step past its millisecond, a Receive Location carrying one Stream at a
  time. Nothing outside observe calls it.
- **Placement names what is missing, once, at configuration.** ADR-0056
  refuses a requirement no node satisfies, both sides named. Nothing says
  it while the cluster runs.
- **Events carry what Xmip did** (ADR-0065): one model, delivered in
  process and over Xmip's own HTTP, Kafka and AMQP to a Party that proved
  who it is, authorized for what it sees, every delivery audited.
- **Diagnosis has a home and no code** (ADR-0058): `xmip-core-diagnose`,
  *explaining why a running node, Journey or endpoint is in the state it
  is*.
- **"Provision" is taken.** In Xmip it means obtaining a certificate
  (ADR-0034, `xmip-core-provision`). This record says *capacity request*.

## Decision

### 1. Pressure is measured on what a node bounds

A node publishes, beside its counts, the pressure on each resource it
already bounds: each pool's threads against its most and the work waiting
for one (`runtime::pool`), the time a step waited for room — receive, send
and Work Process admission — the large lane's, each byte budget held
against its ceiling (`runtime::budget`), the age of the oldest Message
waiting at each stage, the Ledger's sync time, and the room left where
Xmip Storage keeps its files. Each is a figure of `observe`, named once,
exported as every figure is (OTLP, Prometheus) and kept in history.

### 2. Stressed and Exhausted are said from sustained pressure

A resource is **Working** while it keeps up, whatever its queue holds.
It is **Stressed** when, across the history window, arrivals outrun
completions and the oldest wait grows — sustained pressure, not depth. It
is **Exhausted** when it is Stressed and at its most: no thread, budget or
room left for it to grow into on this node. Severity shades each by how
far it is gone. The window and the limits are `[tuning]` keys with
defaults, set per cluster and per node like every hardware assumption.
Nothing that is a fault is said in either mood (ADR-0041, amendment
2026-12-03).

**The defaults**, decided 2026-12-03 on the owner's *For the rest do as
you recommend*:

- **The window is a minute** (`[tuning] pressure_window`, above nothing
  and at most an hour; `observe::pressure::WINDOW`). Long enough that a
  burst a queue absorbs, as it is there to, clears within it and is never
  called strain; short enough that strain is said within the minute an operator
  first looks, the span a load average is first read over.
- **At its most is ninety percent of its most** (`[tuning]
  exhausted_share`, 1 to 100; `observe::pressure::EXHAUSTED_SHARE`). With
  under a tenth left a resource cannot take in the burst that strained
  it: a pool grows a thread at a time, and a byte budget's waiting charge
  is often larger than what is left, so a share below the whole reads
  both.
- **Severity**: Working and Stressed by the share of its most a resource
  holds, Exhausted by the work waiting against its most, each 0 to 100.

### 3. Whether capacity helps is decided first

Before it proposes capacity, diagnosis looks at what the waiting work waits
on, and says capacity does not help, and what would, where it waits on:

- a far end — a Send Port retrying — or a dependency that is Done:
  Storage, a certificate, a secret, a member that does not answer;
- a step over its millisecond (`step_cost`'s advice): a faster step;
- work held in sequence — a Receive Location carrying one Stream at a
  time, a Correlation's key, an exclusive Location (ADR-0017): where the
  configuration may spread it, how; where order is the point, that more
  nodes will not carry it faster.

Only pressure on a resource the cluster can add to is answered with
capacity.

### 4. The capacity advice says what, why, and what it would bring

Diagnosis is `xmip-core-diagnose`'s first code, and observe's advice moves
there with its two subjects (answering open problem 238's first
question). For each Stressed or Exhausted leaf, the node holding the
monitoring role reads the cluster's gathered view and its history once,
and says:

- **the bottleneck**, by scope, and the figures that show it sustained,
  over the window it was read in;
- **what would relieve it**, in placement's terms (ADR-0056): a node with
  these roles and capabilities, or more of a resource — hardware threads,
  memory, storage — on a named node;
- **the benefit to expect**, from the measured rates: what the added node
  or resource would carry, and where the work cannot spread to it;
- **the constraints** placement would hold it to: a sequence, a
  Correlation's key, an exclusive Location, the Storage primary and its
  standbys, identity separation (ADR-0022);
- **whether capacity helps**, clause 3's answer, with the cause where it
  does not.

Evidence carries figures and scopes, never a Message's content.

### 5. Every surface shows it

The advice reaches the C ABI first, then the CLI, PowerShell and the GUI
(Desktop and Mobile), each drilling from a mood's evidence to the advice
behind it, every item carrying its meaning as its tooltip.

### 6. A capacity request is an Event an authorized Party subscribes to

Where capacity helps, the advice is published as a **capacity request**, an
Event of `xmip-core-event` (ADR-0065): opened once per bottleneck while it
lasts, carrying the advice, and closed when the pressure ends. The
organization's own automation — its DSC or Ansible run, its service desk —
subscribes as a Party that proved who it is and is authorized for capacity
Events; every delivery is audited. That subscription is the authorization:
where nothing subscribes, the advice stands on the surfaces alone. Xmip
never starts a node, a machine or a container, and never calls a
platform's interface to add one. A node the organization adds joins as
every node does, through the cluster file and its signed slice.

## Consequences

- The runtime gains pressure figures and moods from them; `observe` names
  the figures; `xmip-core-diagnose` gains its first code and observe's
  advice; `xmip-core-event` gains the capacity request; the C ABI, CLI,
  PowerShell and GUI show the advice; `[tuning]` gains the window and the
  limits.
- terminology.md gains *pressure*, *capacity advice* and *capacity
  request* when this record is accepted.
- What a mood means does not change; what makes a node say it does.

## Not decided

- Whether a node reads the memory its machine has left, beside the bytes
  its budgets bound, and whether a tiny device measures room at all. The
  room left where Xmip Storage keeps its files is read on Windows and
  Unix and absent elsewhere (Built).
- The capacity request's fields in the Event wire form.
- The form of the advice on each surface, to be shown to the owner before
  it is built.

## Built

2026-12-03, before this record is accepted: a member that does not answer
is Done (ADR-0041, amendment 2026-12-03), so clause 2's moods are free of
faults.

2026-12-03, accepted: **clauses 1 and 2 are built**; clauses 3 to 6 are
not, and land in their order.

- **The figures** are ten kinds of `observe::Counted`, each a level
  (`Kind::Gauge`) of `observe::FIGURES`, exported by OTLP and Prometheus
  as every figure is and kept in history: `threads` and `threads_most`,
  `places` and `places_most`, `held_bytes` and `held_bytes_most`,
  `waiting`, `waited_ms` (the oldest wait), `sync_us` (the Ledger's sync
  time of the last Messages sent, fastest of five, `outcome::Measured`)
  and `room_bytes`. Each figure's description is its meaning on every
  surface (`Figure::of`). Summed beneath a scope, a time is the longest
  and room the least (`Counted::rollup`).
- **Where the runtime reads them** (`runtime::pressure`): each pool's
  threads at work and the work queued for one, with when the oldest was
  handed over, and a Receive Location's own wait for a thread
  (`pool::Pool`, `receiving`); each byte budget and each lane's carries,
  with when each wait for room began (`budget::Budget`); the Send pool's
  places in each lane and the Work pool's turns, with the oldest Message
  found with no place, read from when Xmip Storage held it or its retry
  fell due (`send_step::admission`, `work_step::admission`). A pool or a
  budget writes atomics under the lock it takes anyway and the publisher
  reads them without one; the places are read once a publication, under
  the lock their figures are read under. The room is the operating
  system's word for the node's data directory's `storage` folder
  (`statvfs`, `GetDiskFreeSpaceExW`), absent where the node keeps none.
- **Where they are published**: `<node>/pressure/<resource>`, each with
  its four figures and its mood — `receive-pool/<Location>`,
  `send-pool`, `work-pool`, `send-admission/<lane>`, `work-admission`,
  `carries/<lane>`, `received-bytes/<lane>`, `sent-bytes/<lane>` — a
  lane's only where a Location takes it; `sync_us` and `room_bytes` at
  `<node>/storage`, with no mood of their own.
- **The moods** (`observe::pressure::sustained`): Fine while nothing waits
  for room; Working while work waits and the resource keeps up; Stressed
  where, across the window, what waits never cleared, ends no smaller than
  it began, and the oldest wait spans the whole window; Exhausted where it
  is Stressed and holds `exhausted_share` of its most. The evidence says
  the figures it was read from in words. The publisher keeps at most 64
  readings of each resource across the window, and a clock that steps
  back starts them over; a snapshot read once, outside a publisher, is
  never more than Working.

2026-12-03: **clause 5 is built for the figures and the moods only**; the
advice is not, and reaches the surfaces when clauses 3 and 4 give it.

- **The C ABI** carries the ten kinds, `XMIP_COUNTED_THREADS` (7) to
  `XMIP_COUNTED_ROOM_BYTES` (16), what each figure means
  (`xmip_counted_meaning_v1`), what each mood means
  (`xmip_health_meaning_v1`, `observe::Health::meaning`) and the
  published figures on one line (`xmip_pressure_line_v1`; ADR-0027,
  amendment 2026-12-03).
- **The command line**: `xmip list` and `show` say the published figures
  beneath a row's six, and where they say why, each figure with its
  meaning and what the mood means beside its evidence; `xmip measure`
  says each figure with its meaning; JSON carries them as `pressure`.
- **PowerShell**: `Get-XmipScope`'s rows carry `Pressure`, its
  `Published` a `PressureFigure` each with its `Meaning`, and
  `MoodMeaning`.
- **The GUI** (Web, Desktop and phone, one set of views): the Monitor's
  drill says the figures beside a row's six, each with its meaning as its
  tooltip, and a mood's tooltip is its meaning and its evidence.
- **The language server** suggests, explains and checks `[tuning]
  pressure_window` and `exhausted_share`.

## Provenance

The requirement is the owner's, 2026-12-03, quoted in Context; his
*Provisioning remains under the organization's control* is clause 6's
rule that Xmip never adds capacity itself. Shown the assessment this
record holds — what existed, the gaps, the fit — the owner, the same day:
*Yes, go ahead*, to drafting this record for him to strike from and to its
first step. Reading pressure from sustained rates rather than depth, the
four causes clause 3 names, the monitoring role as the one that advises,
the Event as the request's carrier and its subscription as the
authorization, and the word *capacity request* in place of provisioning
are the assistant's drafting. The owner, 2026-12-03, accepting it: *For
the rest do as you recommend*. The defaults, the figures' names and
where each is published are the assistant's, on that word.
