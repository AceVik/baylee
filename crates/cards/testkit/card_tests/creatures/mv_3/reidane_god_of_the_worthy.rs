#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn valkmira_prevents_one_for_each_recipient_of_the_same_spell() {
    use baylee_engine::choice::CastModeKind;
    let card = index::REIDANE_GOD_OF_THE_WORTHY;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::HILL_GIANT, index::GRIZZLY_BEARS],
            &[],
            &[card],
            &[index::PYROCLASM],
        );
        let giant = lk::obj(&e, P0, index::HILL_GIANT);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::White, 4)]);
        cast_with_floating(&mut e, P0, card);
        let mode = choose_cast_kind(&e, CastModeKind::Face(1));
        e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
        lk::settle(&mut e);
        lk::next_main(&mut e, P1);
        lk::float(&mut e, P1, &[(ManaColor::Red, 2)]);
        cast_with_floating(&mut e, P1, index::PYROCLASM);
        lk::go_on(&mut e);
        if revision < 9 {
            assert!(matches!(
                e.pending(),
                Pending::AllocatePrevention {
                    player: P0,
                    total: 1,
                    ..
                }
            ));
            continue;
        }
        assert_eq!(lk::damage_on(&e, giant), 1);
        assert_eq!(lk::damage_on(&e, bear), 1);
        assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
    }
}
