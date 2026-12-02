//! `xmip-service` started in a console over loopback, as an operating
//! system or a terminal starts it, and held to what it does (ADR-0018,
//! amendments 2026-09-28 and 2026-09-30). What every test here starts it
//! with is `started.rs`, shared with the timing program `measured`; each test is
//! in the file named for what it proves:
//!
//! - `stop.rs`: a stop drains the node and the process exits 0, within a
//!   bound, having declared and audited itself; a node it cannot start, or
//!   a Storage node it cannot open, is refused with exit 2 (`refused.rs`);
//!   a Subscription paused at its door is paused still after a restart.
//! - `activation.rs`: a correctly signed slice the node cannot start leaves
//!   the configuration that ran before running and recoverable, the pin
//!   kept and an older serial still refused; signed again, it runs, and
//!   `--activation` says so (ADR-0031, amendment 2026-11-12); and
//!   `--readiness` says a node ready while it runs its slice and its Xmip
//!   Storage stands Fine, and not before it published nor once it stopped
//!   (ADR-0056, amendment 2026-11-23).
//! - `operate.rs`: a node configured with `[operate]` is reached on its
//!   operate listener as a surface on another machine reaches it, its
//!   publication read and an act taken as the certificate's subject.
//! - `door.rs`: an act asked at the door of a node declaring the
//!   operational role is written to Xmip Storage and taken by the receiving
//!   node it is asked of, audited at both; asked while that node is
//!   stopped, it is answered asked and taken as the node starts again.
//! - `accepted.rs`: a Receive Location terminating TLS with the node's
//!   `[provision.receive]` certificate accepts a Stream from the Party its
//!   `accept.party` names, through the build's own identity technologies,
//!   and refuses and audits one whose certificate names another.
//! - `failover.rs`: a receiving and a sending node reach the test cluster's
//!   two Storage nodes over Xmip's mutual TLS, keeping none themselves;
//!   the primary Storage node is stopped in order while files are dropped,
//!   its standby succeeds it at once and every file dropped while it is
//!   gone arrives through it; started again, the former primary follows
//!   it, and every file dropped arrives once, whole (ADR-0056, amendment
//!   2026-11-23).
//! - `authority.rs`: a node whose `[provision.node]` serves the cluster's
//!   authority answers ACME for the premises and publishes its revocation
//!   list, `--listening` names both ports, and a client obtains, is told
//!   when to renew and revokes into the list while the node runs.
//! - `routed.rs`: where the build links the `content` route technology and
//!   the `edi` path language, an EDIFACT document dropped in goes to the
//!   Send Port its message type and recipient name, whole, and one no
//!   Subscription takes goes nowhere.
//! - `linked.rs`: one file dropped in is sent over every transport the
//!   build links at once, each to the far end its own crate stands, or one
//!   that hears what its protocol sends, a serial line's a device on a
//!   pseudo-terminal (`far_ends.rs`), and every far end takes it whole; a
//!   POP3 Location collects a maildrop's mail (ADR-0015, amendments
//!   2026-11-24 and 2026-11-25).
//! - `encrypted.rs`: an https Send Location reaches a far end that speaks
//!   HTTP inside Xmip's TLS, with the test authority's certificate, which
//!   the node trusts alone (ADR-0015, amendment 2026-12-02).
//! - `namespaced.rs`: on Linux, the same over every transport on a link of
//!   the kernel's, CAN's and Ethernet's, the test run again in a user and
//!   network namespace of its own where it makes their interfaces.
//! - `aired.rs`: on Linux, the same over Thread, Zigbee and `WirelessHART`,
//!   one at a time, the node on one IEEE 802.15.4 interface of the
//!   machine's and each far end on the other (ADR-0015, amendment
//!   2026-11-27).
//! - `approved.rs`: a sales order passes the System Tests' Work Process
//!   *Order approval*, its unit opened through the C ABI as the service
//!   starts, on its way to the ERP (ADR-0066, amendment 2026-11-24).
//!
//! `folder.rs` names a folder as a configuration does and drops a file in
//! it, for every test here that does.
//!
//! A test that measures how long Xmip takes is not here: it is in the
//! root's timing program, `measured` (`.src/test/measured`), which the
//! landing runs after this one, alone, one test at a time, so what it
//! measures is Xmip's work and not these tests'
//! (`doc/governance/rust-style.md` section 5c). The node's publication, a
//! pause asked at its door shown paused at once, is there too.
//!
//! Every Message is received and settled. Each reaches the first gate with
//! what its transport observed, and the build's `ip` identifier claims its
//! peer on the transport layer, passed. Where the Receive Location's
//! configuration declares no `accept`, it accepts nothing: every Message is
//! refused at authentication, by name, counted, and audited with the claim
//! it carried.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use xmip_net::fixture::unheld;
use xmip_observe::Act;

mod started;
use started::*;
mod refused;
use refused::*;

mod folder;

mod accepted;
mod activation;
mod aired;
#[cfg(all(feature = "process", feature = "route-content", feature = "path-edi"))]
mod approved;
mod authority;
mod door;
#[cfg(feature = "transport-http")]
mod encrypted;
mod failover;
mod far_ends;
mod linked;
#[cfg(target_os = "linux")]
mod namespaced;
mod operate;
#[cfg(all(feature = "route-content", feature = "path-edi"))]
mod routed;
mod stop;
