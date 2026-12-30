//! Public roles, individual starting totals and the modes beside them.
use super::Session;
use baylee_cards::decks::{DeckCard, LoadedDeck, apply_room_setup, preset_for_all};
use baylee_core::{
    generated::index::{FOREST, GRIZZLY_BEARS},
    ids::PlayerId,
    preset::{ArchenemySettings, FormatId, GamePreset, RoomSetup, SpecialGameType, TableModes},
};

fn preset(seed: u64, count: usize, boss: u8, modes: TableModes) -> GamePreset {
    let deck = LoadedDeck {
        name: "Bears".into(),
        main: std::iter::repeat_n(FOREST, 24)
            .chain(std::iter::repeat_n(GRIZZLY_BEARS, 36))
            .map(DeckCard::plain)
            .collect(),
        sideboard: Vec::new(),
        commanders: Vec::new(),
    };
    let mut preset = preset_for_all(seed, &vec![&deck; count]);
    let room = RoomSetup {
        game_type: Some(SpecialGameType::Archenemy(ArchenemySettings {
            boss,
            ..Default::default()
        })),
        modes,
        ..RoomSetup::default()
    };
    room.validate_for_host(count).unwrap();
    apply_room_setup(&mut preset, &room).unwrap();
    preset.validate().unwrap();
    preset
}

#[test]
fn archenemy_public_table_matches_the_preset_with_all_modes() {
    for format in [
        FormatId::Commander,
        FormatId::Freeform,
        FormatId::Highlander,
        FormatId::Custom,
    ] {
        let mut game = preset(901, 4, 2, TableModes::supported());
        game.format = format;
        game.validate().unwrap();
        let base = game.default_starting_life();
        assert_eq!(
            base,
            if format == FormatId::Commander {
                40
            } else {
                20
            }
        );
        assert!(!game.house_rules.planar_deck.is_empty());
        assert!(
            game.seats
                .iter()
                .all(|s| s.starting_battlefield.len() == 5 && s.deck == game.seats[0].deck)
        );
        let session = Session::new(&game).unwrap();
        let facts = session.spectator_view().table.unwrap();
        let t = facts.archenemy.unwrap();
        assert_eq!(t.boss, PlayerId::new(2));
        assert_eq!(t.primary, t.boss);
        assert_eq!(t.ally_primary, Some(PlayerId::new(0)));
        assert_eq!(t.active_members.iter().collect::<Vec<_>>(), [t.boss]);
        assert_eq!(
            session
                .state()
                .players
                .iter()
                .map(|p| p.life)
                .collect::<Vec<_>>(),
            [base, base, base * 2, base]
        );
        assert_eq!(
            baylee_core::wire::decode::<baylee_view::TableFacts>(&baylee_core::wire::encode(
                &facts
            ))
            .unwrap(),
            facts
        );
        assert_eq!(
            serde_json::from_slice::<GamePreset>(&serde_json::to_vec(&game).unwrap()).unwrap(),
            game
        );
    }
}

fn observe(
    session: &Session,
    watcher: &mut baylee_view::AdministratorSender,
    reader: &mut baylee_view::AdministratorReader,
) {
    use baylee_protocol::v1::envelope::Msg;
    let before = session.snapshot_hash();
    if let Some(frame) = session.administrator_envelope(watcher, &[]) {
        let Some(Msg::AdministratorTable(table)) = frame.msg else {
            panic!("expected administrator frame")
        };
        reader.read(table.layout, &table.frame).unwrap().unwrap();
    }
    let visible = reader.view().unwrap();
    assert_eq!(visible.seats.len(), session.state().players.len());
    assert!(visible.seats.iter().all(|s| s.role.is_none()));
    assert_eq!(before, session.snapshot_hash());
}

fn play(count: usize, seed: u64) {
    use crate::record::{self, Checked, Line, Recorder, Source};
    use baylee_core::ids::SeatSet;
    use baylee_engine::choice::{Pending, PlayerAction};

    let boss = u8::try_from(usize::try_from(seed).unwrap() % count).unwrap();
    let game = preset(seed, count, boss, TableModes::default());
    let mut session = Session::new(&game).unwrap();
    session.record = Some(Recorder::new(
        &game,
        record::this_build(),
        &session.engine,
        None,
    ));
    let mut watcher = baylee_view::AdministratorSender::default();
    let mut reader = baylee_view::AdministratorReader::default();
    observe(&session, &mut watcher, &mut reader);
    let mut saw_allies = false;
    for _ in 0..800 {
        session.pump_at_most(50);
        observe(&session, &mut watcher, &mut reader);
        let table = session.spectator_view().table.unwrap().archenemy.unwrap();
        saw_allies |= table.primary != table.boss && table.active_members.len() > 1;
        if matches!(session.pending(), Pending::GameOver(_)) {
            break;
        }
    }
    let Pending::GameOver(result) = *session.pending() else {
        panic!(
            "{count} chairs seed {seed} stopped on {:?}",
            session.pending()
        )
    };
    assert!(saw_allies);
    let winners = session.winning_seats(result);
    let solo = PlayerId::new(boss);
    assert!(winners == [solo] || (!winners.contains(&solo) && winners.len() == count - 1));
    let hash = session.snapshot_hash();
    let bytes = session.take_record();
    let mut answered = SeatSet::new();
    for line in record::tests::lines(&bytes) {
        if let Line::Input {
            seat, by, action, ..
        } = line
        {
            assert_eq!(by, Source::House);
            assert!(!matches!(action, PlayerAction::Concede));
            answered.insert(PlayerId::new(seat));
        }
    }
    assert_eq!(answered.len(), count);
    let replay = record::replay_exact(&bytes).unwrap();
    assert_eq!(replay.checked, Checked::Exact);
    assert!(replay.ended);
    assert_eq!(replay.engine.snapshot_hash(), hash);
    eprintln!(
        "Archenemy {count} chairs, seed {seed}, turn {}, winners {winners:?}",
        session.state().turn.number
    );
}

