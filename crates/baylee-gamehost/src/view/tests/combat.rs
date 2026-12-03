use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, LILIANA_OF_THE_VEIL};
use baylee_core::ids::Defender;
use baylee_engine::event::Cause;
use baylee_engine::zone::ZonePosition;

fn declare_attack(engine: &mut Engine<Registry>, attacker: ObjectId, defender: Defender) {
    for _ in 0..20 {
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(
                        player,
                        PlayerAction::DeclareAttackers {
                            attackers: vec![(attacker, defender)],
                        },
                    )
                    .unwrap();
                return;
            }
            other => panic!("expected attackers or priority, got {other:?}"),
        }
    }
    panic!("the attackers question was never offered");
}

#[test]
fn public_combat_keeps_the_attack_but_not_its_blinked_planeswalker() {
    let (active, defending) = (PlayerId::new(0), PlayerId::new(1));
    let mut preset = mixed_print_preset();
    let mut planeswalker_entry = preset.seats[0].starting_battlefield[0].clone();
    planeswalker_entry.card = LILIANA_OF_THE_VEIL;
    preset.seats[0].starting_battlefield[0].card = GRIZZLY_BEARS;
    preset.seats[1]
        .starting_battlefield
        .push(planeswalker_entry);
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let attacker = view
        .battlefield_of(active)
        .find(|card| card.power == Some(2))
        .unwrap()
        .id;
    let walker = view.battlefield_of(defending).next().unwrap().id;
    let view_before_blink = {
        declare_attack(&mut engine, attacker, Defender::Planeswalker(walker));
        seen_by(&engine, active)
    };
    assert!(!view_before_blink.combat.defender_left_combat(attacker));

    let original_version = engine.state().object(walker).unwrap().version;
    let state = engine.dev_state_mut(active).unwrap();
    state
        .move_object(
            walker,
            ZoneLocation::Exile(defending),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    state
        .move_object(
            walker,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    assert_ne!(state.object(walker).unwrap().version, original_version);

    let view = seen_by(&engine, active);
    assert!(
        view.battlefield_of(defending)
            .any(|object| object.id == walker)
    );
    assert_eq!(view.combat.attackers, view_before_blink.combat.attackers);
    assert!(view.combat.defender_left_combat(attacker));
}

#[test]
fn public_combat_reports_an_attacked_player_who_left_the_game() {
    let (active, defending) = (PlayerId::new(0), PlayerId::new(1));
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_battlefield[0].card = GRIZZLY_BEARS;
    preset.seats.push(preset.seats[1].clone());
    let mut engine = Engine::new(&preset, Registry).unwrap();
    let view = settle(&mut engine, None);
    let attacker = view
        .battlefield_of(active)
        .find(|card| card.power == Some(2))
        .unwrap()
        .id;
    declare_attack(&mut engine, attacker, Defender::Player(defending));
    assert!(
        !seen_by(&engine, active)
            .combat
            .defender_left_combat(attacker)
    );

    engine.apply(defending, PlayerAction::Concede).unwrap();
    let view = seen_by(&engine, active);
    assert!(view.seat(defending).unwrap().has_lost());
    assert_eq!(
        view.combat.attackers[0].defending,
        Defender::Player(defending)
    );
    assert!(view.combat.defender_left_combat(attacker));
}
