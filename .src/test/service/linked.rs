//! Every transport this build links carries a file through the node to its
//! own far end (the owner, 2026-11-24: *go through each item and sort it or
//! ask me*). One node, its own Storage node: a file Receive Location over a
//! drop folder, accepting the circumstance, and a Send Port for each linked
//! transport (`far_ends.rs`), each with a Subscription taking the Messages
//! of the file its document is dropped as, so one file dropped in is sent
//! over every transport that carries any bytes at once, a protocol that
//! carries a shape of its own sent a file of its own beside it, and each
//! far end takes what it was sent whole — under the name the file was
//! dropped as, where its technology names what it writes
//! (`Standing::named`). A far end that hands what it took
//! only once its connection is let go is joined after the node stops: a
//! node keeps its connections in its pool while it runs. A transport whose
//! far end is on a link of the kernel's, CAN's or Ethernet's, is carried
//! the same way, by [`carried`], in a namespace that test makes
//! (`namespaced.rs`).
//!
//! A far end that checks a secret does — a broker's or a server's login, an
//! AWS signature, an Azure key, a Google token (`far_ends/secured.rs`) — and
//! so does the POP3 maildrop: each admits only a value drawn for it, which
//! the node presents as the secret its Location names, set on the node
//! through its local operate endpoint once it started, as `Set-XmipSecret`
//! sets one, before the file is dropped (ADR-0019 and ADR-0015, amendments
//! 2026-11-25).
//!
//! A POP3 Location only collects, so it is proven receiving: the node's
//! Receive Location collects a maildrop this test serves, and the node
//! carries the mail to a file Send Port.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use xmip_runtime::plane::{Outcome, Remote};

use super::far_ends::{self, BOUND, Standing};
#[cfg(feature = "transport-pop3")]
use super::far_ends::{DOCUMENT, drawn};
use super::folder::{dropped, named, quoted};
use super::{Ending, command, exited, heard, lines, node_scope, stop, test_cluster};
#[cfg(feature = "transport-pop3")]
use super::{told, watched};

/// The node: `inbox` received from, and each of `standing` a Send Port with
/// a Subscription of its own taking the Messages of the file its document
/// is dropped as (`Standing::file`).
fn configuration(directory: &Path, inbox: &Path, standing: &[Standing]) -> String {
    let (cluster, node) = (&test_cluster().name, &test_cluster().node(0).name);
    let mut ports = String::new();
    let mut declared = String::new();
    for one in standing {
        let name = quoted(one.name);
        let (node, address) = (quoted(node), quoted(&one.address));
        let written = writeln!(
            ports,
            "\n[[applications.send_ports]]\nname = {name}\nnode = {node}\naddress = {address}"
        );
        written.expect("a String takes it");
        if let Some((secret, _)) = &one.secret {
            writeln!(ports, "secret = {}", quoted(secret)).expect("a String takes it");
        }
        if !one.settings.is_empty() {
            ports.push_str("[applications.send_ports.settings]\n");
        }
        for (key, value) in &one.settings {
            writeln!(ports, "{key} = {value}").expect("a String takes it");
        }
        let written = writeln!(
            declared,
            "\n[[xmip_applications.send_ports]]\nname = {name}\n\n\
             [[xmip_applications.subscriptions]]\nid = {name}\n\
             destination = {{ send-port = {name} }}\n\
             filter = \"xmip.transport.mechanism = 'circumstance' and file.name = '{}'\"",
            one.file()
        );
        written.expect("a String takes it");
    }
    format!(
        "roles = \"executing, storage\"\n\n[service]\nname = \"xmip-{node}\"\n\
         cluster_name = \"{cluster}\"\nnode_name = \"{node}\"\n\n\
         [tuning]\nsend_scan = \"50ms\"\nreceive_backoff = \"50ms\"\n\n\
         [[applications]]\nname = \"Linked\"\n\n\
         [[applications.receive_locations]]\nname = \"In\"\nnode = {}\naddress = {}\n\
         [applications.receive_locations.accept]\nmechanism = [\"circumstance\"]\n\
         transport = \"claimed\"\n{ports}\n\
         [[xmip_applications]]\nname = \"Linked\"\n\n\
         [[xmip_applications.receive_ports]]\nname = \"Linked\"\n\n\
         [[xmip_applications.receive_locations]]\nname = \"In\"\nreceive_port = \"Linked\"\n\
         depth = \"light\"\n{declared}\n[operate]\nlocal = {}\n{}",
        quoted(node),
        quoted(&named(inbox)),
        quoted(&super::endpoint(directory)),
        super::operating(),
    )
}

