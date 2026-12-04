# ADR-0041: Health is a mood, and the worst one does not propagate

- Status: Accepted
- Date: 2026-09-06
- Related: ADR-0027 (the operator boundary, amendment 2026-09-05 "three states,
  no fourth"; amendments 2026-09-24, the mood's word, color, order and
  rollup exported),
  ADR-0028 (the System Tests), ADR-0052 (amendment 2026-09-24, one
  implementation), ADR-0076 (capacity is explained and requested, never
  taken; amendment 2026-12-03 below), doc/architecture/observability-model.md

## In brief

- Theme: What Xmip is at runtime
- Subject: Health names a mood, not a color, and the worst does not roll up
- Name: Health is a mood and does not propagate
- Order: 12
- Concepts: Health as a mood; Fine, Paused, Working, Stressed, Exhausted, Done;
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

## Context

The owner, 2026-09-06, watching a System Tests board go a sea of red: a rollup that
propagated the worst state upward meant one red leaf turned its transport, its
scenario and the cluster all red, so the top of the tree screamed the moment
anything anywhere failed. *The severity on lower levels must not propagate to a
red for the cluster; one has to drill down through the yellows to find the red
ones.*

And the states were named as colors — Green, Yellow, Red — which fixed the
rendering into the model. The owner's correction: *Health is a mood. It is not
colors.* He first named the moods, then complemented them — the set landed as
`Fine`, `Paused`, `Working`, `Stressed`, `Exhausted`, `Done`, with `Holding` the
rollup. A color is how a surface shows a mood, not what the mood is.

This revises ADR-0027's 2026-09-05 amendment, which fixed three states and named
them as colors. The owner set both in motion; this records where they land.

## Decision

### 1. Health is a mood — what a human gets from the resource

