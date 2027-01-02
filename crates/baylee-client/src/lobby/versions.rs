//! The gateway's version, on its way to the updater.
//!
//! A gateway restarts into a new version before this client's own package is
//! published. Its word that it is newer is what makes the updater look, at a
//! table as in the lobby; what the updater then finds and installs is GitHub's
//! and signed (`docs/client/update.md` §"Updating"). The way back is how far
//! the update is, for the places that say a gateway is too new for this
//! client.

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
        None => without_an_updater(state.one_gateway(), named.version.as_deref()),
    };
    if *said != named {
        use baylee_client_core::deployment::{self, Deployment};
        if let Some(mut requests) = requests
            && (deployment::current() == Deployment::Live
                || state.gateway.trim_end_matches('/') == Deployment::Staging.gateway())
        {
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

/// Where nothing installs an update, a page is updated by loading it again:
/// its one gateway serves the page of its own version.
fn without_an_updater(page: bool, gateway: Option<&str>) -> Updating {
    if page && gateway.is_some_and(|version| version != baylee_build::VERSION) {
        Updating::Page
    } else {
        Updating::ByHand
    }
}

/// How far this client's own update is.
fn stand(notice: &UpdateNotice) -> Updating {
    match &notice.shown {
        Some(Shown::Ready { .. }) if notice.waits => Updating::AfterGame,
        Some(Shown::Ready { .. }) => Updating::Ready,
        Some(Shown::Fetching { stage, .. }) if *stage != Fetch::Paused => Updating::Arriving,
        // Found, and the player's to fetch.
        Some(Shown::Fetching { .. } | Shown::Available { .. } | Shown::Failed { .. }) => {
            Updating::ByHand
        }
        _ if notice.expecting.is_none() => Updating::ByHand,
        _ if notice.installs => Updating::Awaited,
        // On its way, and the player's to install when it is there.
        _ => Updating::Preparing,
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
        names(&mut app, "0.5.4", Some("0.6.0"));
        assert_eq!(hints(&mut app), ["0.5.4", "0.6.0"]);
        names(&mut app, &"9".repeat(500), None);
        assert!(hints(&mut app).is_empty(), "no version at all");
    }

    /// A gateway for two connections: it sells tickets, says `first` with its
    /// lobby and goes, and is there again as `then`.
    fn restarting_gateway(first: &'static str, then: &'static str) -> String {
        use std::io::{Read as _, Write as _};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let mut versions = [first, then].into_iter();
            let mut open = Vec::new();
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut start = [0; 4];
                stream.peek(&mut start).unwrap();
                if &start == b"POST" {
                    let _ = stream.read(&mut [0; 4096]);
                    let body = r#"{"ticket":"fixture","expires_in":120}"#;
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    continue;
                }
                let Some(version) = versions.next() else {
                    break;
                };
                let mut socket = tungstenite::accept(stream).unwrap();
                let page = format!(r#"{{"games":[],"total":0,"version":"{version}"}}"#);
                socket.send(tungstenite::Message::text(page)).unwrap();
                if version == then {
                    open.push(socket);
                }
            }
        });
        address
    }

    /// A player at a table hears of the version their gateway came back with,
    /// from the socket the table keeps, and the updater is told there and then.
    #[test]
    fn a_gateway_that_restarts_during_a_game_is_heard_at_the_table() {
        let mut app = App::new();
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.gateway = restarting_gateway("0.5.4", "0.6.0");
        state
            .lobby
            .apply(baylee_client_core::lobby::LobbyEvent::LoggedIn {
                token: "fixture-session".into(),
                username: None,
            });
        app.add_plugins((bevy::time::TimePlugin, bevy::state::app::StatesPlugin))
            .insert_state(crate::DuelPhase::Playing)
            .insert_resource(state)
            .init_resource::<super::super::Mailbox>()
            .init_resource::<Feed>()
            .init_resource::<UpdateNotice>()
            .init_resource::<OwnUpdate>()
            .add_message::<UpdateRequest>()
            .add_systems(Update, (super::super::feed::feed, pass_the_word).chain());
        let mut heard = Vec::new();
        let end = web_time::Instant::now() + std::time::Duration::from_secs(60);
        while heard.len() < 2 && web_time::Instant::now() < end {
            app.update();
            heard.extend(hints(&mut app));
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(heard, ["0.5.4", "0.6.0"]);
    }

    /// A browser's page is offered a new one only by a gateway of another
    /// version than its own, and a program without an updater never.
    #[test]
    fn only_a_page_of_another_version_than_its_gateway_is_loaded_again() {
        let ours = release_of(baylee_build::VERSION);
        assert_eq!(ours, baylee_build::VERSION, "compared as it is written");
        for (page, gateway, stands) in [
            (true, None, Updating::ByHand),
            (true, Some(ours), Updating::ByHand),
            (true, Some("99.0.0"), Updating::Page),
            (false, Some("99.0.0"), Updating::ByHand),
        ] {
            assert_eq!(without_an_updater(page, gateway), stands, "{gateway:?}");
        }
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
        let waiting = |waits| UpdateNotice {
            shown: Some(Shown::Ready {
                version: "0.6.0".into(),
                page: String::new(),
            }),
            waits,
            ..UpdateNotice::default()
        };
        assert_eq!(stand(&waiting(false)), Updating::Ready);
        assert_eq!(stand(&waiting(true)), Updating::AfterGame);
        let ready = Shown::Ready {
            version: version.clone(),
            page: page.clone(),
        };
        // Promised only where it installs itself.
        let mut awaited = UpdateNotice {
            expecting: Some(version.clone()),
            ..UpdateNotice::default()
        };
        assert_eq!(stand(&awaited), Updating::Preparing);
        awaited.installs = true;
        assert_eq!(stand(&awaited), Updating::Awaited);
        for (shown, expecting, stands) in [
            (None, None, Updating::ByHand),
            (None, Some(version.clone()), Updating::Preparing),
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
