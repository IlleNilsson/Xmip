//! `--listening`: each port the node's configuration listens on, one line
//! each, `<port>/<protocol> <listener>` — what an environment opens its
//! firewall for, and nothing else (ADR-0015, amendment 2026-10-21). The
//! environment templates ask this and never read the configuration
//! themselves.
//!
//! What listens is what the configuration says: the operate listener at
//! `[operate] listen`, the Storage listener at `[storage] listen` where the
//! node declares the Storage role, and each started Receive Location, its
//! own and its bindings', whose address names a port and whose technology
//! waits for what is sent to it — never one that goes to look, as an SFTP
//! Location fetching from a far end does — over what its technology says it
//! listens over, TCP or UDP (`LinkedTransport::listens`). The cluster's
//! authority, where `[provision.node]` serves it, listens at its `serve`
//! and `publish` addresses (ADR-0034, amendment 2026-10-22). Each port is
//! said once for each protocol, so a TCP and a UDP Location on one port are
//! both said. Until 2026-12-05 every port was said over TCP, a UDP
//! Location's too, and a port once whatever listened on it (ADR-0015,
//! amendment 2026-12-05; open problem 173).

use std::process::ExitCode;

use xmip_audit::program_audit::ProgramAudit;
use xmip_configure::XmipConfigurationDocument;
use xmip_runtime::registration::REFUSED;
use xmip_transport::Carrier;

use crate::arguments::Arguments;
use crate::audit;

