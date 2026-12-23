//! Lim-Dûl's Vault, played: five cards deeper for each life paid, and the last five on top.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::zones2_kit::onward;
use kit::P0;

fn card() -> CardIndex {
    card_index("3f8e7a45-4c6e-4ee6-93d0-b7de9715ec97")
}

fn cast(e: &mut Engine<RegistryLookup>) {
    kit::float(e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    cast_with_floating(e, P0, card());
}

/// "You may pay 1 life": what the offer is answered with. The five cards are
/// shown before it is made.
#[track_caller]
fn offered(e: &mut Engine<RegistryLookup>, pay: bool) {
    onward(e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    kit::yes_no(e, pay);
}

#[test]
fn each_life_digs_five_cards_deeper() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let library = e.state().zones.list(ZoneLocation::Library(P0)).len();
    let first = kit::top_of(&e, P0, 5);
    let second: Vec<_> = kit::top_of(&e, P0, 10)[5..].to_vec();
    cast(&mut e);
    offered(&mut e, true);
    assert_eq!(kit::life(&e, P0), 19);
    assert_eq!(
        kit::arrange(&mut e, &first),
        P0,
        "to the bottom in any order"
    );
    assert_eq!(
        kit::top_of(&e, P0, 5),
        second,
        "the next five are looked at"
    );
    offered(&mut e, false);
    let wanted: Vec<_> = second.iter().rev().copied().collect();
    assert_eq!(kit::arrange(&mut e, &wanted), P0, "on top in any order");
    kit::settle(&mut e);
    assert_eq!(kit::top_of(&e, P0, 5), wanted);
    assert_eq!(kit::life(&e, P0), 19, "one payment");
    let after = e.state().zones.list(ZoneLocation::Library(P0));
    assert_eq!(after.len(), library, "no card went anywhere else");
    let bottom: Vec<_> = after.iter().take(5).copied().collect();
    assert!(
        !first.iter().all(|id| bottom.contains(id)),
        "the rest of the library was shuffled, seed {SEED}"
    );
}

/// "If you pay no life, you shuffle the rest of your library and then put
/// the top five cards back on top in any order."
#[test]
fn refused_at_once_the_first_five_stay_on_top() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let first = kit::top_of(&e, P0, 5);
    cast(&mut e);
    offered(&mut e, false);
    kit::arrange(&mut e, &first);
    kit::settle(&mut e);
    assert_eq!(kit::top_of(&e, P0, 5), first);
    assert_eq!(kit::life(&e, P0), 20);
}

/// Below rules revision 6 the card is the stub old games recorded.
#[test]
fn an_old_game_plays_it_as_it_was() {
    let mut e = kit::game_at(5, SEED, &[], &[], &[card()], &[]);
    let first = kit::top_of(&e, P0, 5);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::top_of(&e, P0, 5), first);
}
