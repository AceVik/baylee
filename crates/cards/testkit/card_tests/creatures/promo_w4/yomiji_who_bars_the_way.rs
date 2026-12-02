//! `cards/creatures/promo_w4/yomiji_who_bars_the_way.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn yomiji_who_bars_the_way() -> CardIndex {
    card_index("438be2fa-5f8d-42ff-894a-671ba4221196")
}

/// Yomiji, Who Bars the Way ({5}{W}{W} 4/4 Legendary Spirit):
/// "Whenever a legendary permanent other than Yomiji is put into a graveyard
/// from the battlefield, return that card to its owner's hand."
#[test]
fn yomiji_returns_other_legendary_permanents_to_owners_hand_not_nonlegendary_or_self() {
    let mut e = lk::game(
        SEED,
        &[yomiji_who_bars_the_way(), mox_opal(), grizzly_bears()],
        &[index::YARGLE_GLUTTON_OF_URBORG],
        &[vindicate(), lightning_bolt(), lightning_bolt(), vindicate()],
        &[],
    );
    let yomiji = lk::obj(&e, lk::P0, yomiji_who_bars_the_way());
    let opal = lk::obj(&e, lk::P0, mox_opal());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_yargle = lk::obj(&e, lk::P1, index::YARGLE_GLUTTON_OF_URBORG);
    assert_eq!(pt(&e, yomiji), (4, 4));

    // Legendary noncreature artifact (Mox Opal) returns to P0's hand.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[opal], &[]);
    assert_eq!(
        lk::zone_of(&e, opal),
        Zone::Hand,
        "legendary noncreature permanent returned to owner's hand"
    );

    // Opponent's legendary creature (Yargle) returns to P1's hand.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[opp_yargle], &[]);
    assert_eq!(lk::zone_of(&e, opp_yargle), Zone::Hand);

    // Non-legendary creature (Grizzly Bears) stays in graveyard.
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[bear], &[]);
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);

    // Yomiji itself dying does not return Yomiji ("other than Yomiji").
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[yomiji], &[]);
    assert_eq!(lk::zone_of(&e, yomiji), Zone::Graveyard);
}
