//! A private Play fixture for the passive rendering harness. Menus, layout,
//! controls and notifications are real. Only the account's data and the two
//! queue replies below are supplied locally, without credentials or a host.
//! The Daily and the Weekly are answered by `challenges::visual_fixture`.
use super::{Action, Format, League, LobbyState, api, queue};
use crate::lobby::{Hub, central};
use api::ai::AiOpponents;
use api::{QueueState, Rank};
use baylee_client_core::aiplayers::Opponents;
use baylee_client_core::lobby::play::own::Own;
use baylee_client_core::lobby::play::{Kind, TableDraft};
use baylee_client_core::lobby::{
    DeckSummary, GameListing, GameSeat, GameSummary, LobbyEvent, SeatKind,
};
use baylee_core::preset::TableMode;
use bevy::prelude::*;
use uuid::Uuid;

fn enabled() -> bool {
    std::env::var("BAYLEE_E2E_RANKED_FIXTURE").as_deref() == Ok("1")
        && std::env::var_os("BAYLEE_DEV_PASSIVE").is_some()
        && std::env::var_os("BAYLEE_DEV_CONTROL").is_some()
        && std::env::var("BAYLEE_GATEWAY").as_deref() == Ok("http://127.0.0.1:9")
}
pub(crate) fn fixture_session(state: &LobbyState) -> bool {
    // A real Central account has a UUIDv7 and a real gateway bearer.
    state.lobby.token() == Some("")
        && state
            .central_handle()
            .is_some_and(|h| h.public_id == Some([0; 16]))
}

/// The isolated QA desk has no account worker. Exercise the same projection
/// and attribution layout without sending even synthetic cards to Central.
pub(super) fn deck_rating(state: &LobbyState) -> Option<(Format, Uuid, api::DeckPreview)> {
    if !enabled()
        || !fixture_session(state)
        || std::env::var_os("BAYLEE_CENTRAL_DEV_ENDPOINT").is_some()
    {
        return None;
    }
    let format = queue::effective_format(state);
    let (id, _) = queue::selected(state)?;
    Some((format, id, preview(format)))
}

fn preview(format: Format) -> api::DeckPreview {
    let recorded = format == Format::Highlander;
    api::DeckPreview {
        format,
        elo: 1463,
        source: if recorded {
            api::PreviewSource::Recorded
        } else {
            api::PreviewSource::Inherited
        },
        edit_loss: if recorded { 0 } else { 7 },
        changed_copies: if recorded { 0 } else { 2 },
        compared_copies: if recorded { 100 } else { 60 },
        rank: Rank {
            league: League::Gold,
            division: Some(2),
            champion_place: None,
        },
        placement_games: 10,
    }
}

/// A different deck league under the champion player in the test room.
pub(crate) fn room_deck(
    state: &LobbyState,
    game: &str,
    seat: u32,
    name: &str,
) -> Option<api::DeckPreview> {
    if !fixture_session(state)
        || !enabled()
        || std::env::var_os("BAYLEE_CENTRAL_DEV_ENDPOINT").is_some()
        || state.lobby.awaiting()?.game_id != game
        || seat != 0
        || name != ROOM_DECKS[0]
    {
        return None;
    }
    Some(api::DeckPreview {
        format: Format::Commander,
        elo: 2101,
        source: api::PreviewSource::Recorded,
        edit_loss: 0,
        changed_copies: 0,
        compared_copies: 99,
        placement_games: 10,
        rank: Rank {
            league: League::Diamond,
            division: Some(1),
            champion_place: None,
        },
    })
}

