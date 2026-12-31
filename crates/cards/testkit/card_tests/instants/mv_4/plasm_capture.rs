#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn countering_a_two_mana_spell_can_produce_two_colours() {
    let card = index::PLASM_CAPTURE;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[index::GRIZZLY_BEARS, card], &[]);
        let spell = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::Blue, 2)]);
        lk::cast_at(&mut e, P0, card, &[spell], &[]);
        assert_eq!(lk::zone_of(&e, spell), Zone::Graveyard);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseColor { .. })
        });
        e.apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
            .unwrap();
        e.apply(P0, PlayerAction::ChooseColor(ManaColor::Green))
            .unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::pool_of(&e, P0, ManaColor::Red), 1);
        assert_eq!(lk::pool_of(&e, P0, ManaColor::Green), 1);
    }
}
