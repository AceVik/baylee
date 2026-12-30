use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn ferocious_counters_without_offering_a_payment() {
    let card = card_index("3adc3af3-5086-4d61-b38c-c1dddeaeebe6");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[index::SERRA_ANGEL],
            &[index::LIGHTNING_BOLT],
            &[card],
        );
        let bolt = in_hand(&e, P0, index::LIGHTNING_BOLT).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        lk::announce(&mut e, P0, index::LIGHTNING_BOLT, 0, 0, &[], &[P1]);
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Blue, 1)]);
        lk::announce(&mut e, P1, card, 0, 0, &[bolt], &[]);
        lk::go_on(&mut e);
        assert_eq!(
            matches!(e.pending(),Pending::YesNo{player,..} if *player==P0),
            revision < 9
        );
        if revision < 9 {
            lk::may(&mut e, P0, false);
        }
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P1), 20);
        assert_eq!(lk::zone_of(&e, bolt), Zone::Graveyard);
    }
}
