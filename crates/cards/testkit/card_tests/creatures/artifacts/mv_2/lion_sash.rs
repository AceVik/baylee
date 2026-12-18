//! `cards/creatures/artifacts/mv_2/lion_sash.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::lands::bury_from_hand;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn lion_sash() -> CardIndex {
    card_index("50330e48-db74-4c5f-a0bc-f9a8607e8f31")
}

fn opt() -> CardIndex {
    card_index("713332c1-5bd8-400f-bfff-c1ca0697a043")
}

/// "Reconfigure {2}": attach to target creature you control.
const RECONFIGURE: u32 = 1;
/// "Reconfigure {2}": unattach from a creature.
const UNATTACH: u32 = 2;
/// "{W}: Exile target card from a graveyard. If it was a permanent card, put
/// a +1/+1 counter on this permanent."
const EXILE: u32 = 3;

const NOW: u16 = baylee_core::preset::RULES_REVISION;

/// Player 0's first main phase at rules revision `revision`: the Sash and
/// the Lions on player 0's side, a Mountain, an Opt and `extra` in player
/// 0's graveyard, Grizzly Bears in player 1's, and seven {W} floating.
/// Answers the Sash, the Lions and the graveyard cards in that order.
fn table(
    revision: u16,
    extra: &[CardIndex],
) -> (Engine<RegistryLookup>, ObjectId, ObjectId, Vec<ObjectId>) {
    let mut hand = vec![mountain(), opt()];
    hand.extend_from_slice(extra);
    let mut e = lk::game_at_with(
        revision,
        SEED,
        &[lion_sash(), savannah_lions()],
        &[],
        &hand,
        &[grizzly_bears()],
        |e| {
            panic!(
                "nothing was expected before the main phase, got {:?}",
                e.pending()
            )
        },
    );
    let sash = lk::obj(&e, lk::P0, lion_sash());
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let mut buried: Vec<ObjectId> = hand
        .iter()
        .map(|&card| bury_from_hand(&mut e, lk::P0, card))
        .collect();
    buried.push(bury_from_hand(&mut e, lk::P1, grizzly_bears()));
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 7)]);
    (e, sash, lions, buried)
}

/// Activates the exile at `card` and lets it resolve.
fn exile(e: &mut Engine<RegistryLookup>, card: ObjectId) {
    lk::use_ability(e, lk::P0, lion_sash(), EXILE, &[card], &[]);
    assert_eq!(lk::zone_of(e, card), Zone::Exile, "the card was exiled");
}

/// Lion Sash ({1}{W} 1/1 Equipment Cat): "{W}: Exile target card from a
/// graveyard. If it was a permanent card, put a +1/+1 counter on this
/// permanent."
///
/// A land is the card that tells "permanent card" (CR 110.4a: artifact,
/// battle, creature, enchantment, land or planeswalker) from "creature card"
/// or "nonland card"; an instant is the one that is no permanent card. The
/// old card put the counter on the exiled card itself, and for any card, so
/// the Sash never grew (report 01a26eb2).
#[test]
fn lion_sash_grows_for_a_permanent_card_and_never_for_an_instant() {
    let (mut e, sash, _, cards) = table(NOW, &[]);
    let [land, instant, creature] = cards[..] else {
        unreachable!("three graveyard cards")
    };

    activate(&mut e, lk::P0, lion_sash(), EXILE);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("the exile targets, got {:?}", e.pending())
    };
    assert!(
        options.contains(&land) && options.contains(&instant) && options.contains(&creature),
        "a card in either graveyard is a target: {options:?}"
    );
    assert!(
        !options.contains(&sash),
        "a permanent is not a card in a graveyard"
    );
    lk::aim(&mut e, &[instant], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, instant), Zone::Exile);
    assert_eq!(
        counters_on(&e, sash, CounterKind::P1P1),
        0,
        "an instant is no permanent card: no counter"
    );
    assert_eq!(
        counters_on(&e, instant, CounterKind::P1P1),
        0,
        "and the exiled card never takes one"
    );
    assert_eq!(pt(&e, sash), (1, 1));

    exile(&mut e, land);
    assert_eq!(
        counters_on(&e, sash, CounterKind::P1P1),
        1,
        "a land card is a permanent card: the counter is the Sash's"
    );
    assert_eq!(counters_on(&e, land, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, sash), (2, 2));

    exile(&mut e, creature);
    assert_eq!(
        counters_on(&e, sash, CounterKind::P1P1),
        2,
        "a creature card from the opponent's graveyard counts the same"
    );
    assert_eq!(counters_on(&e, creature, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, sash), (3, 3));
}

