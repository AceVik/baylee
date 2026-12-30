use super::*;

// ---- a card an effect reveals is shown to every seat (CR 701.20a)

use crate::log::GameLog;
use baylee_view::{LogEvent, LogObject};

fn entry(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::generated::ALL
            .iter()
            .find(|(_, card)| card.name() == name)
            .unwrap_or_else(|| panic!("{name} is in the pool"))
            .1
            .index,
        print: PrintRef::new(0),
    }
}

/// Three seats; seat 0 holds Mystical Tutor beside an Island, and its
/// library is Islands with one Lightning Bolt in it.
fn a_tutor_table() -> Engine<Registry> {
    let mut preset = mixed_print_preset();
    preset.seats.push(preset.seats[1].clone());
    let mut deck: Vec<DeckEntry> = (0..59).map(|_| entry("Island")).collect();
    deck.insert(20, entry("Lightning Bolt"));
    preset.seats[0].deck = deck;
    preset.seats[0].starting_hand = Some(vec![entry("Mystical Tutor")]);
    preset.seats[0].starting_battlefield = vec![entry("Island")];
    Engine::new(&preset, Registry).unwrap()
}

/// Seat 0 casts Mystical Tutor and finds the Bolt. Returns the log from
/// before the cast, where the lines about it begin, and the Bolt.
fn tutor_for_the_bolt(engine: &mut Engine<Registry>) -> (GameLog, usize, ObjectId) {
    let me = PlayerId::new(0);
    let view = settle(engine, None);
    let mut log = GameLog::new(engine.state());
    let from = log.len();
    engine
        .apply(
            me,
            PlayerAction::ActivateManaAbility {
                source: view
                    .battlefield
                    .iter()
                    .find(|o| o.controller == me)
                    .unwrap()
                    .id,
            },
        )
        .unwrap();
    let tutor = view
        .hand
        .iter()
        .find(|o| o.name == "Mystical Tutor")
        .unwrap()
        .id;
    engine
        .apply(me, PlayerAction::CastSpell { card: tutor })
        .unwrap();
    for _ in 0..8 {
        if let Pending::Priority { player, .. } = engine.pending() {
            engine.apply(*player, PlayerAction::PassPriority).unwrap();
        } else {
            break;
        }
    }
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("Mystical Tutor asks its caster, got {:?}", engine.pending());
    };
    assert_eq!(player, me);
    let bolt = *options.first().expect("the Bolt is offered");
    engine
        .apply(
            me,
            PlayerAction::ChooseObjects {
                objects: vec![bolt],
            },
        )
        .unwrap();
    log.consume(engine.state());
    (log, from, bolt)
}

/// Every seat's log names the card the tutor revealed, by its handle and
/// its card, and the caster's too.
#[test]
fn a_tutors_reveal_names_the_found_card_to_every_seat() {
    let mut engine = a_tutor_table();
    let (log, from, bolt) = tutor_for_the_bolt(&mut engine);
    let bolt_index = engine.state().object(bolt).unwrap().card.unwrap().index;
    for seat in (0..3).map(PlayerId::new) {
        let told: Vec<LogEvent> = log
            .told(seat, from, log.len())
            .into_iter()
            .map(|line| line.event)
            .collect();
        let shown: Vec<&LogObject> = told
            .iter()
            .filter_map(|event| match event {
                LogEvent::Revealed {
                    cards,
                    reveal_context,
                    ..
                } => {
                    assert_eq!(reveal_context.origin, Some(baylee_view::LogZone::Library));
                    assert_eq!(
                        reveal_context.cause.map(|c| c.index),
                        Some(entry("Mystical Tutor").card)
                    );
                    Some(cards.iter())
                }
                _ => None,
            })
            .flatten()
            .collect();
        assert!(
            matches!(
                shown[..],
                [LogObject::Known { id, card: Some(card), .. }] if *id == bolt && card.index == bolt_index
            ),
            "{seat:?} is told which card was revealed: {told:?}"
        );
    }
}

