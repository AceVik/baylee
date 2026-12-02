//! `cards/creatures/promo_w6f/inkfathom_witch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn inkfathom_witch() -> CardIndex {
    card_index("60b6e96a-63e6-4520-b2dd-b20b7dfbcd57")
}

/// Inkfathom Witch ({1}{U/B} 1/1 Merfolk Wizard):
/// "Fear"
/// "{2}{U}{B}: Each unblocked creature has base power and toughness 4/1 until
/// end of turn."
#[test]
fn inkfathom_witch_has_fear_and_sets_only_unblocked_creatures_to_4_1_until_eot() {
    let mut e = lk::game(
        SEED,
        &[inkfathom_witch(), llanowar_elves(), grizzly_bears()],
        &[giant_spider(), ornithopter()],
        &[],
        &[],
    );
    let witch = lk::obj(&e, lk::P0, inkfathom_witch());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let spider = lk::obj(&e, lk::P1, giant_spider());
    let thopter = lk::obj(&e, lk::P1, ornithopter());

    assert_eq!(pt(&e, witch), (1, 1));
    assert!(keywords(&e, witch).contains(KeywordSet::FEAR));

    // Attack with Witch and Elf (Bear stays back).
    let offer = lk::attack(&mut e, &[witch, elf]);
    // Fear: green non-artifact Giant Spider can't block Witch; artifact Ornithopter can.
    assert!(!lk::may_block(&offer, spider, witch));
    assert!(lk::may_block(&offer, thopter, witch));

    // Ornithopter blocks Elf, leaving Witch unblocked.
    lk::block(&mut e, &[(thopter, elf)]);

    // During DeclareBlockers priority, activate {2}{U}{B}.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 2),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::use_ability(&mut e, lk::P0, inkfathom_witch(), 0, &[], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Only the unblocked creature (Witch) becomes 4/1; blocked Elf and non-attacking Bear stay unchanged.
    assert_eq!(pt(&e, witch), (4, 1));
    assert_eq!(pt(&e, elf), (1, 1));
    assert_eq!(pt(&e, bear), (2, 2));

    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, lk::P1),
        16,
        "unblocked Witch dealt 4 combat damage"
    );
    assert_eq!(
        pt(&e, witch),
        (4, 1),
        "stays 4/1 through second main until EOT"
    );

    // Wears off on the next turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, witch), (1, 1));
}
