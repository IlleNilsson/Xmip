# ADR-0019: Identity, Parties and the two directions

- Status: Accepted
- Date: 2026-08-25
- Related: ADR-0006 (send-side identity inheritance), ADR-0007 (communication
  domain model), ADR-0008 (Xmip entities as actors), ADR-0009 (security roles
  versus actor capabilities), ADR-0013 (disposition and the Journey model),
  ADR-0050 (an identity technology is one mechanism at one gate), ADR-0052
  (the operator surfaces share one model; amendment 2026-09-29, the Topology
  draws a Party on each side of the nodes it sends to or is delivered by)

## In brief

- Theme: Identity and security
- Subject: Identity, Parties and the two directions
- Name: Identity, Parties and direction
- Order: 1
- Concepts: Alignment, misalignment; Authentication, authorization, and their order; Kerberos; Party; Receive Location, Receive Port

A Receive Location declares a **closed set** of identities and mechanisms it
accepts; anything else is refused at authentication and is not attempted
against the others. Authentication precedes authorization. A Send Location
presents its configured identity outward. A Party holds identities in both
directions.

Where transport identity and message identity disagree, the model is DMARC's:
**alignment, not precedence**.

## Context

Three things were true at once and none of them fitted together.

**ADR-0006 settled the send side** in 2026 and settled it correctly: a Send
Location resolves the identity it exposes independently of any receive-side
identity, inheriting up through Send Port and Send Port Group to the Sending
Process. Targets only care which identity Xmip presents.

**The receive side had no counterpart.** Nothing said what a Receive Location
accepts, or whether it accepts anything a caller happens to present.

**`xmip-core-party` existed with no identity semantics.** The manifest
described it as "Xmip Party model and associations", and nothing connected a
Party to a credential in either direction.

Meanwhile the identity model was accreting inside ADR-0013, which is about
message disposition. Two layers, alignment policy, the WCF and DMARC
precedents — none of that is disposition, and it had grown to a third of that
record. This ADR takes it, and ADR-0013 keeps the lifecycle and what Xmip
retains at each refusal.

## Decision

### 1. A Receive Location declares what it can authenticate

A Receive Location configures a **closed set** of identities and mechanisms it
accepts. An identity presented by a mechanism the Receive Location does not
declare is refused at authentication. It is not attempted against the other
configured mechanisms, and it is not attempted at all.

```toml
[receive.location.party-x]
address = "https://xmip.example/party-x"   # the scheme chooses the transport

  [receive.location.party-x.accept]
  mechanism = ["mutual-tls", "oauth2"]
  party     = ["party-x"]
```

Trying every configured mechanism against every caller is how credential
stuffing across mechanisms works, and how a downgrade to the weakest configured
scheme works. It is also slow, in the one place in Xmip where latency is paid
by the caller waiting on a connection.

This is the receive-side mirror of ADR-0006, and the reason both exist: **a
Receive Location declares what it accepts, a Send Location declares what it
presents.** Neither infers anything from the other.

### 2. Authentication always precedes authorization

The gate order in ADR-0013 is not an implementation detail and does not vary by
transport:

```text
identity  ->  authentication  ->  authorization
who is claimed    is the claim true    may this true identity do this
```

An unauthenticated identity cannot be authorized, because there is nothing to
authorize — only a claim. Where a Receive Location accepts anonymous callers,
**anonymous is an authenticated outcome, not a skipped gate**: the claim is
"nobody", it is verified as such, and authorization then decides whether nobody
may post here. Most of the time it may not, and that decision is made once, in
authorization, rather than scattered across every handler.

### 3. A Send Location presents a configured identity

ADR-0006, unchanged, restated here as the mirror:

```text
Send Location
Send Port
Send Port Group
Xmip Sending Process
```

The first identity found is presented. Transport handlers receive the resolved
identity and apply it with their own technology-specific mechanism — an
X.509 certificate on FTPS, a bearer token on HTTP, an SSH key on SFTP.

On send, **Xmip is the client**. It is somebody else's producer, arriving at
somebody else's Receive Location, and the symmetry is exact:

| | Receive | Send |
| --- | --- | --- |
| Xmip is | the server | the client |
| The counterparty is | the producer | the consumer |
| Identity is | accepted | presented |
| Configured on | Receive Location | Send Location, inherited upward |
| Governed by | this ADR, clause 1 | ADR-0006 |

### 4. The Xmip Party is the identity holder, in both directions

A **Party** is the thing that has identities. It is not a credential store and
not a role; it is the actor, per ADR-0007 and ADR-0008, and its identities are
how it is recognized.

```text
Party  party-x
  identity  mutual-tls    CN=party-x.example        accepted on receive
  identity  oauth2        sub=party-x               accepted on receive
  identity  edi-x12       ISA06=PARTYX              accepted on receive
  identity  sftp-key      SHA256:...                  presented on send
```

- **On receive**, a Receive Location names the Parties it accepts. Authentication
  verifies the presented credential and resolves it to a Party, or refuses;
  only a proven or vouched identity is resolved, never a claim nothing
  proved (amendment 2026-11-11).
- **On send**, a Send Location names the Party whose identity it presents, and
  the transport handler applies it.

One registry, two directions. The alternative — credentials configured inline
on every Receive and Send Location — means a Party's certificate rotation is
a search across the estate rather than one edit, and it means nothing can
answer "what does party-x use to reach us, and what do we use to reach them".

A Party's identities are **per direction and per mechanism**, because they
genuinely differ: the certificate a Party presents to Xmip is not the
certificate Xmip presents to that Party.

Security roles remain separate from Party identity, per ADR-0009. A Party is
recognized; a role is granted. Resolving a credential to a Party answers
authentication, and authorization is a separate question asked afterwards
against that Party.

### 5. Identity travels on both layers

Identity is not the property of one layer. It may travel on the **transport**,
on the **message**, or on both, where the technology makes it feasible and
configuration asks for it.

```text
transport   TLS client certificate, Kerberos ticket, bearer token, SFTP key,
            the permissions and path of a drop folder
message     EDI interchange sender qualifier and id, SOAP WS-Security header,
            a signed JWT inside the payload, an HL7 MSH sending application
```

Neither substitutes for the other, because they answer different questions. The
transport says who opened the connection. The message says on whose behalf the
content was produced.

Feasibility is a property of the technology and is not negotiable by
configuration. A file dropped in a folder carries no transport credential, so
its identity is implied by circumstance — the path, the permissions, the source
address — and verified as that. A raw CSV carries no message identity at all.

This is why the mandatory pass is transport and the optional pass is message,
rather than one configurable pass over whichever happens to be present.
Transport security always has *something* to verify, even when that something is
a circumstance. Message security often has nothing.

**The line between them**, derived from the gate order and needing no new
concept:

> Anything Xmip can read before Message creation is **transport** identity.
> Anything that requires the Message to exist is **message** identity.

So an HTTP `Authorization` header is transport, even though it is not TLS — it
is in the request envelope, readable before deserialization. A WS-Security
header inside a SOAP envelope is message, because reading it means parsing the
body, and Xmip does not parse content from an unauthorized sender.

`doc/architecture/identity-by-technology.md` sorts the whole estate by this
rule, per transport and per representation, against the standards.

### 6. Where both exist, both are recorded and neither is discarded

Message Context carries the transport identity and the message identity
separately, each with the evidence that authenticated it, the layer it came
from, and the Party it resolved to. Collapsing them into one `identity` field
loses the distinction exactly when it is needed — a dispute about who sent what
is a question about both.

Authorization is evaluated per layer. Transport authorization answers whether
this connection may post a Stream into this Receive Location at all. Message
authorization answers whether this named Party may send this contract on this
Path. Both must pass where both apply, and neither implies the other.

### 7. Disagreement is configured alignment, not precedence

"Which identity wins" is the wrong question, and asking it produces a rule
wrong for half the estate:

| | Authoritative for |
| --- | --- |
| **Message identity** | who the Journey is **for** — Subscription matching, Party resolution, contract selection, billing |
| **Transport identity** | who is **accountable for the transmission** — audit, rate limiting, credential revocation, non-repudiation of delivery |

Disagreement is not an error. It is the normal case for a relaying VAN, a
service bus, an API gateway and a managed file transfer broker — every
arrangement where one authenticated connection carries traffic for many
Parties. A platform that treats misalignment as a fault cannot integrate with
any of them.

