use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn return_both_permanents_together_then_exile_the_spell() {
    let card = card_index("157a4cba-b2e6-4c42-b7dc-62db19625c9c");
    for (revision, before) in [(8, Zone::Hand), (RULES_REVISION, Zone::Graveyard)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[card, index::GRIZZLY_BEARS, index::SOL_RING],
            &[],
        );
        let spell = in_hand(&e, P0, card).unwrap();
        let creature = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        let artifact = lk::graveyard_commander(&mut e, index::SOL_RING);
        lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        cast_with_floating(&mut e, P0, card);
        lk::return_pair(&mut e, creature, artifact, before);
        assert_eq!(lk::zone_of(&e, spell), Zone::Exile);
    }
}
