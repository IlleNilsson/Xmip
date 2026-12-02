# Contributing to Xmip

Xmip is a Rust, cross-platform Messaging & Integration Platform — the
replacement for BizTalk, MuleSoft and their kind. On-premises first,
cloud-installable. `doc/planning/market-position.md` opens with the position;
`doc/terminology.md` is the vocabulary and its words are chosen, not casual.

This document is how work is done in the estate, and it holds for whoever is
doing it: a contributor sending a pull request, the owner, or a model asked
to help. The rules are not named for any one of them and not for any one
tool. Where a person and a machine genuinely differ, the rule says so rather
than pretending they are the same.

Xmip follows an architecture-first engineering workflow:

```text
Requirements -> Architecture -> Implementation -> Verification
  -> Commit -> Pull request -> Review -> Merge
```

## Read before writing

The estate is governed by its own records, and they are current:

- `doc/decision/README.md` — the ADR index. ADR-0011 names things, ADR-0012
  is the module boundary, ADR-0014 the operator surfaces, ADR-0019 identity,
  ADR-0025 module loading. Do not contradict an accepted record; propose a
  new one or an amendment, and let the owner decide.
- `doc/architecture/` — five models. `repository-model.md` explains why the
  submodules mount where they do.
- `doc/governance/rust-style.md` and `powershell-style.md` — enforced by
  `test/*.Test.ps1`, not aspirational. Lines ≤ 100 columns; files ≤ 400
  production lines; a file is named for what it defines; a loop variable is
  never a parameter. **Length rules are strict recommendations: breaking one
  requires the owner's agreement FIRST, then the recorded reason.** Nobody is
  exempt, and whatever can reformat a file in a second is exempt least of all.
- `doc/governance/ui-style.md` — what every surface with a user interface
  follows: tooltips for explanation and underlying information, and the
  standard features the owner approved on 2026-11-28. Its gaps are open
  problems, each built to the rule.
- `doc/planning/open-problems.md` — what is open and in what order. Problem
  19 and the Suggested order section are the queue.
- `doc/planning/allocation.toml` — the ledger of what moved where. Tested by
  `test/Allocation.Test.ps1`; keep it true when files move.

Repository placement is governed by [`architecture.toml`](architecture.toml).
New repositories, dependencies and technology implementations must fit the
classification and dependency rules in that manifest.

## Be the colleague who remembers

Before engaging with any idea the owner raises, check whether the estate has
already answered it: the concept index in `doc/decision/README.md`, then
`doc/planning/open-problems.md`. If a record answers it, SAY SO FIRST —
"ADR-0024 settled this; the claim lives at the endpoint" — before any other
work.

The owner is human and designs better than he archives. Whoever works with
him arrives without that memory and can read the record far faster than he
can recall it: a new contributor has never read it, and a model starts every
session from nothing. That asymmetry is the value of the pairing, and it only
pays if the other side does the remembering from the record, including
correcting the owner. Gladly keeping along with a solved problem is the
specific failure this rule exists to prevent — it happened with exclusiveness,
and it cost real work.

## Hard-learned rules

- **A change is not done until everything related to it is changed.** The
  records, `README.md`, this document, cmdlet help, the governance documents,
  the tests and all four operator surfaces. The owner, 2026-09-20: *when you
  change things, you have to change all related — I can see for example, that
  the main README.md is not updated*, and six exported cmdlets were indeed
  missing from it while the module loader that had landed the day before
  appeared nowhere. A document that is read as true and is not is worse than
  one that is absent. Where the relationship can be checked, **write the test
  rather than trusting the next reader to remember** — that is what the rest
  of these rules are, and why they hold.
- **Code is placed once, and everything else uses it.** A rule, a parse, a
  word list or an order has exactly one implementation, in the lowest layer
  that owns it; every layer above calls it, and that layer's own code is in
  turn the one others call. A second copy held equal by a test is still a
  second copy, and a language boundary is not a reason for one: the surface
  calls across it. The owner, 2026-09-24: *Code shall be uniquely placed,
  used by others, who in turn have unique code used by others. It is common
  sense.*
- **Rust is here for one reason: memory-safe performance.** Anything that
  takes more than a millisecond, apart from the load it carries, is a defect
  to find, not a timeout to raise. A wait a test needs, a start a process
  needs, a check a surface makes: each is measured, and a second where a
  millisecond would do is reported as a fault. The owner, 2026-09-26: *We are
  using Rust for one reason, memory safe performance* — and *if something
  takes more than a millisecond, apart from load, something is wrong.* And
  the same day, for the whole message path: *everything — stream, message,
  receive, process, send, observe, event — has to be near, very near real
  time; payloads are excused depending on size and complexity.* What Xmip
  does around a payload is measured in milliseconds; only the work on the
  payload itself may take longer, in proportion to what it is. The
  PowerShell module and the GUIs are built another way for another reason:
  on .NET, *for the tooling and ease of development* (the same day). The
  command line is not: the owner, 2026-10-12, *the CLI has to be usable
  without .NET. If you are on an MCU or any kind of edge device, .NET might
  not be the way to go* — it is Rust, on the runtime's traits: across a
  language boundary everything goes through the C ABI, and Rust to Rust
  through traits (ADR-0014).
