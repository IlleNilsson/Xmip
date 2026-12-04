//! `xmip-service`: the Xmip Service, the one program the operating system
//! starts (ADR-0018, amendment 2026-09-26).
//!
//! ```text
//! xmip-service --configuration <path> [--console] [--purpose test|runtime]
//! xmip-service --configuration <path> --definition
//! xmip-service --configuration <cluster cluster.xmip> --node <name> [--cluster <name>] --slice
//! xmip-service --configuration <cluster cluster.xmip> --node <name> --cluster <name>
//!     [--account <account>] --install
//! xmip-service --configuration <path> --listening
//! xmip-service --configuration <path> --activation
//! xmip-service --configuration <path> --readiness [--within <seconds>]
//! xmip-service --configuration <path> --uninstall
//! ```
//!
//! It starts the node configured at `<path>` with the technologies this build
//! linked, by the runtime's order (`running::activation::started`): the slice
//! at `<path>` where its trust admits it and every step of its start passes,
//! else the node's active configuration, the last slice that ran (ADR-0031,
//! amendment 2026-11-12). It serves until it is stopped, and then drains it
//! (`Running::stop`, ADR-0018 clause 12) and exits 0. Every stop is the same
//! drain, however it arrives:
//!
//! - **Windows, as a service**: the service control manager's Stop or
//!   Shutdown (`control_manager.rs`).
//! - **Linux, as a systemd unit, and macOS, as a launchd daemon**: SIGTERM,
//!   which is how both stop a service; systemd is told the node is ready once
//!   it accepts work (`readiness.rs`).
//! - **In a console, `--console`, on every platform**: Ctrl+C (and on Linux
//!   and macOS SIGTERM and SIGHUP too) (`console.rs`).
//!
//! A node with nothing it can start — its slice refused and no active
//! configuration that starts — is refused before anything serves, in words,
//! with exit code 2, which no service manager restarts
//! (`registration::REFUSED`). Nothing here restarts anything: the service
//! manager owns restarts, and nothing in Xmip starts itself.
//!
//! `--activation` says, in the node's words, whether the node runs the slice
//! at `<path>` as its active configuration, and exits 0 only where it does
//! (`activation.rs`): what a deployment asks after it restarts a node.
//! `--readiness` says whether the node is ready — it runs that slice and
//! its Xmip Storage stands Fine, a Storage node the primary or a standby
//! ready and following, by what it published since its start now — waiting
//! `--within` seconds for it where given, told as it publishes (`ready.rs`;
//! ADR-0056, amendments 2026-11-23 and 2026-11-24): what a deployment asks
//! before it restarts the next node.
//!
//! `--definition` prints what this platform's service manager is told about
//! the node's service — a systemd unit, a launchd property list, or the
//! `sc.exe create` arguments one per line — from `registration.rs`, the one
//! place it is written, so an installer registers what the runtime generates.
//!
//! `--slice` prints the node `--node` names its configuration, sliced from
//! `cluster.xmip` at `--configuration` by `xmip-core-configure`'s
//! one slicing (`slice.rs`; ADR-0031, amendment 2026-10-03): desired state
//! writes each node what it prints. `--cluster` names the cluster a file
//! that names none runs as (ADR-0028, amendment 2026-10-21).
//!
//! `--listening` prints each port the node's configuration listens on, and
//! over which protocol, `<port>/tcp` or `<port>/udp`, which an environment
//! opens its firewall for (`listening.rs`; ADR-0015, amendments 2026-10-21
//! and 2026-12-05).
//!
//! Where `[provision.node]` names the cluster's authority and `serve`, it
//! answers ACME there for the premises while the node runs, and publishes the
//! authority's revocation list where `publish` says (`authority.rs`; ADR-0034,
//! amendment 2026-10-22).
//!
//! `--install` lays a node out from its cluster's `cluster.xmip` — a starter
//! where there is none, the node's slice beside it, its data and audit
//! directories — and registers and starts the service `--definition`
//! prints, as `--account` where it is given (`account.rs`), and writes the
//! command line's `cli.toml` beside the programs where there is none,
//! stating that node (`command_line.rs`); `--uninstall`
//! stops and removes the service of the node
//! configured at `<path>` and deletes nothing
//! (`install.rs`). Every package runs these two (ADR-0015, amendment
//! 2026-10-13).
//!
//! The node keeps its runtime store where its configuration's `[store]`
//! says, over `RocksDB`, the one engine, sealed under the platform's key
//! store (ADR-0018, amendments 2026-09-30 and 2026-10-01); a build without
//! `RocksDB`, a store naming a key store this build left out, or one that
//! does not open, is refused as any node that cannot start is. While it
//! serves, its act watch takes each act an operator asked of it through
//! Xmip Storage — a pause or a resume of a Subscription, a Replay, a Retry
//! or a Dismiss — at any node's door (`xmip_runtime::act_watch`; ADR-0014,
//! amendment 2026-11-13), and it publishes what the node says of itself —
//! its health, figures, topology and Subscriptions — to
//! `<data>/snapshot.xmip`, every quarter of a second and at once after an
//! act was taken, where the operation surfaces read it (`publication.rs`;
//! ADR-0018, amendments 2026-09-30 and 2026-10-17). Between them it waits
//! to be told, using no processor (`run.rs`).
//!
//! It declares itself (ADR-0053) — its configuration and its snapshot
//! among what it says — and audits its start, its stop and every failure
//! (`audit.rs`; ADR-0062).