/// Print the ports, or refuse in words.
pub fn print(audit: &ProgramAudit, arguments: &Arguments) -> ExitCode {
    match xmip_runtime::start::read(&arguments.configuration) {
        Ok((document, _, _)) => {
            for line in listening(&document) {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(unread) => {
            audit::fail(
                audit,
                "listening",
                &format!("xmip-service: {}", unread.reason),
            );
            ExitCode::from(REFUSED)
        }
    }
}

/// The node's listeners, `<port>/<tcp|udp> <listener>`, in the order the
/// configuration says them, each port once for each protocol.
fn listening(document: &XmipConfigurationDocument) -> Vec<String> {
    let node = &document.service.node_name;
    let mut said: Vec<(u16, Carrier, String)> = Vec::new();
    let operate = document
        .operate
        .as_ref()
        .and_then(|operate| operate.listen.as_deref());
    if let Some(port) = operate.and_then(port_of) {
        said.push((port, Carrier::Tcp, "operate".to_string()));
    }
    // Only a node declaring the Storage role serves Xmip Storage.
    let roles = xmip_node::NodeRole::declared(document.roles.as_deref().unwrap_or(""));
    let stores = roles.is_ok_and(|roles| roles.contains(&xmip_node::NodeRole::Storage));
    let storage = document.storage.listen.as_deref().filter(|_| stores);
    if let Some(port) = storage.and_then(port_of) {
        said.push((port, Carrier::Tcp, "storage".to_string()));
    }
    for (address, what) in crate::authority::listens(&document.provision) {
        if let Some(port) = port_of(&address) {
            said.push((port, Carrier::Tcp, what.to_string()));
        }
    }
    let own = document.receive_locations.iter();
    let bound = document
        .applications
        .iter()
        .flat_map(|application| &application.receive_locations)
        .filter(|bound| bound.node == *node)
        .map(|bound| &bound.location);
    let linked = crate::built::transports();
    // A Location whose technology goes to look — a folder, an SFTP server
    // it fetches from — listens on nothing, whatever port its address names;
    // one no linked technology chooses is said over TCP.
    let listens = |location: &xmip_configure::ConfiguredLocation| {
        linked
            .iter()
            .find(|one| one.chosen_by(location))
            .map_or(Some(Carrier::Tcp), |one| one.listens(location))
    };
    for location in own.chain(bound).filter(|location| location.start) {
        let Some(carrier) = listens(location) else {
            continue;
        };
        if let Some(port) = port_of(&location.address) {
            let listener = format!("receive location {}", location.name);
            said.push((port, carrier, listener));
        }
    }
    let mut seen = Vec::new();
    said.into_iter()
        .filter(|(port, carrier, _)| {
            let first = !seen.contains(&(*port, *carrier));
            seen.push((*port, *carrier));
            first
        })
        .map(|(port, carrier, listener)| format!("{port}/{carrier} {listener}"))
        .collect()
}

/// The port an address names: `host:port`, `[v6]:port`, or the authority of
/// `scheme://host:port/path`. None for a path or an address with no port.
fn port_of(address: &str) -> Option<u16> {
    let authority = address
        .split_once("://")
        .map_or(address, |(_, rest)| rest)
        .split(['/', '?'])
        .next()?;
    let (_, port) = authority.rsplit_once(':')?;
    port.parse().ok().filter(|port| *port > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_is_read_from_every_address_that_names_one() {
        assert_eq!(port_of("0.0.0.0:7401"), Some(7401));
        assert_eq!(port_of("[::]:7401"), Some(7401));
        assert_eq!(port_of("http://0.0.0.0:8080/orders"), Some(8080));
        assert_eq!(port_of("/var/xmip/in"), None);
        assert_eq!(port_of("D:/Xmip/in"), None);
        assert_eq!(port_of("host:0"), None);
    }

    #[cfg(feature = "transport-sftp")]
    #[test]
    fn a_location_fetching_from_the_parties_far_end_listens_on_nothing() {
        let cluster = xmip_configure::fixture::test_cluster();
        let node = cluster.with_role("receiving").name.clone();
        let file = format!(
            "[nodes.{node}]\nroles = \"receiving\"\n\
             [[xmip_applications]]\nname = \"Orders\"\n\
             [[xmip_applications.receive_ports]]\nname = \"In\"\n\
             [[xmip_applications.receive_locations]]\nname = \"From A\"\nreceive_port = \"In\"\n\
             depth = \"light\"\n"
        );
        let far = ["10.77.0.1".to_string()];
        let placed =
            xmip_configure::placed::at_far_ends(&file, std::slice::from_ref(&node), &far, false)
                .expect("placed");
        let text = xmip_configure::slice_named(&placed, &node, "listening").expect("slices");
        let document = xmip_configure::parse_toml(&text).expect("reads");
        assert!(
            listening(&document).is_empty(),
            "{:?}",
            listening(&document)
        );
    }

    /// A Receive Location the far ends push to listens on its own port, so
    /// its machine's firewall opens it.
    #[cfg(feature = "transport-http")]
    #[test]
    fn a_location_the_far_ends_push_to_listens_on_its_port() {
        let cluster = xmip_configure::fixture::test_cluster();
        let node = cluster.with_role("receiving").name.clone();
        let file = format!(
            "[nodes.{node}]\nroles = \"receiving\"\n\
             [[xmip_applications]]\nname = \"Orders\"\n\
             [[xmip_applications.receive_ports]]\nname = \"In\"\n\
             [[xmip_applications.receive_locations]]\nname = \"From A\"\nreceive_port = \"In\"\n\
             depth = \"light\"\n"
        );
        let far = ["external-RX1".to_string()];
        let placed =
            xmip_configure::placed::at_far_ends(&file, std::slice::from_ref(&node), &far, true)
                .expect("placed");
        let text = xmip_configure::slice_named(&placed, &node, "listening").expect("slices");
        let document = xmip_configure::parse_toml(&text).expect("reads");
        let said = listening(&document);
        assert!(
            said.iter().any(|line| line.starts_with("7480/tcp")),
            "{said:?}"
        );
    }

    /// A Receive Location waiting for datagrams is said over UDP, so its
    /// machine's firewall opens UDP and a container publishes UDP; a TCP
    /// Location on the same port is said beside it, not folded into it.
    #[cfg(feature = "transport-udp")]
    #[test]
    fn a_udp_location_is_said_over_udp_beside_a_tcp_one_on_its_port() {
        let cluster = xmip_configure::fixture::test_cluster();
        let node = cluster.with_role("receiving").name.clone();
        let file = format!(
            "[operate]\nlisten = \"0.0.0.0:7401\"\ncertificate = \"node.pem\"\n\
             key = \"node.key\"\nanchors = \"anchors.pem\"\n\
             [[receive_locations]]\nname = \"readings\"\naddress = \"udp://0.0.0.0:5140\"\n\
             [[receive_locations]]\nname = \"orders\"\naddress = \"tcp://0.0.0.0:5140\"\n\
             [[receive_locations]]\nname = \"again\"\naddress = \"udp://0.0.0.0:5140\"\n\
             [nodes.{node}]\nroles = \"receiving\"\n"
        );
        let text = xmip_configure::slice_named(&file, &node, "listening").expect("slices");
        let document = xmip_configure::parse_toml(&text).expect("reads");
        assert_eq!(
            listening(&document),
            [
                "7401/tcp operate",
                "5140/udp receive location readings",
                "5140/tcp receive location orders"
            ],
            "one line for each port and protocol"
        );
    }

    #[test]
    fn the_operate_listener_and_each_started_receive_location_with_a_port_listen() {
        let cluster = xmip_configure::fixture::test_cluster();
        let node = cluster.node(0).name.clone();
        let other = cluster.with_role("receiving").name.clone();
        let file = format!(
            "[operate]\nlisten = \"0.0.0.0:7401\"\ncertificate = \"node.pem\"\n\
             key = \"node.key\"\nanchors = \"anchors.pem\"\n\
             [[receive_locations]]\nname = \"orders\"\naddress = \"tcp://0.0.0.0:9100\"\n\
             [[receive_locations]]\nname = \"stopped\"\nstart = false\n\
             address = \"tcp://0.0.0.0:9101\"\n\
             [[receive_locations]]\nname = \"drop\"\naddress = \"/var/xmip/in\"\n\
             [storage]\nlisten = \"0.0.0.0:7443\"\n\
             [nodes.{node}]\nroles = \"storage\"\n[nodes.{other}]\nroles = \"receiving\"\n"
        );
        let text = xmip_configure::slice_named(&file, &node, "listening").expect("slices");
        let document = xmip_configure::parse_toml(&text).expect("reads");
        assert_eq!(
            listening(&document),
            [
                "7401/tcp operate",
                "7443/tcp storage",
                "9100/tcp receive location orders"
            ]
        );
        let text = xmip_configure::slice_named(&file, &other, "listening").expect("slices");
        let document = xmip_configure::parse_toml(&text).expect("reads");
        assert!(
            !listening(&document).contains(&"7443/tcp storage".to_string()),
            "only a node declaring the Storage role serves it"
        );
    }
}