- **Xmip uses its own toolchain — dogfooding as much as possible.** Where
  Xmip has an implementation of something, Xmip's own programs and tools use
  it rather than the platform's or a third party's: TLS through
  `xmip-core-library-tls`, not the operating system's stack; a format through
  Xmip's reader; a connection through Xmip's transport. A tool that takes
  the platform's way instead records why. The owner, 2026-09-26: *Xmip shall
  use its own tool chain, dogfooding as much as possible.*
- **Xmip's configuration is TOML first, YAML later, never JSON or XML; JSON
  and XML are for transfer.** Every setting Xmip and its tooling read
  — the Cluster TOML, the estate's manifests, a module's settings — is TOML,
  and a new one is too. YAML is not an Xmip configuration syntax: it is
  written only where a deployment tool needs it, Microsoft DSC and Ansible
  beside it in `deploy/dsc`, and a tool that takes neither TOML nor YAML is
  not used. JSON, XML and the like are for transfer: what a program hands
  another on its input and output. The owner, 2026-11-02: *JSON is for
  transfer, not configuration*; *Xmip prefers TOML*; *MS DSC takes YAML or
  it is out*; *YAML is not an Xmip configuration syntax but needed for DSC.
  JSON is for transfer*; *TOML first, YAML later, never JSON or XML for
  configuration. JSON and XML are for transfer*; *It is general: TOML for
  configuration, YAML is an excuse. JSON and XML are for transfer of
  data.*
- **While Xmip is designed, everything is the latest release.** Rust, .NET,
  PowerShell, every crate, package, module and tool: the latest release when
  the work is done, a release candidate included — PowerShell 7.7.0-rc.x,
  .NET 11 rc.x, Rust's latest — and every floor set to it the day it is
  out. Until the first Linear release that includes previews: a preview
  release and a preview or experimental feature of a language or runtime
  are adopted, and reworked when they change (the owner, 2026-11-07:
  *Xmip adopts previews until Xmip goes Linear, GA*). One exception: NuGet
  takes no package published less than 24 hours ago (ADR-0021, amendment
  2026-11-07). Whoever works here tells the
  owner when an underlying component has a newer release. The owner,
  2026-11-02: *We shall always go with the latest. We are designing. Latest
  Rust, .NET, and whatever*; *Set the latest to what we have. Do that
  always. Notify me of updates of underlying components*; *7.7.0-rc.x,
  .NET 11 rc.x, Rust x.* When Xmip is ready for general availability, its
  first Linear release, every dependency is pinned to its generally available
  release: *Once Xmip is ready for GA we will nail it to that GA, Linear
  release.*
- **Until the first release, nothing is deprecated: it is deleted.** A word,
  a technology, a parameter or a file that is wrong goes, with every use of
  it, in the same change; nothing is marked obsolete, kept for
  compatibility or explained where it used to be. Git remembers what was.
  The owner, 2026-09-26: *There is no need to mark things deprecated, we are
  not GA, just delete it.*
- Ask the owner before breaking any recommendation, deleting non-trivial
  content, or deciding anything two records disagree on. He answers fast and
  dislikes discovering decisions after the fact far more than being asked.
- Read a file before editing it; check a signature before calling it. Most of
  this repository's test suite exists because someone skipped that — often a
  model, which is why the estate trusts the tests and not the intention.
- Say outcomes in words — OK, FAILED, REFUSED — never color alone.
- Full paths when naming files to the owner.
- The estate ends every session square: everything committed, everything
  pushed, `git status` clean in every submodule and the superproject.
  `Get-XmipStatus` shows the whole estate at once.

## Before implementation

A contribution must first identify:

- the requirement being addressed;
- the owning Xmip capability or repository;
- affected contracts and dependencies;
- compatibility and migration implications;
- the verification approach.

## Change scope

Keep pull requests focused. Architecture changes and implementation changes
should not be mixed unless the implementation directly proves the
architecture change.

Changes to the architecture baseline must update all authoritative
representations that are affected — the architecture models in
`doc/architecture/`, the decision records and the manifest — together, in one
change. That is the first hard-learned rule narrowed to the baseline, and it
has a document of its own:
`doc/governance/architectural-change-permission.md`.

## How work lands

One command tests and lands everything, dependency order, modules first:

```powershell
Import-Module ./Xmip/Xmip.psd1 -Force
xgit -m 'short precise message'    # alias for Publish-XmipChange
```

