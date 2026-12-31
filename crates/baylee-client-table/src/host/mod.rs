//! Where a duel's state comes from.
//!
//! The renderer never talks to a socket. It talks to a [`DuelHost`], which is
//! either a real connection or a local engine (an owned process on desktop). That is the
//! seam the open-world client will reuse: an embedded duel and a networked one
//! differ only in which host is installed, and every system above this line is
//! written once.

#[cfg(feature = "dev-control")]
use baylee_cards::decks::DevZone;
use baylee_core::ids::PlayerId;
use baylee_core::preset::GamePreset;
#[cfg(test)]
use baylee_engine::choice::Pending;
use baylee_engine::choice::PlayerAction;
#[cfg(test)]
use baylee_protocol::v1::{self, Envelope};
#[cfg(feature = "dev-control")]
use baylee_view::GameStatic;
#[cfg(test)]
use baylee_view::LogTail;
#[cfg(any(test, feature = "dev-control"))]
use baylee_view::PlayerView;
// PLATFORM(mobile): the worker thread a phone's engine runs on (`in_process`).
#[cfg(any(test, target_os = "android", target_os = "ios"))]
mod background;

// PLATFORM(browser, mobile): only a desktop starts its engine as a second process, which it can
// also stop. Both modules offer `install` and `install_resumed`, so no caller asks which it is.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub mod process;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub use process::{install, install_resumed};
#[cfg(any(test, target_arch = "wasm32", target_os = "android", target_os = "ios"))]
mod in_process;
#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
pub use in_process::{install, install_resumed};

#[cfg(feature = "dev-control")]
pub mod snapshot;

/// A passive landscape review starts directly at a real local table.
///
/// # Errors
/// Rejects a bad seat count, an empty deck or a missing engine.
#[cfg(feature = "dev-control")]
pub fn plane_table() -> Result<Option<Box<dyn DuelHost>>, String> {
    use baylee_cards::decks::{load_acceptance, preset_for_all};
    use baylee_core::preset::{HouseRules, RULES_REVISION, SeatController};
    const DECKS: &str = include_str!("../../../../data/acceptance-decks.txt");
    let Ok(count) = std::env::var("BAYLEE_DEV_PLANE_SEATS") else {
        return Ok(None);
    };
    if !crate::harness::offline_pictures() {
        return Err("a plane review needs a passive offline client".to_owned());
    }
    let count = count
        .parse::<usize>()
        .ok()
        .filter(|n| (2..=8).contains(n))
        .ok_or("expected two to eight seats")?;
    let home = load_acceptance(DECKS, "Allytifact")?;
    let house = load_acceptance(DECKS, "Victory")?;
    let mode = std::env::var("BAYLEE_DEV_PLANE_GAME").ok();
    let mut decks = vec![if mode.is_some() { &home } else { &house }; count];
    decks[0] = &home;
    let mut preset = preset_for_all(fresh_seed(), &decks);
    preset.seats[0].controller = SeatController::Open;
    preset.house_rules = HouseRules {
        rules_revision: RULES_REVISION,
        ..HouseRules::for_a_table()
    };
    if let Some(game) = mode {
        use baylee_core::preset::{GameType, RoomSetup, SpecialGameType, TableModes};
        let mut setup = RoomSetup {
            modes: TableModes::supported(),
            ..RoomSetup::default()
        };
        let kind = match game.as_str() {
            "duel" => GameType::Duel,
            "free" => GameType::FreeForAll,
            "teams" => GameType::Teams,
            "giant" => {
                setup.two_headed_giant = true;
                setup.starting_life = 60;
                GameType::TwoHeadedGiant
            }
            "star" => {
                setup.game_type = Some(SpecialGameType::Star);
                GameType::Star
            }
            "traitor" => {
                setup.game_type = Some(SpecialGameType::Traitor(
                    baylee_core::preset::TraitorSettings::default(),
                ));
                GameType::Traitor
            }
            _ => return Err(format!("unknown plane table {game}")),
        };
        let teams = kind
            .initial_teams(count)
            .ok_or("wrong seat count for this game")?;
        for (seat, team) in preset.seats.iter_mut().zip(teams) {
            seat.team = team;
        }
        baylee_cards::decks::apply_room_setup(&mut preset, &setup)?;
    }
    deal_the_dev_board(&mut preset);
    if preset.house_rules.planar_deck.is_empty() {
        return Err("BAYLEE_DEV_PLANE must name at least one plane".to_owned());
    }
    let names = ["Alma", "Ben", "Cleo", "Dara", "Eli", "Finn", "Gio", "Hana"];
    let host = install(&preset, PlayerId::new(0), &names[..count])
        .ok_or("could not start a local plane table")?;
    Ok(Some(host.0))
}