/// Exercise a real import dialog without borrowing the user's clipboard.
pub(crate) fn deck_sample(state: &mut LobbyState, sample: &str) -> bool {
    if !enabled() || !fixture_session(state) {
        return false;
    }
    if sample == "pool" {
        // Keep real print IDs, costs and layout so the review exercises the
        // exact same thumbnail loader and hover preview as an ordinary deck.
        let cards = baylee_cards::pool::rows()
            .iter()
            .filter(|card| matches!(card.english_name.as_str(), "Forest" | "Island" | "Sol Ring"))
            .map(baylee_client_core::PoolCard::from_registry)
            .collect();
        state.lobby.apply(LobbyEvent::Pool {
            cards,
            has_text: true,
            keeps_waiting: true,
        });
        seed_editions(state);
        return true;
    }
    let text = match sample {
        "list" => {
            "4 Forest (MDD) 301 [Foil]\n2 Island (MDD) 294 (etched)\n1 Sol Ring (FRC) 21\n\nSideboard\n1 Forest"
        }
        "prose" => {
            "Bitte vier Forest aus M11, Nummer 247, in Foil und einen Sol Ring ins Sideboard."
        }
        "file" => "https://github.com/example/decks/blob/main/cats.txt",
        _ => return false,
    };
    let builder = state.lobby.builder_mut();
    if !matches!(
        builder.transfer(),
        Some(baylee_client_core::deckbuilder::transfer::Transfer::Import(
            _
        ))
    ) {
        return false;
    }
    builder.import_paste(text);
    true
}

/// Use known catalogue IDs for the choices above, leaving the sideboard
/// Forest on the compiled reference so both prints can be compared.
fn seed_editions(state: &mut LobbyState) {
    use baylee_client_core::deckbuilder::{Printing, Zone};
    let deck = state.lobby.builder_mut();
    for (name, set, number, id) in [
        (
            "Forest",
            "mdd",
            "301",
            "2e781bfd-f8cb-4d20-b977-4359f3a21311",
        ),
        (
            "Island",
            "mdd",
            "294",
            "1335d293-3dd2-4f13-bd2c-22181f4528ee",
        ),
        (
            "Sol Ring",
            "frc",
            "21",
            "8ee443cc-e17a-493b-9c93-1f9e141a30e4",
        ),
    ] {
        let Some(slot) = deck.pool().iter().position(|c| c.english_name == name) else {
            continue;
        };
        let index = deck.pool()[slot].index;
        let _ = deck.open_picker(slot, Zone::Main);
        deck.set_printings(
            index,
            vec![Printing {
                scryfall_id: id.into(),
                set: set.into(),
                collector_number: number.into(),
                lang: "en".into(),
                ..default()
            }],
            true,
        );
        deck.close_picker();
    }
}

pub(super) fn install(app: &mut App) {
    if enabled() {
        if std::env::var_os("BAYLEE_E2E_RANKED_RESULT").is_some() {
            app.add_systems(
                OnEnter(crate::DuelPhase::Finished),
                defeat.after(crate::hud::spawn_finish),
            );
        }
        app.add_systems(
            Update,
            (
                seat_an_ai,
                room_profiles,
                refresh_library,
                dev_own_profile.before(super::apply_player_defaults),
            ),
        );
    }
}

/// Opening Decks refreshes the library and then the table list. The isolated
/// account's inert worker cannot answer, so finish the chain with its own rows.
fn refresh_library(mut state: ResMut<LobbyState>) {
    if !state.reads(crate::lobby::Chapter::Decks)
        || !state.lobby.refreshing()
        || !fixture_session(&state)
        || std::env::var_os("BAYLEE_CENTRAL_DEV_ENDPOINT").is_some()
    {
        return;
    }
    let decks = state.lobby.decks().to_vec();
    let games = GameListing::of(state.lobby.games().to_vec());
    state.lobby.apply(LobbyEvent::Decks(decks));
    state.lobby.apply(LobbyEvent::Games(games));
}