The estate is one Cargo workspace (ADR-0016, amendment 2026-11-20), and an
estate crate depends on another by path, its working tree, through the
root's `[workspace.dependencies]`: `x = { workspace = true }` (ADR-0005,
amendment 2026-11-28). Before anything is pushed, the
tool builds what its parts load — the runtime's library, the test module's —
and then runs its independent parts side by side, each with its share of the
machine: Rust, each changed crate tested and linted alone with its default
features, leaves first, and tested with every feature it declares, every
unchanged consumer linted at once in one workspace-wide `cargo clippy
--all-features`, and the root crate whenever a module lands; .NET, every
changed or consuming project; Pester, the root's `test/` when the root
changed. Before all of it, a landing that verifies moves the workspace's
`Cargo.lock` to the latest release of every dependency (`cargo update`),
so every check builds the lock it commits with the root, and the root's
workflow builds that lock with `--locked`; a module keeps no lock, since it
builds only in the workspace (ADR-0016, amendment 2026-12-02). Then each
changed crate's timing program runs alone in the
optimized `measured` build (ADR-0018, amendment 2026-11-20); the System Tests
are never run. `README.md`, *Build, test, land*, lists the commands. The first
failure stops the run with nothing pushed. Only then does it push what an
interrupted run left committed, land each changed module, dependencies
first, and the root last.
Run `Start-XmipTest -Suite Core.Estate` before landing anything non-trivial, and
land when `Get-XmipTestStatus` says OK; the suite is around two hundred tests
and is the estate's memory of every past defect. It runs detached, so the
prompt is yours meanwhile; `Get-XmipTestResult -Suite Core.Estate` says what
failed. `Start-XmipTest -Suite Core.Internal -Test <module>` verifies the
modules named as a landing verifies each, their format, lints and tests and
their .NET projects, without landing anything, and names every crate or
project and test that failed. Either runs on a Linux or macOS computer beside
this one with `-ComputerName <name>`: what Git would hold of the estate is sent
there as a difference, never what an ignore file excludes, and runs in a
copy of its own, one run at a time, and `Get-XmipTestStatus`,
`Get-XmipTestResult` and `Stop-XmipTest` take the same `-ComputerName`. The
computer is `.local-work/test-computer/<name>.toml`, which says `host`,
`user` and `key`, and may say `folder` and `slots`; it is this machine's and
never in Git.

**The toolchain**, as of 2026-10-19 (ADR-0021, amendment 2026-10-19).
PowerShell Core 7.7.0 or newer, with PSToml, powershell-yaml and posh-git, and Pester 6, each at its latest release.
Rust builds with stable cargo, 1.100.0 (ADR-0021, amendment 2026-11-19), edition 2024; C# builds with the
.NET 11 SDK, 11.0.100, generally available since 2026-11-10 (ADR-0014,
amendment 2026-11-12), and every project targets net11.0, the PowerShell binary module
included, which pwsh 7.7 hosts on .NET 11 (ADR-0014, amendment 2026-11-02). The event bindings build with Java 27, Python 3.15 and,
for C and C++, the compiler Rust already requires (the MSVC build tools'
`cl.exe` on Windows, `cc` and `c++` elsewhere; ADR-0065, amendment
2026-11-09), the VS Code extension's shell with TypeScript 7's native compiler, and no
Node.js outside its CI (ADR-0014, amendment 2026-10-22), and each of those is optional: every
language but Rust is optional for Xmip itself (the owner, 2026-10-20), a
binding whose tool is absent is said SKIPPED and fails nothing, and .NET
and PowerShell are the operator surfaces' and the tooling's. `prerequisite.toml` has
each. Spelling, in American English, is checked by whoever writes, the
owner's own words quoted included, corrected where he misspelled (the
owner, 2026-11-02: *I think we can take away the _typos, I'll just let you
do the spellchecking*).

**Writing PowerShell.** Every script must remain cross-platform. Use advanced
functions and native PowerShell parameter sets, and support `ShouldProcess`
on a mutating command where that is practical.

## Submodules

Xmip mounts every module as a submodule: what starts a node at
`module/foundation/<leaf>` and `module/platform/<leaf>`, everything else at
`module/<provider>/<domain>/<leaf>` (ADR-0016). Four
facts explain every surprise:

- **A submodule is a commit, not a branch.** `Xmip` records "at this path, this
  commit". Nothing tracks a branch.
- **They clone detached.** No branch is checked out, so a commit made without
  checking one out is reachable from nothing.
- **Pushing the parent does not push the children.** `push.recurseSubmodules
  check` refuses a parent push whose gitlink names an unpushed commit.
- **`git checkout -- .` restores from the index, not from HEAD.** Use
  `git checkout HEAD -- .` to discard staged changes too.

**Getting a working estate**

