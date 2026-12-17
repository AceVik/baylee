//! Desktop Adventure lives inside the existing authenticated lobby. The
//! gateway remains the only network endpoint and the table remains a normal
//! Baylee duel. Only the surface to which the player returns is different.

mod audio;
pub(crate) mod decks;
mod discovery;
mod link;
#[cfg(test)]
mod tests;

use crate::host::LinkState;
use crate::lobby::destination::{Destination, LobbyShown};
use crate::{
    DuelCommand, DuelPhase, InstalledHost, LobbyState, NetworkHost, OpeningFormat, SeatTicket,
};
use baylee_core::ids::PlayerId;
use baylee_world_client_core::{ConnectionFailure, Phase, WorldClient, WorldUiSet};
use baylee_world_protocol::{ChatMessage, Command as Intent, Event, Notice, Rival};
use bevy::prelude::*;
use link::{Fault, Link};
use std::time::Duration;

/// Gateway epoch and login serial. A renewed bearer for the same account
/// keeps its visit, a sign-out or gateway switch immediately invalidates it.
type Session = (u64, u64);

pub(super) fn install(app: &mut App) {
    install_bridge(app);
    app.add_plugins((
        baylee_client_world::WorldScenePlugin,
        baylee_client_world_ui::WorldUiPlugin,
    ));
    audio::install(app);
    app.add_systems(Update, request_report.after(WorldUiSet));
}

/// Adventure uses the same report form and consent flow as the lobby and table.
fn request_report(
    mut requests: MessageReader<baylee_client_world_ui::RequestReport>,
    desk: Option<ResMut<crate::report::ReportDesk>>,
) {
    if !requests.is_empty() {
        requests.clear();
        if let Some(mut desk) = desk {
            desk.asked = true;
        }
    }
}

fn install_bridge(app: &mut App) {
    app.init_resource::<WorldClient>()
        .init_resource::<crate::quality::WorldPosition>()
        .add_systems(PostUpdate, track_exploration)
        .init_resource::<Visit>()
        .init_resource::<discovery::Discovery>()
        .add_systems(
            Last,
            discovery::discover
                .run_if(in_state(LobbyShown))
                .run_if(in_state(Destination::Lobby)),
        )
        .add_systems(
            OnTransition {
                exited: Destination::Lobby,
                entered: Destination::Adventure,
            },
            enter,
        )
        .add_systems(
            OnTransition {
                exited: Destination::Adventure,
                entered: Destination::Lobby,
            },
            leave,
        )
        .add_systems(
            OnTransition {
                exited: Destination::AdventureDeck,
                entered: Destination::Lobby,
            },
            leave,
        )
        .add_systems(
            OnEnter(DuelPhase::Opening),
            encounter_table.run_if(in_state(Destination::Adventure)),
        )
        .add_systems(
            OnEnter(DuelPhase::Closed),
            return_from_table.run_if(in_state(Destination::Adventure)),
        )
        .add_systems(
            PostUpdate,
            close_gallery.run_if(in_state(Destination::Adventure)),
        )
        .add_systems(Update, receive.before(WorldUiSet).run_if(visiting))
        .add_systems(
            PostUpdate,
            (decks::synchronize, send).chain().run_if(visiting),
        );
}

/// A visit can survive a duel or an open deck builder. Only the visible
/// world uses exploration pacing, and an unchanged hero can still idle.
fn track_exploration(
    destination: Res<State<Destination>>,
    client: Res<WorldClient>,
    mut position: ResMut<crate::quality::WorldPosition>,
) {
    let at = if *destination.get() == Destination::Adventure && client.phase == Phase::Exploring {
        client
            .view
            .as_ref()
            .map(|view| (view.me.at.x, view.me.at.z))
    } else {
        None
    };
    position.set_if_neq(crate::quality::WorldPosition(at));
}

fn visiting(destination: Res<State<Destination>>) -> bool {
    *destination.get() != Destination::Lobby
}

#[derive(Resource, Default)]
struct Visit {
    session: Option<Session>,
    link: Option<Link>,
    next: Duration,
    /// Limit forced bearer renewals even if every HTTP upgrade returns 401.
    renew_after: Duration,
    /// Also discard previously shown lines after a Central contact update.
    prune_at: Duration,
    attempts: u8,
    /// Do not force the player back into a game they just left, even if a
    /// reconnect to the realm and the game's settlement crossed in flight.
    last_game: Option<String>,
    /// Consumed once after the table plugin has initialized the fresh duel.
    presentation: Option<EncounterPresentation>,
    /// A participant's own game takes priority over an open gallery.
    pending_seat: Option<EncounterSeat>,
    watching: bool,
    /// Survives an interruption until the server confirms settlement.
    battling: bool,
}

