//! `xmip-service` started in a console over loopback, as an operating
//! system or a terminal starts it: what every test of both programs that
//! start it — `xmip-service` and the timing program `measured` — starts, tells,
//! hears and stops it with, here once.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use xmip_net::fixture::unheld;
use xmip_observe::Act;
use xmip_runtime::directory_watch::DirectoryWatch;
use xmip_runtime::plane::{Outcome, Remote};
use xmip_transport::Transport;

/// The Loopback Application, as its section of the node's configuration.
pub(crate) const APPLICATION: &str = r#"
[[xmip_applications]]
name = "Loopback"

[[xmip_applications.receive_ports]]
name = "Loopback"

[[xmip_applications.receive_locations]]
name = "In"
receive_port = "Loopback"
depth = "light"

[[xmip_applications.send_ports]]
name = "Out"

[[xmip_applications.subscriptions]]
id = "onward"
destination = { send-port = "Out" }
filter = "xmip.transport.mechanism = 'circumstance'"
"#;

/// The test cluster, read once: a publication's poll asks for its node.
pub(crate) fn test_cluster() -> &'static xmip_configure::fixture::TestCluster {
    static CLUSTER: std::sync::LazyLock<xmip_configure::fixture::TestCluster> =
        std::sync::LazyLock::new(xmip_configure::fixture::test_cluster);
    &CLUSTER
}

/// The node the service runs as: the test cluster's first node, by name.
pub(crate) fn node_name() -> String {
    test_cluster().node(0).name.clone()
}

/// The node the service runs as, by its scope.
pub(crate) fn node_scope() -> String {
    test_cluster().node_scope(0)
}

/// Who acts at the node's local endpoint: the account this test runs as,
/// as the operating system names it.
pub(crate) fn operator() -> String {
    xmip_runtime::plane::local::running_as().expect("this test's account")
}

/// `[operate]`'s line listing [`operator`] as an Operator.
pub(crate) fn operating() -> String {
    format!("operators = ['{}']\n", operator())
}

/// The configuration at `configuration`, as [`written`] wrote it, listing
/// [`operator`] as an Operator, signed again.
pub(crate) fn operated(configuration: &Path) {
    let text = xmip_runtime::fixture::unsigned(configuration);
    xmip_runtime::fixture::write_signed(configuration, &format!("{text}{}", operating()));
}

/// The test cluster's first node takes both ends: a tcp Receive Location
/// on `receive` and a tcp Send Port to `far`. Its Location waits a tenth
/// of a second per receive, which is what bounds the drain. It declares the
/// storage role, so it keeps Xmip Storage itself; its data — its own
/// Storage node, its keys, its pin and its active
/// configuration — is in the default data directory, the `data` beside its
/// configuration folder ([`written`]).
pub(crate) fn node(receive: &str, far: &str) -> String {
    let cluster = &test_cluster().name;
    let node = node_name();
    format!(
        r#"roles = "executing, storage"

[service]
name = "xmip-{node}"
cluster_name = "{cluster}"
node_name = "{node}"

[[applications]]
name = "Loopback"

[[applications.receive_locations]]
name = "In"
node = "{node}"
address = "tcp://{receive}"
[applications.receive_locations.settings]
timeout = "100ms"

[[applications.send_ports]]
name = "Out"
node = "{node}"
address = "tcp://{far}"
{APPLICATION}"#
    )
}

/// The service's stdout, line by line, on a channel.
pub(crate) fn lines(child: &mut Child) -> Receiver<String> {
    let stdout = child.stdout.take().expect("piped");
    let (said, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if said.send(line).is_err() {
                return;
            }
        }
    });
    lines
}

/// The first line containing `words`, within `bound`.
pub(crate) fn heard(lines: &Receiver<String>, words: &str, bound: Duration) -> String {
    let deadline = Instant::now() + bound;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match lines.recv_timeout(left) {
            Ok(line) if line.contains(words) => return line,
            Ok(_) => {}
            Err(error) => panic!("never said '{words}': {error}"),
        }
    }
}

/// The process's exit, within `bound`.
pub(crate) fn exited(child: Child, bound: Duration) -> ExitStatus {
    let (done, exit) = mpsc::channel();
    let mut child = child;
    std::thread::spawn(move || {
        let _ = done.send(child.wait());
    });
    exit.recv_timeout(bound)
        .expect("it exits within the bound")
        .expect("its status")
}

cfg_select! {
    unix => {
        /// Stop it the way a service manager does on Linux and macOS.
        pub(crate) fn stop(child: &Child) {
            let sent = Command::new("kill")
                .args(["-TERM", &child.id().to_string()])
                .status()
                .expect("kill runs");
            assert!(sent.success(), "SIGTERM sent");
        }
    }
    windows => {
        /// Press Ctrl+Break in its console: the console stop that reaches one
        /// process group alone, where Ctrl+C reaches every process on the
        /// console and is ignored by a group of its own. Sending a console
        /// control event is a call into kernel32 no safe Rust crate makes, and
        /// this estate writes no unsafe outside the files it lists (ADR-0050),
        /// so PowerShell makes it: it leaves its own console, attaches to the
        /// service's and raises the event in the service's group.
        pub(crate) fn stop(child: &Child) {
            let script = format!(
                "$k = Add-Type -Name Console -Namespace XmipStop -PassThru -MemberDefinition '\
                 [DllImport(\"kernel32.dll\")] public static extern bool FreeConsole(); \
                 [DllImport(\"kernel32.dll\")] public static extern bool AttachConsole(uint p); \
                 [DllImport(\"kernel32.dll\")] public static extern bool \
                 GenerateConsoleCtrlEvent(uint e, uint g);'; \
                 [void]$k::FreeConsole(); \
                 if (-not $k::AttachConsole({pid})) {{ exit 3 }}; \
                 if (-not $k::GenerateConsoleCtrlEvent(1, {pid})) {{ exit 4 }}; exit 0",
                pid = child.id()
            );
            let sent = Command::new("pwsh")
                .args(["-NoProfile", "-NonInteractive", "-Command", &script])
                .status()
                .expect("pwsh runs");
            assert!(sent.success(), "Ctrl+Break pressed: {sent}");
        }
    }
    _ => {}
}

