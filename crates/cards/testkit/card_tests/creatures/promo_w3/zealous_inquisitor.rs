//! `cards/creatures/promo_w3/zealous_inquisitor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn zealous_inquisitor() -> CardIndex {
    card_index("e85f6251-8801-414b-adc9-5488794e7456")
}

/// Zealous Inquisitor ({2}{W} 2/2 Human Cleric):
/// "{1}{W}: The next 1 damage that would be dealt to this creature this turn is
/// dealt to target creature instead."
#[test]
fn zealous_inquisitor_redirects_next_one_damage_to_target_creature() {
    let mut e = lk::game(
        SEED,
        &[zealous_inquisitor()],
        &[llanowar_elves()],
        &[giant_growth(), lightning_bolt()],
        &[],
    );
    let inq = lk::obj(&e, lk::P0, zealous_inquisitor());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert_eq!(pt(&e, inq), (2, 2));

    // Pump Inquisitor to 5/5 so it survives the remaining 2 damage from Bolt.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[inq], &[]);

    // Set up a 1-damage redirection shield pointing at opponent's 1/1 Elf.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::White, 1)],
    );
    lk::use_ability(&mut e, lk::P0, zealous_inquisitor(), 0, &[opp_elf], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Deal 3 damage to Inquisitor -> 1 redirects to kill Elf, 2 stays on Inquisitor.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[inq], &[]);

    assert_eq!(
        lk::zone_of(&e, opp_elf),
        Zone::Graveyard,
        "1 redirected damage killed 1/1 Llanowar Elves"
    );
    assert_eq!(lk::zone_of(&e, inq), Zone::Battlefield);
    assert_eq!(
        lk::damage_on(&e, inq),
        2,
        "only 2 of the 3 Lightning Bolt damage remained on Zealous Inquisitor"
    );
}
