//! Maddening Hex — {1}{R}{R} — Enchantment — Aura Curse
//! It bites whoever casts, and moves on to somebody else.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5d96170f-14dd-496e-a485-bd3b9eedfe02")
}

const P2: PlayerId = PlayerId::new(2);

/// Casts `seat`'s Shock at P0 on P0's turn and returns the damage the Hex dealt
/// `seat` for it.
fn shock_from(e: &mut Engine<RegistryLookup>, seat: PlayerId) -> i32 {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    let before = kit::life(e, seat);
    kit::float(e, seat, &[(ManaColor::Red, 1)]);
    kit::cast_at(e, seat, index::SHOCK, &[], &[P0]);
    before - kit::life(e, seat)
}

/// Whom the Hex is on.
fn cursed(e: &Engine<RegistryLookup>) -> Option<PlayerId> {
    e.state()
        .object(kit::obj(e, P0, card()))
        .unwrap()
        .attached_player()
}

/// "Whenever enchanted player casts a noncreature spell, roll a d6. This Aura
/// deals damage to that player equal to the result. Then attach this Aura to
/// another one of your opponents chosen at random." With two opponents it goes
/// back and forth, and never to you.
#[test]
fn the_hex_goes_from_one_opponent_to_the_other() {
    let shock = index::SHOCK;
    let rules = baylee_core::preset::HouseRules {
        rules_revision: baylee_core::preset::RULES_REVISION,
        ..baylee_core::preset::HouseRules::default()
    };
    let mut e = Duel::table(SEED, forest(), 3)
        .house_rules(rules)
        .hand(0, &[card()])
        .hand(1, &[shock, shock])
        .hand(2, &[shock])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    assert_eq!(cursed(&e), Some(P1));
    let bite = shock_from(&mut e, P1);
    assert!((1..=6).contains(&bite), "a six-sided die, got {bite}");
    assert_eq!(cursed(&e), Some(P2));
    assert_eq!(shock_from(&mut e, P1), 0, "it is no longer theirs");
    assert_eq!(cursed(&e), Some(P2));
    let bite = shock_from(&mut e, P2);
    assert!((1..=6).contains(&bite), "a six-sided die, got {bite}");
    assert_eq!(cursed(&e), Some(P1));
}

/// With nobody else to go to it stays where it is.
#[test]
fn in_a_duel_the_hex_stays() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[index::SHOCK]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    assert!((1..=6).contains(&shock_from(&mut e, P1)));
    assert_eq!(cursed(&e), Some(P1));
}