/// A console of its own that nobody sees, and on Windows a process group of
/// its own, so the console stop reaches the service alone.
pub(crate) fn spawned(configuration: &Path, directory: &Path) -> Child {
    command(configuration, directory)
        .spawn()
        .expect("xmip-service starts")
}

/// `xmip-service` on `configuration`, as [`spawned`] starts it, for a test
/// that sets more of its environment before it starts it.
pub(crate) fn command(configuration: &Path, directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xmip-service"));
    command
        .args(["--configuration", configuration.to_str().expect("UTF-8")])
        .args(["--console", "--purpose", "test"])
        .env("XMIP_AUDIT_DIRECTORY", directory.join("audit"))
        .env("XMIP_PROCESS_DIRECTORY", directory.join("process"))
        // Its input held open for as long as the child is, which a test
        // ends to stop it (`console.rs`); Ctrl+Break is what these press.
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    command
}

/// Ends the service where the test failed before it did, so a failing test
/// leaves nothing running and nothing holding its output open.
pub(crate) struct Ending(pub(crate) Option<u32>);

impl Drop for Ending {
    fn drop(&mut self) {
        if let Some(pid) = self.0 {
            let pid = pid.to_string();
            let _ = if cfg!(windows) {
                Command::new("taskkill").args(["/F", "/PID", &pid]).status()
            } else {
                Command::new("kill").args(["-KILL", &pid]).status()
            };
        }
    }
}

/// The node's configuration in `directory`'s configuration folder
/// (`fixture::configuration_folder`), so its data, the pin and the active
/// configuration it keeps included, is `directory`'s own `data`; its local
/// operate endpoint — which always starts — named for the directory, so
/// tests running at once never meet on `xmip-<node>`. `[operate]` is its
/// last table: a test adds a key to it by adding a line.
pub(crate) fn written(directory: &Path, receive: &str) -> PathBuf {
    let path = xmip_runtime::fixture::configuration_folder(directory).join("node.xmip");
    let text = format!(
        "{}\n[operate]\nlocal = \"{}\"\n",
        node(receive, &unheld().to_string()),
        endpoint(directory)
    );
    xmip_runtime::fixture::write_signed(&path, &text);
    path
}

/// The local endpoint the node configured in `directory` is called: the
/// random end of the name `xmip_file::temporary::Folder` gave the
/// directory, the test's own and short enough for a Unix socket's path,
/// which holds the name twice.
pub(crate) fn endpoint(directory: &Path) -> String {
    let name = directory.file_name().and_then(|name| name.to_str());
    let name = name.expect("a directory of its own");
    name.rsplit('-').next().unwrap_or(name).to_string()
}

/// Ask `act` of the Subscription `onward` at the node configured in
/// `directory`, as [`operator`], at its door on its local endpoint, through
/// `surface` where one is held: what came of it and the node's sentence.
pub(crate) fn acted(directory: &Path, act: Act, surface: Option<&Remote>) -> (Outcome, String) {
    let opened;
    let surface = if let Some(surface) = surface {
        surface
    } else {
        let clock = std::sync::Arc::new(xmip_core::SystemClock);
        opened = Remote::local(&endpoint(directory), Duration::ZERO, clock).expect("a surface");
        &opened
    };
    let asked = ("subscription", "onward", act.word());
    surface
        .act(0, &node_scope(), asked)
        .expect("the node answers")
}

/// `directory` watched: a word on the channel each time it changes, until
/// the watch is dropped.
pub(crate) fn watched(directory: &Path) -> (Receiver<()>, DirectoryWatch) {
    let (tell, told) = mpsc::channel();
    let watch = DirectoryWatch::spawn(directory, move || {
        let _ = tell.send(());
    })
    .expect("watched");
    (told, watch)
}

/// When `holds` first held, asked at once and again each time the
/// directory behind `changed` changes; `None` where it did not by
/// `deadline`.
pub(crate) fn told(
    changed: &Receiver<()>,
    deadline: Instant,
    holds: impl Fn() -> bool,
) -> Option<Instant> {
    loop {
        if holds() {
            return Some(Instant::now());
        }
        let left = deadline.checked_duration_since(Instant::now())?;
        if changed.recv_timeout(left).is_err() {
            return holds().then(Instant::now);
        }
    }
}

/// How many Messages a test carries through the node.
pub(crate) const MESSAGES: u64 = 50;

/// Send one Message, once: a node's Receive Location listens from the
/// moment it says it accepts work (the owner, 2026-11-16, *Bind at open*).
pub(crate) fn deliver(address: &str, payload: &[u8]) {
    xmip_transport_tcp::TcpTransport::loopback()
        .send(address, payload)
        .unwrap_or_else(|failed| panic!("nothing took it at {address}: {failed:?}"));
}

pub(crate) fn declarations(directory: &Path) -> Vec<String> {
    std::fs::read_dir(directory.join("process")).map_or_default(|entries| {
        entries
            .flatten()
            .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
            .collect()
    })
}