/// Each of `secrets`, a name and its value, set on the node configured in
/// `directory` through its local operate endpoint, as `Set-XmipSecret` sets
/// one, so a Location naming it presents it as it next connects.
fn set(directory: &Path, secrets: &[(String, String)]) {
    let clock = std::sync::Arc::new(xmip_core::SystemClock);
    let surface =
        Remote::local(&super::endpoint(directory), Duration::ZERO, clock).expect("a local surface");
    for (name, value) in secrets {
        let (outcome, said) = surface
            .set_secret(0, &node_scope(), (name, "password", value))
            .expect("the node answers");
        assert_eq!(outcome, Outcome::Taken, "{name}: {said}");
    }
}

/// The node configured in `directory`, started, once it accepts work; its
/// TLS clients trusting the certificates in `trusted` alone where it is
/// given: the file `SSL_CERT_FILE` names, which a client reads in place of
/// the operating system's trust store (`rustls-native-certs`), so a test
/// adds nothing to the machine's store.
fn started(
    directory: &Path,
    text: &str,
    trusted: Option<&Path>,
) -> (std::process::Child, Ending, mpsc::Receiver<String>) {
    let path = xmip_runtime::fixture::configuration_folder(directory).join("node.xmip");
    xmip_runtime::fixture::write_signed(&path, text);
    let mut command = command(&path, directory);
    if let Some(trusted) = trusted {
        command.env("SSL_CERT_FILE", trusted);
    }
    let mut child = command.spawn().expect("xmip-service starts");
    let ending = Ending(Some(child.id()));
    let said = lines(&mut child);
    heard(
        &said,
        &format!("{} accepts work", test_cluster().node_scope(0)),
        Duration::from_secs(20),
    );
    (child, ending, said)
}

/// What `name`'s far end took, or why it took nothing whole of `document`,
/// or took it under another name than `file`, where its far end names what
/// it took (`Standing::named`).
fn judged(
    name: &str,
    document: &str,
    file: Option<&str>,
    taken: xmip_transport::Result<xmip_transport::Taken>,
) -> Option<String> {
    let taken = match taken {
        Ok(taken) => taken,
        Err(failed) => return Some(format!("{name}: {failed}")),
    };
    if taken.bytes != document.as_bytes() {
        let took = String::from_utf8_lossy(&taken.bytes);
        return Some(format!("{name}: took {took:?}"));
    }
    match file {
        Some(file) if !taken.origin_uri.ends_with(&format!("/{file}")) => Some(format!(
            "{name}: took it as {}, not as {file}",
            taken.origin_uri
        )),
        _ => None,
    }
}

#[test]
fn a_file_dropped_in_is_sent_over_every_linked_transport_to_its_own_far_end() {
    carried("service-linked", None, far_ends::every);
}

/// One node in a folder named for `test`, a Send Port for each of what
/// `standing` stands in it, and every document dropped in: each far end
/// takes what it was sent, whole, and under the name it was dropped as
/// where it names what it took (`namespaced.rs` and `encrypted.rs` drive it
/// too). Where `trusted` is given, PEM, the node's TLS clients trust those
/// certificates alone ([`started`]).
pub(crate) fn carried(
    test: &str,
    trusted: Option<&str>,
    standing: impl FnOnce(&Path) -> Vec<Standing>,
) {
    let directory = xmip_file::temporary::Folder::new(test);
    let inbox = directory.join("in");
    std::fs::create_dir_all(&inbox).expect("a drop folder");
    let trust = directory.join("trusted.pem");
    if let Some(trusted) = trusted {
        std::fs::write(&trust, trusted).expect("the certificates trusted");
    }
    let standing = standing(&directory);
    let configured = configuration(&directory, &inbox, &standing);
    let (child, mut ending, said) =
        started(&directory, &configured, trusted.map(|_| trust.as_path()));
    let secrets: Vec<_> = standing
        .iter()
        .filter_map(|one| one.secret.clone())
        .collect();
    set(&directory, &secrets);

    let (took, taking) = mpsc::channel();
    let (mut first, mut last) = (Vec::new(), Vec::new());
    let mut files = BTreeMap::new();
    for one in standing {
        if one.at_close { &mut last } else { &mut first }.push(one.name);
        files.insert(one.file(), one.document);
        let named = one.named.then(|| one.file());
        let took = took.clone();
        std::thread::spawn(move || {
            let _ = took.send((one.name, one.document, named, one.far.take_one()));
        });
    }
    for (file, document) in files {
        dropped(&directory, &inbox, &file, document);
    }
    let mut failed = Vec::new();
    let deadline = Instant::now() + BOUND + Duration::from_secs(5);
    let heard_from = |waited: &mut Vec<&str>, failed: &mut Vec<String>| {
        while !waited.is_empty() {
            let left = deadline.saturating_duration_since(Instant::now());
            let Ok((name, document, named, taken)) = taking.recv_timeout(left) else {
                failed.extend(waited.drain(..).map(|name| format!("{name}: nothing")));
                return;
            };
            waited.retain(|waiting| *waiting != name);
            failed.extend(judged(name, document, named.as_deref(), taken));
        }
    };
    heard_from(&mut first, &mut failed);
    stop(&child);
    heard_from(&mut last, &mut failed);
    heard(&said, "stopped by the console", Duration::from_secs(10));
    assert!(exited(child, Duration::from_secs(10)).success());
    ending.0 = None;
    assert!(
        failed.is_empty(),
        "not carried whole:\n{}",
        failed.join("\n")
    );
}

