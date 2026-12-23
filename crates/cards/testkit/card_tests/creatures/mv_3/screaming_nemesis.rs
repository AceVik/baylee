//! Screaming Nemesis — {2}{R} — Creature — Spirit (3/3)
//! It passes its pain on, and nobody it reaches heals again.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fcb7c93c-46ab-49b5-a6e0-35d73f3be8f0")
}

/// Shocks the Nemesis and sends its damage on.
fn hurt(e: &mut Engine<RegistryLookup>, objects: &[ObjectId], players: &[PlayerId]) {
    let nemesis = kit::obj(e, P0, card());
    kit::float(e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, P0, index::SHOCK);
    kit::aim(e, &[nemesis], &[]);
    drive(
        e,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::ChooseTargets { options, .. } => {
                assert!(!options.contains(&nemesis), "any other target");
                Some(PlayerAction::ChooseTargets {
                    objects: objects.to_vec(),
                    players: players.to_vec(),
                })
            }
            _ => None,
        },
    );
}

/// "Whenever this creature is dealt damage, it deals that much damage to any
/// other target. If a player is dealt damage this way, they can't gain life for
/// the rest of the game." Neither this turn nor turns later; the other player
/// still can.
#[test]
fn a_player_it_burned_never_gains_life_again() {
    let life = index::LIFE_GOES_ON;
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::SHOCK, life], &[life, life]);
    let before = [P0, P1].map(|seat| kit::life(&e, seat));
    hurt(&mut e, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), before[1] - 2);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, life, &[], &[]);
    assert_eq!(kit::life(&e, P0), before[0] + 4);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P1, life, &[], &[]);
    assert_eq!(kit::life(&e, P1), before[1] - 2);

    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P1, life, &[], &[]);
    assert_eq!(kit::life(&e, P1), before[1] - 2);
}

/// Sent at a creature, it takes nobody's life gain away.
#[test]
fn a_creature_it_burned_costs_no_player_anything() {
    let (life, giant) = (index::LIFE_GOES_ON, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card()], &[giant], &[index::SHOCK, life], &[life]);
    let foe = kit::obj(&e, P1, giant);
    let before = kit::life(&e, P1);
    hurt(&mut e, &[foe], &[]);
    assert_eq!(kit::damage_on(&e, foe), 2);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P1, life, &[], &[]);
    assert_eq!(kit::life(&e, P1), before + 4);
}