#[test]
fn ten_games_one_against_two() {
    for seed in 0..10 {
        play(3, seed);
    }
}

#[test]
fn ten_games_one_against_three() {
    for seed in 0..10 {
        play(4, seed);
    }
}

#[test]
fn archenemy_concessions_and_lead_succession_replay_in_every_lens() {
    use crate::replay::{Perspective, Verify, project};
    use baylee_engine::choice::PlayerAction;
    use baylee_protocol::v1::envelope::Msg;
    use std::ops::ControlFlow;
    let [lead, second, boss, last] = [0, 1, 2, 3].map(PlayerId::new);
    let mut game = preset(104, 4, 2, TableModes::default());
    for seat in &mut game.seats {
        seat.controller = baylee_core::preset::SeatController::Open;
    }
    let mut table = Session::new_recorded(&game, crate::record::this_build()).unwrap();
    for player in [boss, last, lead, second] {
        table.act(player, PlayerAction::MulliganKeep).unwrap();
    }
    for player in [boss, last, second, lead] {
        table
            .act(player, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    for p in [lead, second, last, boss] {
        let own = table.seat_view(p);
        assert!(own.shared_hands.is_empty());
        assert_eq!(own.table, table.spectator_view().table);
        assert_eq!(own.active_partner, None);
    }
    table.act(lead, PlayerAction::Concede).unwrap();
    let now = table.spectator_view().table.unwrap();
    assert_eq!(now.archenemy.unwrap().ally_primary, Some(second));
    assert!(now.winners.is_empty());
    table.act(boss, PlayerAction::Concede).unwrap();
    let ended = table.spectator_view().table.unwrap();
    assert_eq!(
        ended.winners.iter().collect::<Vec<_>>(),
        [lead, second, last]
    );
    let bytes = table.take_record();
    for lens in [
        Perspective::Public,
        Perspective::Seat(lead),
        Perspective::AllHands(second),
    ] {
        let mut reader = baylee_view::ViewReader::default();
        let mut states = Vec::new();
        project(
            &bytes,
            vec![String::new(); 4],
            lens,
            Verify::Stop,
            |moment| {
                for frame in moment.frames {
                    if let Some(Msg::StateDelta(delta)) = frame.msg
                        && let Some(view) = reader.read(&delta.view_frame).unwrap()
                    {
                        states.push(view.table.unwrap());
                    }
                }
                ControlFlow::Continue(())
            },
        )
        .unwrap();
        assert_eq!(states.pop(), Some(ended));
        assert!(states.contains(&now));
    }
}

#[test]
fn an_allied_hand_changes_neither_public_frames_nor_the_priority_round() {
    use baylee_engine::choice::{Pending, PlayerAction};
    use baylee_view::digest;
    let build = |slot: usize| {
        let mut game = preset(805, 4, 0, TableModes::default());
        for seat in &mut game.seats {
            seat.controller = baylee_core::preset::SeatController::Open;
        }
        let card = game.seats[3].deck[slot];
        game.seats[3].starting_hand = Some(vec![card]);
        Session::new(&game).unwrap()
    };
    let (mut a, mut b) = (build(0_usize), build(59_usize));
    let hidden = PlayerId::new(3);
    assert_ne!(digest(&a.seat_view(hidden)), digest(&b.seat_view(hidden)));
    for _ in 0..120 {
        assert_eq!(a.spectator_envelopes(), b.spectator_envelopes());
        for player in (0..3).map(PlayerId::new) {
            assert_eq!(digest(&a.seat_view(player)), digest(&b.seat_view(player)));
            assert_eq!(a.snapshot(player), b.snapshot(player));
        }
        assert_eq!(a.engine.awaited(), b.engine.awaited());
        let (seat, action) = match a.pending() {
            Pending::Mulligan { player, .. } => (*player, PlayerAction::MulliganKeep),
            Pending::ChooseCards {
                player,
                prompt: baylee_engine::choice::ChoicePrompt::OpeningHandAction,
                ..
            } => (*player, PlayerAction::ChooseObjects { objects: vec![] }),
            Pending::Priority { player, .. } => (*player, PlayerAction::PassPriority),
            Pending::DiscardChoice { player, count } => {
                let hand = a
                    .state()
                    .zones
                    .list(baylee_engine::zone::ZoneLocation::Hand(*player));
                let objects = hand.iter().copied().take(usize::from(*count)).collect();
                (*player, PlayerAction::ChooseObjects { objects })
            }
            Pending::ChooseAttackers { player, .. } => (
                *player,
                PlayerAction::DeclareAttackers { attackers: vec![] },
            ),
            other => panic!("unexpected question {other:?}"),
        };
        if a.state().turn.number == 2
            && seat == hidden
            && a.state().turn.phase == baylee_engine::turn::Phase::FirstMain
        {
            return;
        }
        a.act(seat, action.clone()).unwrap();
        b.act(seat, action).unwrap();
    }
    panic!("the third ally never got priority")
}
