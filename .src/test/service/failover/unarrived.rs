//! Where the files a failover test is missing stand once its bound has
//! passed, so a failure says whether they are lost or late (open problems 84
//! and 161).

use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

use xmip_observe::Publication;
use xmip_runtime::plane::Remote;

use super::{CARRY, HALF, declaring, listed, local_of};

/// What `node`, configured beneath `directory`, publishes of its Receive
/// Locations, its Send Ports and its Storage, asked at its local endpoint.
fn published(directory: &Path, node: &str) -> String {
    let clock = std::sync::Arc::new(xmip_core::SystemClock);
    let read = Remote::local(&local_of(directory, node), Duration::ZERO, clock)
        .and_then(|remote| remote.publication())
        .and_then(|(_, text)| Publication::read(&text));
    let publication = match read {
        Ok(publication) => publication,
        Err(why) => return format!("\n{node} published nothing: {why}"),
    };
    let parts = ["/send/", "/receive/", "/storage"];
    let shown = |scope: &str| parts.iter().any(|part| scope.contains(part));
    let mut said = format!("\n{node} published:");
    for record in &publication.records {
        if shown(&record.scope) {
            let (scope, health) = (&record.scope, record.health);
            let _ = write!(said, "\n  {scope} {health:?}: {}", record.evidence);
        }
    }
    for count in &publication.counts {
        if shown(&count.scope) {
            let (scope, counted, value) = (&count.scope, &count.counted, count.value);
            let _ = write!(said, "\n  {scope} {counted:?} = {value}");
        }
    }
    said
}

/// Where the files not in `arrived` stand once the bound has passed: what
/// lies in `drop`, as dropped or claimed by the receiving node, what each
/// node still running publishes — a successor not promoted says why — and
/// the last of what each node beneath `directory` audited.
pub(super) fn unarrived(directory: &Path, drop: &Path, arrived: &[String]) -> String {
    let missing: Vec<String> = (0..2 * HALF)
        .map(|n| format!("order-{n}.edi"))
        .filter(|name| !arrived.contains(name))
        .collect();
    let mut said = format!(
        "{} not sent within {CARRY:?}: {missing:?}\nin the drop directory: {:?}",
        missing.len(),
        listed(drop)
    );
    let storage = declaring("storage").into_iter().take(2);
    let carriers = ["receiving", "sending"].map(|role| declaring(role)[0].clone());
    for node in storage.chain(carriers) {
        said.push_str(&published(directory, &node));
    }
    for node in listed(directory) {
        let audit = directory.join(&node).join("audit").join("audit.toml");
        let Ok(text) = std::fs::read_to_string(&audit) else {
            continue;
        };
        let messages: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("message = "))
            .collect();
        let last = &messages[messages.len().saturating_sub(40)..];
        let _ = write!(
            said,
            "\n{node} audited, last {}:\n{}",
            last.len(),
            last.join("\n")
        );
    }
    said
}
