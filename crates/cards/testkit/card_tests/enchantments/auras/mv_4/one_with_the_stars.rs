use super::*;
use baylee_core::{
    generated::{index, subtypes::enchantment},
    preset::RULES_REVISION,
};
use legends_kit::{self as lk, P0, P1};

#[test]
fn losing_creature_leaves_the_shrine_subtype() {
    let card = card_index("0ab43fc3-53ec-4686-873d-8dbeee2634f4");
    let shrine = index::GO_SHINTAI_OF_BOUNDLESS_VIGOR;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[shrine], &[card], &[]);
        let host = lk::obj(&e, P1, shrine);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
        lk::cast_at(&mut e, P0, card, &[host], &[]);
        let c = e.state().object(host).unwrap().characteristics();
        assert_eq!(c.types, TypeSet::ENCHANTMENT);
        assert_eq!(c.subtypes.contains(enchantment::SHRINE), revision >= 9);
    }
}
