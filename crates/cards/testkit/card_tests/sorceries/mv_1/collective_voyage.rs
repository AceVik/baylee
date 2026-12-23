//! Collective Voyage: what everyone pays together is how many basic lands
//! each may find.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("00f82f84-81a5-45e5-9c35-9d627a180950")
}

/// "X is the total amount of mana paid this way": two from one player and one
/// from the other let each find three.
#[test]
fn everyone_finds_as_many_as_were_paid_together() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let lands = |e: &Engine<RegistryLookup>, p| lands_of(e, p).len();
    let before = [lands(&e, P0), lands(&e, P1)];
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    kit::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, card());
    for (seat, pays) in [(P0, 2), (P1, 1)] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        let Pending::ChooseNumber { player, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert_eq!(player, seat, "starting with the caster");
        e.apply(seat, PlayerAction::ChooseNumber(pays)).unwrap();
    }
    for (seat, finds) in [(P0, 3), (P1, 2)] {
        let (player, options) = kit::card_choice(&mut e);
        assert_eq!(player, seat);
        assert!(matches!(
            e.pending(),
            Pending::ChooseCards { min: 0, max: 3, .. }
        ));
        kit::choose(&mut e, &options[..finds]);
        // Nothing moves until both have chosen.
        if seat == P0 {
            assert_eq!([lands(&e, P0), lands(&e, P1)], before);
        }
    }
    kit::settle(&mut e);
    assert_eq!(
        [lands(&e, P0), lands(&e, P1)],
        [before[0] + 3, before[1] + 2]
    );
    let tapped = lands_of(&e, P1)
        .iter()
        .filter(|&&l| kit::tapped(&e, l))
        .count();
    assert_eq!(tapped, 2);
}
