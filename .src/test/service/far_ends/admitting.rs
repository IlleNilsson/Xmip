//! What a far end that checks a login admits it through: the mechanism's
//! inward side, from its module, before its authenticator holding what the
//! far end expects, which stands alone, so the authenticator is its gates
//! (`admit::Proving`; ADR-0068, amendment 2026-12-04). The node presents
//! its secret by the mechanism's presenter, which the transport's feature
//! brings into the build.
//!
//! The vendors' far ends check a signed request against the value drawn
//! for the far end (`secured.rs`); a far end of the MySQL family checks its
//! probe's login, an account without a password, as the System Test's does.

use std::sync::Arc;

use xmip_authenticate::Authenticator;
use xmip_authenticate::admit::{Admit, Gated, Inward, Proving};

/// Signature Version 4, `access_key`'s secret key `drawn`.
#[cfg(any(
    feature = "transport-aws-kinesis",
    feature = "transport-aws-s3",
    feature = "transport-aws-sns",
    feature = "transport-aws-sqs"
))]
pub(super) fn sigv4(access_key: &str, drawn: &str) -> Arc<dyn Admit> {
    use xmip_authenticate_aws_sigv4::{SigV4Authenticator, SigV4Inward};
    let authenticator = SigV4Authenticator::new().holding(access_key, held(drawn));
    gated(Arc::new(SigV4Inward), Arc::new(authenticator))
}

/// Shared Key, `account`'s key `drawn`, in base 64 as an account's key
/// is.
#[cfg(feature = "transport-azure-blob")]
pub(super) fn shared_key(account: &str, drawn: &str) -> Arc<dyn Admit> {
    use xmip_authenticate_azure_shared_key::{SharedKeyAuthenticator, SharedKeyInward};
    let authenticator = SharedKeyAuthenticator::new().holding(account, held(drawn));
    gated(Arc::new(SharedKeyInward), Arc::new(authenticator))
}

/// The Shared Access Signature, `policy`'s key `drawn`.
#[cfg(any(
    feature = "transport-azure-event-hubs",
    feature = "transport-azure-service-bus"
))]
pub(super) fn sas(policy: &str, drawn: &str) -> Arc<dyn Admit> {
    use xmip_authenticate_azure_sas::{SasAuthenticator, SasInward};
    let authenticator = SasAuthenticator::new().holding(policy, held(drawn));
    gated(Arc::new(SasInward), Arc::new(authenticator))
}

/// `user`, an account without a password, in `mysql_native_password`, the
/// plugin every server of the MySQL family speaks.
#[cfg(any(feature = "transport-mariadb", feature = "transport-mysql"))]
pub(super) fn plugin_account(user: &str) -> Arc<dyn Admit> {
    use xmip_authenticate_mysql_native_password::{NativeAuthenticator, NativeInward};
    let mut accounts = NativeAuthenticator::new();
    accounts.insert(user, "");
    gated(Arc::new(NativeInward), Arc::new(accounts))
}

fn gated(inward: Arc<dyn Inward>, authenticator: Arc<dyn Authenticator>) -> Arc<dyn Admit> {
    Arc::new(Gated::new(
        vec![inward],
        Arc::new(Proving(vec![authenticator])),
    ))
}

/// `drawn` as the secret the far end holds: a password, as the node's
/// is kept.
#[cfg(any(
    feature = "transport-aws-kinesis",
    feature = "transport-aws-s3",
    feature = "transport-aws-sns",
    feature = "transport-aws-sqs",
    feature = "transport-azure-blob",
    feature = "transport-azure-event-hubs",
    feature = "transport-azure-service-bus"
))]
fn held(drawn: &str) -> xmip_core::Secret {
    use xmip_core::{Secret, SecretKind, SecretName};
    let name = SecretName::new("far-end.drawn").expect("a secret name");
    Secret::new(name, SecretKind::Password, drawn.as_bytes().to_vec()).expect("a secret")
}
