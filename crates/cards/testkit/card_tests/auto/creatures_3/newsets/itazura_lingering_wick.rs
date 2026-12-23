//! Itazura, Lingering Wick (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P2: PlayerId = PlayerId::new(2);

fn itazura() -> CardIndex {
    card_index("55b45ac9-9ce7-4d17-9efb-3c0c51482950")
}

/// Player 0's upkeep with Itazura and Bolt, Bears and a Forest on top of the
/// library (the Bolt uppermost), stopped at the first number asked for.
fn upkeep(seats: usize) -> (Engine<RegistryLookup>, [ObjectId; 3]) {
    let mut e = Duel::table(SEED, forest(), seats)
        .hand(0, &[itazura(), index::GRIZZLY_BEARS, index::LIGHTNING_BOLT])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && e.state().turn.phase == Phase::FirstMain
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 3)]);
    lk::cast_at(&mut e, lk::P0, itazura(), &[], &[]);
    let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
    let bolt = lk::put_on_top(&mut e, lk::P0, index::LIGHTNING_BOLT);
    let land = lk::top_of(&e, lk::P0, 3)[2];
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    for card in [bolt, bears, land] {
        assert_eq!(lk::zone_of(&e, card), Zone::Exile, "the top three");
    }
    (e, [bolt, bears, land])
}

fn say(e: &mut Engine<RegistryLookup>, seat: PlayerId, number: u32) {
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!("a number was expected, got {:?}", e.pending());
    };
    assert_eq!((player, min, max), (seat, 0, u32::MAX));
    e.apply(seat, PlayerAction::ChooseNumber(number)).unwrap();
}

/// "Choose an opponent with the highest number. Itazura deals that much damage
/// to them, then they may cast a spell from among those cards without paying
/// its mana cost. You put a card from among them that wasn't cast this way
/// into your hand." Two opponents tie: her controller chooses one of them.
#[test]
fn itazura_burns_one_of_the_highest_and_lets_them_cast() {
    let (mut e, [bolt, bears, land]) = upkeep(3);
    say(&mut e, lk::P1, 4);
    say(&mut e, P2, 4);
    let Pending::ChoosePlayer { player, options } = e.pending().clone() else {
        panic!("a tie is broken by her controller: {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options, [lk::P1, P2]);
    lk::aim_player(&mut e, P2);

    assert_eq!(lk::life(&e, P2), 16, "that much damage, and once");
    assert_eq!(lk::life(&e, lk::P1), 20);
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, P2);
    assert!(options.contains(&bolt) && options.contains(&bears));
    assert!(!options.contains(&land), "a land is no spell");
    lk::choose(&mut e, &[bears]);

    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0);
    assert_eq!(lk::zone_of(&e, bears), Zone::Stack);
    assert!(options.contains(&bolt) && options.contains(&land));
    assert!(!options.contains(&bears), "it was cast this way");
    lk::choose(&mut e, &[bolt]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Hand);
    assert_eq!(lk::zone_of(&e, land), Zone::Exile);
    assert_eq!(on_battlefield(&e, P2, index::GRIZZLY_BEARS), Some(bears));
}

/// Only an opponent with the highest number is chosen, and they need not cast.
#[test]
fn itazura_takes_the_higher_number_and_the_cast_is_optional() {
    let (mut e, [bolt, bears, land]) = upkeep(3);
    say(&mut e, lk::P1, 7);
    say(&mut e, P2, 3);
    let (player, _) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P1, "nobody is tied, so nobody is asked");
    assert_eq!((lk::life(&e, lk::P1), lk::life(&e, P2)), (13, 20));
    lk::choose(&mut e, &[]);
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!((player, options.len()), (lk::P0, 3));
    lk::choose(&mut e, &[land]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, land), Zone::Hand);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Exile);
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);
}

/// Nought is a number: no damage, and the highest all the same.
#[test]
fn itazura_lets_an_opponent_who_said_nought_cast() {
    let (mut e, [bolt, ..]) = upkeep(2);
    say(&mut e, lk::P1, 0);
    let (player, _) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P1);
    assert_eq!(lk::life(&e, lk::P1), 20);
    lk::choose(&mut e, &[bolt]);
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        lk::aim(&mut e, &[], &[lk::P0]);
    }
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!((player, options.len()), (lk::P0, 2));
    lk::choose(&mut e, &options[..1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 17);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Graveyard);
}
