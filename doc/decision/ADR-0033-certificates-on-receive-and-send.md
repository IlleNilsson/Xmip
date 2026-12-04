# ADR-0033: Certificates on Receive and Send, Let's Encrypt prioritized

- Status: Accepted
- Date: 2026-09-05
- Related: ADR-0019 (identity, parties, direction), ADR-0022 (identity classes),
  ADR-0010 (contract and transport boundaries), ADR-0028 (the System Tests'
  injected faults), ADR-0034 (provisioning versus usage — this record is the
  *usage* half; provisioning, including where Let's Encrypt fits, is there)

## In brief

- Theme: Identity and security
- Subject: Certificate identity is the first mechanism built, provisioned by ACME
- Name: Certificates on Receive and Send
- Order: 5
- Concepts: Certificates, mutual-TLS; ACME, Let's Encrypt; TLS session resumption; secure scheme on a receive riding on HTTP

**Certificate identity is the first authentication mechanism Xmip implements,
on both directions: a Receive Location verifies the certificate a caller
presents, and a Send Location presents one. And provisioning those certificates
prioritizes ACME — Let's Encrypt — among the identity protocols.** Twenty-eight
mechanisms are declared and none is built (the survey, 2026-09-05); this picks
the order, starting with certificates.

## Context

The owner's requirement, 2026-09-05: *incorporate certificates on Receive and
Send, and make Let's Encrypt a priority amongst the identity protocols.* The
identity model is thorough and unimplemented — `core/mechanism/declared.rs` names
`mutual-tls`, `certificate`, `oauth2`, `password` and the rest; the
`Authenticator` gate and `Acceptance` (closed set) are built; no concrete
authenticator exists. This decides what gets built first.

Where certificate proof lives matters. A `mutual-tls` handshake is proven at the
transport layer — the TLS stack verifies the peer certificate before a byte of
content is read — so the authenticate gate's job for it is to record what the
transport already proved, not to redo cryptography. `certificate` (an X.509
outside a TLS handshake — S/MIME in AS2, an OPC UA instance certificate) is
proven where the content is. The transport crate carries a client-only rustls
path today (`http/tls.rs`); server TLS and client-certificate presentation are
not built.

## Decision

### 1. Certificate identity is built first, both directions

- **Receive** — a Receive Location can require and verify a peer certificate.
  For `mutual-tls` the transport's TLS server requests and verifies the client
  certificate during the handshake and hands the proven subject to the gate; for
  `certificate` the presented X.509 is verified where the content arrives — and,
  since 2026-11-11, proven only with its sender's signature over this arrival
  (ADR-0019, amendment 2026-11-11). The
  verified subject becomes the [`Presented`] value the `Acceptance` gate checks.
- **Send** — a Send Location presents a client certificate: the transport's TLS
  client is configured with a key pair, so the far end can authenticate Xmip.

The gate and `Acceptance` are unchanged; what is new is the transport growing a
**server TLS** path and **client-certificate** presentation, and two concrete
`Authenticator`s (`mutual-tls`, `certificate`) that surface what was proven.

### 1a. Identification, Authentication, Authorization stay three stages

A certificate touches all three, and they are not the same question — the estate
keeps them in three capabilities and this work keeps that line (ADR-0019):

- **Identification** (`xmip-core-identify`) — *who is claimed.* The certificate's
  subject or SAN is a claimed identity, a [`Presented`] value. Extracting it is
  not proving it.
- **Authentication** (`xmip-core-authenticate`) — *does the claim hold.* The TLS
  handshake or the certificate chain proves the subject cryptographically →
  `Verified::Proven`. This is the substrate the server-TLS work in clause 1
  builds.
- **Authorization** (`xmip-core-authorize`) — *what may that proven party do.*
  Whether it may use this Receive or Send Location, this operation. A proven
  identity is not a permission (ADR-0009).

A certificate that is identified but not authenticated is a claim, not a caller;
a caller that is authenticated but not authorized is refused with the reason. The
three never collapse into one check, and this holds for every mechanism, not just
certificates.

### 2. Provisioning prioritizes ACME (Let's Encrypt)

The Receive side needs server certificates. Among the ways to obtain them, **ACME
(RFC 8555 — Let's Encrypt) is prioritized**: an Xmip node can obtain and renew
its own certificate rather than an operator installing one by hand. It is a
capability of its own (`xmip-core-authenticate-acme`, or the certificate
module's provisioning half), not a transport.

### 3. Let's Encrypt is one source, not the story

Recorded already in ADR-0028 and restated here as a constraint on clause 2: ACME
with Let's Encrypt issues **public, domain-validated** certificates over HTTP. It
does not cover mutual-TLS against a private Party, an internal certificate
authority, client certificates, or any non-public endpoint. Those remain, and
for high-assurance Party integration the **internal CA + mutual-TLS** path is
the default; Let's Encrypt is prioritized for the public edge, not made
universal.

### 4. The build order

1. Server TLS in the transport (accept a TLS connection with a server cert).
2. Client-certificate verification on the server side — `mutual-tls` on Receive.
3. Client-certificate presentation on the send side — `mutual-tls` on Send.
4. The `mutual-tls` and `certificate` `Authenticator`s surfacing the proof.
5. ACME provisioning of the server certificate — Let's Encrypt.

Each is security-critical and lands on its own, tested, rather than as one drop.

## Consequences

- The transport crate's `tls` feature grows a server path; it stops being
  client-only. Its crypto still comes from rustls, the one place the estate
  admits a crypto dependency, kept behind the feature.
- `xmip-core-authenticate-certificate` (already declared in `architecture.toml`)
  gains the two authenticators; an ACME capability is added for provisioning.
- The System Tests' authentication faults (ADR-0028) become exercisable against a
  real mechanism rather than only simulated.
- `open-problems.md` gains this as a prioritized item.

*Step 5 is built, and Let's Encrypt is an option rather than the
priority: see the amendment of 2026-10-13.*

## Amendment, 2026-09-18: the two authenticators are built, and where X.509 lives

Step 4 of the build order, on the owner's *go ahead, and be sure to split
into repos and modules so slicing and packaging can be done*. Built the same
day, tested, each in its own repository as the manifest already had them:

- **`authenticate/certificate`** walks the chain the first gate handed over
  as the `certificate.chain` proof to one of the anchors the node holds, at
  the clock it is given, against the CRLs it was configured with; then
  requires the leaf to name the claimed value — subject or DNS name — and
  the reported fingerprint to be the leaf's. The usage the leaf must be for
  is configuration, any unless said, because an S/MIME certificate in AS2
  is not a client-auth certificate. Since 2026-11-11 a chain alone proves
  nobody: the leaf's key must also have signed this arrival — signed
  attributes whose `messageDigest` is the digest the transport measured of
  its content — so a `certificate` claim is refused until a transport
  reports that possession (ADR-0019, amendment 2026-11-11).
- **`authenticate/mutual-tls`** records what the transport proved and redoes
  no cryptography, as clause 1 says: the transport that verified the client
  chain in its handshake promotes `tls.peer.verified = verified`, the first
  gate presents that as the `mutual-tls.handshake` proof, and the gate
  answers Proven for it and refuses anything else with the reason. It may
  narrow the issuers it takes.
- **X.509 is the capability's, behind a feature.** Two technologies need
  the chain walk, the names and the revocation lists, so they live in
  `xmip-core-authenticate` (ADR-0044) as `authenticate::x509`, on only for
  the two that ask (`features = ["x509"]`) and absent from the sixteen that
  do not. The crypto beneath is webpki over ring — rustls's own — so the
  estate still admits one crypto dependency. A `mint` feature issues test
  chains and ships in no build. This is the split that lets a package carry
  certificate verification or not.
- **Revocation is by CRL and offline** (ADR-0045). Held lists are checked
  down the whole chain and a certificate no held list covers is refused,
  not passed. OCSP asks a responder and waits for the `online` switch.
- **Steps 2 and 3 stay open.** The transport's server TLS still says
  `with_no_client_auth()`, and nothing promotes `tls.peer.*` yet: the
  vocabulary the two gates read is fixed here so the transport can grow
  into it. Step 5, ACME, is untouched.

## Amendment, 2026-09-18: hybrid certificates, classical and post-quantum in one

The owner, the same day: *we need this: an X.509 hybrid certificate
combines traditional classical cryptography (RSA or ECDSA) with
post-quantum cryptography in a single digital certificate, to ensure
backward compatibility while migrating to quantum-safe security.* Nothing in
the record had said post-quantum before; this does.

- **The shape is ITU-T X.509 (10/2019) clause 9.8, alternative
  signatures.** The classical signature stays where it always was, and
  three extensions carry a second public key (`subjectAltPublicKeyInfo`),
  the algorithm of a second signature (`altSignatureAlgorithm`) and that
  signature (`altSignatureValue`), computed over the `tbsCertificate`
  without its `signature` field and without the `altSignatureValue`
  extension (clause 7.2.2). A verifier that knows nothing of the extensions
  sees an ordinary certificate, which is the backward compatibility the
  owner named. Chosen over IETF LAMPS composite signatures
  (draft-ietf-lamps-pq-composite-sigs), which a legacy verifier cannot read
  at all; composite is the next slice, its own feature beside this one, on
  the owner's word of the same day: alternative signatures first.
- **The post-quantum algorithm is ML-DSA (FIPS 204)**, in its three
  parameter sets, recognized by the identifiers RFC 9881 gives them.
  Verification is aws-lc-rs's, because ring has no post-quantum signature;
  so it is its own feature, `x509-alt` on the capability and `hybrid` on
  `authenticate/certificate`, and a package is quantum-ready or not. The
  classical walk stays on ring beneath webpki; the alternative walk follows
  the very path the classical walk proved, leaf to anchor, and verifies
  each certificate's alternative signature with its issuer's alternative
  key — the anchor's with its own.
- **The policy is the node's, in three words.** `Ignored`, a legacy
  verifier's view; `WherePresent`, the default, where a certificate that
  carries the extensions is held to them and one that does not is taken on
  its classical signature, so a Party may move before the node requires
  it; `Required`, every certificate on the path, anchor included, or
  refused saying which one lacks it. A certificate carrying an alternative
  signature its issuer has no alternative key for, or by an algorithm this
  build does not know, is refused under any policy but `Ignored`.
- **Minting for tests signs twice.** The alternative signature covers the
  certificate without its own extension and without the classical
  `signature` field, so the test minter signs once to learn those bytes,
  alternative-signs them, and signs again with the third extension in
  place; the classical signature covers all three. Proved in the
  capability: a hybrid path verifies under every policy, a classical one
  passes where present and is refused where required, and an alternative
  signature by the wrong key is refused naming ML-DSA-65.
- **Not yet.** Composite signatures; a hybrid key on Xmip's own side (a
  Send Location presenting one, ACME issuing one); and the transport's
  handshake, which is rustls's and follows rustls on post-quantum
  certificates. Each is a slice of its own.


## Amendment, 2026-09-23: the handshake's key exchange is hybrid, and TLS has a home

The owner asked whether TLS hybrid was built, and on hearing it was not:
*Fix ... TLS Hybrid.* The certificate had been hybrid since 2026-09-18 and
the session it opened was not: the key exchange was X25519 alone, so a
recording of today's traffic could be read by whoever later holds a quantum
computer, however quantum-safe the certificate that authenticated it.

- **The group is X25519MLKEM768**, the hybrid of X25519 and ML-KEM-768
  (FIPS 203) that the IETF's hybrid design for TLS 1.3 names and that
  browsers, CDNs and OpenSSL 3.5 already offer. A session agreed on it is as
  safe as the stronger of the two: a flaw found in the young lattice scheme
  still leaves X25519, and a quantum computer still faces ML-KEM.
- **Offered first, never alone.** Both sides build from one provider whose
  groups are, in order, X25519MLKEM768, X25519, P-256 and P-384. Two Xmip
  nodes agree the hybrid; a peer that knows only classical groups is served
  with X25519, so nothing that connects today stops connecting. The
  handshake records which was agreed, and the tests prove both.
- **The provider is aws-lc-rs, not ring**, because ring has no ML-KEM. It is
  rustls's default and the crypto the estate already builds for ML-DSA in
  `x509-alt`; its assembler comes prebuilt, so a Windows build needs no NASM.
  The groups are listed explicitly rather than taken from the provider's
  default, so a change of rustls's preference cannot quietly change Xmip's.
- **TLS is a repository of its own, `xmip-core-library-tls`**, on the owner's
  decision of 2026-09-22. It sat inside `xmip-core-transport-http`, where the
  transports riding on HTTP could reach it and the twenty that do not — SMTP
  and IMAP with STARTTLS, MQTT, AMQP, Kafka, the databases, syslog — could
  not. Four technologies mapped their `https` URLs to a stack they had no way
  to load, and `webdav` mapped `webdavs://` and then refused it; all five now
  reach TLS, and webdav connects through the http technology's endpoint like
  every other rider. *(Corrected 2026-09-24: msmq did not — it still wrote
  `http://` and never used its `tls` feature. Since problem 25 row (g) it
  connects through the same endpoint, and `msmqs://`, `https://` and
  `DIRECT=HTTPS://` queues are refused rather than sent in the clear without
  `tls`.)* A client, a server, the node's certificate and the
  operating system's trust store live there; one call serves STARTTLS, since
  an upgrade in place is the same wrap on a socket already negotiated. When
  to upgrade, and what a protocol sends first, stays with the protocol.
- **Not yet**, still: composite signatures, and a hybrid key on Xmip's own
  side. A post-quantum *certificate* in the handshake — ML-DSA as the TLS
  signature rather than beside it — waits on rustls and on public CAs issuing
  one.

The requirement and the priority are the owner's, 2026-09-05: certificates on
Receive and Send, Let's Encrypt prioritized among the identity protocols.
Clauses 1 to 4 are the assistant's drafting of it, on the instruction to
proceed and to write the decision down.

## Amendment, 2026-10-13: Let's Encrypt is an option, and step 5 is built

The owner, 2026-10-13: *When we have internet, Let's use Let's Encrypt, ACME
for Receive Locations and between nodes.*

**What Let's Encrypt no longer issues.** Its certificates have carried no
TLS Client Authentication since 2026-07-08: the default profile dropped the
extended key usage on 2026-02-11, and from 2026-07-08 *no further
certificates with the Client Authentication EKU will be issued* — *only TLS
Server Authentication will be available from Let's Encrypt*
(<https://letsencrypt.org/2025/05/14/ending-tls-client-authentication>).
Between nodes each end presents a certificate (ADR-0063 clause 1), so a Let's
Encrypt certificate can prove what a Party reaches and never the calling
node. Told this, and offered Let's Encrypt for Receive Locations and the
cluster's own authority over ACME between nodes, the owner answered *As an
option*: Let's Encrypt is one option a node's configuration chooses, never
required and never a default; and the domain validation is an option too.

**Where the authority asks.** The owner, the same day: *On any port.*
Let's Encrypt validates http-01 on port 80 alone — *The HTTP-01 challenge can
only be done on port 80*, and it follows redirects only to ports 80 or 443 —
and tls-alpn-01 *via TLS on port 443*; dns-01 is a TXT record at
`_acme-challenge.<domain>` and needs no port
(<https://letsencrypt.org/docs/challenge-types/>; RFC 8555 section 8.3,
RFC 8737). So a node's http-01 answer listens on any port its configuration
names, `0.0.0.0:80` unless it says otherwise, and is reached from public
port 80 through forwarding where it listens elsewhere; dns-01 suits a node
behind a firewall, and is the only way to a wildcard name.

1. **Provisioning is `xmip-core-provision`**, created 2026-10-13 at
   `module/core/capability/provision` as ADR-0034's amendment of 2026-09-24
   placed it: a `Source` obtains a certificate for an `Order` — a purpose and
   its DNS names — and a `Provisioner` keeps it in the purpose's place and
   obtains again at two thirds of the life it was issued with, read from the
   certificate, since public lifetimes are shortening (CA/Browser Forum
   ballot SC-081) and no lifetime is assumed. Two purposes: `receive`, what
   a Party reaches, server authentication alone; `node`, between nodes,
   server and client authentication. The P-256 key, the CSR and the
   certificate are written once there over `xmip-core-library-asn1` and
   signed with aws-lc-rs, the crypto `xmip-core-library-tls` already builds;
   an operator's own files are the source of a purpose that names none.
2. **Three technologies, each its own repository** under the capability, as
   the 2026-09-24 amendment of ADR-0034 named them and ADR-0044 and ADR-0049
   shape a capability's technologies, rather than one crate with features:
   each is a source a package carries or not, a provider's source sits beside
   them by the same trait, and what two of them share — the key, the CSR, the
   certificate — went up into the capability (ADR-0044 clause 1).
   - **`acme`** — RFC 8555 over Xmip's own HTTP and TLS: the directory, the
     nonce, an account by a P-256 key signing JWS with ES256 and kept across
     renewals, the order, http-01 or dns-01, the CSR finalized, the chain
     fetched. Any directory a node names; Let's Encrypt's is one value. dns-01
     writes through a `DnsWriter` a DNS provider's module implements, and
     Xmip ships none for a vendor. A certificate that does not serve the
     purpose asked — a Let's Encrypt one asked for `node` — is refused in
     words. tls-alpn-01 is not built.
   - **`internal-ca`** — the cluster's own authority: a root kept in the
     purpose's place, issuing node certificates for server and client
     authentication, and served over ACME so every node uses the one
     protocol; it rides on `acme` as its carrier, from the same JWS and
     objects. It validates http-01 on the port it is configured with, and
     dns-01 through a `DnsLookup` it is given; Xmip ships none yet.
   - **`self-signed`** — a lone offline node's certificate, its own anchor.
3. **A node's configuration**: `[provision.receive]` and `[provision.node]`,
   `source` the technology's module name and the rest its settings, refused
   in words when incomplete (`node-configuration.md`, *Where a node's
   certificates come from*).
4. **Proved offline**, in `internal-ca`'s tests: a node obtains its
   certificate by ACME from the authority in process, by http-01 and by
   dns-01, and presents it on mutual TLS to the authority's own node; a
   certificate is renewed at two thirds of its life and not before; a
   challenge nobody answers is refused with the authority's reason. This is
   open problem 27's `identity-local`, without step-ca.

**Not yet.** `xmip-service` reads no `[provision]` table and starts no
provisioner or authority; `identity-online` against Let's Encrypt waits on
what the owner gives it (open problem 27); a provisioned key is a PEM file in
the node's data directory, not sealed under the key home (ADR-0063 clause 4).

Provenance: the owner's three sentences above. The two purposes, the
settings, the renewal fraction and the split into three repositories are
the assistant's drafting, each the owner's to strike.

## Amendment, 2026-10-19: steps 1 and 2 of the build order, in the assembled service

Clause 1's receive half is built and assembled (open problem 33): a
receiving transport terminates TLS, requests the client's certificate,
verifies its chain in the handshake and hands the proven subject to the
gates.

- **What the handshake proved is read once, in `xmip-core-library-tls`.**
  `tls::peer::answered` finishes a server's handshake before a byte of
  content is read and reports the client's certificate (`tls::Peer`): its
  subject and issuer as `tls::Name` writes them, and its SHA-256
  fingerprint. `Name` — a distinguished name as its attributes, written in
  one order — and the fingerprint moved down from `xmip-core-authenticate`,
  so the name a transport writes and the name the gates compare are one
  implementation; `authenticate::x509` re-exports `Name` for the gates and
  keeps the alternative names and the user principal name, which are
  theirs. The word a transport writes for a verified handshake,
  `verified`, is `context::property::TLS_HANDSHAKE_VERIFIED`, which
  `mutual-tls` reads; `context` had said `true`.
- **The transport capability guards a receive** (`transport::Guard`,
  behind its `tls` feature): handed to every transport once, as the node
  builds it (`Configured::guarded_by`, after `on_node`), it answers a
  connection in TLS and writes `tls.peer.subject`, `.issuer`,
  `.fingerprint` and `.verified` on the arrival. A failed handshake is the
  client's alone, retryable, and the Location takes the next.
- **tcp terminates TLS where its Location says `tls = true`**, a receive
  setting, off unless said, and refuses to be built so on a node with no
  `receive` certificate. Other technologies keep their own TLS as before.
- **The certificate is `[provision.receive]`'s** (ADR-0034): the node reads
  the operator's own files as it starts — `certificate`, `key` and, for
  `mutual-tls`, `anchors`, which a client's chain must reach; without
  `anchors` the node presents its certificate and requests none. A table
  naming a `source` is refused: no node runs a provisioner yet (open
  problem 27). Renewal while running is not built.
- **The chain is not reported.** The handshake verified it, and
  `mutual-tls` records that rather than walking it again, so `tls.peer.chain`
  is written by no transport yet; `certificate` over a terminated handshake
  waits for it.

Step 3, a Send Location presenting a client certificate, is not built.

Provenance: clause 1 and the build order are the record's; the guard's
shape, the `tls` setting, reading the anchors from `[provision.receive]`
and leaving the chain unreported are the assistant's drafting, 2026-10-19,
for the owner to overrule.

## Amendment, 2026-10-20: the handshake is read under its own bound

The service test of 2026-10-19 gave its Receive Location a one-second wait
per read, because the handshake was read under the Location's own wait —
a tenth of a second — and a client on a loaded machine let a tenth lapse
between its handshake messages. A longer wait is a defect, never a fix
(CONTRIBUTING.md, the millisecond rule).

**The guard reads the handshake under a bound of its own**
(`transport::Guard::answer`): each read of the handshake waits at most
`[tuning] receive_handshake`, five seconds by default
(`transport::guard::HANDSHAKE`, as long as a node's Event link waits on its
peer's handshake), and the waits the connection came with — the Location's
`timeout`, which bounds its content — are put back before a byte of
content is read. The runtime gives the guard the node's bound as it builds
it (`Guard::handshaking_within`). The service test is back to the
Location's tenth, and passed at `RUST_TEST_THREADS=4` across six runs of
the whole service suite; tcp's own test holds a client slower than the
Location's wait before its handshake answered, and its stalled content let
go after the Location's wait, not the guard's.

Provenance: the bound's place and its key are the assistant's, 2026-10-20,
for the owner to overrule. **Decided by the owner, 2026-10-21:** the TLS
handshake's default of five seconds.

## Amendment, 2026-11-10: TLS session resumption is off

Found 2026-11-10, designing how trust is taken back (the trust design,
*taking trust back*): a peer whose certificate was revoked, expired or
whose anchor was withdrawn could keep connecting for as long as it resumed
a session. rustls resumes one without calling the verifier — a resumed
TLS 1.3 handshake asks the client for no certificate and copies the chain
the session stored onto the connection (`server/tls13.rs` of rustls
0.23.46, the version `xmip-core-library-tls` pins), and a client resuming
does not look at the server's certificate again. The library kept rustls's
defaults: a server's session cache and two tickets after every handshake,
a client's cache of 256 sessions. So the revocation lists every mutual-TLS
listener refuses by (ADR-0034, amendment 2026-11-07) decided a client's
first handshake and none it resumed, and a test proved it: a client
admitted, then revoked, was admitted again on its kept configuration, its
handshake `Resumed`. Only the proving server of the possession proof
resumed nothing (ADR-0009, amendment 2026-11-02).

- **No configuration the library builds resumes a session.** A server
  stores no session and sends no ticket; a client keeps none to offer; TLS
  1.3 and 1.2 alike. It is placed once, the library's `configuration`,
  which builds every server and client configuration — `server_config`,
  `configure`, `Identity::server`, `server_asking` and `client`, and
  `possession::proving`. A test reads the library's source and fails where
  another file builds a configuration or sets its resumption; a caller
  holding a `ClientConfig` or `ServerConfig` can still set those fields
  back, and no module does. Every handshake is full and verifies
  the peer's certificate as it stands. A client still keeps the key
  exchange group each server chose, as rustls's cache did, so a server
  that takes neither X25519MLKEM768 nor X25519 — one limited to P-256 or
  P-384 — asks for another group with a `HelloRetryRequest` at the first
  connection only.
- **Off, not limited.** RFC 8446 section 4.6.1 caps a ticket's life at
  seven days and lets a server hold one valid for less, and Go's
  `crypto/tls` checks a resumed session against the trust it holds now
  since its fix for CVE-2025-68121 (February 2026). rustls 0.23 makes no
  check during a resumed handshake, but hands the stored chain over after
  one (`server/tls13.rs`, `client/tls13.rs`), so verifying it again in
  `peer::completed`, as Go does, was possible. It was not chosen: resuming
  saved a fraction of a millisecond (below), and every connection would
  have carried a second path to trust beside the verifier's. A lifetime of
  any length lets a revoked peer in for that long.
- **What it costs.** Measured by the library's timing program
  (`tests/measured/resumption.rs`), both ends on one thread over memory
  against rustls's defaults, 201 rounds each, four runs on 2026-11-10 with
  the processor at 80 to 94% from other builds: a mutual-TLS handshake
  1.66 to 2.24 ms at its fastest where a resumed one took 1.27 to 1.42 ms,
  0.38 to 0.87 ms more (medians 2.37 to 3.68 ms against 1.86 to 2.91 ms);
  a server authenticated alone 1.37 to 1.63 ms where it took 1.24 to
  1.49 ms, 0.07 to 0.29 ms more (medians 2.04 to 2.92 ms against 1.82 to
  2.60 ms). The program holds the added cost, at the fastest, under a
  millisecond; a run on a quiet machine is still owed, and the more loaded
  the machine, the closer the mutual-TLS cost came to the bound. Resuming
  saved only the certificates' signatures and their checks, since a
  resumed TLS 1.3 handshake still agrees a fresh X25519MLKEM768 key in the
  same one round trip. A TLS 1.2 peer pays a round trip more: a full TLS
  1.2 handshake takes two where a resumed one took one, milliseconds to
  tens of milliseconds to a Party across a wide-area link. The cost is
  paid once per connection, and what is sent on a connection already open
  pays nothing more.
- **Taking trust back depends on it.** The trust design of 2026-11-10 — a
  certificate withdrawn, revoked or expired is refused from the next
  connection on — holds only while no session is resumed. Turning
  resumption back on reopens it, and the tests say so: the revocation test
  above, which checks the refusal is the revocation's; a kept client
  configuration resuming nothing from a server of rustls's defaults; and a
  client of rustls's defaults given nothing to resume, in TLS 1.3 or by a
  TLS 1.2 session ID.
- **One login resumes its own session.** The ftp transport's data
  connections resumed the control connection's session, which a server
  insisting on session reuse checks (vsftpd's `require_ssl_reuse`, on by
  default), and such a server refuses a guarded transfer that does not.
  `login_trusting` builds a client configuration for one login with a
  session store of its own: the control connection's handshake is full and
  checks the server's certificate, and only the data connections of that
  login resume it, while the control connection they belong to stays open
  and is checked no more than they are. No other login and no other
  connection sees the store, and a listener of Xmip's still resumes
  nothing. The ftp transport builds one per login (`Secured::login`, called
  as `Client::connect_secured` starts the login) and guards that login's
  control and data connections with it; no test yet holds a data
  connection to resuming against a far end that refuses one that does not
  (open problem 61).

Provenance: the defect and the reading of rustls are the trust design's,
2026-11-10; turning resumption off on both sides, placing it once, keeping
the client's group and resuming within one login are the assistant's, for
the owner to overrule.

## Amendment, 2026-11-13: a secure scheme on a receive riding on HTTP is refused, never served in the clear

A design review of 2026-11-10 found AS2 and AS4 Receive Locations entered
with a secure scheme — `as2s://`, `as4s://` — listening in the clear: the
address was read and the listener bound at its authority whatever the
scheme said, so a Party believed it spoke TLS while the node served plain
text. WebDAV's far end did the same with `webdavs://`. HTTP refused
`https://` as it binds (ADR-0064, amendment 2026-10-28) in a copy of its
own, and MSMQ handed `msmq://…` to the socket as it was, so its
Receive Location bound under neither scheme.

- **One rule, in the http technology:** `http::server::listen(entered,
  schemes)` reads a listener's address as it was entered, under the
  technology's schemes (`net::Endpoint::parse_under`), refuses it where the
  scheme asks for TLS and binds it in the clear where it does not; a bare
  `host:port` a program gives names no scheme and is bound as it is. HTTP,
  AS2, AS4 (and Peppol's access point through it), MSMQ and WebDAV's far
  end bind through it; HTTP's copy and its `secure` flag are deleted.
- **The words name what to enter.** The refusal is permanent and names the
  address from its scheme, authority and path, never its user information,
  then the same under its plain twin, the port kept
  (`net::Schemes::plain_twin`): *as4s://host:8443/msh asks for TLS, which a
  Receive Location riding on HTTP does not terminate yet, and is refused
  rather than served without it: enter it as as4://host:8443/msh to listen
  in the clear* (`http::server::NOT_TERMINATED`).
- **Not served in TLS yet.** No receive riding on HTTP terminates TLS: its
  callers' connections are read as bare sockets (`http::inbound`), and
  none takes the guard `Configured::guarded_by` hands it. A node with a
  `receive` certificate refuses the address as one without does, so HTTP,
  AS2, AS4, Peppol and MSMQ over TLS cannot be received yet; the Peppol AS4
  profile requires TLS between access points. Terminating TLS there with
  the guard is open problem 68; until it is built, a secure scheme never
  listens.

Proved by `http::server`'s tests (a secure scheme refused naming its plain
twin, a plain one and a bare address bound), HTTP's, AS2's, AS4's and
MSMQ's (each Location entered with its secure scheme refused as it binds,
AS2's and AS4's as they receive too, both failing first by binding in the
clear) and `net::endpoint`'s (`plain_twin`).

Provenance: the defect is the review's; the shared function and its words
are the assistant's, 2026-11-13, for the owner to overrule.

## Amendment, 2026-11-13: one certificate reader, one PEM, one client settings

The owner, 2026-11-13: *Do we have all code in the modules, repos that we
should. This is a refactoring statement*, then *Good that you found it, fix
it*. The placement audit found a certificate read three ways, PEM read four
ways and the pair a client checks a server by declared three times:

- **One certificate reader, `tls::certificate`.** `Certificate::read` walks
  a certificate once over the estate's X.690 reader
  (`xmip-core-library-asn1`), which `xmip-core-library-tls` now takes: what
  its issuer signed, serial, issuer and subject, validity, key, extensions in
  order and signature, and from them its common name, DNS names, other
  names, authority key identifier and extended key usages;
  `unique_extension` refuses one carried twice; `signed_by`, `verifies` and
  `verify` check a P-256 signature; `certificate::oid` holds the object
  identifiers the reader and provisioning's writer both name. Provisioning's
  walk (`provision::Parsed`) moved here; `tls::Name`,
  `peer::authenticates_servers` and `possession`'s transcript check, the
  `x509` module of `xmip-core-authenticate` (alternative names, the user
  principal name, validity, the alternative signature's extensions, the
  anchor's key) and the SAML gate's IdP key read through it. x509-parser is
  in no build of the estate. webpki stays the one that walks and verifies a
  chain: reading is not verifying.
- **One PEM, `codec::pem`.** Read and written in the lowest layer, beside
  base 64, because `xmip-core-library-ssh` takes no TLS: certificates,
  chains, anchors, revocation lists, requests, the three private-key labels
  (`first_of`) and `OPENSSH PRIVATE KEY` (`encode_wrapped`, its 70 columns).
  rustls-pki-types' `PemObject` is read nowhere; provisioning's, SAML's and
  SSH's own armor are deleted.
- **One client settings, `tls::ClientSettings`.** The trust store a
  server's certificate is checked against and the name it is checked for,
  with `client` (the host reached where no name is given, the operating
  system's store where no trust is) and `login` (FTPS's per-login
  configuration). The `MariaDB` library's `Guard` and DB2's and FTP's
  `Secured` are deleted, and the MariaDB and MySQL transports, the LDAP and
  OAuth 2.0 gates and the ACME client hold it where they kept a trust store
  alone. `tls::client_trusting` and `tls::login_trusting` are no longer
  public.
- **SHA-256 from `codec::digest`.** The fingerprint `peer` reports and
  `possession`'s nonce binding hash through the estate's one SHA-256 (ADR-0044,
  amendment 2026-11-13). The TLS 1.3 transcript a recorded handshake is read
  with, by suite SHA-256 or SHA-384, its HKDF and its AEAD stay the
  provider's (aws-lc-rs), as rustls's own key schedule is.

What changes for a peer: nothing a test of the old readers held. A name's
attribute that is not text is still written `#` and its hexadecimal; a
certificate is read DER-strict, as the X.690 reader reads everything, where
x509-parser forgave some BER; a PEM block of another label that does not
end refuses the text where the old readers passed it over. Proved by
`tls::certificate`'s tests (a leaf's names, times, usages and issuer; an
other name; a twice-carried extension refused), `tls::pem`'s (a key under
each label), `tls::client_settings`' (a login's own configuration),
`tls::client`'s (a given store trusted for the name the settings give, the
system's refusing), `codec::pem`'s, and every test of the readers' callers,
unchanged.

Provenance: the audit and the destinations are the coordinator's; the
names `Certificate`, `ClientSettings` and `encode_wrapped` are the
assistant's drafting, 2026-11-13, for the owner to overrule.

## Amendment, 2026-11-15: the handshake's costs are held by the fastest of five

**Provenance.** The coordinator's brief of 2026-11-15, after the wait rule
of 2026-11-14 (`doc/governance/rust-style.md` section 5c): every timing
test holds its figure so that a landing under the owner's daytime load
fails only on a real defect; no bound raised. The holds are the
assistant's, for the owner to overrule.

The library's timing program (`xmip-core-library-tls`, `tests/measured`)
holds what the amendment of 2026-11-10 measured, and what proving a
browser's key costs (ADR-0009, amendment 2026-11-02), by the estate's one
figure, the fastest of five (`xcore::latency::spread`):

- **A full handshake against one resumed** by rustls's defaults, 200
  rounds of each in turn, the added cost under a millisecond; until this
  day the fastest of all 201. Measured once on 2026-11-15 under the day's
  load: mutual TLS 1.21 ms in full against 0.95 ms resumed, 0.26 ms more;
  the server authenticated alone 1.26 ms against 1.17 ms, 0.09 ms more.
- **A handshake bound and recorded against one served plainly** in the
  same 30 rounds, the binding under a millisecond added (1.81 ms against
  1.83 ms), and the node's check of a transcript under one (61 µs); until
  this day the median of 31 each.
- **A write while a read waits on the same connection**, five writes, the
  fastest under 100 ms (`xcore::latency::at_once`; 22 µs); until this day
  one write, timed once.

The resumption setting itself, off, stands.

## Amendment, 2026-11-16: ACME's JWS is the JOSE library's

Clause 2 stands: `acme` opens an account by a P-256 key signing JWS with
ES256, and `internal-ca` serves from the same signed requests and objects.
The JWS and the account key's JWK, its thumbprint and its ES256 check are
written and read by the estate's one JOSE, `xmip-core-library-jose`; what
RFC 8555 asks of a request stays in `acme` (ADR-0034 and ADR-0050,
amendments 2026-11-16).

## Amendment, 2026-12-03: a client presents a certificate secret, and IBM MQ speaks TLS as its protocol defines it

Clause 3 of ADR-0019, amended 2026-12-03, hands a Send Location the
identity it presents. A Party's `mutual-tls` identity or Xmip's own
certificate is a `certificate` secret: one PEM text holding its chain, leaf
first, and then its private key. Until this day only `tls::Identity`
presented a client certificate, and it trusted only the anchors it was
handed. IBM MQ spoke no TLS at all.

- **`tls::ClientSettings::presenting`.** Settings that present a
  certificate secret's chain and key when the server asks. They keep the
  same name and trust (the operating system's store where none is given)
  and resume no session. They are built at each connection, as the secret
  is read, and nothing keeps them past it. Kafka and IBM MQ present through
  it.
- **A protocol's own suites and name.** `tls::suite` names the suites Xmip's
  TLS speaks by IANA's names, every one an AEAD with an ephemeral key
  exchange. `ClientSettings::offering` and `Identity::offering` narrow a
  connection to the suites a protocol names, at the TLS versions they belong
  to, so an IBM MQ `CipherSpec` named is the one agreed.
  `ClientSettings::indicating` indicates a name of the protocol's own (SNI)
  while the server's certificate is still checked for the given name or the
  host. `ClientSettings::anchored` checks against given anchors alone.
- **IBM MQ's channel in TLS.** A Location whose channel names a `CipherSpec`
  names the same in `cipher_spec`, and its connections speak TLS from the
  first byte, as IBM MQ does:
  - It offers the suites the `CipherSpec` means alone. A weak one (RSA key
    transport, CBC, an eight-byte tag, null, RC4, RC2, DES, 3DES, SSL 3.0,
    TLS 1.0) is refused in words as the Location is built, as are AES in
    CCM and a name IBM MQ does not give.
  - It indicates the channel's name as IBM MQ writes it
    (`to2e-qmgr1.chl.mq.ibm.com`), or the host's where `outbound_sni`
    says so.
  - It checks the queue manager's certificate against the operating
    system's store for `tls_name` or the host.
  - It presents the resolved certificate when asked, and the resolved
    password in the user identification record (`MQCSP`) before `MQCONN`.
- **A password goes inside TLS alone (decided 2026-12-04).** A Location
  that presents a password, its own or a Party's, on a channel in the clear
  is refused as its node starts, in words that name the secret and say to
  name the channel's `CipherSpec` (`SSLCIPH`) in `cipher_spec`. Xmip sends
  no password where anyone on the path could read it, and does not fall
  back to sending it in the clear. A Party's certificate on a channel in the
  clear is refused the same way, since it can only be presented in TLS.
  Xmip's own certificate, presented where nothing names an identity, goes
  out only where the channel speaks TLS, and a channel in the clear presents
  none.
  - A refusal is said in words: a channel that speaks otherwise, a
    certificate refused or missing, and `2035` naming the user refused or
    saying none was presented.
- **The queue manager the tests stand up links no authenticator.** It is
  handed the TLS a node's receives speak (`transport::Guard`) and the check
  a login is asked of (`net::login::Check`), each a seam. Both directions
  are proved: each presented identity admitted, and each refused with a
  wrong secret, a stranger's certificate, none, another `CipherSpec`, or a
  channel that speaks otherwise.

Not built: `SSLPEER`, the queue manager's certificate checked by its
distinguished name. Also not built: IBM MQ's Advanced Message Security,
which waits on a CMS engine (open problem 52).

Provenance: the round's brief, 2026-12-03, and the owner, 2026-12-04:
*No sneaky things, do it right*. The hybrid of P-256 and ML-KEM-768 and a
FIPS list of groups were drafted the same day and taken out by that
ruling, recorded for after the demonstration. The names `presenting`,
`offering`, `indicating`, `anchored`, `Suites` and `Admission` are the
assistant's drafting, for the owner to overrule. The refusal of a password
on a channel in the clear was drafted the same way and decided in the
round, 2026-12-04. `tls_name`, the name a server's certificate is checked
for, moved from `transport::sql` to the transport's root,
`transport::TLS_NAME`, which the SQL technologies and IBM MQ read.

## Amendment, 2026-12-04: Kafka speaks TLS and SASL, both sides, through the seams

Until this day the kafka and redpanda technologies, and the Event wire over
Kafka (ADR-0065 clause 3), spoke PLAINTEXT alone. A Location now chooses
Kafka's security protocol by two settings, `tls` and `sasl`, said once in
the kafka technology's declaration (`declaration::SECURITY`), which
redpanda's declaration takes. One `kafka::Security` secures a Location's,
a redpanda Location's and a Party's `Topic` on the Event wire alike.

- **TLS is Xmip's own.** The hybrid key exchange first, the broker's
  certificate checked against the operating system's store for its host or
  `tls_name`, no session resumed. A Party's `mutual-tls` identity, or
  Xmip's own certificate, is read at each connection and presented through
  `tls::ClientSettings::presenting` when the broker asks. The technology's
  `tls` feature links it; without it, `tls = true` is refused in words.
- **SASL PLAIN, SCRAM-SHA-256 and SCRAM-SHA-512, both sides, each in its
  mechanism's module.** SCRAM's client and server are
  `xmip-core-authenticate-scram`'s, PLAIN's message
  `xmip-core-authenticate-password`'s (`plain`), and a transport reaches
  them through the capability's presenting trait alone, keeping its
  framing. A client's proof and a server's check use the keys the
  credential store derives its verifiers with, so the two sides cannot
  disagree. The SHA family is picked by `codec::digest::Sha`, SHA-512
  beside SHA-256, and the store keeps a verifier under each hash. PLAIN is
  refused in the clear. `SaslHandshake` v1 and `SaslAuthenticate` v1 carry
  the messages; a session with a lifetime is logged in again at 85 per cent
  of it, on the same connection, counted on the node's clock (KIP-368).
  Each mechanism is its own module (the owner, 2026-12-04: *Each
  authentication should be in its module aka repo*).
- **The far end asks; it never answers for itself.** A `Session` accepted
  through the node's guard (`transport::Guard`) answers in TLS and keeps
  what the handshake proved under the names the identity gates read. One
  handed an `Admission` logs its client in through
  `authenticate::admit::Admit` (`transport::admit`), opened on the channel
  it answers over: the mechanisms' inward sides before the identity gates,
  built where they are linked (ADR-0068, amendment 2026-12-04), as
  `net::login::Check` is for a one-message login. Before the login only
  `ApiVersions` and the login are answered; a refused login is answered in
  words and closed; a session past its lifetime closes at its next request.
- **No technology depends on another for it** (ADR-0068). Kafka and
  redpanda depend on the libraries `net`, `codec` and `tls`, and on no
  identity technology, not even in their tests: a stand-in is handed
  through the seam. The test that admits SCRAM through the real gates
  belongs where concrete technologies meet, and is not written yet.

Not built, recorded for after the demonstration of 2026-12-18: GSSAPI;
OAUTHBEARER with an OAuth 2.0 client credentials token; `AWS_MSK_IAM`,
which would present through Signature Version 4's own module,
`xmip-core-authenticate-aws-sigv4`, since this day out of
`xmip-core-transport-aws`; the Admin API's own security in redpanda.

Provenance: the round's brief, 2026-12-03; the owner, 2026-12-04: *The core
of Xmip shall be clean, all interactions should be done with 'interfaces'*
and *No sneaky things, do it right*, which took OAUTHBEARER and
`AWS_MSK_IAM` out of this round; *Each authentication should be in its
module aka repo* and *outwards we just have to present an identity. It is
no joke.* The names `Security`, `Admission`,
`SECURITY`, `secured_by` and `tls_name`, the renewal at 85 per cent, and
the refusal of PLAIN in the clear are the assistant's drafting, for the
owner to overrule.