#[cfg(test)]
use baylee_local_link::envelopes::push_host_message;
pub use baylee_local_link::envelopes::{SeatViews, host_message, try_merge_log_chunk};
pub use baylee_local_link::{HostMessage, ResumePoint};
mod types;
pub use types::{Closure, DuelHost, LinkState, RankedClocks};
#[cfg(any(
    test,
    feature = "embedded-host",
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
))]
mod embedded;
#[cfg(any(
    test,
    feature = "embedded-host",
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
))]
pub use embedded::LocalHost;

pub(crate) mod record;

fn record_name(seed: u64) -> String {
    baylee_client_core::bugreport::record_file_name(wall_ms(), seed)
}
/// The wall time the game log stamps its lines with (#300), through
/// `web_time`, because `std::time::SystemTime::now` panics in a browser.
pub(crate) fn wall_ms() -> u64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Builds a standalone two-seat test duel (`Allytifact` vs `Victory`) from the
/// acceptance deck file's contents.
///
/// Takes the text rather than a path so test fixtures parse the real data file
/// without depending on a working directory.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn demo_duel(deck_file: &str, seed: u64) -> Option<GamePreset> {
    let player = baylee_cards::decks::load_acceptance(deck_file, "Allytifact").ok()?;
    let house = baylee_cards::decks::load_acceptance(deck_file, "Victory").ok()?;
    let mut preset = baylee_cards::decks::preset_for(seed, &player, &house);
    // Seat 0 is the person at the keyboard.
    preset.seats.first_mut()?.controller = baylee_core::preset::SeatController::Open;
    preset.house_rules.order_triggers = true;
    preset.house_rules.divide_trample = true;
    preset.house_rules.colorless_pays_generic_first = true;
    preset.house_rules.stack_hold_tracks_objects = true;
    preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
    Some(preset)
}

/// A board — and a hand — dealt by hand, for proving something about a card.
///
/// `BAYLEE_DEV_SEAT_BOARD` is a **semicolon**-separated list of card names,
/// each optionally prefixed with a seat and a colon:
/// `Kazandu Blademaster; 1:Baleful Strix` puts the first on the player's side
/// and the second on the house's. The separator is a semicolon because a comma
/// is part of a card's name far too often — "Sokka, Tenacious Tactician" —
/// and a colon only counts as a seat prefix when what precedes it is a number,
/// for the same reason.
///
/// The cards arrive on the battlefield before turn one, through the same
/// `SeatSpec::starting_battlefield` the duel-flow tests use, so the engine
/// treats them exactly as it treats a boss board or a puzzle.
///
/// `BAYLEE_DEV_SEAT_HAND` is the same list one zone along, and **replaces**
/// the opening deal for the seats it names rather than adding to it — a
/// `starting_hand` is the whole hand. `BAYLEE_DEV_SEAT_HAND="Reveillark"`
/// with six `Plains` on the board is AZ's acceptance criterion, set up in two
/// variables instead of by playing a ninety-card singleton deck into
/// position.
///
/// `BAYLEE_DEV_SEAT_COMMANDER` is the third, and it names a card no amount of
/// playing can reach: a seat either started with a commander or it did not.
/// It does not make a commander *visible* — a deck names its own, and the
/// acceptance file's Allytifact sits down with General Tazri — it decides
/// **which** one, which is what a measurement usually needs: the slips were
/// photographed off Ragavan at `{R}`, castable on turn one from a dealt
/// board and cheap enough to copy twice, where Tazri costs six.
///
/// It exists because the alternative is playing a duel into position, and a
/// singleton in a ninety-card deck is not something a game reaches on request:
/// ten turns of the offline duel put four lands and no creature on the table,
/// which proves nothing about a rail of keyword marks that only a creature
/// wears. Anything about how a permanent is *drawn* needs that permanent, and
/// needs it in under a second.
///
/// Behind the `dev-control` feature with the rest of the harness, because a
/// shipped binary that seats cards from the environment is a cheat, and loud
/// on a name it cannot find — a typo that quietly dealt nothing would turn
/// "this mark does not animate" into a conclusion about the shader.
///
/// A dealt card wears the printing its seat's own deck holds of it
/// ([`wear_the_decks_printings`]), and only the registry's when the deck has
/// none. With `BAYLEE_DEV_DECKS` set (the showcase decks a published picture
/// is dealt from) a dealt card the seat's deck does not hold is refused: its
/// printing would be the registry's, which is often Universes Beyond.
///
/// # Panics
///
/// On a card name no printing in the registry answers to, or a seat this game
/// does not have. Deliberately, and see above: the alternative is a harness
/// that reports a measurement of a board it never dealt.
#[cfg(feature = "dev-control")]
pub fn deal_the_dev_board(preset: &mut GamePreset) {
    let showcase = std::env::var_os("BAYLEE_DEV_DECKS").is_some();
    // A showcase table holds the room's own starting board to its decks too.
    let before = held(preset, !showcase);
    deal_the_dev_zone(preset, "BAYLEE_DEV_SEAT_BOARD", DevZone::Battlefield);
    deal_the_dev_zone(preset, "BAYLEE_DEV_SEAT_HAND", DevZone::Hand);
    deal_the_dev_zone(preset, "BAYLEE_DEV_SEAT_COMMANDER", DevZone::Command);
    deal_the_dev_zone(preset, "BAYLEE_DEV_PLANE", DevZone::Plane);
    deal_the_dev_life(preset);
    if let Err(why) = wear_the_decks_printings(preset, &before, showcase) {
        panic!("BAYLEE_DEV_SEAT_*: {why}");
    }
}

