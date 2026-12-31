#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn count_the_bishop_and_the_kindred_vampire() {
    for revision in [8, RULES_REVISION] {
        let card = index::BISHOP_OF_THE_BLOODSTAINED;
        let mut e = lk::game_at(revision, SEED, &[index::FIRDOCH_CORE], &[], &[card], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        cast_with_floating(&mut e, P0, card);
        lk::go_on(&mut e);
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            lk::aim(&mut e, &[], &[P1]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P1), if revision >= 9 { 18 } else { 19 });
    }
}