/// Exercise both surfaces after a real offline concession. This is only
/// installed for the isolated loopback fixture, never for a signed-in seat.
fn defeat(
    mut commands: Commands,
    mut state: ResMut<LobbyState>,
    slots: Query<Entity, With<crate::hud::FinishRatings>>,
    fonts: Res<crate::hud::UiFonts>,
) {
    let Ok(slot) = slots.single() else { return };
    if !state.lobby.offline() || state.central_handle().is_some() {
        return;
    }
    let id = Uuid::now_v7().into_bytes();
    let format = Format::Commander;
    let mut result = settled(format, id);
    if let QueueState::Finished {
        outcome,
        before,
        after,
        delta,
        deck,
        ..
    } = &mut result
    {
        *outcome = api::Outcome::SecondWins;
        std::mem::swap(before, after);
        std::mem::swap(&mut deck.before, &mut deck.after);
        *delta = -12;
        deck.delta = -11;
    }
    state.ranked_net.played = Some(id);
    state.ranked_net.show_for_fixture(result, AiOpponents::None);
    super::receipt::reserve(
        &mut commands,
        slot,
        &fonts,
        state.lobby.lang(),
        id,
        0,
        format,
    );
}

/// Cover the podium, ordinary divisions, and missing profiles without
/// accepting handles from outside the fixture's isolated waiting room.
fn room_profiles(state: Res<LobbyState>, mut book: ResMut<crate::lobby::ranked_profile::Book>) {
    if !fixture_session(&state) || std::env::var_os("BAYLEE_CENTRAL_DEV_ENDPOINT").is_some() {
        return;
    }
    let Some(ticket) = state.lobby.awaiting() else {
        return;
    };
    let Some(game) = state
        .lobby
        .games()
        .iter()
        .find(|g| g.id == ticket.game_id && g.name == "Abendrunde")
    else {
        return;
    };
    let ranks = [
        (League::Champion, None, Some(1)),
        (League::Diamond, Some(2), None),
        (League::Champion, None, Some(2)),
        (League::Gold, Some(4), None),
        (League::Champion, None, Some(3)),
        (League::Master, None, None),
        (League::Platinum, Some(1), None),
        (League::Bronze, Some(3), None),
    ];
    for ((seat, (league, division, champion_place)), elo) in game
        .seats
        .iter()
        .zip(ranks)
        .zip([2710, 1830, 2675, 1550, 2660, 2200, 1790, 1210])
    {
        let Some(key) = seat
            .player
            .as_ref()
            .filter(|h| book.arrival_profile(h).is_none())
        else {
            continue;
        };
        let games = 120 + seat.seat;
        book.seed_public(
            key.clone(),
            crate::lobby::ranked_profile::Profile {
                account: *Uuid::now_v7().as_bytes(),
                season: api::Season {
                    id: [1; 16],
                    name: "S1".into(),
                    starts: 0,
                    ends: None,
                },
                formats: vec![api::Standing {
                    format: Format::Commander,
                    track: api::Track::Player,
                    deck: None,
                    rank: Rank {
                        league,
                        division,
                        champion_place,
                    },
                    elo,
                    placement_games: 10,
                    games,
                    wins: 77,
                    losses: games - 77,
                    draws: 0,
                    career: api::Record {
                        games,
                        wins: 77,
                        losses: games - 77,
                        draws: 0,
                    },
                }],
                awards: Vec::new(),
                ai: None,
            },
        );
    }
}

fn dev_own_profile(
    state: Res<LobbyState>,
    mut book: ResMut<crate::lobby::ranked_profile::Book>,
    mut requested: Local<bool>,
    mut pending: Local<
        Option<
            std::sync::Mutex<
                std::sync::mpsc::Receiver<Option<crate::lobby::ranked_profile::Profile>>,
            >,
        >,
    >,
) {
    if !fixture_session(&state)
        || book.own_loaded()
        || std::env::var_os("BAYLEE_CENTRAL_DEV_ENDPOINT").is_none()
    {
        return;
    }
    let received = pending
        .as_ref()
        .and_then(|rx| rx.lock().ok().and_then(|guard| guard.try_recv().ok()));
    if let Some(maybe_profile) = received {
        *pending = None;
        if let Some(profile) = maybe_profile {
            book.seed_own_for_test("Laurel#0001", profile);
        }
        return;
    }
    if *requested {
        return;
    }
    *requested = true;
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    *pending = Some(std::sync::Mutex::new(rx));
    let _ = std::thread::Builder::new()
        .name("dev-fixture-profile".into())
        .spawn(move || {
            let profile = crate::lobby::central::endpoint()
                .and_then(|ep| {
                    baylee_account::ranked_read(
                        &ep,
                        api::Request::Profile {
                            target: api::ProfileTarget::Handle("Laurel#0001".to_owned()),
                            season: None,
                        },
                    )
                })
                .ok()
                .and_then(|res| crate::lobby::ranked_profile::Profile::accept("Laurel#0001", res));
            let _ = tx.send(profile);
        });
}

