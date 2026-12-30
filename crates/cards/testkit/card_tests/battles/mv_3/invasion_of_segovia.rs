//! `cards/battles/mv_3/invasion_of_segovia.rs`, played: its back face too.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn invasion_of_segovia() -> CardIndex {
    card_index("7b3c0d89-55ed-43d7-a00a-7b060857ec4e")
}

/// Invasion of Segovia cast by player 0 beside Grizzly Bears, against a Hill
/// Giant, with what burns its four defense away in hand.
#[track_caller]
fn front(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let hand = [
        invasion_of_segovia(),
        index::LIGHTNING_BOLT,
        index::SHOCK,
        index::DIVINATION,
    ];
    let (own, other) = ([index::GRIZZLY_BEARS], [index::HILL_GIANT]);
    let mut e = lk::game_at(revision, SEED, &own, &other, &hand, &[]);
    let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 2)];
    lk::float(&mut e, lk::P0, &mana);
    lk::cast_at(&mut e, lk::P0, invasion_of_segovia(), &[], &[]);
    let siege = lk::obj(&e, lk::P0, invasion_of_segovia());
    (e, siege)
}

/// The Siege is defeated and cast transformed: Caetus, Sea Tyrant of Segovia.
#[track_caller]
fn caetus(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let (mut e, siege) = front(revision);
    for burn in [index::LIGHTNING_BOLT, index::SHOCK] {
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, lk::P0, burn);
        lk::aim(&mut e, &[siege], &[]);
        lk::go_on(&mut e);
    }
    lk::choose(&mut e, &[siege]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, siege), Zone::Battlefield);
    assert_eq!(pt(&e, siege), (3, 3));
    (e, siege)
}

/// Taps these, as a board is built.
fn tap_all(e: &mut Engine<RegistryLookup>, ids: &[ObjectId]) {
    let state = e.dev_state_mut(lk::P0).expect("the harness may set up");
    for id in ids {
        state.object_mut(*id).unwrap().status.insert(Status::TAPPED);
    }
    e.refresh_offer();
}

/// The question at the beginning of player 0's end step.
#[track_caller]
fn asked_at_the_end(e: &mut Engine<RegistryLookup>) -> Vec<ObjectId> {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    let Pending::ChooseTargets {
        player,
        ref options,
        min,
        max,
        ..
    } = *e.pending()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (lk::P0, 0, 4), "up to four");
    assert_eq!(e.state().turn.step, Step::End);
    options.clone()
}

fn krakens(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let all = e.state().zones.list(ZoneLocation::Battlefield).iter();
    all.copied()
        .filter(|id| e.state().object(*id).is_some_and(|o| o.token.is_some()))
        .collect()
}

/// "When this Siege enters, create two 1/1 blue Kraken creature tokens with
/// trample."
#[test]
fn invasion_of_segovia_brings_two_krakens() {
    let (e, siege) = front(RULES_REVISION);
    assert_eq!(counters_on(&e, siege, CounterKind::Defense), 4);
    assert_eq!(lk::token_names(&e, lk::P0), ["Kraken", "Kraken"]);
    for kraken in krakens(&e) {
        assert_eq!(pt(&e, kraken), (1, 1));
        assert!(keywords(&e, kraken).contains(KeywordSet::TRAMPLE));
    }
}

/// "Noncreature spells you cast have convoke": Divination for three creatures
/// and no mana.
#[test]
fn caetus_lets_creatures_pay_for_a_noncreature_spell() {
    let (mut e, caetus) = caetus(RULES_REVISION);
    let held = lk::cards_in_hand(&e, lk::P0);
    let mut paying = krakens(&e);
    paying.push(caetus);
    cast_with_floating(&mut e, lk::P0, index::DIVINATION);
    lk::aim(&mut e, &paying, &[]);
    lk::settle(&mut e);
    assert!(paying.iter().all(|id| lk::tapped(&e, *id)));
    assert_eq!(lk::cards_in_hand(&e, lk::P0), held + 1, "one out, two in");
}

/// "At the beginning of your end step, untap up to four target creatures":
/// anybody's.
#[test]
fn caetus_untaps_anybodys_creatures() {
    let (mut e, caetus) = caetus(RULES_REVISION);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    tap_all(&mut e, &[bears, giant, caetus]);
    let menu = asked_at_the_end(&mut e);
    assert_eq!(menu.len(), 5, "two Krakens as well: {menu:?}");
    assert!(menu.contains(&giant) && menu.contains(&bears));
    lk::aim(&mut e, &[bears, giant], &[]);
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, bears) && !lk::tapped(&e, giant));
    assert!(lk::tapped(&e, caetus), "it was not chosen");
}

/// `COMPAT(rules_revision 8)`: below it only its controller's creatures were
/// offered.
#[test]
fn below_revision_8_caetus_untaps_only_own_creatures() {
    let (mut e, _) = caetus(7);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    tap_all(&mut e, &[bears, giant]);
    let menu = asked_at_the_end(&mut e);
    assert_eq!(menu.len(), 4, "{menu:?}");
    assert!(!menu.contains(&giant));
    let refused = PlayerAction::ChooseTargets {
        objects: vec![giant],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, bears) && lk::tapped(&e, giant));
}
