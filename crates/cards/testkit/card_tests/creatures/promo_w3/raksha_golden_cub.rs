//! `cards/creatures/promo_w3/raksha_golden_cub.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn raksha_golden_cub() -> CardIndex {
    card_index("a3c672b8-9c7d-47cc-877b-580904c6d72b")
}

/// Raksha Golden Cub ({5}{W}{W} 3/4 Legendary Cat Soldier, Vigilance):
/// "As long as Raksha Golden Cub is equipped, Cat creatures you control get
/// +2/+2 and have double strike."
#[test]
fn raksha_golden_cub_buffs_your_cats_only_while_equipped() {
    let mut e = lk::game(
        SEED,
        &[
            raksha_golden_cub(),
            index::ORESKOS_SWIFTCLAW,
            grizzly_bears(),
            index::BONESPLITTER,
        ],
        &[index::ORESKOS_SWIFTCLAW],
        &[],
        &[],
    );
    let raksha = lk::obj(&e, lk::P0, raksha_golden_cub());
    let my_cat = lk::obj(&e, lk::P0, index::ORESKOS_SWIFTCLAW);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_cat = lk::obj(&e, lk::P1, index::ORESKOS_SWIFTCLAW);

    // Unequipped: no Cat bonus.
    assert_eq!(pt(&e, raksha), (3, 4));
    assert!(keywords(&e, raksha).contains(KeywordSet::VIGILANCE));
    assert!(!keywords(&e, raksha).contains(KeywordSet::DOUBLE_STRIKE));
    assert_eq!(pt(&e, my_cat), (3, 1));
    assert!(!keywords(&e, my_cat).contains(KeywordSet::DOUBLE_STRIKE));

    // Equip Bonesplitter (+2/+0, Equip {1} at ability 0) onto Raksha.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    lk::use_ability(&mut e, lk::P0, index::BONESPLITTER, 0, &[raksha], &[]);

    assert_eq!(pt(&e, raksha), (7, 6), "3/4 + 2/0 Bonesplitter + 2/2 Cat");
    assert!(keywords(&e, raksha).contains(KeywordSet::DOUBLE_STRIKE));
    assert_eq!(pt(&e, my_cat), (5, 3));
    assert!(keywords(&e, my_cat).contains(KeywordSet::DOUBLE_STRIKE));
    assert_eq!(pt(&e, bear), (2, 2), "non-Cat is unaffected");
    assert!(!keywords(&e, bear).contains(KeywordSet::DOUBLE_STRIKE));
    assert_eq!(pt(&e, opp_cat), (3, 1), "opponent's Cat is unaffected");
    assert!(!keywords(&e, opp_cat).contains(KeywordSet::DOUBLE_STRIKE));

    // Move Bonesplitter onto Grizzly Bears -> Raksha is no longer equipped.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    lk::use_ability(&mut e, lk::P0, index::BONESPLITTER, 0, &[bear], &[]);

    assert_eq!(pt(&e, raksha), (3, 4));
    assert!(!keywords(&e, raksha).contains(KeywordSet::DOUBLE_STRIKE));
    assert_eq!(pt(&e, my_cat), (3, 1));
    assert!(!keywords(&e, my_cat).contains(KeywordSet::DOUBLE_STRIKE));
}