/// A second after the fill-in time, the fixture seats an AI as Central would:
/// the house for a search taking the local AIs, a language model for one
/// taking every AI. The desk then shows the match found with its badge.
fn seat_an_ai(mut state: ResMut<LobbyState>) {
    if !fixture_session(&state) {
        return;
    }
    let QueueState::Waiting {
        key,
        format,
        ai_fill_in_at: Some(at),
        ..
    } = state.ranked_net.queue
    else {
        return;
    };
    if time::OffsetDateTime::now_utc().unix_timestamp() < at + 1 {
        return;
    }
    let (name, opponent) = match state.ranked.opponents {
        Some(Opponents::Any) => (
            "KI-Haiku-Hoch#0f3a",
            api::ai::AiBadge {
                kind: api::ai::AiKind::Model,
                label: "Claude Haiku · Hoch".into(),
            },
        ),
        _ => (HOUSE_NAME, house()),
    };
    let match_id = *Uuid::now_v7().as_bytes();
    let assigned = QueueState::Assigned {
        key,
        assignment: api::Assignment {
            match_id,
            host_id: *Uuid::now_v7().as_bytes(),
            origin: "https://host.invalid".into(),
            format,
            account: [0; 16],
            seat: 0,
            deck: [0; 32],
            game: None,
            opponent_ai: Some(opponent.clone()),
        },
    };
    let ai = state
        .ranked
        .opponents
        .map_or(AiOpponents::None, Opponents::wire);
    let net = &mut state.bypass_change_detection().ranked_net;
    net.show_for_fixture(assigned, ai);
    net.name_for_fixture(match_id, name, Some(opponent));
}

/// The house AI's account, as an administrator named it.
const HOUSE_NAME: &str = "KI-Haus-Expert#6699";

pub(crate) fn populate(state: &mut LobbyState) -> bool {
    use baylee_client_core::lobby::gateway_info::{GatewayInfo, Probe};
    if !enabled() || state.central_ready() || state.lobby.token().is_some() {
        return false;
    }
    central::enable(state);
    let Some(account) = &mut state.central else {
        return false;
    };
    let handle = central::Handle::inert_fixture_handle();
    account.handle = Some(handle.clone());
    account.profile_handle = Some("Laurel#0001".into());
    // This fixture supplies its two table rows in memory. As in the ordinary
    // headless lobby harness, no endpoint means there is no live feed to dial.
    state.gateway.clear();
    state.gateway_selected = true;
    state.hub = Hub::Play;
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: String::new(),
        username: Some("Laurel".into()),
    });
    let decks = [
        ("Morgenrot", Format::Standard, "Lightning Strike"),
        ("Waldwache", Format::Standard, "Llanowar Elves"),
        ("Sternenmeer", Format::Highlander, "Counterspell"),
        ("Solstice", Format::Commander, "Giada, Font of Hope"),
    ];
    state.lobby.apply(LobbyEvent::Decks(
        decks
            .into_iter()
            .map(|(name, format, lead)| {
                let id = Uuid::now_v7();
                if format == Format::Highlander
                    && std::env::var_os("BAYLEE_CENTRAL_DEV_ENDPOINT").is_none()
                {
                    state
                        .ranked_net
                        .recorded_for_fixture(handle.clone(), id, preview(format));
                }
                let commanders: Vec<String> = (format == Format::Commander)
                    .then(|| lead.to_owned())
                    .into_iter()
                    .collect();
                let digest = baylee_cards::digest::digest(&[format!("1 {lead}")], &[], &commanders);
                DeckSummary {
                    id: id.to_string(),
                    name: name.into(),
                    format: format.as_str().into(),
                    copies: if format == Format::Standard { 60 } else { 100 },
                    side_copies: if format == Format::Standard { 15 } else { 0 },
                    identity: digest.identity,
                    commanders,
                    leaders: digest.leaders,
                    signature: digest.signature,
                    ..default()
                }
            })
            .collect(),
    ));
    let tables = ["Abendrunde", "Offenes Duell"]
        .into_iter()
        .map(|name| GameSummary {
            id: Uuid::now_v7().to_string(),
            name: name.into(),
            host: Some("Mistral".into()),
            state: "waiting".into(),
            seats: vec![
                GameSeat {
                    seat: 0,
                    host: true,
                    player: Some("Mistral".into()),
                    taken: true,
                    ..default()
                },
                GameSeat {
                    seat: 1,
                    ..default()
                },
            ],
            ..default()
        })
        .collect();
    let mut listing = GameListing::of(tables);
    listing.stats = Some(baylee_client_core::lobby::strips::LobbyStats {
        players_online: 127,
        tables_waiting: 2,
        games_running: 36,
    });
    state.lobby.apply(LobbyEvent::Games(listing));
    state.probes.insert(
        state.gateway.clone(),
        Probe::Known(GatewayInfo {
            name: Some("Baylee · Testrealm".into()),
            version: env!("CARGO_PKG_VERSION").into(),
            protocol_version: baylee_protocol::PROTOCOL_VERSION,
            view_version: baylee_view::VIEW_VERSION,
            ..default()
        }),
    );
    true
}

