use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn one_shield_prevents_both_points_to_a_blue_flier() {
    let card = card_index("9b3b0bef-cdbb-41c2-b8f1-ddda9903b43a");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[index::AIR_ELEMENTAL], &[card], &[]);
        let flier = lk::obj(&e, P1, index::AIR_ELEMENTAL);
        lk::set_counters(&mut e, flier, CounterKind::Shield, 1);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        lk::cast_modal(&mut e, P0, card, 0, 1, &[], &[]);
        assert_eq!(lk::damage_on(&e, flier), 0);
        assert_eq!(counters_on(&e, flier, CounterKind::Shield), 0);
    }
}