mod account;
mod activation;
mod arguments;
mod audit;
mod authority;
mod built;
mod command_line;
mod console;
#[cfg(windows)]
mod control_manager;
mod definition;
mod install;
mod listening;
mod opened;
mod publication;
mod ready;
mod run;
mod slice;
mod starter;

use std::process::ExitCode;

use xmip_audit::program_audit::ProgramAudit;
use xmip_audit_file::FileSink;

use crate::arguments::{Arguments, Mode, USAGE};

/// The name ADR-0053 gives this program, where its image says nothing else.
const PROGRAM: &str = "xmip-service";

fn main() -> ExitCode {
    // The declaration and the audit say the name the operating system lists
    // this process under, read from its own image (ADR-0053 clause 6).
    let program = std::env::current_exe()
        .ok()
        .as_deref()
        .and_then(std::path::Path::file_stem)
        .and_then(|stem| stem.to_str())
        .map_or_else(|| PROGRAM.to_string(), ToString::to_string);
    // What its audit keeps records in, as it starts: the file sink in the
    // directory XMIP_AUDIT_DIRECTORY names, and the operating system's log of
    // this platform for when audit cannot persist (ADR-0062 clause 3).
    #[cfg(windows)]
    xmip_audit::operating_system_log::hand(xmip_audit_windows_event_log::WindowsEventLog);
    #[cfg(unix)]
    xmip_audit::operating_system_log::hand(xmip_audit_syslog::Syslog);
    let audit = ProgramAudit::new(&program, FileSink::stated(None));
    audit.watch_panics();

    let arguments = match Arguments::parse(std::env::args().skip(1)) {
        Ok(arguments) => arguments,
        Err(problem) => {
            audit::fail(&audit, "start", &format!("{program}: {problem}"));
            eprintln!("{USAGE}");
            return ExitCode::from(xmip_runtime::registration::REFUSED);
        }
    };

    match arguments.mode {
        Mode::Definition => definition::print(&audit, &arguments),
        Mode::Slice => slice::print(&audit, &arguments),
        Mode::Install => install::install(&audit, &arguments),
        Mode::Listening => listening::print(&audit, &arguments),
        Mode::Activation => activation::print(&audit, &arguments),
        Mode::Readiness => ready::print(&audit, &arguments),
        Mode::Uninstall => install::uninstall(&audit, &arguments),
        Mode::Console => console::run(&program, &audit, &arguments),
        #[cfg(windows)]
        Mode::Service => control_manager::run(program, audit, arguments),
        // systemd and launchd stop a service with SIGTERM, which the
        // console's stop already takes.
        #[cfg(not(windows))]
        Mode::Service => console::run(&program, &audit, &arguments),
    }
}
