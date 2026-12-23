//! Vault 101: Birthday Party: a guest, a cake, and two presents to put on.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("77322d69-330e-4b00-b984-62c6d45c9540")
}

/// "I — Create a 1/1 white Human Soldier creature token and a Food token. II,
/// III — You may put an Aura or Equipment card from your hand or graveyard onto
/// the battlefield. If an Equipment is put onto the battlefield this way, you
/// may attach it to a creature you control."
#[test]
fn a_guest_a_cake_and_two_presents() {
    let (sword, strength, bolt) = (
        index::SHORT_SWORD,
        index::HOLY_STRENGTH,
        index::LIGHTNING_BOLT,
    );
    let mut e = kit::game_now(SEED, &[], &[], &[card(), sword, strength, bolt], &[]);
    let [wrapped, old] = [sword, strength].map(|c| in_hand(&e, P0, c).unwrap());
    kit::into_graveyard(&mut e, P0, strength);
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let guests = tokens_of(&e, P0);
    let guest = *guests
        .iter()
        .find(|t| pt(&e, **t) == (1, 1))
        .expect("a Human Soldier");
    assert_eq!(guests.len(), 2, "and a Food");
    // Chapter II, a turn later: the Equipment out of the hand.
    let (_, mut offered) = kit::card_choice(&mut e);
    offered.sort_unstable();
    let mut both = vec![wrapped, old];
    both.sort_unstable();
    assert_eq!(offered, both, "from hand and graveyard alike");
    kit::choose(&mut e, &[wrapped]);
    kit::resolve_with(&mut e, &[guest]);
    assert_eq!(e.state().object(wrapped).unwrap().attached_to, Some(guest));
    assert_eq!(pt(&e, guest), (2, 2));
    // Chapter III: the Aura out of the graveyard, on a creature chosen for it.
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[old]);
    kit::resolve_with(&mut e, &[guest]);
    assert_eq!(e.state().object(old).unwrap().attached_to, Some(guest));
    assert_eq!(pt(&e, guest), (3, 4));
    assert!(
        on_battlefield(&e, P0, card()).is_none(),
        "the party is over"
    );
}
