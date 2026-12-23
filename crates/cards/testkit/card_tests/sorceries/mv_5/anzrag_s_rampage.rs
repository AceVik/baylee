//! Anzrag's Rampage — {3}{R}{R} — Sorcery
//! Each broken artifact turns over a card, and one creature runs along.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ce690a21-8117-420e-be00-cd6d9923a812")
}

/// "Destroy all artifacts you don't control, then exile the top X cards of your
/// library, where X is the number of artifacts that were put into graveyards from
/// the battlefield this turn. You may put a creature card exiled this way onto
/// the battlefield. It gains haste. Return it to your hand at the beginning of
/// the next end step." Two artifacts fall and the caster's own one stands.
#[test]
fn two_artifacts_turn_over_two_cards_and_the_giant_goes_home() {
    let (giant, bolt, myr) = (index::HILL_GIANT, index::LIGHTNING_BOLT, index::GOLD_MYR);
    let mut e = kit::game_now(
        SEED,
        &[myr],
        &[index::SOL_RING, index::ORNITHOPTER],
        &[card(), giant, bolt],
        &[],
    );
    let bolt = kit::put_on_top(&mut e, P0, bolt);
    let giant = kit::put_on_top(&mut e, P0, giant);
    let library = library_size(&e, P0);
    let fallen = [index::SOL_RING, index::ORNITHOPTER].map(|c| kit::obj(&e, P1, c));
    let myr = kit::obj(&e, P0, myr);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, P0, card());
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            player,
            options,
            min,
            ..
        } => {
            assert_eq!((*player, *min), (P0, 0), "you may");
            assert_eq!(options.as_slice(), &[giant][..]);
            Some(PlayerAction::ChooseObjects {
                objects: vec![giant],
            })
        }
        _ => None,
    });
    for id in fallen {
        assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    }
    assert_eq!(kit::zone_of(&e, myr), Zone::Battlefield);
    assert_eq!(library_size(&e, P0), library - 2);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Exile);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);
    assert!(kit::attackers_offered(&mut e).contains(&giant), "haste");
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::zone_of(&e, giant), Zone::Hand);
}
