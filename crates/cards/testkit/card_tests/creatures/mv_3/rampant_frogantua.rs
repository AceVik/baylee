//! `creatures/mv_3/rampant_frogantua.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::preset::RULES_REVISION;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn frogantua() -> CardIndex {
    card_index("a08393b5-603b-41c4-aa03-2ae9c74884a7")
}
fn vesuva() -> CardIndex {
    card_index("4001b868-ada1-43f4-92e2-27ab0e80c913")
}
fn rest_in_peace() -> CardIndex {
    card_index("087f9ad7-e74f-40e2-8102-1ed2925d0418")
}

/// The Frogantua connects for its three damage. `true` if its controller is
/// then asked whether to mill.
#[track_caller]
fn connect(e: &mut Engine<RegistryLookup>) -> bool {
    let frog = on_battlefield(e, P0, frogantua()).unwrap();
    assert!(keywords(e, frog).contains(KeywordSet::TRAMPLE));
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(frog, Defender::Player(P1))],
        },
    )
    .unwrap();
    pass_until(e, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
            || (e.state().players[1].life == 17 && stack_is_empty(e))
    });
    assert_eq!(e.state().players[1].life, 17);
    matches!(
        e.pending(),
        Pending::YesNo {
            player: P0,
            prompt: YesNoPrompt::MayDo,
            ..
        }
    )
}

/// A board with `top` on top of the library, the last of them topmost.
fn table(mine: &[CardIndex], top: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut e = Duel::new(SEED, steadfast_guard())
        .at_revision(RULES_REVISION)
        .battlefield(0, mine)
        .hand(0, top)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let top = top
        .iter()
        .map(|card| hand_to_library_top(&mut e, P0, *card))
        .collect();
    (e, top)
}

/// "That many" is the three damage. Any number of the milled lands come back
/// tapped, and only lands.
#[test]
fn the_frogantua_puts_milled_lands_onto_the_battlefield() {
    for chosen in [0, 1, 2] {
        let (mut e, top) = table(
            &[frogantua()],
            &[forest(), island(), llanowar_elves(), forest()],
        );
        let library = library_size(&e, P0);
        assert!(connect(&mut e));
        e.apply(P0, PlayerAction::YesNo(true)).unwrap();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert_eq!(library_size(&e, P0), library - 3);
        let Pending::ChooseCards {
            mut options,
            min,
            max,
            ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        let mut lands = vec![top[1], top[3]];
        lands.sort_unstable();
        options.sort_unstable();
        assert_eq!(options, lands, "the milled lands, not the Elves");
        assert_eq!((min, max), (0, 2), "as many as were milled and are lands");
        e.apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: lands[..chosen].to_vec(),
            },
        )
        .unwrap();
        pass_until(&mut e, stack_is_empty);
        for (at, land) in lands.iter().enumerate() {
            let object = e.state().object(*land).unwrap();
            if at < chosen {
                assert_eq!((object.zone, object.controller), (Zone::Battlefield, P0));
                assert!(is_tapped(&e, *land));
            } else {
                assert_eq!(object.zone, Zone::Graveyard);
            }
        }
        let zone = |id| e.state().object(id).unwrap().zone;
        assert_eq!(zone(top[2]), Zone::Graveyard, "the Elves stay");
        assert_eq!(
            zone(top[0]),
            Zone::Library,
            "the fourth card was not milled"
        );
    }
}

/// Declined, nothing is milled; with fewer cards than that in the library the
/// mill can't be chosen at all (CR 701.17b).
#[test]
fn the_frogantua_mills_only_if_it_may_and_can() {
    let (mut e, _) = table(&[frogantua()], &[forest()]);
    let library = library_size(&e, P0);
    assert!(connect(&mut e));
    e.apply(P0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(library_size(&e, P0), library);

    let (mut e, _) = table(&[frogantua()], &[forest()]);
    let cards = e.state().zones.list(ZoneLocation::Library(P0)).clone();
    let state = e.dev_state_mut(P0).unwrap();
    for card in &cards[2..] {
        state
            .move_object(
                *card,
                ZoneLocation::Exile(P0),
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Effect,
            )
            .unwrap();
    }
    assert!(!connect(&mut e), "two cards are not three");
    assert_eq!(library_size(&e, P0), 2);
}

/// The lands enter at the same time, so a Vesuva among them can't copy the
/// other (CR 614.12); with no land on the battlefield it enters as itself.
#[test]
fn the_lands_of_the_frogantua_enter_together() {
    let (mut e, top) = table(
        &[frogantua()],
        &[lightning_bolt(), vesuva(), treetop_village()],
    );
    assert!(connect(&mut e));
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![top[2], top[1]],
        },
    )
    .unwrap();
    while !matches!(e.pending(), Pending::Priority { .. }) {
        let Pending::ChooseCards { options, .. } = e.pending().clone() else {
            panic!("only Vesuva could ask: {:?}", e.pending())
        };
        assert!(!options.contains(&top[2]), "the Village is not there yet");
        e.apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    for (land, name) in [(top[1], "Vesuva"), (top[2], "Treetop Village")] {
        let object = e.state().object(land).unwrap();
        assert_eq!(object.zone, Zone::Battlefield);
        assert_eq!(e.state().names.get(object.characteristics().name), name);
    }
}

/// Milled cards that something exiles instead are still "among them": exile
/// is a public zone (CR 701.17c).
#[test]
fn the_frogantua_finds_milled_lands_in_exile() {
    let (mut e, top) = table(
        &[frogantua(), rest_in_peace()],
        &[llanowar_elves(), forest(), lightning_bolt()],
    );
    assert!(connect(&mut e));
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    assert_eq!(e.state().object(top[1]).unwrap().zone, Zone::Exile);
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![top[1]],
        },
    )
    .expect("the exiled land");
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(top[1]).unwrap().zone, Zone::Battlefield);
    assert_eq!(e.state().object(top[0]).unwrap().zone, Zone::Exile);
}

/// +10/+10 for each player who has lost, also from before it entered.
#[test]
fn the_frogantua_grows_with_every_player_who_lost() {
    let mut e = Duel::table(SEED, steadfast_guard(), 4)
        .battlefield(0, &[forest(), forest(), forest(), frogantua()])
        .hand(0, &[frogantua()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let first = on_battlefield(&e, P0, frogantua()).unwrap();
    assert_eq!(pt(&e, first), (3, 3));
    e.apply(PlayerId::new(2), PlayerAction::Concede).unwrap();
    assert_eq!(pt(&e, first), (13, 13));
    cast_from_hand(&mut e, P0, frogantua());
    pass_until(&mut e, stack_is_empty);
    let second = mine(&e, P0, frogantua(), Zone::Battlefield)
        .into_iter()
        .find(|id| *id != first)
        .expect("the second one resolved");
    assert_eq!(pt(&e, second), (13, 13), "it counts the past as well");
    e.apply(PlayerId::new(3), PlayerAction::Concede).unwrap();
    assert_eq!((pt(&e, first), pt(&e, second)), ((23, 23), (23, 23)));
}