/// How many entries one seat held in each zone a board is dealt into.
#[cfg(any(test, feature = "dev-control"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Held {
    field: usize,
    hand: usize,
    command: usize,
}

/// What every seat held before a board was dealt into it. Without `boards`
/// its starting battlefield and hand count as empty, so what a room's rules
/// put there (`decks::apply_room_setup`) is held to the decks as well; the
/// deck's own commanders always count.
#[cfg(any(test, feature = "dev-control"))]
pub(crate) fn held(preset: &GamePreset, boards: bool) -> Vec<Held> {
    preset
        .seats
        .iter()
        .map(|seat| Held {
            field: if boards {
                seat.starting_battlefield.len()
            } else {
                0
            },
            hand: if boards {
                seat.starting_hand.as_ref().map_or(0, Vec::len)
            } else {
                0
            },
            command: seat.commanders.len(),
        })
        .collect()
}

/// Gives each card dealt since `before` the printing its seat's own deck
/// (library, sideboard or command zone) holds of it.
///
/// `baylee_cards::decks::deal_named` deals the registry's printing, the only
/// one a name says; but a deck may name another, and a dealt board that
/// draws a card unlike the same card in its own deck is a picture of a game
/// nobody plays. The showcase decks pin every printing so that a published
/// picture shows no Universes Beyond card, and the registry's printing often
/// is one: with `strict`, a dealt card its seat's deck does not hold is an
/// error, so such a picture cannot be dealt at all.
///
/// # Errors
/// With `strict`, the first dealt card its seat's deck does not hold.
#[cfg(any(test, feature = "dev-control"))]
pub(crate) fn wear_the_decks_printings(
    preset: &mut GamePreset,
    before: &[Held],
    strict: bool,
) -> Result<(), String> {
    for (at, seat) in preset.seats.iter_mut().enumerate() {
        let held = before.get(at).copied().unwrap_or_default();
        let own: Vec<_> = seat
            .deck
            .iter()
            .chain(&seat.sideboard)
            .chain(&seat.commanders[..held.command.min(seat.commanders.len())])
            .map(|e| (e.card, e.print, e.rule_print))
            .collect();
        let dealt = seat
            .starting_battlefield
            .iter_mut()
            .skip(held.field)
            .chain(seat.starting_hand.iter_mut().flatten().skip(held.hand))
            .chain(seat.commanders.iter_mut().skip(held.command));
        for entry in dealt {
            match own.iter().find(|(card, ..)| *card == entry.card) {
                Some(&(_, print, rule_print)) => {
                    entry.print = print;
                    entry.rule_print = rule_print;
                }
                None if strict => {
                    let name = baylee_cards::by_index(entry.card).map_or("?", |def| def.name());
                    return Err(format!(
                        "seat {at}'s deck holds no {name}, so it would be drawn in the \
                         registry's printing; a showcase board deals only its seats' own cards"
                    ));
                }
                None => {}
            }
        }
    }
    Ok(())
}