/// The reveal is over once the tutor has resolved: the library was
/// shuffled, which ends it (CR 701.20d), and putting the card on top does
/// not turn it face up (CR 701.20b: revealing never moved it, and nothing
/// reveals it again). No seat but its owner's search was ever asked about
/// it, so no view names it: not as a library top, not as a card being
/// looked at, not anywhere else. What the table saw stays in the log.
#[test]
fn the_revealed_card_is_hidden_again_once_it_is_back_in_the_library() {
    let mut engine = a_tutor_table();
    let (_, _, bolt) = tutor_for_the_bolt(&mut engine);
    let me = PlayerId::new(0);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(me)).last(),
        Some(&bolt),
        "the Bolt is on top"
    );
    for seat in (0..3).map(PlayerId::new) {
        let view = seen_by(&engine, seat);
        assert!(view.library_tops.is_empty(), "{seat:?}: no public top");
        assert!(view.looking_at.is_empty(), "{seat:?}: nothing shown");
        let named = view
            .battlefield
            .iter()
            .chain(&view.stack)
            .chain(view.graveyards.iter().flatten())
            .chain(view.exile.iter().flatten())
            .chain(view.command.iter().flatten())
            .any(|o| o.id == bolt)
            || view.hand.iter().any(|o| o.id == bolt);
        assert!(!named, "{seat:?}'s view names the Bolt");
    }
}

