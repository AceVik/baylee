use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_sacrificed_creature_returns_to_its_owner_with_three_counters() {
    let card = card_index("20418984-bc6d-42e5-ada6-30b5281925c0");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[index::GRIZZLY_BEARS],
            &[index::ACT_OF_TREASON],
            &[],
        );
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Red, 5)]);
        lk::cast_at(&mut e, P0, index::ACT_OF_TREASON, &[bear], &[]);
        assert_eq!(lk::obj(&e, P0, index::GRIZZLY_BEARS), bear);
        activate(&mut e, P0, card, 1);
        lk::go_on(&mut e);
        lk::may(&mut e, P0, true);
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            lk::choose(&mut e, &[bear]);
        }
        lk::settle(&mut e);
        assert_eq!(pt(&e, bear), (5, 5));
        assert_eq!(
            e.state().object(bear).unwrap().controller,
            if revision >= 9 { P1 } else { P0 }
        );
    }
}
