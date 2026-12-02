//! `crates/cards/sets/2006/src/gpt/order_of_the_stars.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn order_of_the_stars() -> CardIndex {
    card_index("66418c65-a15f-489e-8a2d-6cee1b5d977c")
}

/// Order of the Stars ({W} 0/1 Human Cleric):
/// "Defender."
/// "As this creature enters, choose a color."
/// "This creature has protection from the chosen color."
#[test]
fn order_of_the_stars_chooses_color_and_has_protection_from_it() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[order_of_the_stars(), index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut e, lk::P0, order_of_the_stars());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut e);

    let order = lk::obj(&e, lk::P0, order_of_the_stars());
    assert!(keywords(&e, order).contains(KeywordSet::DEFENDER));

    // Red Lightning Bolt cannot target Order of the Stars (protection from red).
    cast_with_floating(&mut e, lk::P0, index::LIGHTNING_BOLT);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&order),
        "protection from chosen color Red prevents red targeting"
    );
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    // On P1's turn, blocking red 3/3 Hill Giant prevents all 3 combat damage.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[giant]);
    assert!(lk::may_block(&offer, order, giant));
    lk::block(&mut e, &[(order, giant)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, order), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, order), 0);
}
