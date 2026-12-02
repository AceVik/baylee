//! `crates/cards/sets/2004/src/chk/matsu_tribe_decoy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn matsu_tribe_decoy() -> CardIndex {
    card_index("90d8020c-a3e4-4dee-9abf-25d80406b8ab")
}

/// Matsu-Tribe Decoy ({2}{G} 1/3 Snake Warrior):
/// "{2}{G}: Target creature blocks this creature this turn if able."
/// "Whenever this creature deals combat damage to a creature, tap that
/// creature and it doesn't untap during its controller's next untap step."
#[test]
fn matsu_tribe_decoy_forces_block_and_freezes_damaged_blocker() {
    let mut e = lk::game(
        SEED,
        &[matsu_tribe_decoy()],
        &[index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let decoy = lk::obj(&e, lk::P0, matsu_tribe_decoy());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Activate ability 0: Grizzly Bears must block Matsu-Tribe Decoy this turn if able.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    lk::use_ability(&mut e, lk::P0, matsu_tribe_decoy(), 0, &[bears], &[]);

    let offer = lk::attack(&mut e, &[decoy]);
    assert!(lk::may_block(&offer, bears, decoy));

    // Declining to block with Bears must be rejected.
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "Grizzly Bears must block Matsu-Tribe Decoy this turn if able"
    );

    lk::block(&mut e, &[(bears, decoy)]);
    lk::through_combat(&mut e);

    // Both survive (1/3 vs 2/2); Bears is tapped and frozen through P1's next untap step.
    assert_eq!(lk::zone_of(&e, decoy), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert!(lk::tapped(&e, bears));

    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        lk::tapped(&e, bears),
        "Bears does not untap during P1's next untap step"
    );

    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        !lk::tapped(&e, bears),
        "Bears untaps on P1's following turn"
    );
}