struct EncounterPresentation {
    rival: Rival,
    reinforcements: Vec<Rival>,
}

struct EncounterSeat {
    ticket: SeatTicket,
    presentation: EncounterPresentation,
}

fn enter(
    lobby: Res<LobbyState>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut visit: ResMut<Visit>,
    mut client: ResMut<WorldClient>,
) {
    *visit = Visit {
        session: lobby.adventure.available,
        ..default()
    };
    *client = WorldClient {
        phase: Phase::Connecting,
        german: lobby.lobby.lang() == baylee_client_core::Lang::De,
        reduce_motion: prefs.is_some_and(|p| p.all().reduce_motion),
        ..default()
    };
    debug!("Adventure: connecting through the selected gateway");
}

fn leave(
    mut lobby: ResMut<LobbyState>,
    mut visit: ResMut<Visit>,
    mut client: ResMut<WorldClient>,
    mut discovery: ResMut<discovery::Discovery>,
    mailbox: Res<crate::lobby::Mailbox>,
) {
    decks::abandon(&mut lobby);
    if visit.battling && visit.current(&lobby) {
        lobby.check_adventure_seat(&mailbox);
    }
    *visit = Visit::default();
    *client = WorldClient::default();
    *discovery = discovery::Discovery::default();
    lobby.adventure = crate::lobby::destination::Entry::default();
    debug!("Adventure: returned to the lobby");
}

fn encounter_table(
    mut visit: ResMut<Visit>,
    client: Res<WorldClient>,
    mut duel: ResMut<crate::Duel>,
    mut theme: ResMut<crate::feltmat::ActiveTableTheme>,
) {
    use crate::feltmat::{Landscape, TableTheme};
    use baylee_world_protocol::Zone;
    if client.phase != Phase::Duel {
        return;
    }
    let Some(presentation) = visit.presentation.take() else {
        return;
    };
    let Some(game) = visit.last_game.clone() else {
        return;
    };
    let arena = match presentation.rival.zone {
        Zone::Town | Zone::Capital | Zone::Harbor => Landscape::Town,
        Zone::Forest | Zone::Meadow | Zone::Fen | Zone::Frost | Zone::Bloom => Landscape::Forest,
        Zone::Dungeon | Zone::Ridge | Zone::Gorge | Zone::Summit => Landscape::Vault,
    };
    let labels = std::iter::once(presentation.rival)
        .chain(presentation.reinforcements)
        .map(|opponent| {
            if client.german {
                opponent.name.de
            } else {
                opponent.name.en
            }
        })
        .collect();
    duel.adventure_opponents(game, labels);
    theme.0 = TableTheme::Adventure(arena);
}

fn return_from_table(mut visit: ResMut<Visit>, mut client: ResMut<WorldClient>) {
    visit.watching = false;
    if client.phase == Phase::Duel {
        client.phase = if !client.roster.is_empty() {
            Phase::Editor
        } else if client.view.is_some() {
            Phase::Exploring
        } else {
            Phase::Failed
        };
        client.revision = client.revision.wrapping_add(1);
        debug!("Adventure: table closed");
    }
}

// Let the gallery enter its own table state before closing it. The watch and
// seat messages can arrive in the same frame, before the opening transition.
fn close_gallery(
    phase: Res<State<DuelPhase>>,
    visit: Res<Visit>,
    host: Option<Res<InstalledHost>>,
    mut client: ResMut<WorldClient>,
    mut duel: MessageWriter<DuelCommand>,
) {
    if !visit.watching || *phase.get() == DuelPhase::Closed {
        return;
    }
    if visit.pending_seat.is_some() {
        duel.write(DuelCommand::Close);
    } else if *phase.get() == DuelPhase::Opening
        && host.is_some_and(|host| {
            matches!(
                host.0.link(),
                LinkState::Down | LinkState::Refused { .. } | LinkState::Closed(_)
            )
        })
    {
        // The game can end or the world grant can expire before the gallery opens.
        client.apply(Event::Notice(Notice::WatchUnavailable));
        duel.write(DuelCommand::Close);
    }
}