Where they must agree, configuration says so. **This is DMARC's structure and
Xmip adopts it deliberately**: SPF proves the envelope sender, DKIM proves the
author domain, and DMARC is neither — it is the alignment policy between them
plus what to do when alignment fails. The same problem, a decade in production
on internet mail, standardized as RFC 9989.

```toml
[receive.location.party-x.identity]
alignment      = "none"      # none | relaxed | strict
onMisalignment = "accept"    # accept | quarantine | reject
```

| `alignment` | Means |
| --- | --- |
| `none` | record both, never compare. The relaying case. |
| `relaxed` | the same Party through a different endpoint, matched at the Party rather than at the credential |
| `strict` | transport credential and message identity must resolve to the same Party |

| `onMisalignment` | Effect |
| --- | --- |
| `accept` | proceed, misalignment recorded in Message Context and audited |
| `quarantine` | to the Xmip DMQ with both identities and the alignment result, per ADR-0013 |
| `reject` | refused at message authorization |

**The default is `none`.** A default of `strict` would refuse every relayed
integration on the first day, and the failure would present as a routing bug
rather than a policy decision — which is precisely how this goes wrong in
products that ship the other default.

Because alignment is expressed at the Party rather than at the credential,
`relaxed` is meaningful: a Party reaching Xmip through two endpoints with two
certificates is still one Party, and still aligned with its own `ISA06`.

Two degenerate cases close the rule:

- **No message identity.** The transport identity is authoritative for both
  questions and alignment is vacuously satisfied. This is most of the estate.
- **No presented transport identity.** The circumstance *is* the transport
  identity — implied, and authenticated as such. A Party drop folder is not
  an absence of identity.

### 8. A Stream arrives three ways, and an identity is established three ways

A Stream gets into Xmip by being **pushed** (something connects and sends it),
**detected** (Xmip is watching a folder, a queue, a table, and it appears) or
**scheduled** (a timer fires and Xmip goes and fetches it). All three are
arrivals and all three run the same gates. Only the first has a caller.

Independently of that, an identity is established by being **passed** (the
sender presented it), **inferred** (the configuration says so — this folder,
this schedule, this credential Xmip used to go and get it) or **detected** (read
out of what arrived — `ISA06`, a signature, an envelope).

**Both are recorded, and neither implies the other.** A pushed Stream can yield
a detected identity: a Party posts an X12 interchange over plain HTTP and the
only name anywhere is inside the envelope. A scheduled pickup can only ever
yield an inferred identity, because there was nobody there to pass anything —
and the credential in play was Xmip's own, which proves something about Xmip and
nothing about the source.

This is provenance, not strength. **Inferred is not weak by definition and
passed is not strong by definition:** a drop folder reachable only over a
dedicated line says more than a bearer token pasted into a header. Strength is
the mechanism's class and assurance, which are ADR-0022's.

Both values are declared by the module that did the work and are never
configurable, for the reason ADR-0022 clause 1 gives about class: an operator who
could relabel an inferred identity as passed would have relabelled away the only
thing the record is for. When a Journey is disputed, *was it proven* answers
whether the claim held; this answers why there was a claim at all, and a record
with only the first cannot tell a forged certificate from a folder that anyone on
the network could write to.

## Consequences

- `xmip-core-party` owns the Party and its identities, and gains a reason to
  exist beyond "model and associations".
- The identity vocabulary — mechanism, layer, class, assurance, purpose, and
  clause 8's two — lives in `xmip-core`. `xmip-core-identify`, `-authenticate`
  and `-authorize` depend on it and **never on `xmip-core-party`**, which is what
  `architecture.toml` already said. The gates answer with a `PartyId`; resolving
  the Party happens elsewhere. Proving a credential and knowing whose it is are
  different questions, and a gate able to see the answer to the second would
  eventually decide something with it.
- `xmip-core-authenticate` resolves a presented credential to a Party.
  `xmip-core-authorize` decides what that Party may do, and owns alignment
  evaluation.
- `xmip-core-context` carries both identities, their evidence, their layer,
  their resolved Party and the alignment result. Five facts, none discarded.
- `xmip-core-receive` gains the accepted-mechanism set on a Receive Location.
  `xmip-core-send` is unchanged: ADR-0006 already specified it.
- ADR-0013 loses its identity sections to this record and keeps disposition.
  Its clauses 8 and 9 are clauses 6 and 7 here.
- A Receive Location that declares no accepted mechanism accepts nothing. That
  is a deliberate failure mode: an unconfigured endpoint is closed, not open.

## Open

- **Whether a Party may be recognized by an unverified message identity alone.**
  A `ISA06` with no transport credential behind it is a claim. Clause 7 makes
  the transport identity authoritative for accountability, which implies the
  answer is no, but EDI over a shared drop folder is a real deployment and it
  deserves an explicit ruling rather than an inference.
- **Party hierarchy.** ADR-0007 makes communication domains recursive —
  organization, company, fleet, department, device. Whether identity inherits
  down that hierarchy, so a fleet certificate authenticates a ship, is not
  decided here.

## Amendment, 2026-09-05: identity is three stages — Identification, Authentication, Authorization

This record paired *authentication and authorization*; identity is **three**
stages, and the estate is three capabilities to match. The owner's articulation,
2026-09-05: *Identification, Authentication, Authorization* — identify the
claimed identity, authenticate that identity, then check whether the identity may
do what it claims.

1. **Identification** (`xmip-core-identify`) — determine the *claimed* identity:
   a certificate subject, an `ISA06`, an OAuth `sub`. A claim, extracted, nothing
   proven. A stage of its own, not the front of Authentication.
2. **Authentication** (`xmip-core-authenticate`) — prove the claim holds: the TLS
   handshake, the certificate chain, the shared secret. Only now is there a
   caller rather than a claim. Authentication runs only for a declared mechanism
   (the closed set above).
3. **Authorization** (`xmip-core-authorize`) — decide whether that proven
   identity may do what it is asking. A proven identity is not a permission
   (ADR-0009).

The order is fixed and the stages never collapse: a claim that is not proven is
not a caller; a caller that is not authorized is refused with the reason. Where
clause text says "authentication precedes authorization", read the full chain:
**Identification precedes Authentication precedes Authorization.**

**The three stages are the invariant; the security technology is not.** A
certificate, mutual-TLS, Let's Encrypt/ACME, OAuth, OIDC, Kerberos, a password,
an API key, an EDI interchange id — each is a *mechanism* behind Authentication,
with its claim extracted by Identification and its permissions decided by
Authorization. Xmip keeps to Identification → Authentication → Authorization
whatever the mechanism is. Adding a security technology adds a mechanism module
(ADR-0010, one per technology); it never adds, removes, reorders or merges a
stage. The pipeline does not bend to a mechanism, and a mechanism that would
need it to is refused rather than accommodated. This is what makes the
twenty-eight declared mechanisms a list of plug-ins rather than twenty-eight
different identity models.

## Amendment, 2026-09-24: a name one layer writes and another reads is context's

Clause 6 puts both identities and their evidence in the Message Context, and
the consequences make `xmip-core-context` the crate that carries them. The
names those facts travel under before they are identities had no such home:
the transport writes them on the arrival, the gates read them, and each side
declared its own. The peer's address was `xmip-core-library-net`'s; the SFTP
transport declared `ssh.key`, `ssh.user`, `ssh.signature` and `ssh.session`
and `identify/ssh-key` and `authenticate/ssh-key` declared them again; two
identify technologies each declared the HTTP header prefix; the peer
certificate's issuer and fingerprint and the first two NTLM legs sat in
`identify::evidence` although a transport writes them; and the runtime wrote
the sending Party under a literal `route/party` declared for itself.

**The owner, 2026-09-24: `xmip-core-context` owns every property name one
layer writes and another reads.** `context::property` declares each once,
below both sides:

- what a transport says about an arrival — the peer's address and hardware
  address; HTTP's header and query prefixes, the `Authorization`, `Cookie`,
  `Forwarded` and `X-Forwarded-For` headers, the posted `SAMLResponse`, the
  method and the target; the TLS peer certificate's subject, UPN, chain,
  issuer, fingerprint and the handshake's word that it verified; the SSH
  key, user, signature and session; the NTLM NEGOTIATE and CHALLENGE — which
  the identity gates read;
- what the runtime writes into the Message Context for a route to read: the
  sending Party, `xmip.party`, and the receiving one.

