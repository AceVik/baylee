//! The gateway's version, on its way to the updater.
//!
//! A gateway restarts into a new version before this client's own package is
//! published. Its word that it is newer is what makes the updater look, at a
//! table as in the lobby; what the updater then finds and installs is GitHub's
//! and signed (`docs/client.md` §"Updating"). The way back is how far the
//! update is, for the places that say a gateway is too new for this client.

use super::LobbyState;
use super::feed::Feed;
use crate::OwnUpdate;
use crate::update::{Fetch, Shown, UpdateNotice, UpdateRequest};
use baylee_client_core::lobby::GameListing;
use baylee_client_core::lobby::gateway_info::Probe;
use baylee_client_core::updating::{Updating, release_of};
use bevy::prelude::*;

/// The versions a gateway names with every page of its lobby.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Named {
    /// Its own.
    version: Option<String>,
    /// A newer one it knows of.
    release: Option<String>,
}

impl Named {
    pub(super) fn of(listing: &GameListing) -> Self {
        let read = |version: &Option<String>| {
            let version = release_of(version.as_deref()?);
            (!version.is_empty()).then(|| version.to_owned())
        };
        Self {
            version: read(&listing.version),
            release: read(&listing.release),
        }
    }
}

/// Tells the updater what the gateway named, once for each word, and the
/// lobby and the table how far the update is.
pub(super) fn pass_the_word(
    mut state: ResMut<LobbyState>,
    feed: Res<Feed>,
    notice: Option<Res<UpdateNotice>>,
    requests: Option<ResMut<Messages<UpdateRequest>>>,
    table: Option<ResMut<OwnUpdate>>,
    mut said: Local<Named>,
) {
    let mut named = if feed.epoch == state.gateway_epoch {
        feed.named.clone()
    } else {
        Named::default()
    };
    // A gateway from before it said so with its lobby says it in `/info`.
    if named.version.is_none()
        && let Some(Probe::Known(info)) = state.probes.get(&state.gateway)
    {
        named.version = Some(release_of(&info.version).to_owned()).filter(|v| !v.is_empty());
    }
    let updating = match notice.as_deref() {
        Some(notice) => stand(notice),
        // No updater: a page is updated by loading it again.
        None if state.one_gateway()
            && named
                .version
                .as_deref()
                .is_some_and(|v| v != baylee_build::VERSION) =>
        {
            Updating::Page
        }
        None => Updating::ByHand,
    };
    if *said != named {
        if let Some(mut requests) = requests {
            for version in [&named.version, &named.release].into_iter().flatten() {
                requests.write(UpdateRequest::Hint(version.clone()));
            }
        }
        *said = named;
    }
    if state.updating != updating {
        state.updating = updating;
    }
    if let Some(mut table) = table
        && table.0 != updating
    {
        table.0 = updating;
    }
}

/// How far this client's own update is.
fn stand(notice: &UpdateNotice) -> Updating {
    match &notice.shown {
        Some(Shown::Ready { .. }) => Updating::Ready,
        Some(Shown::Fetching { stage, .. }) if *stage != Fetch::Paused => Updating::Arriving,
        // Found, and the player's to fetch.
        Some(Shown::Fetching { .. } | Shown::Available { .. } | Shown::Failed { .. }) => {
            Updating::ByHand
        }
        _ if notice.expecting.is_some() => Updating::Awaited,
        _ => Updating::ByHand,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::Why;

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<LobbyState>()
            .init_resource::<Feed>()
            .init_resource::<UpdateNotice>()
            .init_resource::<OwnUpdate>()
            .add_message::<UpdateRequest>()
            .add_systems(Update, pass_the_word);
        app
    }

    fn hints(app: &mut App) -> Vec<String> {
        app.world_mut()
            .resource_mut::<Messages<UpdateRequest>>()
            .drain()
            .filter_map(|request| match request {
                UpdateRequest::Hint(version) => Some(version),
                _ => None,
            })
            .collect()
    }

    fn names(app: &mut App, version: &str, release: Option<&str>) {
        let listing = GameListing {
            version: Some(version.into()),
            release: release.map(Into::into),
            ..GameListing::default()
        };
        app.world_mut().resource_mut::<Feed>().named = Named::of(&listing);
        app.update();
    }

    /// Every page carries the version and the updater hears of it once; a
    /// restarted gateway's new one, and a newer release it knows of, are news.
    #[test]
    fn what_the_gateway_names_reaches_the_updater_once() {
        let mut app = app();
        names(&mut app, "0.5.4", None);
        names(&mut app, "0.5.4", None);
        assert_eq!(hints(&mut app), ["0.5.4"]);
        names(&mut app, "0.5.4", Some("0.5.5"));
        assert_eq!(hints(&mut app), ["0.5.4", "0.5.5"]);
        names(&mut app, &"9".repeat(500), None);
        assert!(hints(&mut app).is_empty(), "no version at all");
    }

    #[test]
    fn a_gateway_that_names_none_with_its_lobby_is_read_by_its_info() {
        let mut app = app();
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let gateway = state.gateway.clone();
        let info = baylee_client_core::lobby::gateway_info::GatewayInfo {
            version: "0.5.4+build.9 (0123456789)".into(),
            ..Default::default()
        };
        state.probes.insert(gateway, Probe::Known(info));
        app.update();
        assert_eq!(hints(&mut app), ["0.5.4"]);
    }

    /// The lobby and the table say what the updater is doing, and ask the
    /// player to update only where the player has to.
    #[test]
    fn the_places_that_name_the_gateway_too_new_follow_the_update() {
        let mut app = app();
        let (version, page) = ("0.5.4".to_owned(), String::new());
        let fetching = |stage| Shown::Fetching {
            version: version.clone(),
            page: page.clone(),
            stage,
        };
        let available = Shown::Available {
            version: version.clone(),
            page: page.clone(),
            why: Why::Off,
        };
        let ready = Shown::Ready {
            version: version.clone(),
            page: page.clone(),
        };
        for (shown, expecting, stands) in [
            (None, None, Updating::ByHand),
            (None, Some(version.clone()), Updating::Awaited),
            (Some(fetching(Fetch::Downloading)), None, Updating::Arriving),
            (Some(fetching(Fetch::Paused)), None, Updating::ByHand),
            (Some(available), None, Updating::ByHand),
            (Some(ready), None, Updating::Ready),
        ] {
            let mut notice = app.world_mut().resource_mut::<UpdateNotice>();
            notice.shown = shown;
            notice.expecting = expecting;
            app.update();
            assert_eq!(app.world().resource::<LobbyState>().updating, stands);
            assert_eq!(app.world().resource::<OwnUpdate>().0, stands);
        }
    }
}
