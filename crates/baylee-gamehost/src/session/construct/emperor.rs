//! Six house seats, normal requests, ordinary recording and replay.
use super::Session;
use crate::record::{self, Checked, Line, Recorder, Source};
use baylee_cards::decks::{DeckCard, LoadedDeck, apply_room_setup, preset_for_all};
use baylee_core::{
    generated::index::{
        FOREST, GRIZZLY_BEARS, HILL_GIANT, KARN_THE_GREAT_CREATOR, LIGHTNING_BOLT, MOUNTAIN,
        PLAINS, SAVANNAH_LIONS, SOUL_WARDEN,
    },
    ids::{CardIndex, PlayerId, SeatSet},
    preset::{EmperorRange, EmperorSettings, LoopPolicy, RoomSetup, SpecialGameType, TableModes},
};
use baylee_engine::choice::{Pending, PlayerAction};

fn deck(land: CardIndex, creature: CardIndex) -> LoadedDeck {
    LoadedDeck {
        name: "Emperor".into(),
        main: std::iter::repeat_n(land, 24)
            .chain(std::iter::repeat_n(creature, 36))
            .map(DeckCard::plain)
            .collect(),
        sideboard: Vec::new(),
        commanders: Vec::new(),
    }
}

fn play(seed: u64, deck: &LoadedDeck, five_lands: bool) {
    let mut preset = preset_for_all(seed, &[deck; 6]);
    let room = RoomSetup {
        game_type: Some(SpecialGameType::Emperor(EmperorSettings {
            range: EmperorRange::Official,
        })),
        modes: TableModes {
            five_lands,
            ..TableModes::default()
        },
        ..RoomSetup::default()
    };
    apply_room_setup(&mut preset, &room).unwrap();
    preset.validate().unwrap();
    assert_eq!(
        baylee_engine::emperor::unavailable_at_table(&preset, baylee_cards::by_index),
        None
    );
    let mut session = Session::new(&preset).unwrap();
    let table = session.spectator_view().table.unwrap();
    let ring = table.emperor.unwrap();
    assert!(ring.limited);
    assert_eq!(ring.reach.map(SeatSet::len), [3, 5, 3, 3, 5, 3]);
    assert_eq!(
        baylee_core::wire::decode::<baylee_view::TableFacts>(&baylee_core::wire::encode(&table))
            .unwrap(),
        table
    );
    session.record = Some(Recorder::new(
        &preset,
        record::this_build(),
        &session.engine,
        None,
    ));
    if seed == 1 {
        let mut watcher = baylee_view::AdministratorSender::default();
        assert!(session.administrator_envelope(&mut watcher, &[]).is_some());
        for _ in 0..400 {
            session.pump_at_most(100);
            let _frame = session.administrator_envelope(&mut watcher, &[]);
            if matches!(session.pending(), Pending::GameOver(_)) {
                break;
            }
        }
    } else {
        session.pump_at_most(40_000);
    }
    let Pending::GameOver(result) = *session.pending() else {
        panic!("seed {seed} stopped on {:?}", session.pending())
    };
    let winners = session.winning_seats(result);
    assert!(winners.len() == 3 || result.winner.is_none());
    let hash = session.snapshot_hash();
    let bytes = session.take_record();
    let mut answered = SeatSet::new();
    let mut deployments = 0;
    for line in record::tests::lines(&bytes) {
        if let Line::Input {
            seat, by, action, ..
        } = line
        {
            assert_eq!(by, Source::House);
            assert!(!matches!(action, PlayerAction::Concede));
            if matches!(
                action,
                PlayerAction::ActivateAbility {
                    ability_index: baylee_engine::choice::DEPLOY_CREATURE,
                    ..
                }
            ) {
                deployments += 1;
            }
            answered.insert(PlayerId::new(seat));
        }
    }
    assert_eq!(answered.len(), 6);
    if seed == 0 {
        assert!(deployments > 0, "the emperor never sent a creature");
        let replay = record::replay_exact(&bytes).unwrap();
        assert_eq!(replay.checked, Checked::Exact);
        assert!(replay.ended);
        assert_eq!(replay.engine.snapshot_hash(), hash);
    }
    eprintln!(
        "Emperor seed {seed} finished on turn {} with {winners:?}, {deployments} deployments",
        session.state().turn.number
    );
}

#[test]
fn bears() {
    for seed in 0..10 {
        play(seed, &deck(FOREST, GRIZZLY_BEARS), false);
    }
}
#[test]
fn lions_and_life_gain() {
    let mut white = deck(PLAINS, SAVANNAH_LIONS);
    white.main[52..].fill(DeckCard::plain(SOUL_WARDEN));
    for seed in 0..10 {
        play(seed, &white, false);
    }
}
#[test]
fn giants_and_burn_with_five_lands() {
    let mut red = deck(MOUNTAIN, HILL_GIANT);
    red.main[48..].fill(DeckCard::plain(LIGHTNING_BOLT));
    for seed in 0..10 {
        play(seed, &red, true);
    }
}