#[test]
fn a_filtered_inspection_shows_all_six_only_to_the_chooser_then_reveals_only_the_pick() {
    use baylee_engine::{
        event::{Cause, GameEvent},
        zone::{ZoneLocation, ZonePosition},
    };
    let me = PlayerId::new(0);
    let them = PlayerId::new(1);
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![entry("Silundi Vision"), entry("Lightning Bolt")]);
    preset.seats[0].starting_battlefield = vec![entry("Island"); 3];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let bolt = view
        .hand
        .iter()
        .find(|o| o.name == "Lightning Bolt")
        .unwrap()
        .id;
    engine
        .dev_state_mut(me)
        .unwrap()
        .move_object(
            bolt,
            ZoneLocation::Library(me),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    let source = view
        .hand
        .iter()
        .find(|o| o.name == "Silundi Vision")
        .unwrap()
        .id;
    for land in view.battlefield.iter().filter(|o| o.controller == me) {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: land.id })
            .unwrap();
    }
    engine
        .apply(me, PlayerAction::CastSpell { card: source })
        .unwrap();
    for _ in 0..8 {
        if let Pending::Priority { player, .. } = engine.pending() {
            engine.apply(*player, PlayerAction::PassPriority).unwrap();
        } else {
            break;
        }
    }
    let Pending::ChooseCards { options, .. } = engine.pending() else {
        panic!("filtered inspection")
    };
    assert_eq!(options, &vec![bolt]);
    assert_eq!(seen_by(&engine, me).looking_at.len(), 6);
    assert!(seen_by(&engine, them).looking_at.is_empty());
    let hash = engine.snapshot_hash();
    let wrong = *engine
        .inspected_cards()
        .iter()
        .find(|id| **id != bolt)
        .unwrap();
    assert!(
        engine
            .apply(
                me,
                PlayerAction::ChooseObjects {
                    objects: vec![wrong]
                }
            )
            .is_err()
    );
    assert_eq!(engine.snapshot_hash(), hash);
    let seq = engine.state().journal.last_seq();
    engine
        .apply(
            me,
            PlayerAction::ChooseObjects {
                objects: vec![bolt],
            },
        )
        .unwrap();
    assert!(seen_by(&engine, me).looking_at.is_empty());
    assert!(seen_by(&engine, them).looking_at.is_empty());
    let reveals: Vec<_> = engine
        .state()
        .journal
        .entries()
        .iter()
        .filter(|e| e.seq > seq)
        .filter_map(|e| {
            if let GameEvent::Revealed { cards, .. } = &e.event {
                Some(cards.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(reveals, vec![vec![bolt]]);
}

#[test]
fn mindcensor_search_exposes_only_the_top_four_to_the_searcher_including_nonmatches() {
    use baylee_engine::{event::Cause, zone::ZonePosition};
    let me = PlayerId::new(0);
    let them = PlayerId::new(1);
    let mut preset = mixed_print_preset();
    preset.seats[0].deck = vec![entry("Island"); 60];
    preset.seats[0].starting_hand = Some(vec![entry("Lightning Bolt")]);
    preset.seats[0].starting_battlefield = vec![entry("Evolving Wilds")];
    preset.seats[1].starting_battlefield = vec![entry("Aven Mindcensor")];
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let bolt = view
        .hand
        .iter()
        .find(|o| o.name == "Lightning Bolt")
        .unwrap()
        .id;
    let source = view
        .battlefield
        .iter()
        .find(|o| o.controller == me)
        .unwrap()
        .id;
    engine
        .dev_state_mut(me)
        .unwrap()
        .move_object(
            bolt,
            ZoneLocation::Library(me),
            ZonePosition::Top,
            Cause::Setup,
        )
        .unwrap();
    engine
        .apply(
            me,
            PlayerAction::ActivateAbility {
                source,
                ability_index: 0,
            },
        )
        .unwrap();
    for _ in 0..8 {
        let Pending::Priority { player, .. } = engine.pending() else {
            break;
        };
        engine.apply(*player, PlayerAction::PassPriority).unwrap();
    }
    let Pending::ChooseCards { options, .. } = engine.pending() else {
        panic!("search");
    };
    assert_eq!(options.len(), 3);
    assert!(!options.contains(&bolt));
    let view = seen_by(&engine, me);
    assert_eq!(view.looking_at.len(), 4);
    assert!(
        view.looking_at
            .iter()
            .any(|o| o.id == bolt && o.name == "Lightning Bolt")
    );
    assert!(seen_by(&engine, them).looking_at.is_empty());
    engine
        .apply(me, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    assert!(seen_by(&engine, me).looking_at.is_empty());
}

#[test]
fn amnesia_reveals_target_hand_to_every_seat_and_keeps_remaining_hand_and_bystander_hand_hidden() {
    let caster = PlayerId::new(0);
    let target = PlayerId::new(1);
    let bystander = PlayerId::new(2);
    let mut preset = mixed_print_preset();
    preset.seats.push(preset.seats[1].clone());
    preset.seats[0].starting_hand = Some(vec![entry("Amnesia")]);
    preset.seats[0].starting_battlefield = vec![entry("Island"); 6];
    preset.seats[1].starting_hand = Some(vec![
        entry("Forest"),
        entry("Lightning Bolt"),
        entry("Sol Ring"),
    ]);
    preset.seats[2].starting_hand = Some(vec![entry("Counterspell")]);
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let target_hand = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(target))
        .clone();
    assert_eq!(target_hand.len(), 3);
    let target_forest = seen_by(&engine, target)
        .hand
        .iter()
        .find(|o| o.name == "Forest")
        .unwrap()
        .id;
    let bystander_card = engine.state().zones.list(ZoneLocation::Hand(bystander))[0];

    let mut log = GameLog::new(engine.state());
    let from = log.len();
    for land in view.battlefield.iter().filter(|o| o.controller == caster) {
        engine
            .apply(
                caster,
                PlayerAction::ActivateManaAbility { source: land.id },
            )
            .unwrap();
    }
    let amnesia = view.hand.iter().find(|o| o.name == "Amnesia").unwrap().id;
    cast_and_resolve_on_player(&mut engine, caster, amnesia, target);
    log.consume(engine.state());

    // Every seat is told the entire revealed hand of `target` (Forest, Lightning Bolt, Sol Ring),
    // and never `bystander_card`.
    for seat in [caster, target, bystander] {
        let told: Vec<LogEvent> = log
            .told(seat, from, log.len())
            .into_iter()
            .map(|line| line.event)
            .collect();
        let revealed_ids: Vec<ObjectId> = told
            .iter()
            .filter_map(|event| match event {
                LogEvent::Revealed { cards, .. } => Some(cards.iter()),
                _ => None,
            })
            .flatten()
            .filter_map(|obj| match obj {
                LogObject::Known {
                    id, card: Some(_), ..
                } => Some(*id),
                _ => None,
            })
            .collect();
        for &hand_id in &target_hand {
            assert!(
                revealed_ids.contains(&hand_id),
                "{seat:?} must see {hand_id:?} in LogEvent::Revealed: {told:?}"
            );
        }
        assert!(
            !revealed_ids.contains(&bystander_card),
            "{seat:?} must not see bystander's hand card in LogEvent::Revealed"
        );
    }

    // After resolution, Forest remains in `target`'s hand and is hidden from `caster` and `bystander`
    // in their current PlayerViews, while `bystander_card` is hidden from `caster` and `target`.
    for observer in [caster, bystander] {
        let obs_view = seen_by(&engine, observer);
        assert!(obs_view.looking_at.is_empty());
        let wire = serde_json::to_string(&obs_view).unwrap();
        assert!(
            !wire.contains("Forest"),
            "{observer:?}'s view must not name target's remaining Forest in hand"
        );
        assert!(
            !obs_view.hand.iter().any(|o| o.id == target_forest),
            "{observer:?} must not have target's Forest in view.hand"
        );
    }
    for observer in [caster, target] {
        let obs_view = seen_by(&engine, observer);
        let wire = serde_json::to_string(&obs_view).unwrap();
        assert!(
            !wire.contains("Counterspell"),
            "{observer:?}'s view must not name bystander's Counterspell in hand"
        );
    }
}

fn cast_and_resolve_on_player(
    engine: &mut Engine<Registry>,
    caster: PlayerId,
    spell: ObjectId,
    target: PlayerId,
) {
    engine
        .apply(caster, PlayerAction::CastSpell { card: spell })
        .unwrap();
    for _ in 0..20 {
        match engine.pending().clone() {
            Pending::ChoosePlayer { player, .. } => {
                engine
                    .apply(player, PlayerAction::ChoosePlayer(target))
                    .unwrap();
            }
            Pending::ChooseTargets { player, .. } => {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![target],
                        },
                    )
                    .unwrap();
            }
            Pending::Priority { player, .. } if !engine.state().zones.stack_is_empty() => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            _ => break,
        }
    }
    assert!(engine.state().zones.stack_is_empty(), "spell resolved");
}

// ---- a card that says "look at" shows the table what is taken, no more

/// Seat 0 plays `card` with `top` on its library, up to the choice among the
/// `looked` cards. Seat 0 sees them all; the other seat is told of none, in
/// its view and in its log.
#[track_caller]
fn look_for(
    card: &str,
    board: &[&str],
    top: [&str; 3],
    looked: usize,
) -> (Engine<Registry>, GameLog, usize, [ObjectId; 3]) {
    use baylee_engine::{event::Cause, zone::ZonePosition};
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(std::iter::once(card).chain(top).map(entry).collect());
    preset.seats[0].starting_battlefield = board.iter().map(|name| entry(name)).collect();
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let held = |name: &str| view.hand.iter().find(|o| o.name == name).unwrap().id;
    let on_top = top.map(held);
    for id in on_top {
        engine
            .dev_state_mut(me)
            .unwrap()
            .move_object(
                id,
                ZoneLocation::Library(me),
                ZonePosition::Top,
                Cause::Setup,
            )
            .unwrap();
    }
    let mut log = GameLog::new(engine.state());
    let from = log.len();
    for land in view
        .battlefield
        .iter()
        .filter(|o| o.controller == me && o.types.contains(baylee_core::types::TypeSet::LAND))
    {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: land.id })
            .unwrap();
    }
    engine
        .apply(me, PlayerAction::CastSpell { card: held(card) })
        .unwrap();
    for _ in 0..12 {
        let (player, action) = match engine.pending().clone() {
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::ChooseNumber { player, .. } => (player, PlayerAction::ChooseNumber(3)),
            _ => break,
        };
        engine.apply(player, action).unwrap();
    }
    log.consume(engine.state());
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending()
    else {
        panic!("{card} asks its player, got {:?}", engine.pending());
    };
    assert_eq!(*player, me);
    assert!(on_top[..2].iter().all(|id| options.contains(id)));
    assert!(!options.contains(&on_top[2]), "{} is no choice", top[2]);
    let seen = seen_by(&engine, me).looking_at;
    assert_eq!(seen.len(), looked, "{card}: its player looks at them all");
    assert!(on_top.iter().all(|id| seen.iter().any(|o| o.id == *id)));
    hears_nothing_of(&engine, &log, from, them, &on_top, &top);
    (engine, log, from, on_top)
}

