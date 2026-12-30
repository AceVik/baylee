#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_discount_is_only_for_the_permanent_spell() {
    use baylee_engine::choice::CastModeKind;
    let card = index::BELUNA_GRANDSQUALL;
    let giant = index::BONECRUSHER_GIANT;
    for revision in [8, RULES_REVISION] {
        for face in [0, 1] {
            let mut e = lk::game_at(revision, SEED, &[card], &[], &[giant], &[]);
            lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
            cast_with_floating(&mut e, P0, giant);
            let mode = choose_cast_kind(
                &e,
                if face == 0 {
                    CastModeKind::Normal
                } else {
                    CastModeKind::Face(1)
                },
            );
            e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
            if face == 1 {
                lk::aim(&mut e, &[], &[P1]);
            }
            lk::settle(&mut e);
            assert_eq!(
                lk::pool_total(&e, P0),
                if face == 1 && revision < 9 { 2 } else { 1 }
            );
        }
    }
}