`identify::evidence` keeps only the names that cross the gates inside
identity (ADR-0050, amendment 2026-09-24), and a test in `identify` refuses
an evidence name that is also a property name. No copy is left in `net`, the
SFTP transport or any gate. A name a gate hands on under the name the
transport wrote it — the peer's address, the certificate's issuer — is still
the transport's name, and so still here.

Not moved, and asked: `route/header` reads a header from the Message Context
under `header.<name>`, while the transport's vocabulary puts one on the
arrival under `http.header.<name>`. Nothing writes the first yet. Whether
promotion writes the second spelling into context, or the two stay distinct
vocabularies for two moments, is the owner's.

*Answered by the owner the same day: one spelling, and it names the
protocol.* A header a transport writes — on the arrival or into the Message
Context — is `<protocol>.header.<name>`, the name in lower case where
the protocol folds it (ADR-0046, amendment 2026-09-25): `http.header.*`,
`amqp.header.*`, `kafka.header.*`. `context::property::header`
builds it and is the only place the spelling is written; the well-known HTTP
header names beside it are built from the same spelling, the identity gates
that read a named header call it, and `route/header` reads through it, its
filter naming the protocol: `header:http.content-type` (ADR-0046, amendment
2026-09-25). The bare `header.<name>` is gone.

Provenance: the ruling is the owner's, 2026-09-24; the list of names, and the
module holding them, are the assistant's drafting under it.

## Amendment, 2026-09-25: a group Managed Service Account wherever one exists

The owner, 2026-09-25: *I do not know if gMSA accounts exist on all
platforms (Windows, Linux, OS X), but where it exists it should be
supported.* The Service Identity a node runs as (`doc/architecture/
deployment-model.md` section 5, the operator-facing half of this record)
may be a group Managed Service Account wherever the platform offers one, and
Xmip supports it there: the service installs and runs under it with no
password Xmip holds, and a technology that reaches a counterparty as the
node itself — SQL Server with integrated security, an SMB share, LDAP, an
HTTP endpoint that negotiates Kerberos — authenticates with its ticket.

Where one exists, as known on 2026-09-25: Windows joined to Active
Directory, natively; Windows containers and Kubernetes Windows pods, through
a credential spec. On Linux there is no native one; an AD-joined host can
hold a gMSA's Kerberos ticket through a daemon that fetches it (AWS's
open-source `credentials-fetcher` is one), unverified here on AlmaLinux 10.
macOS has none. Where none exists, the platform's own Service Identity in
section 5's table stands, and nothing is emulated.

Not built: a node running under a group Managed Service Account, filed as
open problem 28.

The owner's, the requirement; the platform list and the unverified Linux
route are the assistant's.

## Amendment, 2026-09-28: a Receive Location's closed set is configured

Clause 1's closed set is read from the Location's configuration:
`accept.mechanism` on a `ConfiguredLocation` (`xmip-core-configure`), each
mechanism by the name it declares. A node that starts one builds its gate
once (`ReceiveGate::of` in `xmip-core-runtime`) and refuses a mechanism no
authenticator it was built with verifies; `accept` on a Send Location is
refused. Clause 1's `party` list is refused rather than read, because a
node's configuration names no Party yet, and clause 7's `identity` table is
not read yet, so every Receive Location keeps the defaults `none` and
`accept`. `xmip-core-receive`'s `ReceiveLocation`, a second model of a
Location that nothing configured, is deleted; the Location is the
configuration's.

## Amendment, 2026-10-06: every Stream brings its identity to the gate

The owner, 2026-10-06: *The first stream will come from somewhere, it will
carry its identity via transport or on its message* — clause 5 — and, of
every receiving technology, *that goes for all streams*.

- **Nothing a transport hands over is dropped.** A technology writes what
  it observed of the sender on its arrival (`transport::Arrived`), each
  under the name `context::property` declares (amendment 2026-09-24): the
  socket peer as `peer.address`, an HTTP request's method, target and query
  as `http.method`, `http.uri` and `http.query.<name>`, its headers as
  HTTP's. It says whether the arrival was pushed, detected or scheduled
  (clause 8): a dropped file is detected. The runtime hands all of it to the
  first gate, and the headers to the Message Context (ADR-0046, amendment
  2026-09-25, later).
- **Each technology says what its arrival carries.** `Loopback` asks every
  receiving technology for its `ArrivalIdentity` — the names it writes, or
  why it has nothing beyond its origin — and every loopback round fails
  where the arrival dropped one.
- **Every receiving technology was audited for it, the same day.** A
  socket server writes its peer — a datagram's included, and Thread's IPv6
  source — and a link-layer one the hardware address (`peer.mac`); a
  technology riding on HTTP carries the request's headers, peer and request
  line (`http::server::Sender`), and a broker what its protocol says of
  the publisher: its headers (`stomp`, `amqp`, `kafka`, `nats` HMSG), a
  Pub/Sub message's attributes, a Service Bus answer's properties, AMQP's
  `user-id`, IBM MQ's `UserIdentifier`, SQS's `SenderId`. Where a protocol's
  own word for its sender had no name, `context::property` gained one per
  field, named after the field in its standard: SMTP's `MAIL FROM`, DICOM's
  Calling-AE-title, the CAN identifier (and ISO-TP, UDS and OBD-II over
  it), the J1939 source address, the CANopen Node-ID, the EtherCAT station
  address, the IO-Link port, the HART address and WirelessHART nickname,
  the M-Bus primary address and identification number, a Unix socket
  peer's `SO_PEERCRED` user, group and process, a named pipe client's
  process id, and a file's owner, group and mode (a local folder on Unix,
  an NFS export's attributes). Bluetooth and Zigbee addresses are
  link-layer addresses and travel as `peer.mac` where the transport sees
  one. What no receiving transport terminates, TLS, and what a technology
  still cannot say, each says as why.
- **Detected and scheduled, read so for the owner to confirm.** What a
  broker, a queue, a table, an object store, a share or a mailbox delivers
  is *detected*: Xmip found it waiting, and the connection's peer is the
  broker's. A value Xmip reads from a device or a server — IEC 61850, OPC
  UA, S7, EtherNet/IP, EtherCAT, IO-Link, CANopen, OBD-II, M-Bus — is
  *scheduled*: Xmip went and fetched it. A file dropped in a watched folder
  is detected. Everything else is pushed.
- **The assembled service identifies.** `xmip-service` links the identify
  technologies that read what its transports write and need no
  configuration: `ip`, `jwt`, `api-key`, `username`. The first claim an
  arrival carries is the one authenticated, so a credential the sender
  presented is asked before the peer it connected from.
- **A refused attempt is audited with its claim.** ADR-0013 clause 1 audits
  the attempt as a transport event; the record names the Location, the
  reason and the claim — its mechanism, value, layer and provenance, under
  the names the Message Context promotes an identity by
  (`xmip.transport.*`, `xmip.message.*`) — and never its proof
  (`Presented::without_proof`).

Authentication is unchanged: no authenticator is set up by configuration
yet, so the service refuses every Stream there. Parties, clause 1's `party`
list, the `location` policy and credential stores wait (open problem 33).

Provenance: the rulings quoted are the owner's, 2026-10-06. The names a
transport writes are the amendment of 2026-09-24's; `ArrivalIdentity`, the
order the service's identifiers are asked in, `http.query.<name>` written
for every query parameter, which arrivals are detected and which scheduled
(clause 8's example calls an SFTP pickup scheduled; no schedule is
configured yet, so a share polled is read as detected), and the audit
record's content are the
assistant's drafting, for the owner to confirm or strike.

## Amendment, 2026-10-19: clause 1's Parties are read, and the service accepts a Party

Clause 1's closed set is of *identities and mechanisms* both, and *anything
else is refused at authentication* (`terminology.md`: *A Receive Location
declares a closed set of mechanisms and Parties it accepts*). Since the
Parties became configuration (`[[parties]]`, ADR-0028, amendment
2026-10-13), the `party` list is read rather than refused (open problem
33):

- **`accept.party` names Parties by their `[[parties]]` name**
  (`configure::Accept`). A name no Party holds is a problem every node's
  binding reports, and a node refuses to start on it.
- **A verified identity resolves to the Party holding it** (clause 4), after
  it was verified and never before: the Party whose `identities` hold the
  value as its mechanism wrote it (the runtime's `Parties`, amendment
  2026-11-06).
