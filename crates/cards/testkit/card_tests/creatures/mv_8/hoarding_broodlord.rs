//! `creatures/mv_8/hoarding_broodlord.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn hoarding_broodlord() -> CardIndex {
    card_index("18e856b5-aab7-4802-8cec-1d44dd95d9f7")
}

/// Hoarding Broodlord resolved from `P0`'s hand with `wanted` in the library,
/// and `wanted` found by its trigger.
fn found(wanted: CardIndex, p0_board: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_now(SEED, p0_board, &[], &[hoarding_broodlord(), wanted], &[]);
    let wanted = lk::put_on_top(&mut e, P0, wanted);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 3), (ManaColor::Colorless, 5)],
    );
    cast_with_floating(&mut e, P0, hoarding_broodlord());
    lk::drive(&mut e, &[], true, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![wanted],
        },
    )
    .expect("any card may be found");
    lk::settle(&mut e);
    (e, wanted)
}

fn offered(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { player, legal }
        if *player == P0 && (legal.castable.contains(&card) || legal.lands.contains(&card)))
}

/// "When this creature enters, search your library for a card, exile it face
/// down, then shuffle. For as long as that card remains exiled, you may play
/// it.": it costs what it costs, and a later turn still offers it.
#[test]
fn hoarding_broodlord_hides_a_card_its_controller_may_play_later() {
    let (mut e, bears) = found(index::GRIZZLY_BEARS, &[]);
    let hidden = e.state().object(bears).unwrap();
    assert_eq!(hidden.zone, Zone::Exile);
    assert!(hidden.status.contains(Status::FACE_DOWN));
    assert!(!offered(&e, bears), "its mana cost is still to be paid");

    // Even after the Dragon has left, on P0's next turn.
    let dragon = lk::obj(&e, P0, hoarding_broodlord());
    kill(&mut e, dragon);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    assert!(offered(&e, bears));
    e.apply(P0, PlayerAction::CastSpell { card: bears })
        .unwrap();
    lk::settle(&mut e);
    let bears = e.state().object(bears).unwrap();
    assert_eq!(bears.zone, Zone::Battlefield);
    assert!(!bears.status.contains(Status::FACE_DOWN));
}

/// "You may play it": a land too.
#[test]
fn hoarding_broodlord_lets_its_controller_play_a_land() {
    let (mut e, mine) = found(index::STRIP_MINE, &[]);
    assert!(offered(&e, mine));
    e.apply(P0, PlayerAction::PlayLand { card: mine }).unwrap();
    assert_eq!(lk::zone_of(&e, mine), Zone::Battlefield);
}

/// "Spells you cast from exile have convoke.": with no mana but {G}, the
/// Dragon itself taps for the generic mana of the card it hid; a card in hand
/// has no convoke.
#[test]
fn hoarding_broodlord_gives_convoke_to_spells_cast_from_exile() {
    let (mut e, bears) = found(index::GRIZZLY_BEARS, &[]);
    let dragon = lk::obj(&e, P0, hoarding_broodlord());
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    e.apply(P0, PlayerAction::CastSpell { card: bears })
        .unwrap();
    let Some((sources, _)) = tap_to_pay_question(&e) else {
        panic!("convoke asks for creatures to tap, got {:?}", e.pending());
    };
    assert!(sources.contains(&dragon));
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![dragon],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert!(lk::tapped(&e, dragon));
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
}
