# ADR-0025: When a Module loads

- Status: Accepted
- Date: 2026-08-29
- Related: ADR-0018 (the Xmip Service and the Host Service), ADR-0012 (the module boundary), ADR-0022 (identity contexts and host processes)

## In brief

- Theme: Modules and the boundary
- Subject: When a Module loads, and what decides it
- Name: When a Module loads
- Order: 3
- Concepts: Delay-load, eager and delayed Modules
- Note: refines ADR-0018 phase 6

Load timing is configuration, per Module. The default comes from
`architecturalDomain`, which every repository already declares in
`architecture.toml`: Foundation, Capabilities and Platform load **eager**
because they are on the path a Message travels, and Operations load **delayed**
because they observe the path rather than carry it. Nothing new to declare.

**Load timing is not placement.** ADR-0022 decides which host process a Module
is loaded into; this decides when. Neither constrains the other.

## Context

ADR-0018 clause 4 gives startup nine phases and puts `load-modules` at phase 6,
"its own Modules, ABI-verified per ADR-0012". Phase 5 says Host Services start
"in configured order".

An order is not a schedule. It says which Module loads before which, and says
nothing about whether the node may begin working before all of them are loaded.
Read literally, phase 9 — `accept-work` — waits for every Module the node
declares, including the ones that only ever produce a report.

That is the wrong trade for the estate this replaces. **A node that cannot
receive is down.** A node that can receive but cannot yet render a report is
working, and the difference matters most at the moment it matters least to the
reporting Module: a cluster coming back after an outage, where every second
before `accept-work` is a second of Party traffic refused.

`xmip-core-runtime`'s `host.rs` already carries `mod dynamic` behind a
`dynamic-loading` feature. It has never compiled, because `xmip-core-abi`
exports the manifest types and not the loading surface its own
`include/xmip_module.h` defines. The code was written to a decision that was
never recorded, against an ABI that was never finished, behind a feature nothing
builds — which is how a compiler never once looked at it.

## Decision

### 1. Configuration decides, and the domain is the default

Load timing is configuration, per Module. Nothing about a Module's technology
implies when it should load, and an operator who depends on an audit sink being
up before the first Message arrives must be able to say so.

**The default comes from `architecturalDomain`, which every repository already
declares in `architecture.toml`:**

| domain | default | why |
| --- | --- | --- |
| Foundation, Capabilities, Platform | eager | on the path a Message travels |
| Operations | delayed | observes the path; does not carry it |

Nothing new to maintain and nothing new to declare. The manifest already sorts
the estate along exactly the line this decision needs, because the line is the
same one: `xmip-core-archive`, `xmip-core-audit`, `xmip-core-diagnose`,
`xmip-core-observe` and `xmip-core-report` are Operations precisely because they
are not what moves a Message.

An explicit setting overrides the default in either direction. A default that
cannot be overridden is a rule pretending to be a default.

### 2. The node is ready when the eager set is loaded

Phase 9 waits for the eager set and no more. Receive Locations poll, Send
Locations are ready and Xmip Processes are runnable while Operations Modules are
still unloaded, because none of those three needs one.

This is what "the cluster is ready at once" means operationally: **ready is a
statement about carrying work, not about having finished starting.**

### 3. Delayed means delay-loaded, not lazily started

A delayed Module is loaded on the first call that needs it — the Windows
delay-load semantics, and deliberately that rather than a background load after
phase 9.

A background load has a window in which the Module is neither loaded nor
loading-on-demand, and something must decide what a call arriving in that window
does. Delay-load has no such window: the first caller loads it, subsequent
callers find it loaded, and there is one path rather than two.

The first caller pays the load. That is the right party — it is the only one who
has expressed an interest.

### 4. A delayed Module that fails to load degrades the node; it does not stop it

An eager Module that fails to load fails the Host Service, and phase 3 already
refuses a configuration that names a Module the node cannot load at all.

A delayed one cannot fail at phase 3, because nothing has tried to load it. When
it fails at first use, the caller gets the failure, the node is reported
degraded per ADR-0018 clause 12, and **work continues**. A node that stopped
receiving because a report could not be rendered would have inverted the whole
decision.

### 5. `xmip-core-abi` exports the loading surface its header already defines

`include/xmip_module.h` is the contract and it is complete. The Rust crate is
behind it, and that gap is what this record closes:

| header | Rust |
| --- | --- |
| `XMIP_ABI_VERSION 1u` | `pub const XMIP_ABI_VERSION: u32` |
| `XMIP_ENTRYPOINT "xmip_create_module_v1"` | `pub const XMIP_ENTRYPOINT: &str` |
| `XmipModuleDescriptor` | `ModuleDescriptor` |
| the `abi_version` check described at section 7 | `validate_module_abi` |

**The Rust names follow the header, less the `Xmip` prefix the crate already
supplies.** C has no namespaces and spells the prefix into every symbol; Rust
does not, and `xmip_abi::XmipModuleDescriptor` says Xmip twice —
`rust-style.md` section 5 on a name repeating its crate.

`host.rs` currently imports `ModuleAbiDescriptor` and `XMIP_MODULE_ENTRYPOINT`,
neither of which is the header's name nor this one. It moves.

### 6. Load timing is not placement

ADR-0022 clause 3 gives a host process the work of one identity context, and
that decides *which* host process a Module is loaded into. This record decides
*when*. The two are independent and neither constrains the other: a delayed
Module loads into the host process its identity context already determined,
whenever it is first called.

## Consequences

- The `dynamic-loading` feature compiles for the first time. It has been dead
  since it was written — the third file in this estate found that way, after
  `technology.rs` and `disposition.rs`, and all three for the same reason:
  nothing ever built the configuration they lived in.
- `Test-XmipModule` gains `cargo build --all-features`. Default-features testing
  cannot see a feature-gated module, so a feature nobody builds is a feature
  nobody compiles, and this ADR would otherwise be the fourth instance rather
  than the last.
- ADR-0018 clause 4 phase 6 reads "its own Modules" and now means "its own eager
  Modules". Phase 9 is reached without the delayed set.
- `architecture.toml` gains an optional per-module load timing. Absent, the
  domain decides, so 43 modules need no edit.
- Startup time becomes a function of the eager set rather than of the estate's
  size. A node that adds a reporting Module does not start more slowly.

## Alternatives considered

**Load everything at phase 6, as ADR-0018 reads today.** Simple, one code path,
and it makes `accept-work` wait on Modules that no arriving Message needs. The
cost lands exactly when a cluster is recovering and every node is loading
everything at once.

**Background load after phase 9.** Everything is loaded shortly after startup
and a failure is discovered without waiting for a caller. Rejected in clause 3:
it needs a second path for calls arriving mid-load, and a second path exists to
be got wrong.

**Criticality named in configuration with no default.** Explicit, and it makes
43 modules declare something the manifest already knows. A default that reads
from `architecturalDomain` cannot drift from the domain, because it is the
domain.

## Amendment, 2026-09-28: a node loads what its configuration names, once

Built in `xmip-core-runtime` (`running.rs`, `startup.rs`, `library.rs`).
At phase 6 a node loads every technology its configuration names — the
transport of each started Location, the route technology of each prefix a
filter uses, the authenticator of each mechanism a Receive Location accepts
— once however many Locations use it, from what the program starting it
linked, and carries each one's settings declaration into the catalogue as it
loads (ADR-0064). Every `[[modules]]` entry it starts is opened from its
library once through the C ABI under the `dynamic-loading` feature, and
refused without it. All of these are Capabilities, eager by clause 1; the
node loads no Operations Module, so clause 3's delayed load is still not
exercised, and a deployed node reads no `architecture.toml`, so where it
learns a Module's domain, or an explicit timing, is open. Dependencies
between technologies are resolved when the program is built (Cargo) or are
inside a loaded library; a descriptor declares none.

2026-10-01: what a program links is its site's — a target, node roles and
the technologies its user chose, built by `Build-XmipService` (ADR-0015,
amendments 2026-10-01 and 2026-10-19); the
deploy lists this amendment left unread are deleted (ADR-0060, amendment
2026-10-01).

## Amendment, 2026-11-17: a probe loads through the node's loader, and loading is its own feature

A library a surface probes is opened by the loader a node opens its modules
with, and nothing of it stays loaded once the probe answers (ADR-0012,
amendment of this date). The runtime's loader — `ffi/loaded_module.rs` and
the host table it hands a module, `ffi/host_table.rs` — is behind its own
feature, `loader`, which the operator library's node build takes to probe;
`dynamic-loading`, a node opening the modules its configuration starts
(`library.rs`, the contract and Work Process tables), includes it. The table
a module is created with is kept beside the instance until after `destroy`,
as the header's section 7 has always required.

## Amendment, 2026-11-21: the host names a module's library, as the header says

