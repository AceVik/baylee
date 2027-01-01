#[allow(clippy::wildcard_imports)] // what is under test
use super::*;

#[test]
fn gateways_are_normalized_and_never_contain_credentials() {
    assert_eq!(
        normalize(" HTTPS://Example.com:443/base/ "),
        Some("https://example.com/base".into())
    );
    assert_eq!(
        normalize("http://127.0.0.1:28766"),
        Some("http://127.0.0.1:28766".into())
    );
    for bad in [
        "",
        "example.com",
        "file:///etc/passwd",
        "https://user:pass@host",
        "https://host/?token=secret",
        "https://host/#x",
    ] {
        assert_eq!(normalize(bad), None);
    }
}

/// A live client takes no name of staging's, typed or out of a saved list.
#[test]
fn a_typed_address_of_the_other_deployment_is_refused() {
    use baylee_client_core::deployment::Deployment;
    let staging = Deployment::Staging;
    for name in [staging.gateway(), staging.play(), staging.central()] {
        assert_eq!(normalize(name), None, "{name}");
        assert_eq!(normalize(&format!("{name}/play/")), None, "{name}");
    }
    let live = Deployment::Live.gateway();
    assert_eq!(normalize(live).as_deref(), Some(live));
}

/// The live gateway's former address, typed, is saved by today's.
#[test]
fn a_typed_former_address_is_the_live_gateway_s() {
    use baylee_client_core::lobby::gateway_list::{KEYED, PINNED};
    assert_eq!(normalize(&format!("{KEYED}/")), Some(PINNED.to_string()));
}
