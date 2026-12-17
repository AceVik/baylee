//! `cards/creatures/artifacts/mv_2/lion_sash.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::lands::bury_from_hand;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn lion_sash() -> CardIndex {
    card_index("50330e48-db74-4c5f-a0bc-f9a8607e8f31")
}

fn opt() -> CardIndex {
    card_index("713332c1-5bd8-400f-bfff-c1ca0697a043")
}

/// "Reconfigure {2}": attach to target creature you control.
const RECONFIGURE: u32 = 1;
/// "{W}: Exile target card from a graveyard. If it was a permanent card, put
/// a +1/+1 counter on this permanent."
const EXILE: u32 = 3;

const NOW: u16 = baylee_core::preset::RULES_REVISION;

/// Player 0's first main phase at rules revision `revision`: the Sash and
/// the Lions on player 0's side, a Mountain and an Opt in player 0's
/// graveyard and Grizzly Bears in player 1's, and {W}{W}{W}{W}{W} floating.
/// Answers the Sash, the Lions and the three graveyard cards.
fn table(revision: u16) -> (Engine<RegistryLookup>, ObjectId, ObjectId, [ObjectId; 3]) {
    let mut e = lk::game_at_with(
        revision,
        SEED,
        &[lion_sash(), savannah_lions()],
        &[],
        &[mountain(), opt()],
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
    let land = bury_from_hand(&mut e, lk::P0, mountain());
    let instant = bury_from_hand(&mut e, lk::P0, opt());
    let creature = bury_from_hand(&mut e, lk::P1, grizzly_bears());
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 5)]);
    (e, sash, lions, [land, instant, creature])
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
/// or "nonland card"; an instant is the one that is no permanent card. Both
/// came out wrong (report 01a26eb2): every exiled card took the counter in
/// exile, and the Sash never grew.
#[test]
fn lion_sash_grows_for_a_permanent_card_and_never_for_an_instant() {
    let (mut e, sash, _, [land, instant, creature]) = table(NOW);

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

/// The report's board: reconfigured onto Savannah Lions, the Sash is no
/// creature (CR 702.151b) but still the permanent the counter goes on, and
/// "equipped creature gets +1/+1 for each +1/+1 counter on this Equipment"
/// makes the 2/1 Lions a 3/2.
#[test]
fn lion_sash_on_the_lions_hands_them_its_counters() {
    let (mut e, sash, lions, [land, instant, _]) = table(NOW);
    lk::use_ability(&mut e, lk::P0, lion_sash(), RECONFIGURE, &[lions], &[]);
    assert_eq!(
        e.state().object(sash).and_then(|o| o.attached_to),
        Some(lions),
        "the Sash is on the Lions"
    );
    assert_eq!(pt(&e, lions), (2, 1), "no counter yet, no bonus");

    exile(&mut e, instant);
    assert_eq!(counters_on(&e, sash, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, lions), (2, 1));

    exile(&mut e, land);
    assert_eq!(counters_on(&e, sash, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, lions), (3, 2));
}

/// Below rules revision 3 (`COMPAT(rules_revision 3)`: every record from
/// before the fix) the Sash plays as it was played: the counter follows the
/// ability's target into exile, a land and an instant alike, and the Sash
/// stays a 1/1.
#[test]
fn a_record_from_before_the_fix_plays_the_old_lion_sash() {
    let (mut e, sash, _, [land, instant, _]) = table(NOW - 1);
    exile(&mut e, instant);
    exile(&mut e, land);
    assert_eq!(counters_on(&e, sash, CounterKind::P1P1), 0);
    assert_eq!(counters_on(&e, instant, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, land, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, sash), (1, 1));
}
