//! Fisher's Talent, played: the catch grows with the level, and the card is drawn in any case.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("44ba2aa5-2bf5-4267-ae82-f0daf8f5e3e8")
}

#[test]
fn a_fish_then_a_shark_then_an_octopus() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let sizes = [(1, 1), (3, 3), (8, 8)];
    for (level, size) in sizes.into_iter().enumerate() {
        if level > 0 {
            kit::float(&mut e, P0, &[(ManaColor::Green, 3), (ManaColor::Blue, 1)]);
            let ability = if level == 1 { 1 } else { 3 };
            kit::use_ability(&mut e, P0, card(), ability, &[], &[]);
        }
        kit::put_on_top(&mut e, P0, forest());
        let before = tokens_of(&e, P0);
        let hand = kit::cards_in_hand(&e, P0);
        pass_until(&mut e, |e| {
            e.state().turn.active == P0 && matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        kit::choose(&mut e, &options[..1]);
        kit::settle(&mut e);
        let new: Vec<_> = tokens_of(&e, P0)
            .into_iter()
            .filter(|id| !before.contains(id))
            .collect();
        assert_eq!(new.len(), 1);
        assert_eq!(pt(&e, new[0]), size);
        assert_eq!(kit::cards_in_hand(&e, P0), hand + 1, "the land is drawn");
        pass_until(&mut e, |e| {
            e.state().turn.phase == Phase::FirstMain
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
        });
    }
}

#[test]
fn a_spell_on_top_makes_no_fish_but_is_drawn() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let bears = kit::put_on_top(&mut e, P0, grizzly_bears());
    kit::next_main(&mut e, P0);
    assert!(tokens_of(&e, P0).is_empty());
    assert_eq!(kit::zone_of(&e, bears), Zone::Hand);
}