/// The half of [`deal_the_dev_board`] that reads one variable into one zone.
///
/// `BAYLEE_DEV_SEAT_HAND` exists for the same reason the board variable does,
/// one zone along: anything about a card *in hand* — which is most of what a
/// click does — needs that card in hand, and a singleton in a ninety-card
/// deck is not something a game reaches on request. It is what makes AZ's own
/// acceptance criterion performable at all (`docs/client/casting.md` §"Which
/// way to cast it is asked before anything is tapped"): Reveillark and six
/// open Plains are two variables and no duel played into position.
///
/// The dealing itself is `baylee_cards::decks::deal_named`, which takes the
/// spec as an argument and reads no environment — the gateway deals the same
/// list behind its own `dev-table` feature, and one parser is what keeps a
/// board dealt there from being a different board.
///
/// # Panics
///
/// As [`deal_the_dev_board`], and for its reasons.
#[cfg(feature = "dev-control")]
fn deal_the_dev_zone(preset: &mut GamePreset, variable: &str, zone: DevZone) {
    let Ok(spec) = std::env::var(variable) else {
        return;
    };
    if let Err(why) = baylee_cards::decks::deal_named(preset, &spec, zone) {
        panic!("{variable}: {why}");
    }
}

/// Each seat's life as the game begins, `BAYLEE_DEV_SEAT_LIFE="0:31;1:24"`.
/// A seat it does not name keeps the format's.
#[cfg(feature = "dev-control")]
fn deal_the_dev_life(preset: &mut GamePreset) {
    const VARIABLE: &str = "BAYLEE_DEV_SEAT_LIFE";
    let Ok(spec) = std::env::var(VARIABLE) else {
        return;
    };
    for part in spec.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let dealt = part.split_once(':').and_then(|(seat, life)| {
            let chair = preset.seats.get_mut(seat.trim().parse::<usize>().ok()?)?;
            chair.starting_life = Some(life.trim().parse().ok().filter(|l| *l > 0)?);
            Some(())
        });
        assert!(dealt.is_some(), "{VARIABLE}: `{part}` is no <seat>:<life>");
    }
}

/// What each of this seat's questions is given to answer it, in
/// milliseconds: `BAYLEE_DEV_CLOCK="42"` in seconds. A local table is
/// untimed, so its clock is only drawn, and nothing ends when it does.
#[cfg(feature = "dev-control")]
#[must_use]
pub fn dev_clock() -> Option<u32> {
    let seconds: u32 = std::env::var("BAYLEE_DEV_CLOCK")
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Some(seconds.saturating_mul(1_000))
}

/// The acceptance deck file, wherever this build can find it.
///
/// Looked for beside the working directory first and then beside the source
/// tree, so `cargo run` from anywhere in the workspace works and so does a
/// binary run from the repository root. The final fallback is the copy
/// embedded at build time — a browser has no filesystem at all.
#[must_use]
pub fn acceptance_text() -> String {
    /// Embedded copy of the deck file (the only source in a browser build).
    const EMBEDDED: &str = include_str!("../../../../data/acceptance-decks.txt");
    #[cfg(not(target_arch = "wasm32"))]
    {
        const CANDIDATES: [&str; 3] = [
            "data/acceptance-decks.txt",
            "../data/acceptance-decks.txt",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../data/acceptance-decks.txt"
            ),
        ];
        if let Some(text) = CANDIDATES
            .iter()
            .find_map(|path| std::fs::read_to_string(path).ok())
        {
            return text;
        }
    }
    EMBEDDED.to_string()
}

/// A fresh shuffle per launch.
///
/// The engine is deterministic given a seed, which is what makes replays work;
/// that is a reason to *record* the seed, never a reason to reuse one. The
/// seed comes from the platform CSPRNG (Web Crypto in the browser) —
/// `std::time` panics on wasm32, so it is not an option here.
#[must_use]
pub fn fresh_seed() -> u64 {
    #[cfg(feature = "dev-control")]
    if let Some(seed) = std::env::var("BAYLEE_DEV_SEED")
        .ok()
        .and_then(|seed| seed.parse().ok())
    {
        return seed;
    }
    let mut bytes = [0u8; 8];
    match getrandom::fill(&mut bytes) {
        Ok(()) => u64::from_le_bytes(bytes),
        Err(_) => 0x5eed_1234,
    }
}

/// A standalone two-seat local duel (`Allytifact` vs `Victory`) for tests.
///
/// Used by local-host and bug-report unit tests that need an installed
/// [`LocalHost`] without driving the offline lobby (`lobby::offline` builds the
/// game a player launches).
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn house_duel() -> Option<LocalHost> {
    let preset = demo_duel(&acceptance_text(), fresh_seed())?;
    LocalHost::new(&preset, PlayerId::new(0), &["You", "House AI"])
}

/// The host's unit tests.
#[cfg(test)]
pub mod tests;
