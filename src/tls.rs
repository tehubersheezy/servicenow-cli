//! The TLS crypto provider behind every connection this binary opens.
//!
//! HTTP (reqwest) and the AMB websocket (tungstenite) both run on rustls with
//! the aws-lc-rs provider. reqwest is built without a provider of its own and
//! picks up the process default, so [`install`] must run before a client is
//! built; the websocket takes [`provider`] directly.

use std::sync::{Arc, OnceLock};

use rustls::NamedGroup;
use rustls::crypto::CryptoProvider;

use crate::error::{Error, Result};

/// The aws-lc-rs provider, with or without post-quantum key exchange.
///
/// By default the hybrid `X25519MLKEM768` group is offered first, so a server
/// that supports it (ServiceNow does) agrees a key that stays secret from a
/// later quantum attacker. Its key share makes the ClientHello about a kilobyte
/// larger, which some TLS-inspecting proxies mishandle; `no_post_quantum`
/// removes every ML-KEM group so the handshake is the classical one.
pub fn provider(no_post_quantum: bool) -> Arc<CryptoProvider> {
    let mut provider = rustls::crypto::aws_lc_rs::default_provider();
    if no_post_quantum {
        provider
            .kx_groups
            .retain(|group| !is_post_quantum(group.name()));
    }
    Arc::new(provider)
}

fn is_post_quantum(group: NamedGroup) -> bool {
    matches!(
        group,
        NamedGroup::X25519MLKEM768
            | NamedGroup::secp256r1MLKEM768
            | NamedGroup::MLKEM512
            | NamedGroup::MLKEM768
            | NamedGroup::MLKEM1024
    )
}

/// Install [`provider`] as the process default, which is where reqwest looks.
///
/// The default can be set once per process. One invocation resolves one
/// profile, so every caller asks for the same setting; a second caller asking
/// for the other one is refused instead of silently getting the first.
pub fn install(no_post_quantum: bool) -> Result<()> {
    static INSTALLED: OnceLock<bool> = OnceLock::new();
    let installed = *INSTALLED.get_or_init(|| {
        // `Err` means a default was already set. Nothing else in this binary
        // sets one, and there is no handle to replace it with.
        let _ = CryptoProvider::install_default((*provider(no_post_quantum)).clone());
        no_post_quantum
    });
    if installed != no_post_quantum {
        return Err(Error::Config(
            "the TLS provider is already installed with a different post-quantum setting".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn groups(no_post_quantum: bool) -> Vec<NamedGroup> {
        provider(no_post_quantum)
            .kx_groups
            .iter()
            .map(|g| g.name())
            .collect()
    }

    #[test]
    fn the_hybrid_group_is_offered_first_by_default() {
        assert_eq!(groups(false).first(), Some(&NamedGroup::X25519MLKEM768));
    }

    #[test]
    fn no_post_quantum_leaves_only_classical_groups() {
        let classical = groups(true);
        assert!(!classical.is_empty());
        assert!(classical.iter().all(|g| !is_post_quantum(*g)));
        assert!(classical.contains(&NamedGroup::X25519));
    }
}
