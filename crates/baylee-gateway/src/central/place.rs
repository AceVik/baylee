//! Which Baylee Central this gateway belongs to: live, staging or one on this
//! machine. The operator's word alone says so, in the environment
//! (`BAYLEE_CENTRAL_ENDPOINT`) or in the bridge's file, and a word that is none
//! of the three stops the start: a slip never ends up at live.

use baylee_account::Endpoint;
use central_api::Deployment;

/// The endpoint `word` names: exactly `live` or `staging`, else a numeric
/// loopback address with its port.
pub(super) fn endpoint(word: &str) -> Result<Endpoint, ()> {
    Deployment::named(word).map_or_else(
        || Endpoint::development(word).map_err(|_| ()),
        |deployment| Ok(deployment.into()),
    )
}

/// What the environment says: live where it says nothing.
pub(super) fn from_env(said: Result<String, std::env::VarError>) -> Result<Endpoint, ()> {
    match said {
        Ok(word) => endpoint(&word),
        Err(std::env::VarError::NotPresent) => Ok(Endpoint::live()),
        Err(std::env::VarError::NotUnicode(_)) => Err(()),
    }
}

/// Holds an address of this gateway's own to `endpoint`: well formed, and no name
/// of the other deployment, whose players and credentials are not this one's.
pub(super) fn own_origin(endpoint: &Endpoint, origin: &str) -> Result<(), ()> {
    baylee_account::gateway::validate_origin(origin, !endpoint.is_deployed()).map_err(|_| ())?;
    if endpoint.is_foreign(origin) {
        return Err(());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::VarError;

    #[test]
    fn a_word_is_live_staging_or_this_machine_and_nothing_else() {
        assert_eq!(from_env(Err(VarError::NotPresent)), Ok(Endpoint::live()));
        assert_eq!(from_env(Ok("live".into())), Ok(Endpoint::live()));
        assert_eq!(from_env(Ok("staging".into())), Ok(Endpoint::staging()));
        assert_eq!(
            from_env(Ok("http://127.0.0.1:28790".into())),
            Ok(Endpoint::development("http://127.0.0.1:28790").unwrap())
        );
        for slip in [
            "",
            "Staging",
            "staging ",
            "stage",
            "LIVE",
            "development",
            "https://central.baylee.app",
            "https://central-staging.home.baylee.app",
            "http://localhost:28790",
        ] {
            assert!(from_env(Ok(slip.into())).is_err(), "{slip:?}");
        }
        assert!(from_env(Err(VarError::NotUnicode("live".into()))).is_err());
    }

    /// Neither deployment's gateway stands at a name of the other.
    #[test]
    fn no_gateway_stands_at_a_name_of_the_other_deployment() {
        for (own, other) in [
            (Deployment::Live, Deployment::Staging),
            (Deployment::Staging, Deployment::Live),
        ] {
            let here = Endpoint::from(own);
            assert!(own_origin(&here, own.gateway()).is_ok());
            assert!(own_origin(&here, "https://gateway.example").is_ok());
            for name in [other.gateway(), other.play(), other.site(), other.central()] {
                assert!(own_origin(&here, name).is_err(), "{own:?} at {name}");
            }
        }
    }
}