#[test]
fn private_rejection_names_a_sideboard_card_before_a_house_seat_plays() {
    let mut list = deck(FOREST, GRIZZLY_BEARS);
    list.sideboard.push(DeckCard::plain(KARN_THE_GREAT_CREATOR));
    let mut preset = preset_for_all(1, &[&list; 6]);
    let room = RoomSetup {
        game_type: Some(SpecialGameType::Emperor(EmperorSettings {
            range: EmperorRange::Official,
        })),
        ..RoomSetup::default()
    };
    apply_room_setup(&mut preset, &room).unwrap();
    assert_eq!(
        baylee_engine::emperor::unavailable_at_table(&preset, baylee_cards::by_index),
        Some("Karn, the Great Creator")
    );
    assert!(Session::new(&preset).is_none());
}

#[test]
fn wide_plays_six_different_decks_and_replays_every_input() {
    let decks = [
        baylee_cards::decks::load_acceptance(
            include_str!("../../../../../data/acceptance-decks.txt"),
            "Victory",
        )
        .unwrap(),
        precon(include_str!(
            "../../../../../data/decks/precon/GNT/black.txt"
        )),
        precon(include_str!(
            "../../../../../data/decks/precon/GNT/white.txt"
        )),
        precon(include_str!(
            "../../../../../data/decks/precon/GNT/green.txt"
        )),
        precon(include_str!("../../../../../data/decks/precon/GNT/red.txt")),
        precon(include_str!(
            "../../../../../data/decks/precon/PS11/wings-of-light.txt"
        )),
    ];
    let mut chairs = decks.each_ref();
    for seed in 0..10 {
        wide(seed, &chairs, TableModes::default());
        chairs.rotate_left(1);
    }
}

fn precon(text: &str) -> LoadedDeck {
    let name = text
        .lines()
        .find_map(|s| s.strip_prefix("# name: "))
        .unwrap();
    baylee_cards::decks::house_deck(&format!("[deck:{name}]\n{text}")).unwrap()
}

#[test]
fn wide_with_planechase_five_lands_and_a_common_deck() {
    let deck = precon(include_str!(
        "../../../../../data/decks/precon/GNT/green.txt"
    ));
    wide(11, &[&deck; 6], TableModes::supported());
}

fn wide(seed: u64, decks: &[&LoadedDeck; 6], modes: TableModes) {
    let mut preset = preset_for_all(seed, decks);
    preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
    let room = RoomSetup {
        game_type: Some(SpecialGameType::Emperor(EmperorSettings::default())),
        loop_policy: Some(LoopPolicy::RunOnceThenBreak),
        modes,
        ..RoomSetup::default()
    };
    apply_room_setup(&mut preset, &room).unwrap();
    assert_eq!(preset.house_rules.loop_policy, LoopPolicy::RunOnceThenBreak);
    assert_eq!(preset.house_rules.modes, room.modes);
    if room.modes.five_lands {
        assert!(
            preset
                .seats
                .iter()
                .all(|s| s.starting_battlefield.len() == 5)
        );
        assert!(!preset.house_rules.planar_deck.is_empty());
    }
    assert_eq!(
        baylee_engine::emperor::unavailable_at_table(&preset, baylee_cards::by_index),
        None
    );
    let mut session = Session::new(&preset).unwrap();
    let ring = session.spectator_view().table.unwrap().emperor.unwrap();
    assert!(!ring.limited);
    assert_eq!(ring.reach.map(SeatSet::len), [6; 6]);
    assert_eq!(ring.adjacent.map(SeatSet::len), [1, 0, 1, 1, 0, 1]);
    if seed == 0 {
        session.record = Some(Recorder::new(
            &preset,
            record::this_build(),
            &session.engine,
            None,
        ));
    }
    session.pump_at_most(40_000);
    let Pending::GameOver(result) = *session.pending() else {
        panic!("wide seed {seed} stopped on {:?}", session.pending())
    };
    assert!(result.winner.is_none() || session.winning_seats(result).len() == 3);
    eprintln!(
        "Wide seed {seed} finished on turn {} with {result:?}",
        session.state().turn.number
    );
    if seed == 0 {
        let hash = session.snapshot_hash();
        let replay = record::replay_exact(&session.take_record()).unwrap();
        assert_eq!(replay.checked, Checked::Exact);
        assert!(replay.ended);
        assert_eq!(replay.engine.snapshot_hash(), hash);
    }
}
