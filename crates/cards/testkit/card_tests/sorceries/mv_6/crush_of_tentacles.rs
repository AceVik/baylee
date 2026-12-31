#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_octopus_requires_paying_the_surge_cost() {
    use baylee_engine::choice::CastModeKind;
    let card = index::CRUSH_OF_TENTACLES;
    for revision in [8, RULES_REVISION] {
        for surge in [false, true] {
            let mut e = lk::game_at(
                revision,
                SEED,
                &[],
                &[index::GRIZZLY_BEARS],
                &[card, index::MEMNITE],
                &[],
            );
            lk::cast_at(&mut e, P0, index::MEMNITE, &[], &[]);
            lk::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
            cast_with_floating(&mut e, P0, card);
            let mode = choose_cast_kind(
                &e,
                if surge {
                    CastModeKind::Alternative(0)
                } else {
                    CastModeKind::Normal
                },
            );
            e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
            lk::settle(&mut e);
            assert!(in_hand(&e, P1, index::GRIZZLY_BEARS).is_some());
            assert_eq!(
                lk::token_names(&e, P0).len(),
                usize::from(surge || revision < 9)
            );
        }
    }
}
