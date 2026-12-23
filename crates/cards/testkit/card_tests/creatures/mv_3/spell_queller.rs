//! Spell Queller: the spell stays with it, and goes back to its owner free of
//! charge.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("135135f2-1643-40db-91f2-bb7b956d212c")
}

/// P1 casts `spell` in their turn and P0 answers with the Queller.
fn quelled(spell: CardIndex, mana: u32) -> (Engine<RegistryLookup>, ObjectId, bool) {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[spell]);
    reach_their_main_phase(&mut e, P1);
    let id = in_hand(&e, P1, spell).unwrap();
    kit::float(&mut e, P1, &[(ManaColor::Green, mana)]);
    cast_with_floating(&mut e, P1, spell);
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. }) || stack_is_empty(e)
    });
    let asked = matches!(e.pending(), Pending::ChooseTargets { player: P0, .. });
    if asked {
        kit::aim(&mut e, &[id], &[]);
        kit::settle(&mut e);
    }
    (e, id, asked)
}

/// The owner, not the Queller's controller, casts it when the Queller is gone.
#[test]
fn its_owner_may_cast_it_when_the_queller_leaves() {
    for wants in [true, false] {
        let (mut e, bears, _) = quelled(index::GRIZZLY_BEARS, 2);
        assert_eq!(kit::zone_of(&e, bears), Zone::Exile);
        let queller = kit::obj(&e, P0, card());
        bury(&mut e, &[queller]);
        let (owner, offer) = kit::card_choice(&mut e);
        assert_eq!((owner, offer), (P1, vec![bears]));
        kit::choose(
            &mut e,
            if wants {
                std::slice::from_ref(&bears)
            } else {
                &[]
            },
        );
        kit::settle(&mut e);
        let there = if wants {
            Zone::Battlefield
        } else {
            Zone::Exile
        };
        assert_eq!(kit::zone_of(&e, bears), there);
        assert_eq!(
            on_battlefield(&e, P1, index::GRIZZLY_BEARS).is_some(),
            wants
        );
    }
}

#[test]
fn a_spell_of_more_than_four_is_out_of_reach() {
    let (e, wurm, asked) = quelled(index::CRAW_WURM, 6);
    assert!(!asked);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Battlefield);
}