fn seat(n: u32, who: Option<&str>, you: bool) -> GameSeat {
    GameSeat {
        seat: n,
        host: you,
        taken: who.is_some(),
        player: who.map(str::to_string),
        you,
        ..default()
    }
}

// Include a full-length legal handle. Longer names are rejected by Central
// and would silently skip the profile, rank ribbon and engraved frame.
const ROOM_PLAYERS: [&str; 8] = [
    "Laurel",
    "Iria",
    "Silberwandererin",
    "Onyx",
    "Altair",
    "Mondfeder",
    "Linn",
    "Nachtwanderer",
];

const ROOM_DECKS: [&str; 8] = [
    "Kristallflut",
    "Dornengarten",
    "Wintersonne",
    "Ruf der Tiefe",
    "Sternenwind",
    "Mosaik",
    "Waldwache",
    "Ein ausgesprochen langer Name für ein Commander-Deck",
];

/// A seated guest sees both public reasons for the host's deck warning.
fn deck_warnings(room: &mut GameSummary) {
    use baylee_cardtext::{DeckWarning, Problem};
    let card = |name| {
        baylee_cards::decks::by_name(name)
            .expect("fixture card")
            .get()
    };
    room.seats.truncate(2);
    for (chair, name) in room.seats.iter_mut().zip(ROOM_DECKS) {
        chair.deck = name.into();
        chair.format = "commander".into();
    }
    room.seats[1].deck_warning = Some(DeckWarning {
        format: "commander".into(),
        problems: vec![
            Problem::Banned {
                card: card("Black Lotus"),
            },
            Problem::TooManyCopies {
                card: card("Sol Ring"),
                have: 2,
                limit: 1,
            },
        ],
        ..DeckWarning::default()
    });
}

