//! Witchbane Orb (ISD), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn orb() -> CardIndex {
    card_index("7411a8f4-b736-482f-886e-5fa671e94e0d")
}

fn players_a_bolt_may_hit(e: &mut Engine<RegistryLookup>, seat: PlayerId) -> Vec<PlayerId> {
    lk::float(e, seat, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, seat, index::LIGHTNING_BOLT);
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        panic!("a target, got {:?}", e.pending())
    };
    lk::aim(e, &[], &[lk::P1]);
    player_options
}

/// "When this artifact enters, destroy all Curses attached to you. You have
/// hexproof": one on the other player stays, and so does an Aura on a
/// creature.
#[test]
fn witchbane_orb_destroys_the_curses_on_you_and_gives_you_hexproof() {
    let curse = index::CURSE_OF_THIRST;
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[
            orb(),
            curse,
            curse,
            index::HOLY_STRENGTH,
            index::LIGHTNING_BOLT,
        ],
        &[index::LIGHTNING_BOLT],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let mut curses = Vec::new();
    for host in [lk::P0, lk::P1] {
        lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
        curses.push(in_hand(&e, lk::P0, curse).expect("held"));
        cast_with_floating(&mut e, lk::P0, curse);
        lk::aim_player(&mut e, host);
        lk::settle(&mut e);
    }
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[bears], &[]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    cast_with_floating(&mut e, lk::P0, orb());
    pass_until(&mut e, |e| {
        lk::zone_of(e, curses[0]) == Zone::Graveyard && stack_is_empty(e)
    });
    assert_eq!(lk::zone_of(&e, curses[1]), Zone::Battlefield);
    lk::obj(&e, lk::P0, index::HOLY_STRENGTH);

    let mine = players_a_bolt_may_hit(&mut e, lk::P0);
    assert_eq!(mine, [lk::P0, lk::P1], "your own spells still reach you");
    lk::settle(&mut e);
    lk::pass_once(&mut e);
    let theirs = players_a_bolt_may_hit(&mut e, lk::P1);
    assert_eq!(theirs, [lk::P1], "hexproof");
}
