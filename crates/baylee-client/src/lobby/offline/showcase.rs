//! The showcase decks, which a `dev-control` client lists in the acceptance
//! file's place when `BAYLEE_DEV_DECKS` names them.
//!
//! A picture we publish (the website, the README, a recording in the
//! repository) shows no Universes Beyond card (owner, 18.12.2026;
//! `docs/legal.md` §3, "Recordings of the game show its card images"). A
//! row that names no printing is drawn in the registry's own, and that is
//! often a crossover one: every basic land is Star Trek's or Marvel's. So a
//! published picture is dealt from `data/decks/showcase/`, whose every row
//! pins a printing that `cargo tools site showcase` holds to Scryfall's data
//! (`docs/dev/media.md` §"Pictures for publication").
//!
//! `BAYLEE_DEV_DECKS="ring-lyra;ring-ryusei;ring-tatyova;ring-sheoldred"`
//! makes those the built-in decks, in that order. The lobby selects the first
//! for the player's chair, and a room opens its other chairs on the next
//! ones in turn (`Offline::open_room`), so a four-seat table seats the four
//! and "Play the house" seats the first two.

use super::{StoredDeck, builtin};

/// The variable that names them.
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
pub(super) const VARIABLE: &str = "BAYLEE_DEV_DECKS";

/// Every showcase deck by key, the file's stem: embedded, because a harness
/// runs a copied binary away from any checkout (`.claude/skills/dev-control`).
pub(super) const DECKS: [(&str, &str); 6] = [
    (
        "ring-lyra",
        include_str!("../../../../../data/decks/showcase/ring-lyra.txt"),
    ),
    (
        "ring-ryusei",
        include_str!("../../../../../data/decks/showcase/ring-ryusei.txt"),
    ),
    (
        "ring-tatyova",
        include_str!("../../../../../data/decks/showcase/ring-tatyova.txt"),
    ),
    (
        "ring-sheoldred",
        include_str!("../../../../../data/decks/showcase/ring-sheoldred.txt"),
    ),
    (
        "duel-stompy",
        include_str!("../../../../../data/decks/showcase/duel-stompy.txt"),
    ),
    (
        "duel-skies",
        include_str!("../../../../../data/decks/showcase/duel-skies.txt"),
    ),
];

/// The decks `spec` names (semicolon-separated keys), in its order, as
/// built-in decks.
///
/// # Errors
/// An empty list, a key that names no showcase deck, or a deck the pool does
/// not load.
pub(super) fn named(spec: &str) -> Result<Vec<StoredDeck>, String> {
    let keys: Vec<&str> = spec
        .split(';')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .collect();
    if keys.is_empty() {
        return Err(format!("names no deck (there are: {})", known()));
    }
    keys.into_iter()
        .map(|key| {
            let (_, text) = DECKS
                .iter()
                .find(|(k, _)| *k == key)
                .ok_or_else(|| format!("no showcase deck `{key}` (there are: {})", known()))?;
            let deck =
                baylee_cards::decks::house_deck(text).map_err(|why| format!("{key}: {why}"))?;
            Ok(builtin(key, &deck))
        })
        .collect()
}

