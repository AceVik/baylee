use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn only_a_declined_legend_returns_to_the_bottom_with_the_other_exiled_cards() {
    let card = card_index("490a8045-e160-4ccf-a05e-658ad2b7ac2d");
    for (revision, cast) in [(8, false), (RULES_REVISION, false), (RULES_REVISION, true)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[],
            &[
                index::SQUEE_GOBLIN_NABOB,
                index::ISAMARU_HOUND_OF_KONDA,
                island(),
            ],
            &[],
        );
        let hound = lk::put_on_top(&mut e, P0, index::ISAMARU_HOUND_OF_KONDA);
        let land = lk::put_on_top(&mut e, P0, island());
        lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        lk::cast_until_asked(&mut e, P0, index::SQUEE_GOBLIN_NABOB);
        // COMPAT(rules_revision 9): the mana value of the triggering spell
        // was unavailable to the filter, so the search never stopped.
        if revision < 9 {
            assert!(stack_is_empty(&e));
            assert_eq!(lk::zone_of(&e, hound), Zone::Library);
            continue;
        }
        let Pending::ChooseCards { options, .. } = e.pending() else {
            panic!("expected an offer, got {:?}", e.pending());
        };
        assert_eq!(options, &[hound]);
        if cast {
            lk::choose(&mut e, &[hound]);
        } else {
            lk::choose(&mut e, &[]);
        }
        lk::settle(&mut e);
        let library = e.state().zones.list(ZoneLocation::Library(P0));
        if cast {
            assert_eq!(library[0], land);
            assert_eq!(lk::zone_of(&e, hound), Zone::Battlefield);
        } else {
            assert!(library[..2].contains(&land));
            assert!(library[..2].contains(&hound));
        }
    }
}