/// Each of the other permanent types grows the Sash, and the other cards
/// that are no permanent cards do not: a sorcery, and a kindred instant,
/// which has a card type besides instant and still cannot be put onto the
/// battlefield (CR 110.4a).
#[test]
fn every_permanent_type_counts_and_no_other_card_does() {
    for (card, grows, what) in [
        (index::MIND_STONE, true, "an artifact card"),
        (index::GLORIOUS_ANTHEM, true, "an enchantment card"),
        (index::JACE_THE_MIND_SCULPTOR, true, "a planeswalker card"),
        (index::INVASION_OF_INNISTRAD, true, "a battle card"),
        (index::PONDER, false, "a sorcery card"),
        (index::CRIB_SWAP, false, "a kindred instant card"),
    ] {
        let (mut e, sash, _, cards) = table(NOW, &[card]);
        exile(&mut e, cards[2]);
        assert_eq!(
            counters_on(&e, sash, CounterKind::P1P1),
            u16::from(grows),
            "{what}"
        );
        assert_eq!(counters_on(&e, cards[2], CounterKind::P1P1), 0, "{what}");
    }
}

/// A target gone before the ability resolves leaves it nothing to do (CR
/// 608.2b): no card is exiled this way, so the Sash takes no counter. While
/// the ability waits on the stack, Reconfigure, a sorcery-speed ability, is
/// not offered, and the exile itself still is.
#[test]
fn a_target_gone_before_resolution_grows_nothing() {
    let (mut e, sash, _, cards) = table(NOW, &[]);
    let land = cards[0];
    activate(&mut e, lk::P0, lion_sash(), EXILE);
    lk::aim(&mut e, &[land], &[]);
    assert!(!stack_is_empty(&e), "the ability waits on the stack");
    assert!(
        !lk::offered(&e, lion_sash(), lk::P0, RECONFIGURE),
        "Reconfigure only as a sorcery"
    );
    assert!(
        lk::offered(&e, lion_sash(), lk::P0, EXILE),
        "the exile is an instant-speed ability"
    );
    e.dev_state_mut(lk::P0)
        .expect("the harness may move cards")
        .move_object(
            land,
            ZoneLocation::Library(lk::P0),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Effect,
        )
        .expect("the harness moves a card");
    lk::settle(&mut e);
    assert_ne!(lk::zone_of(&e, land), Zone::Exile, "nothing was exiled");
    assert_eq!(counters_on(&e, sash, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, sash), (1, 1));
}

/// The report's board: reconfigured onto Savannah Lions, the Sash is no
/// creature (CR 702.151b) but still the permanent the counter goes on, and
/// "equipped creature gets +1/+1 for each +1/+1 counter on this Equipment"
/// makes the 2/1 Lions a 3/2, then a 4/3. Unattached, the Sash is a
/// creature again with its counters, and the Lions are 2/1.
#[test]
fn lion_sash_on_the_lions_hands_them_its_counters() {
    let (mut e, sash, lions, cards) = table(NOW, &[]);
    let [land, instant, creature] = cards[..] else {
        unreachable!("three graveyard cards")
    };
    lk::use_ability(&mut e, lk::P0, lion_sash(), RECONFIGURE, &[lions], &[]);
    assert_eq!(
        e.state().object(sash).and_then(|o| o.attached_to),
        Some(lions),
        "the Sash is on the Lions"
    );
    assert!(
        !types(&e, sash).contains(TypeSet::CREATURE),
        "while attached, this isn't a creature"
    );
    assert_eq!(pt(&e, lions), (2, 1), "no counter yet, no bonus");

    exile(&mut e, instant);
    assert_eq!(counters_on(&e, sash, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, lions), (2, 1));

    exile(&mut e, land);
    assert_eq!(counters_on(&e, sash, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, lions), (3, 2));

    exile(&mut e, creature);
    assert_eq!(counters_on(&e, sash, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, lions), (4, 3), "+1/+1 for each counter");

    lk::use_ability(&mut e, lk::P0, lion_sash(), UNATTACH, &[], &[]);
    assert_eq!(e.state().object(sash).and_then(|o| o.attached_to), None);
    assert!(types(&e, sash).contains(TypeSet::CREATURE));
    assert_eq!(pt(&e, sash), (3, 3), "a 1/1 with two counters");
    assert_eq!(pt(&e, lions), (2, 1));
}

/// Below rules revision 3 (`COMPAT(rules_revision 3)`: every record from
/// before the fix) the Sash plays as it was played: the counter follows the
/// ability's target into exile, a land and an instant alike, and the Sash
/// stays a 1/1.
#[test]
fn a_record_from_before_the_fix_plays_the_old_lion_sash() {
    // Revision 2, below the fix of revision 3 (`NOW` has moved on since).
    let (mut e, sash, _, cards) = table(2, &[]);
    let [land, instant, _] = cards[..] else {
        unreachable!("three graveyard cards")
    };
    exile(&mut e, instant);
    exile(&mut e, land);
    assert_eq!(counters_on(&e, sash, CounterKind::P1P1), 0);
    assert_eq!(counters_on(&e, instant, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, land, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, sash), (1, 1));
}