`Health` is not the machine's state; it is what a human gets out of the resource
under load. The leaf moods, worsening: `Fine` (results flowing), `Paused` (a
deliberate hold — an operator is working on it), `Working` (handling the load),
`Stressed` (strained — the operator's action is to change the load), `Exhausted`
(spent — the action is to replace the hardware), `Done` (blocked or failed — the
one thing to fix: a cert to renew, a password, a missing folder). Each mood is
*actionable*: it either says results are fine or points at what to change. The
word is the model; a surface renders it — the GUIs paint Fine green, Paused
slate, Working blue, Stressed yellow, Exhausted burnt, Done red, and that mapping
lives in the stylesheet, nowhere else.

### 2. A leaf's mood does not propagate

In a perfect world everything is `Fine`. The moment anything below a scope is not
`Fine`, that parent is displeased and reports `Holding` — the rollup mood:
drill in. So a parent — transport, scenario, node, cluster — is only ever `Fine`
or `Holding`; the leaf that owns the trouble carries the real mood, and an
operator drills down through the `Holding` scopes to it. The worst a single
trouble among thousands can do to the cluster is turn it `Holding`. `Fine` still
propagates as the strong guarantee it was — `Fine` at a scope means every leaf
beneath it is `Fine`.

### 3. Validation still reads the leaves

Where the runtime uses health to *validate* rather than to display — a
configuration is invalid if any leaf is `Done` — it inspects the leaf records,
not the rolled-up scope, since the root now reads `Holding` over a `Done` below.
The dashboard softens; the gate does not.

## Consequences

- `xmip-core-observe` owns the `Health` mood and the capping rollup in
  `Snapshot::worst`. `Done` is never returned for a scope above the leaf.
- `xmip-core-abi` and `xmip_operate.h` carry seven wire values, `FINE=0`,
  `PAUSED=1`, `WORKING=2`, `STRESSED=3`, `EXHAUSTED=4`, `DONE=5`, `HOLDING=6`, and
  the header calls them moods.
- The GUIs render each mood to a color (Paused slate, Working blue, Stressed
  yellow, Exhausted burnt, Holding orange, …); the mapping is theirs alone.
- The System Tests publish moods (`fine`/`paused`/`working`/`stressed`/
  `exhausted`/`done`/`holding`) as their state, and their board and terminal readout
  read as moods.
- A scope an operator has paused is in the `Paused` state, not `Stressed`: a
  deliberate hold is not strain. The mood is a state the scope is in.
- observability-model §6 is corrected to the mood set and the non-propagating
  rollup; ADR-0027's three-state amendment is superseded here.
- A node that does not answer is `Done` at that node, with "no answer" as its
  evidence — unchanged in substance, renamed with the rest.

## Amendment, 2026-09-14: the color has a name, said once

Clause 1 put the mood-to-color mapping in the stylesheet and nowhere else, and
the consolidation of the operator surfaces (ADR-0052) found it written a second
time in the GUI and a third time, disagreeing, in the PowerShell prompt — which
cannot read a stylesheet. The mapping now has two halves. Its *name* — Fine
green, Paused slate, Working blue, Stressed yellow, Exhausted burnt, Done red,
Holding orange, unknown muted — is said once, in `Xmip.Surface` beside the
English for a mood (`English.Color`). *(Corrected 2026-09-24: once, in
`observe::Health::color` beside the mood itself; `English.Color` calls it
through the runtime's `xmip_health_color_v1`, and only "muted", for a value
the runtime does not define, is the surface's — see below.)* Its *paint* stays where clause 1 put it:
the stylesheet renders each name to the estate's tokens, and a console prompt
renders each name to the nearest console color — for the prompt, posh-git's
palette, as ADR-0052's amendments of 2026-09-15 rule (clarified 2026-09-24,
problem 25 row (j): `SegmentRender.Paint` is that one rendering, and
`Traffic` keeps no table of its own). No surface names a color of
its own. Clause 1's "nowhere else" now reads: no other place decides what a
mood is called, and no other stylesheet.

Drafted by the assistant on the owner's instruction to consolidate, refactor
and re-engineer, 2026-09-14; the names are the ones clause 1 already listed.

**Corrected 2026-09-24.** The owner: *Code shall be uniquely placed, used by
others, who in turn have unique code used by others. It is common sense.* The
name had one home in .NET and a table in the stylesheet besides — each mood's
class painted its token directly — and the words a mood is called by were
written in C# and in the System Tests again. Now a mood's word, the mood a word
names, its color's name and the worst-first order are `observe::Health` and
`observe::Standing`, written once in Rust; the runtime's library forwards them
(`xmip_operate.h` section 7) and `English` calls them. The stylesheet paints
*names*: an element in a mood carries the mood's word and its color's name
(`MoodClass` in `Xmip.Gui`), the sheet renders each name to its token as
`--mood`, and no rule gives a mood a color — `Xmip.Gui.Test`'s
`StylesheetTest` holds that. The console prompt renders names as it did.
ADR-0052's amendment "one implementation, and the surfaces call the runtime's
exports" is the record of the move.

**The rollup too, 2026-09-24.** What a parent shows — Fine over Fine,
Holding over anything else — was written in `observe::Snapshot::worst` and
again in `ScopeTree.Rolled`. It is `observe::Health::rolled` now; the
snapshot calls it and the surfaces call it through `xmip_health_rolled_v1`
(ADR-0052, amendment "the last cross-language copies, and a publication read
once"). The System Tests' topology draws its parents — the cluster, a node, a
stage, an endpoint, the shared store — through it too, the same day: Fine or
Holding over the worst beneath, a record at the thing's own scope keeping its
mood, and a link the worst leaf at either end. Until then a drawn parent
carried its worst leaf's own mood, which this record never allowed.

## Amendment, 2026-12-03: a member that does not answer is Done, and a mood's severity is said once

**Provenance.** The owner, 2026-12-03, asking that Stressed and Exhausted
lead to an explanation and a proposed response, and that adding capacity
never hide *a fault or an unavailable dependency*; shown that the gatherer
said Exhausted where this record says Done, and the first step of
ADR-0076: *Yes, go ahead*. The reading below is the assistant's.

- **Done, as the Consequences above already say.** *A node that does not
  answer is `Done` at that node, with "no answer" as its evidence.* The
  gatherer's one rule, `runtime::plane::gather::reached`, said Exhausted
  from 2026-11-13 (ADR-0028 and ADR-0052, amendments that day) without this
  record being amended. Exhausted is spent — replace the hardware; a member
  that does not answer may be stopped, unreachable or crashed, and new
  hardware would hide that. It says Done now, its evidence unchanged: where
  it was reached and why it did not answer. Xmip Storage not answering was
  Done already (`runtime::storage::reached`; the owner, 2026-10-06:
  *Storage is not here is a flat-out error*).
- **A mood's severity, once.** The severity a record carries where its
  publisher measures nothing finer — Fine 0, Working 20, Paused 30, and 90
  for Stressed, Exhausted and Done — was the runtime publication's own
  function, and the gatherer wrote its own, Exhausted at 0. It is
  `observe::Health::severity` now, beside the mood's word and color, and
  both call it; a member that does not answer carries 90, as every Done a
  node says of itself.
- **Why it matters now.** ADR-0076 reads Stressed and Exhausted as load,
  the two moods whose answer may be capacity, so nothing that is a fault
  may be said in them.

Tests: the runtime's `plane::gather::tests` and `tests/plane/gathered.rs`,
observe's `health::tests::a_mood_measured_no_finer_carries_its_own_severity`,
and the CLI's `gathered_cluster`.

**Load, said from pressure, 2026-12-03** (ADR-0076, accepted, clauses 1
and 2 built). A node now says Working, Stressed and Exhausted of each
resource it bounds, at `<node>/pressure/<resource>`: Working while work
waits for room and the resource keeps up, Stressed where the pressure is
sustained across `[tuning] pressure_window`, Exhausted where it is
Stressed at `exhausted_share` of its most
(`observe::pressure::sustained`). A resource where nothing waits is Fine.
What a mood means does not change; its severity there is the publisher's
finer measure — the share of its most a resource holds, or what waits
against it — in place of `Health::severity`.

## Provenance

Both moves are the owner's, 2026-09-06: *the worst must not propagate to the
cluster — drill through to find it*, and *Health is a mood, not colors* — the
moods complemented to `Fine`, `Paused`, `Working`, `Stressed`, `Exhausted`,
`Done`, with `Holding` the rollup. The rollup-cap mechanism, the
leaf-versus-rollup split for
validation, and the color-in-the-GUI-only framing are the assistant's
drafting of it, on the instruction to write it down.
