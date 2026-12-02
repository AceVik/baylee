//! `cards/creatures/promo_w4/traproot_kami.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn traproot_kami() -> CardIndex {
    card_index("ce7d555a-9197-4241-94ee-a164a65099a5")
}

/// Traproot Kami ({G} 0/* Defender Reach Spirit):
/// "Defender; reach"
/// "Traproot Kami's toughness is equal to the number of Forests on the
/// battlefield."
#[test]
fn traproot_kami_toughness_tracks_all_forests_and_blocks_fliers_with_reach() {
    let mut e = lk::game(
        SEED,
        &[traproot_kami(), forest(), forest()],
        &[forest(), air_elemental()],
        &[vindicate()],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, traproot_kami());
    let opp_forest = lk::obj(&e, lk::P1, forest());
    let opp_air = lk::obj(&e, lk::P1, air_elemental());

    // 2 own Forests + 1 opponent Forest = 0/3.
    assert_eq!(pt(&e, kami), (0, 3));
    assert!(keywords(&e, kami).contains(KeywordSet::DEFENDER));
    assert!(keywords(&e, kami).contains(KeywordSet::REACH));

    // Destroy opponent's Forest -> toughness drops to 2.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[opp_forest], &[]);
    assert_eq!(pt(&e, kami), (0, 2));

    // Reach lets Traproot Kami block flying Air Elemental.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[opp_air]);
    assert!(lk::may_block(&offer, kami, opp_air));
}