fn known() -> String {
    DECKS.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::{DECKS, named};
    use std::collections::BTreeSet;

    /// The printings a showcase file pins, by its rows.
    fn pins(key: &str) -> BTreeSet<String> {
        let (_, text) = DECKS.iter().find(|(k, _)| *k == key).expect("a deck");
        text.lines()
            .filter_map(|line| baylee_core::deckrow::parse(line).ok())
            .map(|row| {
                row.print
                    .scryfall_id
                    .expect("every showcase row pins a printing")
            })
            .collect()
    }

    /// The printings a seat of a started game is drawn in.
    fn drawn(preset: &baylee_core::preset::GamePreset, seat: usize) -> BTreeSet<String> {
        let spec = &preset.seats[seat];
        spec.deck
            .iter()
            .chain(&spec.commanders)
            .chain(&spec.sideboard)
            .map(|e| {
                preset.prints[usize::from(e.print.get())]
                    .scryfall_id
                    .to_string()
            })
            .collect()
    }

    fn lobby(keys: &str) -> Offline {
        let mut offline = Offline::without_a_file();
        offline.decks = named(keys).expect("the showcase decks load");
        offline
    }

    fn open(offline: &mut Offline, mode: GameMode, chairs: usize) -> LobbyEvent {
        let deck_id = offline.decks[0].id.clone();
        offline.ask(LobbyRequest::CreateGame {
            deck_id,
            mode,
            chairs,
            name: "Showcase".into(),
            password: String::new(),
            clock: None,
            ai: None,
            spectators: true,
        })
    }

    /// Every file is listed, and loads, which `cargo tools site showcase`
    /// cannot see: it holds the printings, this the pool.
    #[test]
    fn every_showcase_deck_loads_as_a_built_in() {
        let all = DECKS.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(";");
        let decks = named(&all).expect("every deck loads");
        assert_eq!(decks.len(), 6);
        assert!(decks.iter().all(|d| d.id.starts_with(BUILTIN)));
        let files = std::fs::read_dir(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/decks/showcase"
        ))
        .expect("the showcase directory")
        .filter(|e| {
            e.as_ref()
                .is_ok_and(|e| e.path().extension().is_some_and(|x| x == "txt"))
        })
        .count();
        assert_eq!(files, DECKS.len(), "a showcase file is embedded here");
    }

    /// Four seats of four Commander decks, each drawn in exactly the
    /// printings its file pins: a showcase ring.
    #[test]
    fn a_four_seat_room_deals_the_ring_in_its_pinned_printings() {
        let keys = ["ring-lyra", "ring-ryusei", "ring-tatyova", "ring-sheoldred"];
        let mut offline = lobby(&keys.join(";"));
        assert!(matches!(
            open(&mut offline, GameMode::Open, 4),
            LobbyEvent::Seated(_)
        ));
        offline.ask(LobbyRequest::SetReady {
            game_id: ROOM.into(),
            ready: true,
        });
        assert_eq!(
            offline.ask(LobbyRequest::StartGame {
                game_id: ROOM.into()
            }),
            LobbyEvent::Moved
        );
        let preset = offline.take_started().expect("the ring starts");
        assert_eq!(preset.format, baylee_core::preset::FormatId::Commander);
        assert_eq!(preset.seats.len(), 4);
        for (seat, key) in keys.iter().enumerate() {
            let spec = &preset.seats[seat];
            assert_eq!(spec.deck.len() + spec.commanders.len(), 100, "{key}");
            assert_eq!(spec.commanders.len(), 1, "{key}");
            assert_eq!(drawn(&preset, seat), pins(key), "{key}");
        }
    }

    /// "Play the house" with the two duel decks: sixty cards a side, each in
    /// its pinned printings.
    #[test]
    fn the_house_duel_deals_the_two_duel_decks_in_their_pinned_printings() {
        let keys = ["duel-stompy", "duel-skies"];
        let mut offline = lobby(&keys.join(";"));
        assert!(matches!(
            open(&mut offline, GameMode::Ai, 2),
            LobbyEvent::Seated(_)
        ));
        let preset = offline.take_started().expect("the duel starts");
        assert_eq!(preset.seats.len(), 2);
        for (seat, key) in keys.iter().enumerate() {
            assert_eq!(preset.seats[seat].deck.len(), 60, "{key}");
            assert_eq!(drawn(&preset, seat), pins(key), "{key}");
        }
    }

    #[test]
    fn an_unknown_or_empty_list_is_refused_by_name() {
        let why = named("ring-lyra;ring-nobody").expect_err("refused");
        assert!(
            why.contains("ring-nobody") && why.contains("duel-skies"),
            "{why}"
        );
        assert!(named(" ; ").is_err());
    }
}
