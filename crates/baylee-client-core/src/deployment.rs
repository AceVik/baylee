//! Which of Baylee's two deployments this client belongs to: live, or staging, where
//! a release is tried before players get it (`docs/central-login.md` §"Staging").
//!
//! It is said once, as the program starts, and never again. An installed client is
//! live unless it was started with `--staging`, and a page is what its own address
//! says. No link, no server, no saved setting and no variable says it: whoever could
//! would choose which server a player's sign-in goes to.

use central_api::Endpoint;
use std::sync::OnceLock;

pub use central_api::Deployment;

/// The switch that starts a program of the client's for staging: the client's own
/// (`baylee_update::staging::FLAG`), and the one it starts its seat bridge with.
pub const SWITCH: &str = "--staging";

static HERE: OnceLock<Deployment> = OnceLock::new();

/// Says which one this process belongs to, before anything asks.
///
/// # Panics
/// Something asked already and was told another: its files or its keys are then the
/// other deployment's, and going on would mix the two.
pub fn choose(deployment: Deployment) {
    assert_eq!(
        *HERE.get_or_init(|| deployment),
        deployment,
        "the deployment is chosen before anything asks for it"
    );
}

/// The one this process belongs to, live unless [`choose`] said otherwise.
#[must_use]
pub fn current() -> Deployment {
    *HERE.get_or_init(|| Deployment::Live)
}

/// The one a page belongs to, by its own address: live for every page that is not
/// staging's, as a gateway somebody runs at home serves one.
#[must_use]
pub fn of_page(origin: Option<&str>) -> Deployment {
    origin
        .and_then(Deployment::of_page)
        .unwrap_or(Deployment::Live)
}

/// Whether `address` is at a name of the deployment this process does not belong to.
/// Nothing is sent there, whoever gave the address.
#[must_use]
pub fn is_foreign(address: &str) -> bool {
    is_foreign_to(current(), address)
}

/// [`is_foreign`] for a process of `here`. Only the host counts: another scheme, port
/// or path is the same machine.
#[must_use]
pub fn is_foreign_to(here: Deployment, address: &str) -> bool {
    url::Url::parse(address.trim())
        .ok()
        .and_then(|url| {
            let host = url.host_str()?.trim_end_matches('.').to_ascii_lowercase();
            Some(Endpoint::from(here).is_foreign(&format!("https://{host}")))
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Deployment::{Live, Staging};

    fn names(of: Deployment) -> Vec<&'static str> {
        [of.central(), of.gateway(), of.play(), of.site(), of.tower()]
            .into_iter()
            .chain(of.gateway_aliases().iter().copied())
            .chain(of.tower_worker())
            .collect()
    }

    /// The point of it all: no name of live is reachable from a staging client and
    /// none of staging from a live one, however it is written.
    #[test]
    fn neither_deployment_reaches_a_name_of_the_other() {
        for (here, other) in [(Live, Staging), (Staging, Live)] {
            for name in names(other) {
                let host = name.trim_start_matches("https://");
                for written in [
                    name.to_owned(),
                    format!(" {name}/play/?x=1 "),
                    format!("http://{host}"),
                    format!("wss://{host}/session"),
                    format!("https://{host}:8443"),
                    format!("https://{host}."),
                    format!("https://someone@{}", host.to_uppercase()),
                ] {
                    assert!(is_foreign_to(here, &written), "{here:?}: {written}");
                    assert!(!is_foreign_to(other, &written), "{other:?}: {written}");
                }
            }
            for anybodys in [
                "https://gateway.example",
                "http://127.0.0.1:28766",
                "https://play.baylee.app.example",
                "https://api.scryfall.com",
                "nonsense",
                "",
            ] {
                assert!(!is_foreign_to(here, anybodys), "{here:?}: {anybodys}");
            }
        }
    }

    #[test]
    fn a_page_is_stagings_by_its_own_address_alone() {
        assert_eq!(of_page(Some(Staging.play())), Staging);
        assert_eq!(of_page(Some(Staging.gateway())), Staging);
        for live in [
            None,
            Some(Live.play()),
            Some(Live.gateway()),
            Some("https://gateway.example"),
            Some("http://127.0.0.1:8080"),
            Some("https://play-staging.home.baylee.app.example"),
            Some("http://play-staging.home.baylee.app"),
        ] {
            assert_eq!(of_page(live), Live, "{live:?}");
        }
    }

    /// A process nobody told anything is a live one.
    #[test]
    fn nobody_said_is_live() {
        assert_eq!(current(), Live);
    }
}