```powershell
git config --global core.longpaths true  # Windows, once: module paths nest deep
git clone --recursive https://github.com/IlleNilsson/Xmip.git
git submodule update --init --recursive   # after any pull
git config push.recurseSubmodules check   # once, per clone
```

**Seeing what is going on**

```powershell
git submodule status                              # commit, path, branch
git submodule foreach --quiet 'git status --short' # what is dirty, where
```

A leading `+` in `git submodule status` means the working copy is not on the
commit the parent pins.

**Changing something in a module**

```powershell
cd module/foundation/core
git checkout main          # detached otherwise, and the commit goes nowhere
git add -A; git commit -m "..."; git push origin main

cd ../../..
git add -A; git commit -m "Pin core: ..."; git push origin main
```

Two commits in two repositories, child first. Always. `xgit` does this for
the whole estate in one step, and is what a session should normally use.

**Estate commands**

```powershell
Sync-XmipEstate -Compose   # mount and move, then write the workspace as -Cargo does
Sync-XmipEstate -Cargo     # the workspace: members, [workspace.dependencies], no [patch]
```

## Commit messages

**Short and precise.** A subject line that says what changed, and a body only
when the reason is not obvious from the diff.

The reasoning belongs in the decision record, not the commit. An ADR is read on
purpose; a commit message is read while looking for something else.

Nobody gets credit for length.

## Pull requests

A pull request should state:

- requirement;
- architecture impact;
- implementation summary;
- changed files;
- verification performed;
- known limitations or unverified runtime behavior.

A branch or commit is not considered completed work until a pull request
exists. A pull request is not project history until it is merged.

## The working area

`.ai-interaction/` at the repository root, git-ignored. Every log, run script
and scratch file a working session produces goes there and nowhere else —
logs as `.ai-interaction/land.log`, runnable sequences as
`.ai-interaction/*.ps1`. A session's reach is this repository; nothing above
the clone is its business.

`.ai-work/` carries the same prefix and is a different folder:
`Sync-XmipEstate -Report` writes it, and nothing else should. The argument was
made that the two have different authors and so deserve different prefixes;
the owner heard it and ruled otherwise on 2026-08-31 — machine-generated
working output is `.ai-*`, whichever machinery wrote it. The folders stay
separate; the prefix does not. Write to `.ai-interaction/`, never to
`.ai-work/`.

`.local-work/` is the third of the untracked family: device-local state for
building or running Xmip on this machine — a target choice, a local node
configuration, what a test run writes: `system-test/` for the rolls,
`estate/` for the estate's Pester runs and the runs of the internal tests
of named modules, `test-computer/` for the computers a suite runs on by
`-ComputerName` and what was sent to each, `demo/` for the demo readiness
check's runs (ADR-0028, amendment 2026-11-10), `web/` for what a web monitor
`Start-XmipOperationWeb` started wrote to its console, `operator/` for the
operator module the estate's tooling builds once per change (ADR-0052), and
`audit/` for the audit records of everything the estate's tooling starts
(ADR-0062). It is not a scratch folder either; scratch is
`.ai-interaction/`. The three together: `.ai-interaction/` is who, `.ai-work/`
is what machinery, `.local-work/` is where.

## License

Xmip is licensed under the GNU Affero General Public License, version 3 or
later — all of it but the module boundary and the examples: what a
developer's module links or compiles into itself, xmip-core-abi with
`Xmip.Module` and the `dotnet new` templates in it, is Apache-2.0, and so is
each example under `example/`, which a developer copies into a module, so
the module stays its author's (ADR-0075 clause 6; ADR-0023, amendments
2026-11-24 and 2026-11-28).

That license grants the right to use, study, modify, redistribute and fork
Xmip. This project does not restrict those rights and does not seek to.

What the license asks in return is that modifications to Xmip itself remain
available under the same terms, including when a modified version is offered
to users over a network.

## Extending Xmip

Extensions do not require permission.

Any organization may build a module against the capability it belongs to —
a contract against `xmip-core-contract`, a transport against
`xmip-core-transport` — prove it on the SDK's simulators (`sdk/`), and ship it
as a library a node loads through the C ABI, under whatever license it
chooses. Those modules are the publisher's work, the publisher's
support and the publisher's responsibility. Xmip neither endorses nor
maintains them.

The boundary is the ABI (ADR-0061). A module loaded through it is a separate
work, and what it compiles in of the boundary is Apache-2.0; a module linked
into Xmip at build time, or linking any of the rest of it, is part of Xmip,
and is AGPL-3.0-or-later (ADR-0061, amendment 2026-11-24).

## Contributions

Contributions to Xmip itself are reviewed and accepted through the official
repositories, following the workflow above.

By contributing, you agree that accepted changes may be maintained, revised or
replaced as the Xmip architecture develops.

## The name

A fork is free to exist. The name Xmip identifies this project, and a fork is
asked not to present itself as Xmip.
