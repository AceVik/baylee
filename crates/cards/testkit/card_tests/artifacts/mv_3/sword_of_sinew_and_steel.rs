use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn an_artifact_planeswalker_targeted_twice_only_needs_one_shield() {
    let sword = card_index("ccab4509-f189-4610-9597-547e7f6b0775");
    let walker = index::JACE_BELEREN;
    for (revision, zone) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Battlefield)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[sword, index::GRIZZLY_BEARS],
            &[index::ENCROACHING_MYCOSYNTH, walker],
            &[],
            &[],
        );
        let jace = lk::obj(&e, P1, walker);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::set_counters(&mut e, jace, CounterKind::Shield, 1);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        lk::use_ability(&mut e, P0, sword, 0, &[bear], &[]);
        lk::attack_to_target(&mut e, bear);
        lk::aim(&mut e, &[jace], &[]);
        lk::aim(&mut e, &[jace], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, jace), zone);
    }
}
