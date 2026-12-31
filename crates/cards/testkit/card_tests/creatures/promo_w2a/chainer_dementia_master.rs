//! `cards/creatures/promo_w2a/chainer_dementia_master.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::Color;
use baylee_core::generated::{index, subtypes::creature};

fn chainer_dementia_master() -> CardIndex {
    card_index("cb905eb0-bb20-41c0-9695-0f5c71972561")
}

/// Chainer, Dementia Master ({3}{B}{B} 3/3 Legendary Human Minion):
/// "All Nightmares get +1/+1."
/// "{B}{B}{B}, Pay 3 life: Put target creature card from a graveyard onto the
/// battlefield under your control. That creature is black and is a Nightmare in
/// addition to its other creature types."
/// "When Chainer leaves the battlefield, exile all Nightmares."
#[test]
fn chainer_buffs_nightmares_reanimates_as_black_nightmare_and_exiles_all_on_ltb() {
    let mut e = lk::game(
        SEED,
        &[chainer_dementia_master(), llanowar_elves()],
        &[index::GLOOM_PANGOLIN, grizzly_bears()],
        &[lightning_bolt(), vindicate()],
        &[],
    );
    let chainer = lk::obj(&e, lk::P0, chainer_dementia_master());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let pangolin = lk::obj(&e, lk::P1, index::GLOOM_PANGOLIN);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // All Nightmares (even opponent's 1/5 Gloom Pangolin) get +1/+1.
    assert_eq!(pt(&e, pangolin), (2, 6));
    assert_eq!(pt(&e, elf), (1, 1));

    // Put opponent's Grizzly Bears into P1's graveyard, then reanimate it with Chainer.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[opp_bear], &[]);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    lk::use_ability(
        &mut e,
        lk::P0,
        chainer_dementia_master(),
        1,
        &[opp_bear],
        &[],
    );

    assert_eq!(lk::life(&e, lk::P0), 17, "paid 3 life");
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Battlefield);
    let reanimated = e.state().object(opp_bear).unwrap();
    assert_eq!(reanimated.controller, lk::P0, "entered under your control");
    let ch = reanimated.characteristics();
    assert!(ch.colors.contains(Color::Black), "became black");
    assert!(
        !ch.colors.contains(Color::Green),
        "overwrote original green color"
    );
    assert!(ch.subtypes.contains(creature::NIGHTMARE));
    assert!(ch.subtypes.contains(creature::BEAR));
    assert_eq!(pt(&e, opp_bear), (3, 3), "now gets +1/+1 as a Nightmare");

    // Removing Chainer triggers exile of all Nightmares on both sides.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 2)],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[chainer], &[]);

    assert_eq!(lk::zone_of(&e, chainer), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Exile);
    assert_eq!(lk::zone_of(&e, pangolin), Zone::Exile);
    assert_eq!(
        lk::zone_of(&e, elf),
        Zone::Battlefield,
        "non-Nightmare creature is unaffected"
    );
}

#[test]
fn chainer_dementia_master_includes_a_kindred_artifact() {
    super::legends_kit::kindred_static(baylee_core::generated::index::CHAINER_DEMENTIA_MASTER);
}