/// Lists a waiting table of each type a gateway hosts, one with each mode and
/// one with both.
pub(crate) fn typed_tables(state: &mut LobbyState) -> bool {
    if !enabled() || !fixture_session(state) {
        return false;
    }
    let tables = [
        ("Ebenenabend", Kind::FreeForAll, 4, &TableMode::ALL[..1]),
        ("Drei gegen drei", Kind::Teams, 6, &[]),
        ("Riesenrunde", Kind::Giant, 4, &TableMode::ALL[1..2]),
        ("Stern zu fünft", Kind::Star, 5, &TableMode::ALL[..]),
        ("Wer hält zum Baron?", Kind::Traitor, 7, &[]),
        ("Verdeckte Karten", Kind::Hidden, 6, &[]),
        ("Kaiserwetter", Kind::Emperor, 6, &TableMode::ALL[1..2]),
        (
            "Alle gegen Mistral",
            Kind::Archenemy,
            4,
            &TableMode::ALL[..1],
        ),
        ("Offenes Duell", Kind::FreeForAll, 2, &TableMode::ALL[2..]),
    ]
    .map(|(name, kind, chairs, modes)| {
        let mut table = TableDraft::of(kind);
        table.seat(chairs);
        if kind == Kind::Emperor {
            table.answer(Own::Range, 1);
        }
        for mode in modes {
            table.modes.switch(*mode, true);
        }
        let sides = table.sides();
        let chair = |(n, side): (u32, u8)| {
            let who = ["Mistral", "Tamarind", "Quill"].get(n as usize).copied();
            let mut chair = seat(n, who.filter(|_| n == 0 || chairs > 4), false);
            chair.host = n == 0;
            chair.format = "commander".into();
            chair.team = (kind == Kind::Teams).then_some(side);
            chair
        };
        GameSummary {
            id: Uuid::now_v7().to_string(),
            name: name.into(),
            host: Some("Mistral".into()),
            state: "waiting".into(),
            setup: table.setup(),
            seats: (0..).zip(sides).map(chair).collect(),
            ..default()
        }
    });
    let listing = GameListing::of(tables.to_vec());
    state.lobby.apply(LobbyEvent::Games(listing));
    true
}

/// The rooms whose kind of game or modes a picture shows.
fn room_rules(room: &mut GameSummary, scene: &str) {
    if scene == "modes" {
        let mut table = TableDraft::of(Kind::Teams);
        for mode in TableMode::ALL {
            table.modes.switch(mode, true);
        }
        room.setup = table.setup();
        for (seat, side) in room.seats.iter_mut().zip([1, 1, 2, 2]) {
            seat.team = Some(side);
            seat.deck = ROOM_DECKS[0].into();
            seat.format = "commander".into();
        }
        // Everyone plays the host's list, which the room shows.
        room.shared_deck = Some(baylee_core::deckrow::SharedDeck {
            cards: vec!["1 Sol Ring".into(), "36 Mountain".into()],
            commanders: vec!["Krenko, Mob Boss".into()],
            ..default()
        });
    }
    if scene == "filling" {
        // Three of four have come, one of them the house's.
        let mut table = TableDraft::with_decks("commander");
        table.play(Kind::Giant);
        for mode in [TableMode::Planechase, TableMode::FiveLands] {
            table.modes.switch(mode, true);
        }
        room.name = "Riesenrunde".into();
        room.setup = table.setup();
        room.rules.format = Some("commander".into());
        for ((seat, side), deck) in room.seats.iter_mut().zip(table.sides()).zip(ROOM_DECKS) {
            seat.team = Some(side);
            if seat.taken {
                seat.deck = deck.into();
                seat.format = "commander".into();
                seat.ready = !seat.host;
            }
        }
        let house = &mut room.seats[3];
        house.kind = SeatKind::Ai;
        house.taken = true;
        house.deck = ROOM_DECKS[3].into();
        house.format = "commander".into();
        house.ready = true;
    }
}

/// The rooms whose chairs a picture shows: an offered swap, or eight people.
fn room_chairs(room: &mut GameSummary, scene: &str) {
    if matches!(scene, "swap" | "incoming") {
        use baylee_core::preset::{RoomSeatSetup, StartingCounter};
        room.setup.seats = vec![
            RoomSeatSetup {
                life: Some(30),
                permanents: vec!["Forest".into(), "Sol Ring".into()],
                counters: vec![
                    vec![],
                    vec![StartingCounter {
                        kind: "charge".into(),
                        amount: 2,
                    }],
                ],
            },
            RoomSeatSetup {
                life: Some(25),
                permanents: vec!["Island".into()],
                ..default()
            },
        ];
        room.places
            .get_or_insert_default()
            .offers
            .push(baylee_protocol::seating::SeatOffer {
                from: 1,
                to: 0,
                setup: scene == "swap",
                assign: false,
            });
    }
    if matches!(scene, "eight" | "eight_teams") {
        room.seats = ROOM_PLAYERS
            .into_iter()
            .zip(ROOM_DECKS)
            .zip(0_u32..)
            .map(|((name, deck), i)| {
                let mut s = seat(i, Some(&format!("{name}#1234")), i == 0);
                s.team = if scene == "eight_teams" {
                    u8::try_from(i + 1).ok()
                } else {
                    Some(if i % 2 == 0 { 1 } else { 2 })
                };
                s.ready = i != 0;
                s.deck = deck.into();
                s.format = "commander".into();
                s
            })
            .collect();
    }
}

