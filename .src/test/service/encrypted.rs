//! An https Send Location reaches its far end in TLS, through the assembled
//! service (open problem 171; ADR-0015, amendment 2026-12-02): HTTP and
//! what rides on it are linked with Xmip's own TLS
//! (`xmip-core-library-tls`), and a Location chooses http or https by its
//! address alone. The far end is HTTP/1.1 inside that TLS on loopback,
//! presenting the test authority's certificate for `127.0.0.1`
//! (`xmip_runtime::fixture::Authority`), and takes what the one request it
//! is sent carries; the node trusts that authority alone
//! (`linked::carried`). A Receive Location riding on HTTP terminates no TLS
//! yet (ADR-0033, amendment 2026-11-13), so the node is sent to here, not
//! through.

use std::io::{BufReader, Write};
use std::net::TcpListener;
use std::sync::Arc;

use xmip_runtime::fixture::Authority;
use xmip_transport::{FarEnd, Taken, TransportError};

use super::far_ends::{BOUND, Standing};

/// HTTP/1.1 inside Xmip's TLS on loopback, waiting for its one request.
struct Guarded {
    listener: TcpListener,
    address: String,
    served: Arc<xmip_tls::ServerConfig>,
}

impl Guarded {
    /// Standing on loopback, presenting `certificate` with `key`, PEM.
    fn stood(certificate: &str, key: &str) -> Self {
        let served = xmip_tls::server_config(certificate.as_bytes(), key.as_bytes())
            .expect("the far end's TLS");
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port on loopback");
        let address = listener.local_addr().expect("its address").to_string();
        Self {
            listener,
            address,
            served: Arc::new(served),
        }
    }
}

/// `what` failed at the far end, as a transport says so.
fn failed(what: &str, error: impl std::fmt::Display) -> TransportError {
    xmip_transport::error::protocol_error(format!("{what}: {error}"))
}

impl FarEnd for Guarded {
    fn address(&self) -> &str {
        &self.address
    }

    fn take_one(self: Box<Self>) -> xmip_transport::Result<Taken> {
        let (tcp, _) = xmip_transport::socket::accept_tcp(&self.listener, Some(BOUND))?;
        let guarded = xmip_tls::server(tcp, self.served).map_err(|e| failed("the handshake", e))?;
        let mut reader = BufReader::new(guarded);
        let request = xmip_net::http::read_request(&mut reader)
            .map_err(|e| failed("the request", e))?
            .ok_or_else(|| failed("the request", "the node sent none"))?;
        let guarded = reader.get_mut();
        let answer = xmip_net::http::Response::new(200);
        xmip_net::http::write_response(guarded, &answer).map_err(|e| failed("the answer", e))?;
        guarded.conn.send_close_notify();
        guarded.flush().map_err(|e| failed("the answer", e))?;
        let origin = format!("https://{}{}", self.address, request.path);
        Ok(Taken::new(origin, request.body))
    }
}

#[test]
fn an_https_send_location_reaches_its_far_end_in_tls() {
    let authority = Authority::new();
    let (certificate, key, anchor) = authority.pem("far-end");
    let far = Guarded::stood(&certificate, &key);
    super::linked::carried("service-https", Some(&anchor), move |_| {
        let address = "https://{far}/probe";
        vec![Standing::new("https", Box::new(far), address, &[], false)]
    });
}