/// A POP3 Receive Location collects the one mail a maildrop this test
/// serves holds, logging in with the password the secret it names holds,
/// and the node carries it to a file Send Port, whole.
#[cfg(feature = "transport-pop3")]
#[test]
fn a_pop3_receive_location_collects_a_maildrop_through_the_node() {
    let directory = xmip_file::temporary::Folder::new("service-pop3");
    let out = directory.join("out");
    std::fs::create_dir_all(&out).expect("a send folder");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a maildrop's port");
    let at = listener.local_addr().expect("its address").to_string();
    let password = drawn();
    let check = xmip_net::login::only("probe", password.clone());
    let maildrop = std::thread::spawn(move || {
        let mail = vec![DOCUMENT.into()];
        xmip_transport_pop3::Session::accept(&listener, mail, check, Some(BOUND))
            .and_then(xmip_transport_pop3::Session::serve)
    });
    let (cluster, node) = (&test_cluster().name, &test_cluster().node(0).name);
    let text = format!(
        "roles = \"executing, storage\"\n\n[service]\nname = \"xmip-{node}\"\n\
         cluster_name = \"{cluster}\"\nnode_name = \"{node}\"\n\n\
         [tuning]\nreceive_backoff = \"50ms\"\n\n\
         [[applications]]\nname = \"Mail\"\n\n\
         [[applications.receive_locations]]\nname = \"In\"\nnode = {}\naddress = {}\n\
         secret = \"linked.pop3\"\n\
         [applications.receive_locations.settings]\nuser = \"probe\"\n\
         [applications.receive_locations.accept]\nmechanism = [\"circumstance\"]\n\
         transport = \"claimed\"\n\n\
         [[applications.send_ports]]\nname = \"Out\"\nnode = {}\naddress = {}\n\n\
         [[xmip_applications]]\nname = \"Mail\"\n\n\
         [[xmip_applications.receive_ports]]\nname = \"Mail\"\n\n\
         [[xmip_applications.receive_locations]]\nname = \"In\"\nreceive_port = \"Mail\"\n\
         depth = \"light\"\n\n[[xmip_applications.send_ports]]\nname = \"Out\"\n\n\
         [[xmip_applications.subscriptions]]\nid = \"onward\"\n\
         destination = {{ send-port = \"Out\" }}\n\
         filter = \"xmip.transport.mechanism = 'circumstance'\"\n\n\
         [operate]\nlocal = {}\n{}",
        quoted(node),
        quoted(&format!("pop3://{at}")),
        quoted(node),
        quoted(&named(&out)),
        quoted(&super::endpoint(&directory)),
        super::operating(),
    );
    let (child, mut ending, said) = started(&directory, &text, None);
    set(&directory, &[("linked.pop3".to_string(), password)]);
    let (changed, _watch) = watched(&out);
    let sent = || {
        std::fs::read_dir(&out).map_or_default(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| !entry.file_name().to_string_lossy().contains(".xmip-"))
                .filter_map(|entry| std::fs::read(entry.path()).ok())
                .collect::<Vec<_>>()
        })
    };
    told(&changed, Instant::now() + BOUND, || !sent().is_empty());

    assert_eq!(sent(), [DOCUMENT.as_bytes()], "the mail, whole");
    assert!(maildrop.join().expect("the maildrop").is_ok(), "collected");
    stop(&child);
    heard(&said, "stopped by the console", Duration::from_secs(10));
    assert!(exited(child, Duration::from_secs(10)).success());
    ending.0 = None;
}