fn open_table(client: &mut WorldClient, commands: &mut Commands, ticket: SeatTicket) -> bool {
    let Ok(host) = NetworkHost::connect(ticket) else {
        warn!("Adventure: could not start the table connection");
        client.apply(Event::Notice(Notice::Interrupted));
        return false;
    };
    client.phase = Phase::Duel;
    client.outbox.clear();
    client.dialogue = None;
    client.revision = client.revision.wrapping_add(1);
    commands.queue(move |world: &mut World| {
        world.insert_resource(InstalledHost(Box::new(host)));
        world.write_message(OpeningFormat(None));
        world.write_message(DuelCommand::Open);
    });
    true
}

impl Visit {
    fn sit(&mut self, client: &mut WorldClient, commands: &mut Commands, seat: EncounterSeat) {
        self.battling = true;
        let game = seat.ticket.game_id.clone();
        if open_table(client, commands, seat.ticket) {
            self.last_game = Some(game);
            self.presentation = Some(seat.presentation);
            debug!("Adventure: opening an encounter");
        }
    }

    fn current(&self, lobby: &LobbyState) -> bool {
        // A late reply to ordinary seat discovery can finish just after
        // entry. Let the lobby take that seat, including its loading cover.
        // An Adventure table never changes the underlying lobby screen.
        self.session.is_some()
            && self.session == lobby.world_session()
            && (matches!(
                lobby.lobby.screen(),
                baylee_client_core::lobby::Screen::Table
            ) || decks::active(lobby))
            && lobby.lobby.awaiting().is_none()
    }

    fn interrupt(&mut self, client: &mut WorldClient, now: Duration, fault: Fault) {
        self.link = None;
        // A dropped request may already have taken effect on the server.
        // Do not replay an old purchase, movement or invitation after reconnect.
        client.outbox.clear();
        client.retain_chat(|_| false);
        client.dialogue = None;
        client.view = None;
        client.connection_failure = match fault {
            Fault::Refused(reason) => Some(reason),
            _ => None,
        };
        if client.phase != Phase::Duel {
            client.phase = Phase::Failed;
        }
        client.apply(Event::Notice(Notice::Interrupted));
        if matches!(fault, Fault::Expired(_)) {
            self.session = None;
            client.exit = true;
            return;
        }
        let delay = 1_u64 << self.attempts.min(4);
        self.next = now + Duration::from_secs(delay);
        self.attempts = self.attempts.saturating_add(1);
        warn!(
            ?fault,
            delay, "Adventure: disconnected, retrying in seconds"
        );
    }

    fn project(
        &mut self,
        client: &mut WorldClient,
        commands: &mut Commands,
        gateway: &str,
        bearer: &str,
        event: Event,
    ) {
        match event {
            Event::Seat {
                game,
                token,
                seat,
                rival,
                reinforcements,
            } => {
                if self.last_game.as_ref() == Some(&game) {
                    return;
                }
                let seat = EncounterSeat {
                    ticket: SeatTicket {
                        gateway: gateway.to_owned(),
                        game_id: game,
                        seat: PlayerId::new(seat),
                        seat_token: token,
                        watch: false,
                    },
                    presentation: EncounterPresentation {
                        rival,
                        reinforcements,
                    },
                };
                if self.watching {
                    self.battling = true;
                    self.pending_seat = Some(seat);
                } else if client.phase == Phase::Exploring {
                    self.sit(client, commands, seat);
                }
            }
            Event::Watch { game } => {
                if client.phase != Phase::Exploring
                    || client.deck_builder
                    || self.battling
                    || self.pending_seat.is_some()
                {
                    return;
                }
                let ticket = SeatTicket {
                    gateway: gateway.to_owned(),
                    game_id: game,
                    seat: PlayerId::new(0),
                    seat_token: bearer.to_owned(),
                    watch: true,
                };
                if open_table(client, commands, ticket) {
                    self.watching = true;
                    debug!("Adventure: opening a gallery");
                }
            }
            Event::Create if client.phase == Phase::Duel => {}
            Event::Create | Event::Roster(_) | Event::View(_) => {
                // A reconnect can deliver the roster after the realm has
                // settled the duel but before the player closes the table.
                let at_table = client.phase == Phase::Duel;
                self.attempts = 0;
                client.connection_failure = None;
                client.apply(event);
                if at_table {
                    client.phase = Phase::Duel;
                }
                self.battling = client.view.as_ref().is_some_and(|view| view.battling);
            }
            _ => client.apply(event),
        }
    }
}

