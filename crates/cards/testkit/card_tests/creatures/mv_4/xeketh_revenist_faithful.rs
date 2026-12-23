//! Xeketh, Revenist Faithful: emerge for your sea monster spells, and two
//! cards, then a discard, whenever a creature of yours emerged.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_core::mana::ManaCost;
use baylee_engine::choice::CastModeKind;
use kit::{P0, P1};

fn xeketh() -> CardIndex {
    card_index("b08dc5e4-04fc-48ae-a5f8-7d6cbad00a74")
}

/// The emerge prices the offer names for `card` in `seat`'s hand.
fn emerges(e: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> Vec<ManaCost> {
    let id = in_hand(e, seat, card).expect("the card is in hand");
    let Pending::Priority { player, legal } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending())
    };
    assert_eq!(*player, seat);
    legal
        .cast_ways
        .iter()
        .filter(|(at, way)| *at == id && way.kind == CastModeKind::Emerge)
        .map(|(_, way)| way.cost)
        .collect()
}

fn hand(e: &Engine<RegistryLookup>) -> usize {
    e.state().zones.list(ZoneLocation::Hand(P0)).len()
}

#[track_caller]
fn choose(e: &mut Engine<RegistryLookup>, id: ObjectId) {
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("a card choice was expected, got {:?}", e.pending())
    };
    assert!(options.contains(&id));
    e.apply(player, PlayerAction::ChooseObjects { objects: vec![id] })
        .unwrap();
}

/// Lets the loot resolve, discarding `card`, and says how many cards the
/// hand had with the two drawn.
#[track_caller]
fn loot(e: &mut Engine<RegistryLookup>, card: ObjectId) -> usize {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let held = hand(e);
    choose(e, card);
    kit::settle(e);
    assert_eq!(kit::zone_of(e, card), Zone::Graveyard);
    held
}

/// "Each sea monster spell you cast has emerge. The emerge cost is equal to
/// its mana cost." Giant Octopus for {3}{U} less Craw Wurm's six, which leaves
/// the {U}; then "draw two cards, then discard a card".
#[test]
fn a_sea_monster_emerges_at_its_mana_cost_and_draws_two_for_one() {
    let (sea, wurm, bears) = (index::GIANT_OCTOPUS, index::CRAW_WURM, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[xeketh(), wurm], &[], &[sea, bears], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Green, 1)]);
    assert_eq!(emerges(&e, P0, sea), [ManaCost::parse("{U}")]);
    let (monster, food) = (in_hand(&e, P0, sea).unwrap(), kit::obj(&e, P0, wurm));
    let kept = in_hand(&e, P0, bears).unwrap();
    cast_with_floating(&mut e, P0, sea);
    choose(&mut e, food);
    assert_eq!(kit::zone_of(&e, food), Zone::Graveyard);
    assert_eq!(kit::pool_total(&e, P0), 1, "only {{U}} was owed");
    let before = hand(&e);
    assert_eq!(loot(&mut e, kept), before + 2);
    assert_eq!(kit::zone_of(&e, monster), Zone::Battlefield);
}

/// Cast for its mana cost it did not emerge, and a creature that is no sea
/// monster has no emerge to be cast for.
#[test]
fn a_creature_cast_for_its_mana_cost_did_not_emerge() {
    let (sea, wurm) = (index::GIANT_OCTOPUS, index::CRAW_WURM);
    let mut e = kit::game_now(SEED, &[xeketh()], &[], &[sea, wurm], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 6), (ManaColor::Blue, 6)]);
    assert!(emerges(&e, P0, wurm).is_empty());
    let monster = in_hand(&e, P0, sea).unwrap();
    cast_with_floating(&mut e, P0, sea);
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        panic!("two ways are payable, got {:?}", e.pending())
    };
    let normal = options
        .iter()
        .position(|way| way.kind == CastModeKind::Normal)
        .unwrap();
    e.apply(P0, PlayerAction::ChooseMode(normal)).unwrap();
    let held = hand(&e);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, monster), Zone::Battlefield);
    assert_eq!(hand(&e), held);
}

/// Elder Deep-Fiend prints emerge {5}{U}{U} and is given emerge {8}: both are
/// offered, and Xeketh itself may be what either is paid with.
#[test]
fn elder_deep_fiend_has_two_emerge_costs_and_xeketh_may_pay_either() {
    let fiend = index::ELDER_DEEP_FIEND;
    let mut e = kit::game_now(SEED, &[xeketh()], &[], &[fiend], &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Colorless, 4), (ManaColor::Blue, 2)],
    );
    let both = [ManaCost::parse("{1}{U}{U}"), ManaCost::parse("{4}")];
    assert_eq!(emerges(&e, P0, fiend), both);
    let (spell, patron) = (in_hand(&e, P0, fiend).unwrap(), kit::obj(&e, P0, xeketh()));
    cast_with_floating(&mut e, P0, fiend);
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        panic!("two ways are payable, got {:?}", e.pending())
    };
    let given = options.iter().position(|way| way.cost == both[1]).unwrap();
    e.apply(P0, PlayerAction::ChooseMode(given)).unwrap();
    choose(&mut e, patron);
    // "When you cast this spell, tap up to four target permanents."
    while let Pending::ChooseTargets { .. } = e.pending() {
        kit::aim(&mut e, &[], &[]);
    }
    assert_eq!(kit::pool_total(&e, P0), 2, "{{4}} was paid");
    let held = hand(&e);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, spell), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, patron), Zone::Graveyard);
    assert_eq!(hand(&e), held, "Xeketh was gone when it entered");
}

/// "You cast": an opponent's sea monster has no emerge.
#[test]
fn an_opponent_s_sea_monster_has_no_emerge() {
    let (sea, wurm) = (index::GIANT_OCTOPUS, index::CRAW_WURM);
    let mut e = kit::game_now(SEED, &[xeketh()], &[wurm], &[], &[sea]);
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
            && e.state().turn.active == P1
    });
    kit::float(&mut e, P1, &[(ManaColor::Blue, 6)]);
    assert!(kit::castable(&e, P1, sea));
    assert!(emerges(&e, P1, sea).is_empty());
}