/// Neither `seat`'s view nor its log since `from` names one of these cards.
#[track_caller]
fn hears_nothing_of(
    engine: &Engine<Registry>,
    log: &GameLog,
    from: usize,
    seat: PlayerId,
    ids: &[ObjectId],
    names: &[&str],
) {
    let view = seen_by(engine, seat);
    assert!(view.looking_at.is_empty(), "{seat:?} is shown cards");
    assert!(
        view.library_tops.is_empty(),
        "{seat:?} sees a library's top"
    );
    let view = serde_json::to_string(&view).unwrap();
    let told = log.told(seat, from, log.len());
    let lines = format!("{told:?}");
    for (id, name) in ids.iter().zip(names) {
        assert!(!view.contains(name), "{seat:?}'s view names {name}");
        assert!(!lines.contains(name), "{seat:?} is told {name}: {lines}");
        assert!(
            !lines.contains(&format!("{id:?}")),
            "{seat:?} is told of {name}'s object: {lines}"
        );
    }
}

/// Seat 0 takes these cards; returns those each seat's log then calls revealed.
#[track_caller]
fn take(
    engine: &mut Engine<Registry>,
    log: &mut GameLog,
    from: usize,
    cards: &[ObjectId],
) -> [Vec<ObjectId>; 2] {
    engine
        .apply(
            PlayerId::new(0),
            PlayerAction::ChooseObjects {
                objects: cards.to_vec(),
            },
        )
        .unwrap();
    log.consume(engine.state());
    [0, 1].map(|seat| {
        log.told(PlayerId::new(seat), from, log.len())
            .iter()
            .filter_map(|line| match &line.event {
                LogEvent::Revealed { cards, .. } => Some(cards),
                _ => None,
            })
            .flatten()
            .map(|card| match card {
                LogObject::Known {
                    id, card: Some(_), ..
                } => *id,
                other => panic!("a revealed card is named, got {other:?}"),
            })
            .collect()
    })
}

