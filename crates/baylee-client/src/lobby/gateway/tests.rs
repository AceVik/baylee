#[allow(clippy::wildcard_imports)] // what is under test
use super::*;

#[test]
fn a_gateway_with_game_totals_may_not_report_presence() {
    for players_online in [None, Some(0), Some(42)] {
        let probe = Probe::Known(baylee_client_core::lobby::gateway_info::GatewayInfo {
            games_running: Some(3),
            rooms_waiting: Some(2),
            players_online,
            ..default()
        });
        let row = row_words(
            &crate::shellkit::look::TAVERN,
            "https://gateway.invalid",
            Some(&probe),
            Lang::En,
        );
        assert_eq!(row.stats, Some((players_online, 2, 3)));
    }
}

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

/// The live gateway's former address, typed, is saved by today's.
#[test]
fn a_typed_former_address_is_the_live_gateway_s() {
    use baylee_client_core::lobby::gateway_list::{KEYED, PINNED};
    assert_eq!(normalize(&format!("{KEYED}/")), Some(PINNED.to_string()));
}
