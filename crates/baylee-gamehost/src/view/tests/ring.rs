//! The Ring and the dungeons are open to the whole table: how often it
//! tempted a player, who bears it for them, how many dungeons they completed
//! (CR 701.54, 309.7) read the same from every chair and from none.
use super::*;
use crate::log::GameLog;
use baylee_view::{LogEvent, LogObject, SeatView};

fn entry_of(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).expect("a card of that name"),
        print: PrintRef::new(0),
    }
}

/// Seat 0's public line, after checking that both seats and a spectator are
/// told the same of every seat's Ring and dungeons.
fn told(engine: &Engine<Registry>) -> SeatView {
    let facts = |seats: &[SeatView]| -> Vec<(u8, Option<ObjectId>, u8)> {
        seats
            .iter()
            .map(|s| (s.ring_temptations, s.ring_bearer, s.dungeons_completed))
            .collect()
    };
    let mine = seen_by(engine, PlayerId::new(0));
    let theirs = seen_by(engine, PlayerId::new(1));
    let watched = spectator_view(
        engine.state(),
        0,
        None,
        SeatSet::new(),
        SeatSet::new(),
        &[],
        &[],
    );
    assert_eq!(facts(&mine.seats), facts(&theirs.seats));
    assert_eq!(facts(&mine.seats), facts(&watched.seats));
    mine.seats[0].clone()
}