/// Seats the fixture's account as the host of a waiting room with one guest
/// and two open chairs: the room page and its chair sheets, with no gateway
/// behind them. Only after [`populate`].
pub(crate) fn host_room(state: &mut LobbyState, scene: &str) -> bool {
    if !enabled() || !fixture_session(state) {
        return false;
    }
    let id = Uuid::now_v7().to_string();
    let mut room = GameSummary {
        id: id.clone(),
        name: "Abendrunde".into(),
        places: Some(baylee_protocol::seating::SeatLayout::default()),
        host: Some("Laurel#0001".into()),
        yours: true,
        state: "waiting".into(),
        seats: vec![
            seat(0, Some("Laurel#0001"), true),
            seat(1, Some("Mistral#0042"), false),
            seat(2, None, false),
            seat(3, None, false),
        ],
        ..default()
    };
    if scene == "two" {
        room.seats.truncate(2);
    }
    if scene == "deck_warnings" {
        deck_warnings(&mut room);
    }
    room_rules(&mut room, scene);
    if matches!(scene, "guest" | "deck_warnings") {
        room.yours = false;
        room.host.clone_from(&room.seats[1].player);
        room.seats[0].host = false;
        room.seats[1].host = true;
    }
    room_chairs(&mut room, scene);
    state.lobby.apply(LobbyEvent::Seated(
        baylee_client_core::lobby::SeatHandover {
            game_id: id,
            seat: 0,
            seat_token: String::new(),
            local: false,
        },
    ));
    let next = state
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![room])));
    // A real host gets this reply after opening a room. Leaving the request
    // unanswered here would keep every network action disabled forever.
    if matches!(
        next,
        Some(baylee_client_core::lobby::LobbyRequest::HostedProfiles)
    ) {
        state.lobby.apply(LobbyEvent::HostedProfiles(Vec::new()));
    }
    true
}

/// The formats' lists, as a gateway answers `GET /bans`: European Highlander
/// as this build was compiled with it, and a quiet Modern.
pub(crate) fn ban_lists(state: &mut LobbyState) -> bool {
    use baylee_cards::formats as council;
    use baylee_cardtext::{BanChange, BanEntry, BanSource, BansBody, FormatBans};
    if !enabled() || !fixture_session(state) {
        return false;
    }
    let since = council::EUROPEAN_BANS_SINCE.to_owned();
    let entry = |card: &baylee_core::ids::CardIndex| BanEntry {
        name: baylee_client_core::deckcheck::english_name(card.0),
        index: Some(card.0),
        group: if council::EUROPEAN_DEXTERITY.contains(card) {
            Some("dexterity".into())
        } else if council::EUROPEAN_POLICY.contains(card) {
            Some("policy".into())
        } else {
            None
        },
        ..default()
    };
    let trial: Vec<BanEntry> = council::EUROPEAN_TRIALS
        .iter()
        .map(|(card, from, until)| BanEntry {
            since: Some((*from).to_owned()),
            until: Some((*until).to_owned()),
            ..entry(card)
        })
        .collect();
    let changes = trial
        .iter()
        .map(|card| BanChange {
            format: "highlander".into(),
            name: card.name.clone(),
            index: card.index,
            was: "banned".into(),
            now: "trial".into(),
            since: card.since.clone(),
            until: card.until.clone(),
            seen: since.clone(),
            ..default()
        })
        .collect();
    let body = BansBody {
        version: "fixture".into(),
        formats: vec![
            FormatBans {
                key: "highlander".into(),
                name: "European Highlander".into(),
                source: BanSource {
                    name: "European Highlander Council".into(),
                    url: "https://europeanhighlander.eu/rules/".into(),
                },
                read: Some("2026-12-24".into()),
                history_from: Some(since.clone()),
                banned: council::EUROPEAN_BANS.iter().map(entry).collect(),
                trial,
                ..default()
            },
            FormatBans {
                key: "modern".into(),
                name: "Modern".into(),
                source: BanSource {
                    name: "Scryfall".into(),
                    url: "https://scryfall.com/".into(),
                },
                read: Some("2026-12-24".into()),
                history_from: Some("2026-12-24".into()),
                banned: vec![entry(&council::EUROPEAN_TRIALS[0].0)],
                ..default()
            },
        ],
        changes,
    };
    state
        .lobby
        .apply(LobbyEvent::Bans(Some(std::sync::Arc::new(body))));
    true
}

