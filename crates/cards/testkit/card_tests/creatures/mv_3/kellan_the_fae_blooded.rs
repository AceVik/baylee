#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn each_other_creature_counts_what_is_attached_to_kellan() {
    let card = index::KELLAN_THE_FAE_BLOODED;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::BONESPLITTER, index::GRIZZLY_BEARS],
            &[],
            &[],
            &[],
        );
        let kellan = lk::obj(&e, P0, card);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        lk::use_ability(&mut e, P0, index::BONESPLITTER, 0, &[kellan], &[]);
        assert_eq!(power_of(&e, bear), Some(if revision >= 9 { 3 } else { 2 }));
        lk::use_ability(&mut e, P0, index::BONESPLITTER, 0, &[bear], &[]);
        assert_eq!(power_of(&e, bear), Some(if revision >= 9 { 4 } else { 5 }));
    }
}