- **A Location naming Parties refuses, at authentication, an identity that
  resolves to another Party or to none** (`Refusal::PartyNotPermitted`,
  `Refusal::NoParty`). Until this change an identity resolving to no Party
  passed a Location that named its Parties; the gate now holds clause 1 as
  written. A Location naming none takes any identity its mechanisms verify,
  resolved or not, as before.
- **The refused attempt is audited with its claim**, as the amendment of
  2026-10-06 says, and a Party's Stream is received: proved end to end in
  the assembled service (`.src/test/service/accepted.rs`) over a tcp
  Receive Location terminating TLS (ADR-0033, amendment 2026-10-19).

The `location` policy (ADR-0050 section 5) is set up from the Receive
Locations a node starts: each admits what its `accept` declares it takes,
its Parties narrowed at authentication and not a second time.

**Drafted, for the owner to overrule.** A configured Party's identifier is
its place among `[[parties]]`, counted from one, as the System Tests already
counted (`configure::party::id`); every node of a cluster holds the same
list, so each gives a Party the same identifier, and a Party written in
another place has another. A configured identity names neither its
mechanism nor its direction, against clause 4's *per direction and per
mechanism*, so a value resolves to the Party holding it whatever mechanism
verified it, and the send side's directory still holds no configured Party.
The `location` policy admits anyone a Location's closed set authenticated:
a Location's hours and the identities it admits by value have no key yet.

Provenance: clause 1 and the terminology are the records'; reading the
`party` list and refusing an unresolved identity are clause 1 applied; the
drafted points above are the assistant's, 2026-10-19.

## Amendment, 2026-10-20: a Party's id is written with it, its identities state mechanism and purpose, and a drop folder is accepted

The owner ruled on 2026-10-19 on what the amendment of 2026-10-19 drafted,
and on what a file Receive Location needs to accept on a real node:

- *A Party's identifier:* **each `[[parties]]` entry gets an `id` key
  holding a UUIDv7 written once with the Party (not its position in the
  list). Every surface that writes a Party writes one; a configuration
  without it is refused in words.**
- *`[[parties]]` identities state their mechanism and purpose* (clause 4):
  **each identity names the mechanism that verifies it and whether it is
  for receiving or sending.**
- *A drop folder's implied identity* (the `circumstance` mechanism, clause
  7; `terminology.md`, *Implied identity*): **linked into the service and
  chosen by configuration, so a file Receive Location can accept on a real
  node.**

Built the same day:

- **`id`** (`configure::PartyConfiguration::id`): a UUIDv7, minted once by
  `PartyConfiguration::new` (`configure::party::mint`), which the cluster
  designer's `AddEntry` calls for a Party it adds unless it is given one —
  the one way every surface writes a Party, since the GUI, the command
  line and PowerShell each edit the cluster's file through it (ADR-0064,
  amendment 2026-10-13). A Party with none, with one that is not a UUIDv7,
  or with another Party's, is a problem every node's binding reports, and a
  node refuses to start on it: *the Party 'x' has no id: a Party is written
  with its id, a UUIDv7 minted once with it*. `configure::party::id`, the
  place counted from one, is deleted with every use; the System Tests'
  Parties carry ids of their own (ADR-0028, amendment 2026-10-20).