pub(super) fn reply(state: &mut LobbyState, action: Action) -> bool {
    if !matches!(action, Action::Join | Action::Cancel) || !enabled() || !fixture_session(state) {
        return false;
    }
    let format = queue::effective_format(state);
    let result = match action {
        Action::Cancel if matches!(state.ranked_net.queue, QueueState::Waiting { .. }) => {
            QueueState::Idle
        }
        Action::Join if queue::selected(state).is_some() => {
            if format == Format::Commander {
                let match_id = *Uuid::now_v7().as_bytes();
                state.ranked_net.played = Some(match_id);
                settled(format, match_id)
            } else {
                let ai = state
                    .ranked
                    .opponents
                    .map_or(AiOpponents::None, Opponents::wire);
                searching(format, ai)
            }
        }
        _ => return false,
    };
    let ai = state
        .ranked
        .opponents
        .map_or(AiOpponents::None, Opponents::wire);
    let settled_against = match &result {
        QueueState::Finished { match_id, .. } => Some(*match_id),
        _ => None,
    };
    state.ranked_net.show_for_fixture(result, ai);
    if let Some(match_id) = settled_against {
        state
            .ranked_net
            .name_for_fixture(match_id, HOUSE_NAME, Some(house()));
    }
    true
}

/// A waiting search, as Central would answer it: an AI may be seated in
/// eighteen seconds when the search accepts one, so the countdown fades in
/// three seconds after the search began.
fn searching(format: Format, ai: AiOpponents) -> QueueState {
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    QueueState::Waiting {
        key: *Uuid::now_v7().as_bytes(),
        format,
        queued_at: now,
        ai_fill_in_at: (!ai.is_none()).then_some(now + 18),
    }
}

/// The desk's choice moved while the fixture's search waits: the search
/// moves with it at once, as Central's cancel and join would.
pub(super) fn moved(state: &mut LobbyState, choice: Opponents) -> bool {
    if !enabled() || !fixture_session(state) {
        return false;
    }
    let QueueState::Waiting { format, .. } = state.ranked_net.queue else {
        return false;
    };
    state
        .ranked_net
        .show_for_fixture(searching(format, choice.wire()), choice.wire());
    true
}

/// The house AI the fixture's settled game was played against.
fn house() -> api::ai::AiBadge {
    api::ai::AiBadge {
        kind: api::ai::AiKind::House,
        label: "Haus-KI · Expert".into(),
    }
}

fn settled(format: Format, match_id: api::Id) -> QueueState {
    let rank = |league, division| Rank {
        league,
        division: Some(division),
        champion_place: None,
    };
    QueueState::Finished {
        key: *Uuid::now_v7().as_bytes(),
        match_id,
        format,
        outcome: api::Outcome::FirstWins,
        seat: 0,
        elo: 1810,
        delta: 12,
        before: rank(League::Gold, 2),
        after: rank(League::Gold, 1),
        deck: api::DeckResult {
            before: rank(League::Gold, 1),
            after: rank(League::Platinum, 4),
            elo: 1845,
            delta: 11,
            placement_games: 10,
        },
        opponent_ai: Some(house()),
    }
}