**Provenance.** Found by the assistant while a Work Process was made to run
in the System Tests (ADR-0066, amendment 2026-11-21), and decided while
building, told to the owner the same day: one `cluster.xmip` serves the
System Tests' Windows and Linux nodes alike (the owner's rule that one TOML
runs on one computer and on machines of their own), and a `[[modules]]`
entry named its library by one system's file.

`xmip_module.h` section 1 has said since the header was written: *Naming is
a platform convention, not an Xmip decision, and the host applies it
rather than the module author* — `libxmip_core_transport_http.so` on Linux,
`.dylib` on macOS, `xmip_core_transport_http.dll` on Windows. The loader
did not apply it: `runtime::library::located` read `library_path` as
written, and `process::generate` wrote the generating machine's file into
the entry (`order_approval.dll`), so an entry generated on Windows named
nothing a Linux node could open.

- **The host names the file.** A `library_path` whose last part names the
  module rather than a file — no `.dll`, `.so`, a versioned `.so.`, or
  `.dylib` — is the library this system names for it,
  `abi::boundaries::library_file_name`, the header's rule written once;
  one written as a file is that file, on every system, and an absolute one
  stays as written. `runtime::library::located` is the one reader.
- **The generator names the module.** `process::generate::library_name`
  is what the entry writes (`library_path = "order_approval"`), and
  `library_file`, the file cargo builds, is the header's rule over it
  rather than a second copy of it.
- **Held by** `library::tests::a_library_is_read_against_the_configurations_folder_an_absolute_one_as_written`
  in `xmip-core-runtime`: the generated entry names the module, a name in
  a folder is the folder's file as this system names it, the four file
  forms are kept as written, and the unit generated from the runtime's
  example design still opens from beside a node's configuration and turns
  (`a_unit_generated_from_a_design_opens_from_beside_its_configuration_and_turns`),
  on Windows and on Linux.

## Amendment, 2026-12-02: every module a node opens is started and stopped, and its table agrees with its descriptor

**Provenance.** Found by the outside review of 2026-11-28, checked against
the code, and built on the owner's word, 2026-12-02: *If you agree do what
Codex review found*.

The amendment of 2026-09-28 has a node open every `[[modules]]` entry it
starts, and `xmip_module.h` section 8 has every table configured once,
started, and called on its trait only between `start` and `stop`. The
loader kept that for a contract alone.

- **A Work Process unit's module is started and stopped.** `library.rs`
  opened it and took its flows, whose `declared` and `advance` were then
  called on a module neither configured nor started, and destroyed without
  a `stop`; the lifecycle calls of a generated unit do nothing, so nothing
  failed. Now every module a node opens is held as
  `ffi::lifecycle::Started`, whatever its trait: configured once and
  started as it opens, and stopped as it is let go, before its own drop
  destroys it and unloads its library. A Work Process unit's module is
  started once however many flows are taken from it
  (`ffi::loaded_work_process::UnitModule`), and stopped once, when the last
  is let go. Work Process units are not exempt: section 8 holds for every
  table, and the header says so in sections 8 and 13, the specification in
  sections 3 and 10.
- **A partial start is unwound.** A module that refused `configure` is
  destroyed, never started; one asked to `start` is stopped before it is
  destroyed whatever it answered, which conformance rule 7 has a module
  take, so what it began before refusing is wound down; and a refusal by
  any module lets every module the node started go, stopped, the contract
  branch and the Work Process branch alike.
- **The table's head is judged once, for every trait.** Whether a table's
  own `trait_major` and `trait_minor` are its descriptor's was asked by
  `LoadedContract::of` alone; `LoadedFlow::of` called `declared` without
  asking. `ffi::lifecycle::head`, beside the lifecycle the same head
  carries, is the one judgment, its refusal naming both versions, and
  `LoadedModule::open` applies it to a module of any trait as it takes it,
  before anything on the table is called; each trait's file asks it again
  before it casts the table, and the contract's own copy is deleted.
- **Held by** `xmip-core-runtime`'s tests over `ffi::strict_unit`, a module
  they link that records `configure`, `start`, `declared`, `advance`,
  `stop` and `destroy` in order and refuses a call out of section 8's
  order: `library::tests::started`, each module started once and a unit
  stopped once its last flow is let go, a module refusing `start` or
  `configure` leaving none started, a disagreeing table never configured;
  and
  `ffi::loaded_work_process::tests::a_table_that_disagrees_with_its_descriptor_is_refused_before_any_call`,
  a table a major and a minor apart refused naming both, with neither
  `declared` nor `advance` called.