- **Identities** (`configure::PartyIdentity`): `{ mechanism, purpose, value
  }`, the mechanism by the name it declares, the purpose `receive` or
  `send` in `xcore::Purpose`'s words (`Purpose::word`, written there once),
  offered by the designer as a choice of those two. A bare string is
  refused. A verified identity resolves to the Party holding its value
  under the mechanism that verified it, for `receive`
  (the runtime's `Parties`, amendment 2026-11-06), and an
  identity is held twice only where two Parties hold the same mechanism,
  purpose and value.
- **`circumstance`** (`xmip-core-authenticate`'s `Circumstance`): every
  build of `xmip-service` carries it — the service's required features
  include `authenticate` — and a Receive Location takes it only where its
  `accept.mechanism` names it. It verifies what a circumstance is: a claim
  the node inferred from where the Stream arrived, never one a sender
  presented, so a passed or detected circumstance is refused, and the
  verdict is *claimed*. Proved in the assembled service by
  `.src/test/measured/carried.rs`.

The drafted points of 2026-10-19 that these answer are struck: a Party's
identifier is no longer its place, and a value no longer resolves whatever
mechanism verified it. What stays drafted: the `location` policy admits
anyone a Location's closed set authenticated (ADR-0050, amendment
2026-10-20); the send side's directory still holds no configured Party,
since a `send` identity presents a credential and where a node's
credentials live is a later task (open problem 33); a circumstance's value
is the whole origin of each Stream, `file:///…/order.edi`, so no Party can
hold it and `accept.party` cannot narrow a drop folder — whether the value
is the folder is the owner's (open problem 33).

Provenance: the three rulings are the owner's, 2026-10-19, quoted as given;
where the authenticator lives, what it verifies, the TOML shape of an
identity and the problems' words are the assistant's, 2026-10-20.

## Amendment, 2026-10-21: the `location` policy and a drop folder's circumstance, decided

The owner decided on 2026-10-21 what the amendment of 2026-10-20 left
drafted or open:

- **The `location` policy admits whoever the Location's mechanisms
  authenticated**, at a Receive and at a Send Location, as built
  (ADR-0050, amendment 2026-10-20); no longer drafted.
- **A drop folder's circumstance value stays the whole file path**, each
  Stream's origin, `file:///…/order.edi`. Making the value the folder was
  considered and declined; so no Party holds a drop folder's value, and
  `accept.party` does not narrow one.

What stays as it was: the send side's directory holds no configured Party
until the credential store is built (open problem 33).

Provenance: both decisions are the owner's, 2026-10-21.

## Amendment, 2026-10-28: an SFTP server's host key is pinned on first contact

Clause 8 named the SSH host key an inferred identity, and the SFTP
transport took it as presented: any server answering at a Location's
address was believed. Decided 2026-10-28, with the address-only Locations
the owner agreed that day (ADR-0064, amendment 2026-10-28): **an SFTP
server's host key is pinned on first contact, with no confirmation
step.**

- The first host key `sftp://<host:port>` presents, its signature over the
  key exchange verified, is kept; the same key again is held; another is
  refused as a permanent failure naming both fingerprints, before any
  password or key is presented, so no credential reaches a server that is
  not the one it was (`transport_sftp::Client::connect`).
- One place keeps the pins, the transport capability's
  `transport::Pinned`, and every technology that holds a far end to a key
  no anchor vouches for uses it, handed in as the runtime builds the
  Location's transport (`Configured::pinned_by`). A node keeps them in one
  file under its data directory, `pinned-keys`, a line a server,
  `<fingerprint> <sftp://host:port>`, so a node started again holds each
  server to the key it presented before; a transport built outside a node
  pins in memory for its own life. A server whose key was changed on
  purpose is pinned again by deleting its line.

A TLS server, FTPS's or HTTPS's, is checked against its anchors as before;
pinning its chain on first contact was drafted with this and not decided.
Provenance: pinning on first contact without a confirmation step is the
assistant's decision of 2026-10-28, recommended to the owner the same day;
the names `Pinned`, `pinned_by` and `pinned-keys` are the assistant's, for
the owner to overrule.

## Amendment, 2026-10-29: a Location names its secret, kept in the Administration Database

Agreed by the owner, 2026-10-29, as step 3 of the address-only Locations
(ADR-0064, amendment 2026-10-28), with **secret** as the common word, never
"credential": **a Location that connects to a party names the proof it
presents with `secret = "<name>"`, and the secret itself is never in the
TOML: it is kept in the Xmip Administration Database, in a table of its
own.** No open, standard, cross-platform store exists, so the
Administration Database it is. The address carries only where to go and,
where the scheme allows, who logs in (`sftp://party-x@host/in`).

- **Kinds**: `password`; `key`, an SSH private key in OpenSSH's own form,
  unencrypted; `certificate`, a PEM chain, leaf first, with its private key.
  What a secret is — its name, its kind and the one check of a value against
  its kind — is said once, beneath every capability, in `xmip-core`
  (`xcore::SecretName`, `SecretKind`, `Secret`, and `Secrets`, the trait a
  node is handed to read one). A name is one to 128 ASCII letters, digits,
  `.`, `_` and `-`, opening with a letter or digit. A value is overwritten
  when dropped and never printed.
- **Where it is kept**: the administration database's `secret` table —
  `secret` (its `UUIDv7`, kept when it is set again), `name` (unique),
  `kind`, `sealed` — the value sealed by Xmip under the administration
  database's data key, its name and kind bound in, whatever store keeps it
  (ADR-0063, amendment of this date) — `set_at`, `set_by`, found by its index
  `secret_name`
  (`persist::storage::schema`; the scripts under `deploy/database`). Xmip
  Storage's operations `write_secret`, `read_secret` and `list_secrets`,
  on the embedded Storage node and over the wire alike (operations 34 to
  36, answers 24 and 25).
- **Read as the Location connects, not as the node starts** (the
  transport capability's `Secured`, `Configured::secured_by`): a secret set
  or replaced reaches the Location's next connection without a restart, and
  a node whose Location names a secret not set yet still starts — so it can
  be set through it — that Location failing each attempt with *the secret
  '<name>' is not set*. One point read of Xmip Storage per connection,
  never per Message on a kept one. A technology that presents no secret
  refuses a Location naming one as the node starts.
- **Presented, in this change**: SFTP, a password or a key
  (`ssh::private_key`, which reads OpenSSH's form, once); FTP and FTPS, the
  password of the address's user; HTTP and HTTPS, the password as Basic
  authentication (RFC 7617) for the address's user; SQL Server,
  PostgreSQL, MySQL, MariaDB, Oracle Database and IBM DB2, the login's
  password (`transport::secured::logged_in`, the one way a technology with
  a user and password presents it).
- **Set through a node** (`runtime::secret`): `Set-XmipSecret` reaches the
  node at its operate listener, which admits the act by role, as every act
  (ADR-0009), and audits it with the secret's name, never its value
  (`xmip_operate.h` section 24, `xmip_secret_v1` and `xmip_secrets_v1`).
  **Reading a value back out is offered on no surface**: a listing says
  each secret's name, kind, and when and by whom it was set.
- **`credentials` and `CredentialRef` are deleted** with every use: a
  Location's `credentials` key is `secret`, and a Party's sending or
  processing identity names a `SecretName` where it named a store and a
  reference.

Decided by the assistant while building, for the owner to overrule: the
secret is read at each connection rather than at the node's start; a
Receive Location that goes to look — an SFTP or FTP receive — presents its
secret as a Send Location does, and an HTTP Receive Location, which is
connected to, presents none; one cmdlet for the noun, `Set-XmipSecret`, its
listing the parameter `-List` (ADR-0014, amendment 2026-09-15); a node
named by none on `Set-XmipSecret` is the one node the surface reaches; an
SSH key is Ed25519 in OpenSSH's form, an encrypted one refused, since its
passphrase would be a second secret; a `certificate` secret is kept and
checked and presented by no technology yet. Not built here: a client
certificate presented over HTTPS or FTPS, the probe and the issued key or
certificate (step 4), and the hand-out per Receive Location (step 5).

## Amendment, 2026-10-30: every claim authenticated

The owner, 2026-10-29: *First you present your identity, then you get
identified. Then we look to authentication, does your identification hold
up. When authenticated we look for Authorization, then you may enter your
load, stream.* The receive spine (`runtime::arrival`) was already in that
order. A review the same day queued one rule on it: **no identity a caller
presents reaches authorization, or is recorded as its proven identity,
without an authenticator having checked it; a claim nothing checks is
recorded as claimed, never as proven.**

- **The verdict, not the mechanism, says proven.** `xmip.transport.proven`
  and `xmip.message.proven` in the Message Context were written from the
  assurance the mechanism's catalog states (`Mechanism::authenticates`),
  so a drop folder's circumstance, which its authenticator answers
  *claimed*, read as proven. They are now written from the gate's verdict
  (`context::Verified::is_proven`, the one answer to "proven"), with
  `xmip.transport.verified` and `xmip.message.verified` beside them, the
  verdict's word: `proven` or `claimed`.
- **One claim per layer is authenticated; every other is recorded as
  claimed.** An arrival may present more than one claim. The first the
  identifiers read on a layer goes to the gate as before; every other was
  dropped unrecorded. It is now kept on `IdentityFacts::unchecked`
  (`context::UncheckedClaim`: mechanism, value, how it was established, its
  proof left behind), recorded as claimed and handed to no authorizer. The
  identity facts' binary form is form 2, the unchecked claims after the
  alignment.

Open, in open problem 59: the operate plane's caller proven through the
same gate, and the SSH and FTP servers' passwords checked. The first is
built (ADR-0009, amendment 2026-11-01): `peer-credentials` and the
handshake verified beside the circumstance, and the plane's caller what
`authenticate::authenticate` answered.

## Amendment, 2026-10-31: a Location's minimum, and vouched

The owner, 2026-10-31, on the assistant's suggestions: *Take a stab at it,
it must be secure.* Nothing in a node's configuration names an
authorization rule yet — the `location` policy admits anyone a Location
accepts — so the Location, not a rule, says how strong a claim it takes.

- **Four verdicts, the strongest first:** `proven`, `vouched`, `claimed`,
  `refused` (`context::Verified`). **Vouched** is a claim a third party Xmip
  proved checked and says so — a broker that matched a message's user id
  against the connection it authenticated — as strong as Xmip's own proof
  of that party and never called proven. The identity facts' binary form
  is form 3.
- **Each Receive Location takes a minimum per layer**, `accept.transport`
  and `accept.message`, each `proven`, `vouched` or `claimed`, and
  `proven` where absent (`context::Minimum`). A drop folder writes
  `transport = "claimed"`; a Location taking an X12 interchange's sender
  writes `message = "claimed"`. Refused meets none.
- **The minimum is checked in `authorize::authorize`, before misalignment
  and before any policy is asked**, so no authorization technology can
  grant on a weaker claim; the denial names `verification`. A Send
  Location authorizes again what its Receive Location took
  (`Minimum::TAKEN`); a program in the node's own process is held to
  `proven`.

- **The broker's word is `broker`**, an identifier and an authenticator in
  every build beside the circumstance. The transport writes the sender
  field the broker delivered (`amqp.user-id`, `ibm-mq.user-identifier`,
  `sqs.sender-id`), the broker's host under `broker`, and its word under
  `broker.verified` only where its own connection proved the broker — the
  broker's certificate verified for its host and the Location's secret
  accepted — never from a header. The authenticator answers vouched for
  that word with the broker named, claimed without it, and refuses any
  other word. Today only `aws-sqs` over `https://` with the Location's
  secret writes it; the AMQP and IBM MQ transports have no TLS, so their
  senders are claimed.

## Amendment, 2026-11-01: the SSH and FTP servers check the password

The second item the amendment of 2026-10-30 left open in open problem 59,
built on the assistant's draft with the owner's assistant settling its
three questions. Xmip's SSH and FTP servers — the loopbacks' far ends and
the System Tests' — admitted any password, and the SFTP far end chose a
user's directory by that unchecked name.

- **The server is handed the check; it links no authenticator.**
  `architecture.toml`: *Credential and identity presentation is a
  security responsibility, not a transport technology.* A login offered
  is `net::login::Offered` (user, secret), asked of a
  `net::login::Check`, one home for SSH and FTP. `ssh::userauth::serve`
  admits a password only where the check admits it, and lets a client go
  after six requests (`MOST_ATTEMPTS`, `OpenSSH`'s own); the FTP session
  answers `PASS` 230 only where the check admits the user `USER` named,
  and every command but the login's 530 until then.
- **The check that proves a password is the password gate's**,
  `PasswordAuthenticator::admits`, its own verdict on the `password`
  claim; a loopback, which knows its one client, checks the one login its
  near end presents (`net::login::only`).
- **Anonymous FTP is refused**: `anonymous` and `ftp` are answered 530
  before any check is asked. Anonymous stays an authenticated outcome at
  a Receive Location's gate; it is not a login Xmip's FTP server takes.
- **The real nodes' far end checks the secrets their own Locations
  hold.** Each placement on the Parties' far end names the secret
  `far-end.<user>` (`configure::placed::far_end_secret`); the System Tests
  mint its password, set it on the Location's node through that node's
  operate listener — the node's secret store, the one place the value is
  kept, never read back out — and the far end keeps only its salted
  verifier. The drop box's far ends mint each Party's password the same
  way, written beside the server's address for the nodes the run starts.
- **Nothing presents a login it was not given.** The built-in SFTP login
  `xmip`/`xmip` and the FTP client's anonymous login are deleted: a
  Location that names no secret presents nothing (SSH's `none` method, or
  no `USER`), and Xmip's servers refuse it.

Decided by the assistant while building: a minted password of full
entropy is enrolled at one PBKDF2 iteration, so a login stays under a
millisecond.

**Closed the same day: a key is checked as the password is.** The first
build left a key admitted on its signature alone, which proves the client
holds the key and not that the key is the user's, so the SFTP far end
still chose a directory by the user a key merely named. Now:

- **One check for both.** A key offered is `net::login::OfferedKey` (the
  user, and the public key's blob as it travels on the wire), beside
  `Offered`; the server is handed one `net::login::Check` over
  `net::login::Offer`, either of the two. `ssh::userauth::serve` verifies
  the signature first, then asks the check, and admits only what it
  admits; a key it does not admit is turned down like a wrong password,
  inside the same six requests. The FTP session asks the check of a
  password, as before.
- **The check that says a key is the user's is the ssh-key gate's**,
  `authenticate_ssh_key::Verifier::admits(user, key)`: the same lookup by
  fingerprint among the `authorized_keys` the gate holds, and the same
  narrowing to one user (`AuthorizedKey::for_user`), as its `verify`,
  placed once and called by both. The server still links no authenticator.
- **Every far end enrolls the keys it accepts.** A loopback admits its near
  end's user with the one password or key it presents
  (`sftp::Credential::admitted_as`, over `net::login::only` and the new
  `net::login::only_key`); the SFTP tests enroll each key they log in
  with for its user. The System Tests' check is both gates
  (`login::checking(passwords, keys)`); the drop box and the real nodes'
  far end enroll no key, since every Location there logs in by password,
  so a key is refused there whatever user it signed for.

Decided by the assistant while building: a key an `authorized_keys` line
does not narrow to one user stays authorized for any user, as the gate
always read it; every far end enrolls its keys narrowed with `for_user`,
so no directory is chosen by a name nothing checked.

## Amendment, 2026-11-02: a caller a web host relays is proven by the node, not vouched

An operator's browser reaches a node through the web host that takes its
TLS (ADR-0009, amendments 2026-11-01 and 2026-11-02). The node does not
take the host's word for it, which would make the caller *vouched* — a
claim a third party proved — and act on nothing at an operate plane that
admits only the proven: it is handed the browser's handshake, bound to a
nonce of its own, and checks the browser's CertificateVerify with its
certificate's key, the chain against its own anchors and the identity
through its own gate (`plane::possessed`, `plane::vouched`). So the caller
is *proven*, by the node, as one its own listener had terminated would be;
the host it came through is recorded beside it (`through`), and the
plane's word `Vouch` names the host's act of handing it over, not the
verdict.

## Amendment, 2026-11-06: one set of Parties per node, built from `[[parties]]`, and a `send` identity names its secret

Until this amendment a node held its Parties twice: the gates resolved a
verified value through the configuration's shape (the runtime's
`Recognized`), and the send side's directory, which reads a Party's
identities per direction and mechanism (clause 4; ADR-0006), was built
empty, because `[[parties]]` did not say what a send presents. The owner
agreed on 2026-11-06 (*Agreed, go ahead*) to what follows:

- **A `send` identity names its secret** (`configure::PartyIdentity`'s
  `secret`), by name and never the secret, as a Location names its own
  (amendment 2026-10-29): `{ mechanism = "ssh-key", purpose = "send",
  value = "xmip", secret = "<party>-sftp" }`. A `send` identity without one,
  and a `receive` identity with one, are problems the binding reports in
  words (`configure::party::problems`): what arrives is matched, and no
  secret is kept for it.
- **A node builds its Parties once, at startup phase 3**
  (`runtime::parties::Parties::of`), as `xmip-core-party`'s `Party`, each
  identity with its declared `Mechanism`. A mechanism is never built from
  configuration (`xcore::mechanism`), so an identity's word is looked up
  among the declarations: the mechanisms the node's authenticators declare
  first, which a third party's module may add to, then the ones Xmip
  declares itself (`xcore::mechanism::named`). A word nothing declares is
  refused as the node starts: *the Party 'x' has an identity under 'y', a
  mechanism neither this node's authenticators nor Xmip declare*.
- **One registry answers both sides**: the gates' question, whose is this
  verified value (`Party::holds`, every value a Party has under a mechanism,
  not only its first), and the send side's, which identity a Party presents.
  `Recognized` and `configure::party::holding` are deleted;
  `configure::party::place_holding` stays for readers of the configuration,
  such as the System Tests.

Not built: a Send Location presents the Party's `send` identity's secret —
the transports present the Location's own (amendment 2026-10-29). A Party's
kind (`PartyKind`) is not configured, and a Party `[[parties]]` declares
has none.

Provenance: the agreement is the owner's, 2026-11-06; the key's name, the
lookup order, the problems' words and what is left unbuilt are the
assistant's, 2026-11-06.

## Amendment, 2026-11-10: IMAP and MQTT present the Location's secret

The owner, 2026-11-10: *Go ahead*. The deep review of 2026-11-07 found two
technologies that said their password was the Location's and never took
it: IMAP and MQTT built their login with an empty password and kept the
transport capability's default `Configured::secured_by`, which refuses a
secret. A Location of either that named its secret was refused as the node
started; one that named none logged in, IMAP with an empty password and
MQTT with its user name and no password.

- **Both present the password through `transport::secured::logged_in`**,
  the one way a technology with a user and a password presents it, as FTP
  does (amendment 2026-10-29): IMAP as the password of `LOGIN` for the
  Location's `user`, MQTT as the password of `CONNECT` beside the
  Location's `username`.
- **Read at each connection**: as IMAP logs in and as MQTT connects, never
  as the node starts and never per Message on a kept connection, so a
  secret set or replaced reaches the next connection without a restart.
- **MQTT presents a password with the Location's user**: a Location that
  names a secret and no `username` is refused as the node starts: MQTT
  3.1.1, the level Xmip speaks, sends no password without a user name
  (section 3.1.2.9).
- **A Location that names no secret** is unchanged, and presents only the
  user it names, as FTP does with the user its address names (`USER`, then
  an empty `PASS` where the server asks): IMAP sends `LOGIN` with an empty
  password for its required `user`, and MQTT sends its `username` alone,
  with no password. The amendment of 2026-11-01 deleted the logins Xmip
  made up — SFTP's `xmip`/`xmip`, FTP's anonymous one — and a user the
  Location names is not one of them.
- **SMB still logs on as a guest.** It presents no secret, and a Location
  of it naming one is refused as the node starts, until its client
  computes the NTLMv2 response (MS-NLMP) and signs its messages: a guest
  logon is never signed. Windows 11, version 24H2 (Enterprise, Pro and
  Education) requires every inbound and outbound SMB connection signed by
  default, and Windows Server 2025 every outbound one; a server requiring
  signing refuses a guest (Microsoft Learn, *Control SMB signing
  behavior*). That is a separate piece, not built.

Not built: Xmip's own IMAP and MQTT servers — the loopbacks' far ends —
admit any login, as the SSH and FTP servers did until the amendment of
2026-11-01; IMAP's `Session` takes `LOGIN` unchecked, and MQTT's
`Session::login` reports what a `CONNECT` carried and checks nothing.

Provenance: the finding is the deep review's, 2026-11-07, and the agreement
the owner's, 2026-11-10; reading a Location that names a user and no secret
as FTP's, and leaving SMB's NTLMv2 response and signing to a piece of their
own, are the assistant's, for the owner to overrule.

## Amendment, 2026-11-11: a Party only from what the sender proved

The review of the trust path found three defects live: an Event subscriber
named its own Party, a certificate that merely arrived was proven, and a
Contract's Party, read from the content, was presented and never compared.
The owner, 2026-11-10, on how far to go: *I'd like to follow you, make it
functional but safe, in this case per protocol, if I'm not wrong.* Agreed
the same day:

1. **A Party is never resolved from what a Message says, only from what the
   sender proved.**
2. **A sender identifier in the content is a claim, checked against the
   proven Party**: a mismatch is refused, and audited with severity Error
   and category Security.
3. **No Guest fallback**: what cannot be proven is refused, never let in as
   a default identity.

Built:

- **The gate resolves only what was proven or vouched for**
  (`authenticate::authenticate`, asking `context::Verified::names_a_party`,
  the one answer; clause 4 and ADR-0050, amendment 2026-11-11). A claim
  nothing proved — an ISA06, a drop folder's circumstance — is still
  authenticated, as claimed, and resolves to no Party, so a Receive
  Location that names its Parties refuses it (`NoParty`) instead of letting
  it in. Who a Message is for is `context`'s `IdentityFacts::subject`, one
  rule: the message identity only where it was proven or vouched for, the
  transport identity otherwise.
- **An Event subscriber is the caller its gate proved.**
  `xmip_event_subscribe_v1` and `xmip_event_listen_v1` take no Party any
  more, changed in place: the subscriber is the account the operating
  system says the process runs as, `peer-credentials` through the operate
  plane's gate, resolved to the one declared Party whose identity names it
  (`plane::caller::subscriber`, the one rule, which the C boundary asks
  through the Parties every node serving in the process lends it as it
  starts, `parties::Parties::serve`). A caller no Party holds, one that
  more than one Party holds — each named, whichever node lent first — and a
  process where no node serves, are refused `XMIP_E_AUTH` with the sentence
  and audited in the program's audit with who asked and what for, under the
  names the hub records its own refusals with
  (`xmip-core-event`'s `subscriber::refused`). `Subscriber::proven` takes
  the gate's identity and the declared Party it resolved to and refuses
  anything else; it checks what it is handed and guards nothing more, since
  any code linked into a process can build a proven identity.
  `Subscriber::in_process` and `Subscriber::declared` are deleted; tests
  build theirs through `subscriber::fixture`, test support behind
  `test-support`. The C, C++, .NET, Java and Python bindings follow, and so
  does the System Tests: each node subscribes through
  `plane::caller::subscriber` as *operations*, declared holding the run's
  account, the one Party it hears every Event and the failures as
  (ADR-0065 and ADR-0027, amendments 2026-11-11).
- **A certificate is proven only with possession, of this arrival**
  (`authenticate/certificate`): the chain, its names and the reported
  fingerprint as before, and then the leaf's signature over this arrival —
  the `certificate.signature` over the `certificate.signed` attributes, a
  CMS SignerInfo's signed attributes as S/MIME signs them (RFC 5652 section
  5.4), whose one `messageDigest` must be the `certificate.digest` the
  transport measured of this arrival's content (`identify::evidence`),
  checked once by `authenticate::x509::possessed`. A chain without it, one
  another key signed, and the holder's own signature replayed from an
  earlier arrival are refused. The proofs carry attributes and a digest,
  never the content. The leaf's classical key is the one checked: under
  `Hybrid::Required` the path's alternative signatures are verified, and
  possession is by the classical key alone. `mutual-tls`, whose handshake
  binds the certificate to the connection, is unchanged.
- **A Contract's Party is compared, once** (`authorize/contract`). The
  identity judged is `IdentityFacts::subject`, the one the sender proved,
  and the gate asks a message-layer policy wherever the attempt names a
  Contract, the content proving an identity of its own or not
  (`authorize::authorize`). A Contract agreed with a Party
  (`Contract::agreed`) presented by an identity that proved to be another
  Party, or none, is denied before any permission is read.
  `identify/contract` presents the Contract the first section is bound to,
  detected, and no Party (ADR-0050, sections 3 and 5).

Not built:

- Rule 2's audit. No node links `authorize/contract` or
  `identify/contract`, so no node refuses a Contract's mismatch yet. When
  one does, the denial reaches `Receiving::audit_refused`, which audits an
  authentication refusal at severity Warning today and an authorization
  denial not at all: it is to audit that denial at severity Error, which
  `xcore::Severity` has. The category alone is missing: the audit has no
  Security category, and none is invented here.
- Rule 3, in part: a Receive Location that names no Parties and takes
  `claimed` on a layer (`accept.transport` or `accept.message`) still
  admits a claim — a claimed ISA06, a drop folder's circumstance — as
  authenticated, resolved to no Party, for its policies to judge.
- No transport reports `certificate.signature`, `certificate.signed` and
  `certificate.digest`, so a `certificate` claim — `identify/certificate`'s
  among them, which reads `tls.peer.*` alone — is refused until AS2's
  S/MIME does; OPC UA's instance certificate signs the node's nonce, not
  signed attributes, and waits for its own (ADR-0033, clause 1).
- The rest of the review's findings: a sender-claim check across every
  content reader, far-end claims, broker vouching, a word for the place a
  found or fetched Stream came from, and whether circumstance, anonymous
  and `accept.message` stay.
- A program draining Events through a binding, and its latency: no export
  lets a node serve in a binding's process, so each binding's test proves
  the refusal alone, and each binding's drain, call back marshalling and
  latency are untested; the runtime's own tests reach the C exports, never
  a binding's marshalling (open problem 66; ADR-0065, amendment
  2026-11-11).
- A serving node hands its process's hub no policy, so in a program's
  process its own policy decides what a proven Party may see, and an act's
  actor is the `who` its caller passes (open problem 67).

Provenance: the rules and the scope are the owner's, 2026-11-10; the names
`certificate.signature`, `certificate.signed`, `certificate.digest`,
`Contract::agreed`, `Parties::serve`, `plane::caller::subscriber` and
`subscriber::refused`, the sentence's words, resolving at the gate only
what was proven or vouched for, binding possession to the arrival by the
signed `messageDigest`, and the System Tests' one Party are the assistant's,
2026-11-11, for the owner to overrule.

## Amendment, 2026-11-25: AMQP, RabbitMQ, ActiveMQ, POP3 and SMB present the Location's secret

The owner, 2026-11-25: *Go ahead with bigger things*. The amendment of
2026-10-29 left the other technologies that log in refusing a Location
that names a secret as the node starts, and the amendment of 2026-11-10
brought IMAP and MQTT across. Five more present it now, each reading it as
it connects, logs in or sets up a session, never as the node starts and
never per Message on a kept connection, through `transport::secured`:

- **AMQP and `RabbitMQ`**: the password of SASL PLAIN, beside the
  Location's `user`, a setting new to both and declared once
  (`amqp::presenting::USER`); who a Location logs in as is kept once for
  both, `amqp::Presenting`. A Location that names no `user` logs in as the
  broker's default guest, as before; one that names a `user` and no secret
  presents it with an empty password, as IMAP's does.
- **`ActiveMQ`**: STOMP's `passcode`, beside its `login`, the Location's
  `user`, a setting new to it; a Location that names no `user` presents no
  login, as before.
- **POP3**: `PASS` for its required `user`, the maildrop lock's check
  logging in with it too.
- **SMB**: the `NTLMv2` response to the server's challenge (MS-NLMP 3.3.2)
  for the Location's `user` in its `domain`, the blob made at the node's
  Clock. The response is computed once, in `xmip-core-library-ntlm`
  (`ntlm::response`: the NT hash, the response key `NTOWFv2`, the
  `NTProofStr`), moved there from the `ntlm` gate, which verifies with it.
  A Location that names no secret logs on as a guest, as before.
- **A secret named without a user is refused as the node starts** where
  the user may be left out — AMQP, `RabbitMQ` and `ActiveMQ`, as MQTT's
  was — by one refusal written once, `transport::secured::without_holder`,
  which the vendors' `access_key_id` and `key_name` share (ADR-0015,
  amendment 2026-11-25).
- **Xmip's own far ends require the login.** AMQP's `Session` closed a
  wrong login with 403 `ACCESS_REFUSED`, and `ActiveMQ`'s answered `ERROR`
  `not authorized`, already. POP3's `Session` is handed a
  `net::login::Check`, as the FTP server is (amendment 2026-11-01), answers
  a `PASS` it does not admit `-ERR [AUTH]` (RFC 3206), and serves nothing
  before a login; SMB's, given a login, admits only an AUTHENTICATE for its
  user whose proof that password makes, answering `STATUS_LOGON_FAILURE`.
  The root's service test carries a file through a node to each of the
  five far ends, each requiring a password drawn for it, which the node
  presents as the secret its Location names, set through the node's local
  operate endpoint.

Not built: SMB message signing, so a server that requires it — Windows 11,
version 24H2, and Windows Server 2025 by default — refuses the session
still (amendment 2026-11-10); and S3's and the vendors' technologies'
secrets.

Decided by the assistant while building, for the owner to overrule: the
`user` of AMQP, `RabbitMQ` and `ActiveMQ` is optional, and left out keeps
what a Location did before, guest or no login; a secret named without one
is refused; SMB sends `Z(24)` as its LM response beside the `NTLMv2` one,
as MS-NLMP 3.1.5.1.2 has a client do, and its far end compares the user
as Windows does, ignoring case; the far ends of AMQP, `RabbitMQ`,
`ActiveMQ` and SMB are given the login they expect as a `transport::Login`
(`logging_in`, SMB's `admitting`), where AMQP's and `RabbitMQ`'s took
`Credentials`, and POP3's a `net::login::Check`, as FTP's is.

## Amendment, 2026-12-03: clause 3 is applied, a Send Location presenting the first identity found

The owner, 2026-12-03: *Xmip can offer its credentials or a safe
configured credential, aka Party*; *We can offer more than BizTalk and
MuleSoft. Do not cut this project short.* Until this day a Location
presented its own secret alone (amendment 2026-10-29), and a Party's
`send` identities were read and never presented (amendment 2026-11-06,
*Not built*).

- **Who presents is found once, as the node starts.** A Send Location
  presents its own `secret`, or the Party its `party` names, never both;
  naming neither, the Party its Send Port names, then the one its Send Port
  Group names, then the Xmip Sending Process, which presents Xmip's own
  certificate: the node's `[operate]` certificate and key (ADR-0034, the
  `node` purpose). The first holder found is presented. One reading,
  `configure::presenting::presents`, is the one the runtime resolves each
  Send Location by and every editor shows. Send Ports leaving by one Send
  Location agree on the Party they name, as do their Groups, or the node is
  refused in words that say to name the Party on the Send Location.
- **What is presented of the holder is decided by where the technology's
  protocol carries an identity.** Each identity is resolved with its
  mechanism, value and secret's name, never the secret. A Party presents
  every `send` identity the technology carries, in the order it declares
  them, each with its own secret, read as each connection is made
  (`runtime::presenting`). A Party named on the Send Location that its
  technology presents nothing of refuses the node in words. One named on
  a Send Port or Group is passed over there, as is Xmip's own certificate
  where the technology carries no client certificate or the node names
  none. A Receive Location presents its own secret alone: the Parties it
  takes are what it accepts.
- **A certificate secret is one PEM text**: its chain, leaf first, then its
  private key. FTPS, MySQL, MariaDB and Db2 present one where the server
  asks, through `tls::ClientSettings::presenting` (ADR-0033, amendment
  2026-12-03), as Kafka and IBM MQ do.
- **A Departure records what was presented**: whose, at which level, and
  each identity by mechanism, value and secret's name, in the words a
  Journey shows: *sent to … presenting …*.

Not built: a send over HTTP presents no client certificate, its TLS checked
against the operating system's store alone.

Provenance: the resolution order is clause 3's and ADR-0006's; the keys
(`party` on a Send Location, Send Port and Send Port Group), the refusal's
words and the record are the assistant's, 2026-12-03.

## Amendment, 2026-12-04: each mechanism in its module, both directions, and a transport presents through a trait

The owner, 2026-12-04: *Each authentication should be in its module aka
repo*; *Identity, Authentication, Authorization*; *outwards we just have
to present an identity. It is no joke.* Inward, an arrival passes the
three gates of clause 2. Outward, Xmip presents the identity clause 3
resolves and the far side does its own checking. Until this day the
transports wrote what a mechanism says, each its own HTTP Basic, bearer
line or SASL message, and `xcore` declared every mechanism in one list.

- **A mechanism's two directions live in its one module**,
  `xmip-core-authenticate-<mechanism>`: the `Authenticator` that checks it
  inward and the `Presenter` (`authenticate::present`) that presents it
  outward. `api-key`, `basic`, `bearer`, `mutual-tls`, `password`, `scram`,
  `aws-sigv4`, `azure-sas`, `azure-shared-key`, `mysql-native-password`,
  `caching-sha2-password`, `ssh-key` and `ntlm` present. HTTP's own Basic
  encoder (`http/src/basic.rs`) is deleted, and so are the SFTP
  transport's own signing with an Ed25519 key it read from its secret and
  the SMB transport's own `NTLMv2` response: `ssh-key` signs SSH user
  authentication with an `ssh-ed25519`, `ecdsa-sha2-nistp256` or `ssh-rsa`
  key (`rsa-sha2-256`) over the signed data the SFTP client lays out
  (`ssh::userauth::Signer`), and `ntlm` writes the NEGOTIATE and the
  AUTHENTICATE the SMB session setup carries, with the MIC and the key
  exchange MS-NLMP 3.1.5.1.2 asks for where the server says its time. The
  `NTLMv2` arithmetic is `xmip-core-library-ntlm`'s, computed once beneath
  the presenter, the gate and the SMB transport's far end. `ntlm`, like the
  MySQL login plugins, presents a `password` identity
  (`Presenter::presents`): a user and a password are what it proves, and
  the protocol is only how. So a Party that logged on over SMB by its
  `password` identity still does, as the user its value names, in the
  domain the value names or else in its Location's `domain`, as SMB carried
  it before, and no `ntlm` identity is needed outward. Where the server
  says no time, the logon is made at the time the node's Clock reads,
  handed to the presenter as the node builds it.
- **A protocol carries an identity in a frame**: an HTTP `Authorization`
  value, SASL, a login, a key, a TLS client certificate, SSH user
  authentication, a security token, a login plugin. A technology declares
  the frames it carries (`transport::Configured::FRAMES`) and, where its
  Location's own secret goes out in a form of its own, that form
  (`Configured::OWN`, or `Configured::own` where a setting chooses it, as
  Kafka's `sasl`). It keeps its framing and nothing more. A presenter says
  what goes in the frame, told whether TLS protects the channel
  (`authenticate::present::Channel`), and a mechanism whose standard
  forbids a clear channel refuses there, as SASL PLAIN does (RFC 4616
  section 5).
- **A Party's identity goes out where a linked presenter of its mechanism
  presents it in a frame the technology carries.** It is passed over
  otherwise, refusing the node where the Party is the Send Location's own,
  as the amendment of 2026-12-03 has it. A Location's own secret whose
  forms no linked presenter presents refuses the node, naming the secret
  and the forms.
- **A mechanism is declared by the module that implements it**
  (`Mechanism::declare`, naming the module). The program collects the
  declarations of the modules it links (`runtime::linked::Linked::declared`),
  and two modules declaring one name refuse the node, naming both
  (`xcore::mechanism::Declared::collect`; ADR-0068, amendment 2026-12-04).
  A Party's identity names its mechanism by a word looked up among them,
  no longer in a list `xcore` kept (`xcore::mechanism::named` of the
  amendment of 2026-11-06, deleted): a word no linked module declares
  refuses the node, *the Party 'x' has an identity under 'y', a mechanism
  no module this program links declares*.

Decided by the assistant while building, for the owner to overrule:
OAUTHBEARER is not presented by `bearer`, its SASL framing left to the
technology that needs it; a mechanism several modules read is declared
once by the capability they share, the identities the identify capability
recognizes (`bearer`, `mutual-tls`, `ssh-key` and the rest) in
`identify::mechanism`, and `password`, `circumstance` and
`peer-credentials`, which only authentication reads, in
`authenticate::mechanism`; a mechanism only tests use (`anonymous`,
`edi-x12-interchange`, `passkey`) is a stand-in in those tests, declared by
no module, and so is every mechanism in a test below the capabilities,
which links no mechanism's module (`xcore::mechanism::stand_in`, behind
`xcore`'s `test-support` feature); a transport whose own secret goes out in a form of its own brings
that form's presenter as `xmip-service` is built (`transport-http` brings
`authenticate-basic`).

Decided by the assistant while moving SSH keys and NTLM, for the owner to
overrule: the SFTP client sends its public key request signed at once,
never the unsigned query RFC 4252 section 7 allows first, since Xmip's SSH
server answers none (open problem 291), and the SFTP loopback logs in with
a password drawn for each pair, a key login proven by the transport's tests
through a stand-in and by `ssh-key`'s against its inward side; the
AUTHENTICATE names no workstation, and SMB's `workstation` setting is
deleted, with no target service and no channel binding either (open
problem 292).

Provenance: the owner's three sentences, 2026-12-04; the frames, their
names and the refusals' words are the assistant's, 2026-12-04.
