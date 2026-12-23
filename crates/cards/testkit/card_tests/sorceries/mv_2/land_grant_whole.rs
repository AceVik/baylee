//! Land Grant: free for a hand without a land card that is shown.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("e36f4649-934d-4e8a-bd5f-39f164ea6937")
}

/// "If you have no land cards in hand, you may reveal your hand rather than
/// pay this spell's mana cost. Search your library for a Forest card, reveal
/// that card, put it into your hand, then shuffle."
#[test]
fn a_hand_without_lands_is_shown_and_pays() {
    let elf = llanowar_elves();
    let mut e = kit::game_now(SEED, &[], &[], &[card(), elf], &[]);
    let wood = kit::put_on_top(&mut e, P0, forest());
    let held = in_hand(&e, P0, elf).unwrap();
    let since = e.state().journal.last_seq();
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Alternative(0));
    pay::is_cast(&e, P0, spell);
    let shown: Vec<ObjectId> = e
        .state()
        .journal
        .entries()
        .iter()
        .filter(|entry| entry.seq > since)
        .filter_map(|entry| match &entry.event {
            baylee_engine::event::GameEvent::Revealed { player, cards } if *player == P0 => {
                Some(cards.clone())
            }
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(shown, [held], "the hand without the spell being cast");
    kit::resolve_with(&mut e, &[wood]);
    assert_eq!(kit::zone_of(&e, wood), Zone::Hand);
    assert_eq!(kit::zone_of(&e, held), Zone::Hand, "shown, not discarded");
}

/// A land card in hand closes the way, a nonbasic one as well; with the mana
/// the spell is cast for it as ever.
#[test]
fn a_land_card_in_hand_closes_the_way() {
    for land in [island(), index::MISHRA_S_FACTORY] {
        let mut e = kit::game_now(SEED, &[], &[], &[card(), land], &[]);
        assert!(!kit::castable(&e, P0, card()));
        kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        let spell = in_hand(&e, P0, card()).unwrap();
        cast_with_floating(&mut e, P0, card());
        pay::is_cast(&e, P0, spell);
    }
    // Land Grant alone in hand: nothing to show, and it pays.
    let e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    assert!(kit::castable(&e, P0, card()));
}
