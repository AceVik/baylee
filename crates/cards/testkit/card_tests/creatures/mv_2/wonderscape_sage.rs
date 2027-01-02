//! `creatures/mv_2/wonderscape_sage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::EVERYTHING;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn sage() -> CardIndex {
    card_index("99994c36-21ec-4a28-b850-d3f2ba8b7f19")
}
fn desert() -> CardIndex {
    card_index("195107ad-879d-4b02-a44a-a3ba70fedf88")
}
/// Enchant land; you control enchanted land.
fn annex() -> CardIndex {
    card_index("5f1f49dd-b7ce-494a-9b4b-ac702d3664c5")
}
fn omo() -> CardIndex {
    card_index("021b91ea-18d8-4b50-97da-dd003380cd68")
}

fn table() -> Engine<RegistryLookup> {
    let mut e = Duel::new(SEED, steadfast_guard())
        .battlefield(0, &[sage(), desert(), forest(), omo()])
        .battlefield(1, &[island()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

fn hand(e: &Engine<RegistryLookup>) -> usize {
    e.state().zones.list(ZoneLocation::Hand(P0)).len()
}

/// Activates with `land` as the price; `true` if a card had to be discarded.
#[track_caller]
fn draw_for(e: &mut Engine<RegistryLookup>, land: ObjectId) -> bool {
    let mut mine = vec![
        on_battlefield(e, P0, desert()).unwrap(),
        on_battlefield(e, P0, forest()).unwrap(),
    ];
    mine.sort_unstable();
    let held = hand(e);
    let library = library_size(e, P0);
    activate(e, P0, sage(), 0);
    let Pending::ChooseCards { mut options, .. } = e.pending().clone() else {
        panic!("a land is asked for: {:?}", e.pending())
    };
    options.sort_unstable();
    assert_eq!(options, mine, "a land of mine");
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![land],
        },
    )
    .unwrap();
    assert_eq!(e.state().object(land).unwrap().zone, Zone::Hand, "a cost");
    assert!(is_tapped(e, on_battlefield(e, P0, sage()).unwrap()));
    assert_eq!((hand(e), library_size(e, P0)), (held + 1, library));
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
    });
    assert_eq!(library_size(e, P0), library - 1, "one card drawn");
    let discards = matches!(e.pending(), Pending::ChooseCards { .. });
    if discards {
        assert_eq!(hand(e), held + 2, "drawn first, then discarded");
        let bolt = in_hand(e, P0, lightning_bolt()).unwrap();
        e.apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![bolt],
            },
        )
        .unwrap();
        assert!(in_graveyard(e, P0, lightning_bolt()).is_some());
    }
    pass_until(e, stack_is_empty);
    assert_eq!(hand(e), held + 2 - usize::from(discards));
    discards
}

/// A Forest costs a card, a Desert does not.
#[test]
fn the_sage_discards_unless_the_land_had_a_nonbasic_type() {
    let mut e = table();
    let sage = on_battlefield(&e, P0, sage()).unwrap();
    assert!(keywords(&e, sage).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, sage), (1, 3));
    let desert = on_battlefield(&e, P0, desert()).unwrap();
    assert!(!draw_for(&mut e, desert));

    let mut e = table();
    let forest = on_battlefield(&e, P0, forest()).unwrap();
    assert!(draw_for(&mut e, forest));
}

/// The land is asked about as it was on the battlefield: a Forest with an
/// everything counter beside Omo was every land type.
#[test]
fn the_sage_remembers_what_the_land_was() {
    let mut e = table();
    let forest = on_battlefield(&e, P0, forest()).unwrap();
    let state = e.dev_state_mut(P0).unwrap();
    state
        .object_mut(forest)
        .unwrap()
        .counters
        .add(EVERYTHING, 1);
    state.refresh_characteristics();
    assert!(!draw_for(&mut e, forest));
}

/// Without a land of its controller's the ability can't be activated.
#[test]
fn the_sage_needs_a_land_of_its_own() {
    let mut e = Duel::new(SEED, steadfast_guard())
        .battlefield(0, &[sage()])
        .battlefield(1, &[desert()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let sage = on_battlefield(&e, P0, sage()).unwrap();
    assert!(!ability_offered(&e, sage, 0));
    assert!(on_battlefield(&e, P1, desert()).is_some());
}

/// A land of another player's that its controller took over is theirs to give
/// back, and goes to its owner's hand.
#[test]
fn the_sage_sends_a_stolen_land_home() {
    let mut e = Duel::new(SEED, steadfast_guard())
        .battlefield(0, &[sage()])
        .hand(0, &[annex()])
        .battlefield(1, &[desert()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let desert = on_battlefield(&e, P1, desert()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, annex());
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        e.apply(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![desert],
                players: vec![],
            },
        )
        .unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(desert).unwrap().controller, P0);
    let (held, library) = (hand(&e), library_size(&e, P0));
    activate(&mut e, P0, sage(), 0);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        e.apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![desert],
            },
        )
        .unwrap();
    }
    assert!(e.state().zones.contains(desert, ZoneLocation::Hand(P1)));
    // No discard is asked for: a Desert, whoever owns it.
    pass_until(&mut e, stack_is_empty);
    assert_eq!((hand(&e), library_size(&e, P0)), (held + 1, library - 1));
}