/// "When Astor enters, look at the top seven cards of your library. You may
/// reveal an Equipment or Vehicle card from among them and put it into your
/// hand."
#[test]
fn astor_shows_the_other_seat_only_the_card_it_takes() {
    let top = ["Bonesplitter", "Smuggler's Copter", "Lightning Bolt"];
    let board = ["Mountain", "Mountain", "Plains", "Plains"];
    let them = PlayerId::new(1);
    let (mut engine, mut log, from, ids) = look_for("Astor, Bearer of Blades", &board, top, 7);
    let shown = take(&mut engine, &mut log, from, &ids[..1]);
    assert_eq!(shown, [vec![ids[0]], vec![ids[0]]]);
    hears_nothing_of(&engine, &log, from, them, &ids[1..], &top[1..]);

    let (mut engine, mut log, from, ids) = look_for("Astor, Bearer of Blades", &board, top, 7);
    let shown = take(&mut engine, &mut log, from, &[]);
    assert_eq!(shown, [vec![], vec![]], "nothing taken, nothing shown");
    hears_nothing_of(&engine, &log, from, them, &ids, &top);
}

/// "Look at the top five cards of your library. You may reveal any number of
/// artifact cards from among them and put the revealed cards into your hand."
#[test]
fn forging_the_anchor_shows_the_other_seat_only_the_cards_it_takes() {
    let top = ["Bonesplitter", "Ornithopter", "Lightning Bolt"];
    let them = PlayerId::new(1);
    for taken in [2, 1, 0] {
        let (mut engine, mut log, from, ids) =
            look_for("Forging the Anchor", &["Island"; 3], top, 5);
        let shown = take(&mut engine, &mut log, from, &ids[..taken]);
        assert_eq!(shown, [ids[..taken].to_vec(), ids[..taken].to_vec()]);
        hears_nothing_of(&engine, &log, from, them, &ids[taken..], &top[taken..]);
    }
}

/// Kamahl's Druidic Vow puts every card it looks at where all can see it, but
/// only once its player has chosen.
#[test]
fn a_vow_shows_nothing_before_its_player_has_chosen() {
    let mut board = ["Forest"; 6];
    board[5] = "Kamahl, Fist of Krosa";
    let top = ["Isamaru, Hound of Konda", "Plains", "Lightning Bolt"];
    let (mut engine, mut log, from, ids) = look_for("Kamahl's Druidic Vow", &board, top, 3);
    let shown = take(&mut engine, &mut log, from, &ids[..2]);
    assert_eq!(shown[1], ids[..2].to_vec());
    let view = seen_by(&engine, PlayerId::new(1));
    assert!(
        ids[..2]
            .iter()
            .all(|id| view.battlefield.iter().any(|o| o.id == *id))
    );
    assert!(view.graveyards.iter().flatten().any(|o| o.id == ids[2]));
}