fn chat_available(lobby: &LobbyState, social: Option<&crate::social::SocialHost>) -> bool {
    lobby.lobby.guest()
        || !lobby.central_ready()
        || social.is_some_and(|host| {
            host.central_contacts_loaded()
                && host
                    .machine()
                    .is_some_and(baylee_client_core::social::Social::online)
        })
}

fn receive(
    mut commands: Commands,
    mut lobby: ResMut<LobbyState>,
    mailbox: Res<crate::lobby::Mailbox>,
    social: Option<Res<crate::social::SocialHost>>,
    time: Res<Time<Real>>,
    mut visit: ResMut<Visit>,
    mut client: ResMut<WorldClient>,
) {
    let now = time.elapsed();
    if !visit.current(&lobby) || client.exit {
        return;
    }
    if client.phase != Phase::Duel
        && let Some(seat) = visit.pending_seat.take()
    {
        visit.sit(&mut client, &mut commands, seat);
    }
    if now < visit.next {
        return;
    }
    let Some(token) = lobby.lobby.token() else {
        return;
    };
    // Gateway-local blocks are enforced on the wire. Central's block list
    // and personal ignores stay on this device. While Central chat is locked
    // or reconnecting, do not show incoming lines without a contact list.
    let machine = social
        .as_deref()
        .and_then(crate::social::SocialHost::machine);
    let chat_ready = chat_available(&lobby, social.as_deref());
    let visible = |line: &ChatMessage| {
        chat_ready
            && machine
                .is_none_or(|m| !m.contacts().is_blocked(&line.tag) && !m.is_ignored(&line.tag))
    };
    if now >= visit.prune_at {
        client.retain_chat(visible);
        visit.prune_at = now + Duration::from_secs(1);
    }
    let link = visit
        .link
        .take()
        .map_or_else(|| Link::open(&lobby.gateway, token, now), Ok);
    let result = link.and_then(|mut link| {
        link.receive(now, |event| {
            if let Event::Chat(line) = &event
                && !visible(line)
            {
                return;
            }
            visit.project(&mut client, &mut commands, &lobby.gateway, token, event);
        })?;
        Ok(link)
    });
    match result {
        Ok(link) => visit.link = Some(link),
        Err(fault) => {
            if let Fault::Expired(reason) = fault {
                lobby.world_session_ended(&mailbox, reason);
            } else if fault == Fault::Refused(ConnectionFailure::Unauthorized)
                && lobby.lobby.central_bound()
                && lobby.lobby.has_registered_gateway_account()
                && now >= visit.renew_after
            {
                // A stale bearer need not end the session. Use the lobby's
                // existing renewal and Central recovery path, also at a table.
                lobby.bypass_change_detection().lobby.renew_the_bearer_now();
                visit.renew_after = now + Duration::from_secs(15);
            }
            visit.interrupt(&mut client, now, fault);
        }
    }
}

fn send(
    lobby: Res<LobbyState>,
    social: Option<Res<crate::social::SocialHost>>,
    time: Res<Time<Real>>,
    mut visit: ResMut<Visit>,
    mut client: ResMut<WorldClient>,
    mut destination: ResMut<NextState<Destination>>,
    mut duel: MessageWriter<DuelCommand>,
) {
    // Re-check after lobby poll, where a sign-out or revoked bearer can land.
    if client.exit || !visit.current(&lobby) {
        if client.phase == Phase::Duel {
            duel.write(DuelCommand::Close);
        }
        visit.link = None;
        client.outbox.clear();
        destination.set(Destination::Lobby);
        return;
    }
    if !matches!(client.phase, Phase::Editor | Phase::Exploring) {
        client.outbox.clear();
        return;
    }
    while let Some(command) = client.outbox.pop_front() {
        if matches!(command, Intent::Chat { .. }) && !chat_available(&lobby, social.as_deref()) {
            client.apply(Event::Notice(Notice::Unavailable));
            continue;
        }
        let sent = visit
            .link
            .as_mut()
            .ok_or(Fault::Unreachable)
            .and_then(|link| link.send(&command));
        if let Err(fault) = sent {
            visit.interrupt(&mut client, time.elapsed(), fault);
            break;
        }
    }
}
