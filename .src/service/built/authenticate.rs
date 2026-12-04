//! The authenticate technologies this build links, both of each mechanism's
//! sides: the authenticators a Receive Location's gate checks an arrival
//! with, the presenters a Location presents an identity by, and the
//! mechanisms their modules declare, each by the module that implements it
//! (ADR-0019 clause 3 and ADR-0068, amendments 2026-12-04; the owner,
//! 2026-12-04: *Each authentication should be in its module aka repo*).

use std::sync::Arc;

use xmip_authenticate::Authenticator;
use xmip_authenticate::present::{Presenter, Presenters};
use xmip_runtime::linked::Linked;

/// The authenticators this build carries, each taken where a Receive
/// Location the node starts accepts its mechanism: `circumstance` in every
/// build, since every node infers a circumstance where nothing was
/// presented (ADR-0019 clause 7); `broker` in every build, which answers
/// for the sender a broker delivered a message as (ADR-0019, amendment
/// 2026-10-31); and those the site linked.
#[allow(
    unused_mut,
    clippy::vec_init_then_push,
    reason = "each push after the first is a feature this build may leave out"
)]
fn authenticators() -> Vec<Box<dyn Authenticator>> {
    let mut authenticators: Vec<Box<dyn Authenticator>> = Vec::new();
    authenticators.push(Box::new(xmip_authenticate::Circumstance));
    authenticators.push(Box::new(xmip_authenticate::Broker));
    #[cfg(feature = "authenticate-mutual-tls")]
    authenticators.push(Box::new(xmip_authenticate_mutual_tls::Verifier::new()));
    authenticators
}

/// The presenters this build carries, each its mechanism module's: what a
/// Location presents a Party's identity, or the secret it names, by, in a
/// form its transport carries (ADR-0019 clause 3). A Location whose
/// identity names a mechanism this build presents by none is refused as
/// the node starts.
#[allow(
    unused_mut,
    clippy::vec_init_then_push,
    reason = "each push is a feature this build may leave out"
)]
fn presenters() -> Presenters {
    let mut presenters: Vec<Arc<dyn Presenter>> = Vec::new();
    #[cfg(feature = "authenticate-api-key")]
    presenters.push(Arc::new(xmip_authenticate_api_key::ApiKeyPresenter));
    #[cfg(feature = "authenticate-aws-sigv4")]
    presenters.push(Arc::new(xmip_authenticate_aws_sigv4::SigV4Presenter));
    #[cfg(feature = "authenticate-azure-sas")]
    presenters.push(Arc::new(xmip_authenticate_azure_sas::SasPresenter));
    #[cfg(feature = "authenticate-azure-shared-key")]
    presenters.push(Arc::new(
        xmip_authenticate_azure_shared_key::SharedKeyPresenter,
    ));
    #[cfg(feature = "authenticate-basic")]
    presenters.push(Arc::new(xmip_authenticate_basic::BasicPresenter));
    #[cfg(feature = "authenticate-bearer")]
    presenters.push(Arc::new(xmip_authenticate_bearer::BearerPresenter));
    #[cfg(feature = "authenticate-caching-sha2-password")]
    presenters.push(Arc::new(
        xmip_authenticate_caching_sha2_password::CachingSha2Presenter,
    ));
    #[cfg(feature = "authenticate-mutual-tls")]
    presenters.push(Arc::new(xmip_authenticate_mutual_tls::MutualTlsPresenter));
    #[cfg(feature = "authenticate-mysql-native-password")]
    presenters.push(Arc::new(
        xmip_authenticate_mysql_native_password::NativePasswordPresenter,
    ));
    // NTLM's logon is made at the time the node's Clock reads, the
    // system's, where the server says none (ADR-0068, amendment 2026-11-15).
    #[cfg(feature = "authenticate-ntlm")]
    presenters.push(Arc::new(xmip_authenticate_ntlm::NtlmPresenter::timed_by(
        Arc::new(xmip_core::SystemClock),
    )));
    #[cfg(feature = "authenticate-password")]
    presenters.push(Arc::new(xmip_authenticate_password::PasswordPresenter));
    #[cfg(feature = "authenticate-scram")]
    presenters.push(Arc::new(xmip_authenticate_scram::ScramPresenter));
    #[cfg(feature = "authenticate-ssh-key")]
    presenters.push(Arc::new(xmip_authenticate_ssh_key::SshKeyPresenter));
    Presenters::new(presenters)
}

/// `linked` with what it authenticates and presents by, and the mechanisms
/// both sides declare: a name two modules declare is refused as the node
/// starts (`Linked::clashes`).
pub fn authenticating(linked: Linked) -> Linked {
    let (authenticators, presenters) = (authenticators(), presenters());
    let inward = authenticators
        .iter()
        .map(|authenticator| authenticator.mechanism());
    let mechanisms = inward.chain(presenters.mechanisms()).collect();
    Linked {
        authenticators,
        presenters,
        mechanisms,
        ..linked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checked(linked: &Linked) -> Vec<String> {
        linked
            .authenticators
            .iter()
            .map(|authenticator| authenticator.mechanism().name().to_string())
            .collect()
    }

    #[test]
    fn every_build_verifies_a_drop_folders_implied_identity() {
        let linked = authenticating(Linked::default());
        let checked = checked(&linked);

        assert!(checked.contains(&"circumstance".to_string()), "{checked:?}");
    }

    #[test]
    fn each_mechanism_this_build_links_is_declared_by_one_module() {
        let linked = authenticating(Linked::default());

        assert_eq!(linked.clashes(), Vec::<String>::new());
        assert!(
            linked.mechanisms.len() >= checked(&linked).len(),
            "{:?}",
            linked.mechanisms
        );
    }

    #[cfg(feature = "authenticate-mutual-tls")]
    #[test]
    fn a_handshake_is_both_verified_and_presented_by_mutual_tls() {
        let linked = authenticating(Linked::default());
        let checked = checked(&linked);
        let presented = linked.presenters.mechanisms();

        assert!(checked.contains(&"mutual-tls".to_string()), "{checked:?}");
        assert!(
            presented
                .iter()
                .any(|mechanism| mechanism.name() == "mutual-tls"),
            "{presented:?}"
        );
    }
}
