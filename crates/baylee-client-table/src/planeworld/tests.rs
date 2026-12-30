use super::*;
use crate::activation_payment_tests::{settle_stack, sync};
use baylee_cards::decks::{DevZone, by_name, deal_named, probe_preset};
use baylee_core::ids::PlayerId;
use baylee_engine::{choice::Pending, engine::Engine, turn::Step};
use baylee_gamehost::RegistryLookup;

#[test]
fn each_number_deals_a_different_plane() {
    let mut ids = std::collections::BTreeSet::new();
    for (name, left, right) in palette::WORLDS {
        let mut preset = probe_preset(41, by_name("Forest").unwrap()).unwrap();
        deal_named(&mut preset, name, DevZone::Plane).unwrap();
        let deck = &preset.house_rules.planar_deck;
        assert_eq!(deck.len(), 1);
        let definition = baylee_cards::by_index(deck[0].card).unwrap();
        let painting = baylee_media::catalog().plane(definition.oracle_id).unwrap();
        assert_eq!(painting.name, name);
        assert!(ids.insert(deck[0].card));
        assert!(
            left.into_iter()
                .chain(right)
                .all(|c| (0.0..=1.0).contains(&c))
        );
    }
    assert_eq!(ids.len(), 40);
}

fn first_main() -> Engine<RegistryLookup> {
    let mut preset = probe_preset(41, by_name("Forest").unwrap()).unwrap();
    deal_named(&mut preset, "Fields of Summer", DevZone::Plane).unwrap();
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    for _ in 0..200 {
        let question = engine.pending();
        let seat = question.asked().unwrap();
        let action = match question {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. }
                if seat == PlayerId::new(0)
                    && engine.state().turn.active == seat
                    && engine.state().turn.step == Step::Main =>
            {
                return engine;
            }
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            other => panic!("unexpected fixture question {other:?}"),
        };
        engine.apply(seat, action).unwrap();
    }
    panic!("no main phase");
}

#[test]
fn each_head_spends_its_own_free_roll_on_the_shared_turn() {
    use baylee_cards::decks::{apply_room_setup, from_lines, preset_for_all};
    use baylee_core::preset::{GameType, HouseRules, RULES_REVISION, RoomSetup, TableModes};
    use baylee_gamehost::{SeatContext, player_view};
    let deck = from_lines("woods", &["60 Forest".into()], &[], &[]).unwrap();
    let mut preset = preset_for_all(41, &[&deck; 4]);
    preset.house_rules = HouseRules {
        rules_revision: RULES_REVISION,
        starting_player: Some(0),
        ..HouseRules::for_a_table()
    };
    for (seat, team) in preset
        .seats
        .iter_mut()
        .zip(GameType::TwoHeadedGiant.initial_teams(4).unwrap())
    {
        seat.team = team;
    }
    let setup = RoomSetup {
        two_headed_giant: true,
        starting_life: 30,
        modes: TableModes::supported(),
        ..RoomSetup::default()
    };
    apply_room_setup(&mut preset, &setup).unwrap();
    deal_named(&mut preset, "Fields of Summer", DevZone::Plane).unwrap();
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let mut seen = [false; 2];
    for seq in 0..80 {
        let pending = engine.pending().clone();
        let seat = pending.asked().unwrap();
        let mut duel = Duel::default();
        let view = player_view(
            engine.state(),
            seat,
            seq,
            Some(&pending),
            &SeatContext::default(),
            &[],
        );
        duel.receive_view(view);
        duel.receive_choice(pending.clone());
        let action = if let Some((id, cost)) = offer(&duel) {
            let index = usize::from(seat.get());
            assert!(index < 2);
            assert_eq!(cost, u32::from(seen[index]));
            if seen[index] {
                PlayerAction::PassPriority
            } else {
                seen[index] = true;
                roll(&mut duel, id, cost);
                duel.take_outbox().pop().unwrap()
            }
        } else {
            match pending {
                Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
                Pending::Priority { .. } => PlayerAction::PassPriority,
                other => panic!("unexpected {other:?} after {seen:?}"),
            }
        };
        engine.apply(seat, action).unwrap();
        if seen == [true, true] {
            return;
        }
    }
    panic!("missing roll {seen:?}");
}

#[test]
fn a_watcher_and_a_stale_price_cannot_spend_the_offer() {
    let mut engine = first_main();
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let (source, price) = offer(&duel).expect("free roll");
    assert_eq!(price, 0);
    assert_eq!(World::current(&duel, false).unwrap().number, 10);
    duel.watching = true;
    roll_key(&mut duel);
    assert!(duel.outbox().is_empty());
    duel.watching = false;
    roll(&mut duel, source, price);
    roll_key(&mut duel);
    let actions = duel.take_outbox();
    assert_eq!(actions.len(), 1);
    for action in actions {
        engine.apply(PlayerId::new(0), action).unwrap();
    }
    settle_stack(&mut engine);
    sync(&mut duel, &engine);
    let (now, price) = offer(&duel).expect("the forest pays for the second roll");
    assert_eq!(price, 1);
    roll(&mut duel, now, 0);
    assert!(duel.outbox().is_empty());
    roll_key(&mut duel);
    let action = duel.take_outbox().pop().unwrap();
    engine.apply(PlayerId::new(0), action).unwrap();
    sync(&mut duel, &engine);
    assert!(offer(&duel).is_none());
}