fn pass_until_settled(engine: &mut Engine<Registry>) {
    while !engine.state().zones.list(ZoneLocation::Stack).is_empty() {
        let Pending::Priority { player, .. } = *engine.pending() else {
            break;
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
}

/// Birthday Escape five times over (`{U}`: "Draw a card. The Ring tempts
/// you."): the bearer is chosen, kept and changed, and the fifth time there
/// is no creature left to bear it. The level stops at four and the count
/// does not.
#[test]
fn five_temptations_are_told_alike_to_every_seat_and_a_spectator() {
    let me = PlayerId::new(0);
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![entry_of("Birthday Escape"); 5]);
    preset.seats[0].starting_battlefield = vec![
        entry_of("Isamaru, Hound of Konda"),
        entry_of("Grizzly Bears"),
    ];
    preset.seats[1].starting_battlefield = vec![entry_of("Grizzly Bears")];
    let mut engine = Engine::new(&preset, Registry).expect("game starts");
    settle(&mut engine, None);
    let mut log = GameLog::new(engine.state());
    log.consume(engine.state());
    assert_eq!(told(&engine).ring_level(), 0);

    let creatures: Vec<ObjectId> = seen_by(&engine, me)
        .battlefield_of(me)
        .map(|o| o.id)
        .collect();
    for time in 1..=5_u8 {
        let state = engine.dev_state_mut(me).expect("dev commands");
        state.players[0].mana_pool.add(ManaColor::Blue, 1);
        if time == 5 {
            for creature in &creatures {
                state
                    .move_object(
                        *creature,
                        ZoneLocation::Graveyard(me),
                        baylee_engine::zone::ZonePosition::Top,
                        baylee_engine::event::Cause::Effect,
                    )
                    .expect("it dies");
            }
            assert_eq!(told(&engine).ring_bearer, None, "a bearer that left");
        }
        engine.refresh_offer();
        let spell = *engine
            .state()
            .zones
            .list(ZoneLocation::Hand(me))
            .iter()
            .find(|id| {
                engine.state().object(**id).is_some_and(|o| {
                    engine.state().names.get(o.characteristics().name) == "Birthday Escape"
                })
            })
            .expect("one is left");
        let from = log.len();
        engine
            .apply(me, PlayerAction::CastSpell { card: spell })
            .expect("cast");
        pass_until_settled(&mut engine);
        let bearer = match time {
            1 | 2 => Some(creatures[1]),
            3 | 4 => Some(creatures[0]),
            _ => None,
        };
        if let Some(bearer) = bearer {
            assert!(matches!(
                engine.pending(),
                Pending::ChooseCards {
                    prompt: baylee_engine::choice::ChoicePrompt::ChooseRingBearer,
                    options,
                    ..
                } if *options == creatures
            ));
            engine
                .apply(
                    me,
                    PlayerAction::ChooseObjects {
                        objects: vec![bearer],
                    },
                )
                .expect("one of the offered");
            pass_until_settled(&mut engine);
        }
        log.consume(engine.state());

        let seat = told(&engine);
        assert_eq!((seat.ring_temptations, seat.ring_bearer), (time, bearer));
        assert_eq!(seat.ring_level(), time.min(4));
        for reader in [0, 1] {
            let lines: Vec<LogEvent> = log
                .told(PlayerId::new(reader), from, log.len())
                .into_iter()
                .map(|line| line.event)
                .filter(|event| matches!(event, LogEvent::RingTempted { .. }))
                .collect();
            let [
                LogEvent::RingTempted {
                    player,
                    bearer: named,
                    count,
                },
            ] = lines.as_slice()
            else {
                panic!("one line for seat {reader}: {lines:?}");
            };
            assert_eq!((*player, *count), (me, time));
            let named = named.as_ref().map(|object| match object {
                LogObject::Known { id, .. } => *id,
                other => panic!("the bearer is face up: {other:?}"),
            });
            assert_eq!(named, bearer, "seat {reader}");
        }
    }
}

/// Tomb of Annihilation by its Oubliette, on three Dungeon Maps: the last
/// room's ability resolved, the dungeon leaves the command zone and is
/// counted for its player before every seat.
#[test]
fn a_completed_dungeon_is_counted_before_every_seat() {
    let me = PlayerId::new(0);
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![entry_of("Island")]);
    preset.seats[1].starting_hand = Some(vec![]);
    preset.seats[0].starting_battlefield = vec![entry_of("Dungeon Map"); 3];
    let mut engine = Engine::new(&preset, Registry).expect("game starts");
    settle(&mut engine, None);
    let maps: Vec<ObjectId> = seen_by(&engine, me)
        .battlefield
        .iter()
        .filter(|o| o.name == "Dungeon Map")
        .map(|o| o.id)
        .collect();
    // The third of the offered dungeons, the second way out of its entrance,
    // and the one way on, which is not asked.
    for (map, pick, room) in [
        (maps[0], Some(2), "Trapped Entry"),
        (maps[1], Some(1), "Oubliette"),
        (maps[2], None, "Cradle of the Death God"),
    ] {
        let state = engine.dev_state_mut(me).expect("dev commands");
        state.players[0].mana_pool.add(ManaColor::Colorless, 3);
        engine.refresh_offer();
        engine
            .apply(
                me,
                PlayerAction::ActivateAbility {
                    source: map,
                    ability_index: 1,
                },
            )
            .expect("ventures");
        // Both pass once: the venture resolves, and what it asks is asked or
        // the room it enters has its ability on the stack.
        for _ in 0..2 {
            let Pending::Priority { player, .. } = *engine.pending() else {
                panic!("a question before the venture resolved");
            };
            engine.apply(player, PlayerAction::PassPriority).unwrap();
        }
        if let Some(pick) = pick {
            assert!(matches!(engine.pending(), Pending::ChooseCastMode { .. }));
            engine.apply(me, PlayerAction::ChooseMode(pick)).unwrap();
        }
        let mine = seen_by(&engine, me);
        assert_eq!(
            mine.command[0].first().map(|o| o.name.to_string()),
            Some(format!("Tomb of Annihilation — {room}")),
            "the command zone names the room before its ability resolves"
        );
        assert_eq!(told(&engine).dungeons_completed, 0);
        // The Oubliette discards the one card in hand; nothing else is asked.
        for _ in 0..12 {
            match engine.pending().clone() {
                Pending::Priority { player, .. }
                    if !engine.state().zones.list(ZoneLocation::Stack).is_empty() =>
                {
                    engine.apply(player, PlayerAction::PassPriority).unwrap();
                }
                Pending::Priority { .. } => break,
                Pending::ChooseCards {
                    player,
                    options,
                    min,
                    ..
                } => {
                    let objects = options.into_iter().take(min.max(1) as usize).collect();
                    engine
                        .apply(player, PlayerAction::ChooseObjects { objects })
                        .unwrap();
                }
                other => panic!("unexpected question: {other:?}"),
            }
        }
    }
    assert_eq!(told(&engine).dungeons_completed, 1);
    assert!(seen_by(&engine, me).command[0].is_empty());
}
