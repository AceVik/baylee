//! `cards/creatures/mv_1/goblin_welder.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const P2: PlayerId = PlayerId::new(2);

fn welder() -> CardIndex {
    card_index("9fc28e1f-f4ea-4bf8-9442-a36dba3b3b29")
}

/// What the pending target question offers player 0.
#[track_caller]
fn asked(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let Pending::ChooseTargets {
        player,
        options,
        player_options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("a target is named, got {:?}", e.pending());
    };
    assert_eq!((player, min, max), (P0, 1, 1));
    assert!(player_options.is_empty());
    options
}

/// Activates the Welder's ability with these targets. It is on the stack then.
#[track_caller]
fn weld(e: &mut Engine<RegistryLookup>, permanent: ObjectId, card: ObjectId) {
    activate(e, P0, welder(), 0);
    kit::aim(e, &[permanent], &[]);
    kit::aim(e, &[card], &[]);
}

/// "Target artifact a player controls and target artifact card in that player's
/// graveyard": the second target follows the first. The artifact goes, the card
/// comes back without being cast.
#[test]
fn an_artifact_is_exchanged_for_one_in_the_same_players_graveyard() {
    let mut e = kit::game_now(
        SEED,
        &[welder(), index::SOL_RING, index::FOREST],
        &[index::MOX_SAPPHIRE],
        &[index::THRAN_DYNAMO, index::GRIZZLY_BEARS],
        &[index::BASALT_MONOLITH],
    );
    let dynamo = kit::into_graveyard(&mut e, P0, index::THRAN_DYNAMO);
    kit::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    let monolith = kit::into_graveyard(&mut e, P1, index::BASALT_MONOLITH);
    let ring = kit::obj(&e, P0, index::SOL_RING);
    let mox = kit::obj(&e, P1, index::MOX_SAPPHIRE);

    activate(&mut e, P0, welder(), 0);
    let mut first = asked(&e);
    first.sort_unstable();
    let mut artifacts = vec![ring, mox];
    artifacts.sort_unstable();
    assert_eq!(first, artifacts, "artifacts of either player, and no more");
    kit::aim(&mut e, &[ring], &[]);
    assert_eq!(asked(&e), [dynamo], "artifact cards of that player alone");
    kit::aim(&mut e, &[dynamo], &[]);
    assert!(kit::tapped(&e, kit::obj(&e, P0, welder())), "{{T}}");
    assert_eq!(kit::zone_of(&e, ring), Zone::Battlefield, "not a cost");
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, dynamo), Zone::Battlefield);
    assert!(!kit::tapped(&e, dynamo));
    assert_eq!(kit::zone_of(&e, mox), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, monolith), Zone::Graveyard);
}

/// An opponent's pair: they sacrifice, and the card returns under their control.
#[test]
fn an_opponent_sacrifices_and_gets_their_own_card() {
    let mut e = kit::game_now(
        SEED,
        &[welder()],
        &[index::THRAN_DYNAMO],
        &[],
        &[index::ORNITHOPTER],
    );
    let thopter = kit::into_graveyard(&mut e, P1, index::ORNITHOPTER);
    let dynamo = kit::obj(&e, P1, index::THRAN_DYNAMO);
    weld(&mut e, dynamo, thopter);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, dynamo), Zone::Graveyard);
    assert_eq!(kit::obj(&e, P1, index::ORNITHOPTER), thopter);
}

/// An artifact is offered only if its controller has an artifact card in the
/// graveyard. Without any such pair the ability can't be activated.
#[test]
fn only_players_with_both_halves_are_offered() {
    let mut e = kit::game_now(
        SEED,
        &[welder(), index::SOL_RING],
        &[index::MOX_SAPPHIRE],
        &[index::GRIZZLY_BEARS],
        &[index::THRAN_DYNAMO],
    );
    kit::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    e.refresh_offer();
    assert!(
        !kit::offered(&e, welder(), P0, 0),
        "no artifact card anywhere"
    );
    kit::into_graveyard(&mut e, P1, index::THRAN_DYNAMO);
    e.refresh_offer();
    assert!(kit::offered(&e, welder(), P0, 0));
    activate(&mut e, P0, welder(), 0);
    assert_eq!(asked(&e), [kit::obj(&e, P1, index::MOX_SAPPHIRE)]);
}

/// At a table of three "that player" is whoever controls the artifact.
#[test]
fn a_third_players_pair_stays_with_them() {
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[welder()])
        .battlefield(1, &[index::MOX_SAPPHIRE])
        .battlefield(2, &[index::SOL_RING])
        .hand(1, &[index::BASALT_MONOLITH])
        .hand(2, &[index::THRAN_DYNAMO])
        .at_revision(baylee_core::preset::RULES_REVISION)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit::into_graveyard(&mut e, P1, index::BASALT_MONOLITH);
    let dynamo = kit::into_graveyard(&mut e, P2, index::THRAN_DYNAMO);
    e.refresh_offer();
    let ring = kit::obj(&e, P2, index::SOL_RING);
    activate(&mut e, P0, welder(), 0);
    assert_eq!(asked(&e).len(), 2);
    kit::aim(&mut e, &[ring], &[]);
    assert_eq!(asked(&e), [dynamo]);
    kit::aim(&mut e, &[dynamo], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P2, index::THRAN_DYNAMO), dynamo);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
}

/// "If both targets are still legal": the artifact was destroyed in response,
/// so the card stays where it is (ruling).
#[test]
fn a_destroyed_artifact_brings_nothing_back() {
    let mut e = kit::game_now(
        SEED,
        &[welder(), index::SOL_RING],
        &[],
        &[index::THRAN_DYNAMO, index::NATURALIZE],
        &[],
    );
    let dynamo = kit::into_graveyard(&mut e, P0, index::THRAN_DYNAMO);
    let ring = kit::obj(&e, P0, index::SOL_RING);
    weld(&mut e, ring, dynamo);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, index::NATURALIZE, &[ring], &[]);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, dynamo), Zone::Graveyard);
}

/// The other way round: the card was exiled in response, so nothing is
/// sacrificed (ruling).
#[test]
fn an_exiled_card_saves_the_artifact() {
    let mut e = kit::game_now(
        SEED,
        &[welder(), index::SOL_RING, index::TORMOD_S_CRYPT],
        &[],
        &[index::THRAN_DYNAMO],
        &[],
    );
    let dynamo = kit::into_graveyard(&mut e, P0, index::THRAN_DYNAMO);
    let ring = kit::obj(&e, P0, index::SOL_RING);
    weld(&mut e, ring, dynamo);
    kit::use_ability(&mut e, P0, index::TORMOD_S_CRYPT, 0, &[], &[P0]);
    assert_eq!(kit::zone_of(&e, dynamo), Zone::Exile);
    assert_eq!(kit::zone_of(&e, ring), Zone::Battlefield);
}

/// An artifact that changed hands in response isn't controlled by the player
/// whose graveyard the card is in: the pair is broken and nothing happens.
#[test]
fn an_artifact_that_changed_hands_stays() {
    let mut e = kit::game_now(
        SEED,
        &[welder()],
        &[index::SOL_RING],
        &[index::WORD_OF_SEIZING],
        &[index::THRAN_DYNAMO],
    );
    let dynamo = kit::into_graveyard(&mut e, P1, index::THRAN_DYNAMO);
    let ring = kit::obj(&e, P1, index::SOL_RING);
    weld(&mut e, ring, dynamo);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    kit::cast_at(&mut e, P0, index::WORD_OF_SEIZING, &[ring], &[]);
    assert_eq!(kit::obj(&e, P0, index::SOL_RING), ring, "seized and kept");
    assert_eq!(kit::zone_of(&e, dynamo), Zone::Graveyard);
}

/// Who controls the artifact counts, not who owns it: a stolen one is paired
/// with the thief's graveyard and goes to its owner's.
#[test]
fn a_stolen_artifact_is_paired_with_the_thiefs_graveyard() {
    let mut e = kit::game_now(
        SEED,
        &[welder()],
        &[index::SOL_RING],
        &[index::STEAL_ARTIFACT, index::THRAN_DYNAMO],
        &[index::BASALT_MONOLITH],
    );
    let dynamo = kit::into_graveyard(&mut e, P0, index::THRAN_DYNAMO);
    kit::into_graveyard(&mut e, P1, index::BASALT_MONOLITH);
    let ring = kit::obj(&e, P1, index::SOL_RING);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, index::STEAL_ARTIFACT, &[ring], &[]);
    activate(&mut e, P0, welder(), 0);
    kit::aim(&mut e, &[ring], &[]);
    assert_eq!(asked(&e), [dynamo]);
    kit::aim(&mut e, &[dynamo], &[]);
    kit::settle(&mut e);
    assert_eq!(in_graveyard(&e, P1, index::SOL_RING), Some(ring));
    assert_eq!(kit::obj(&e, P0, index::THRAN_DYNAMO), dynamo);
}

/// "Simultaneously": neither artifact sees the other. The Justiciar that is
/// sacrificed has gone as the Trawler enters, and the Trawler wasn't there yet
/// as the Justiciar went, so it returns nothing. The Disciple, who was there,
/// sees the sacrifice.
#[test]
fn the_two_artifacts_do_not_see_each_other() {
    let mut e = kit::game_now(
        SEED,
        &[
            welder(),
            index::MANDIBLE_JUSTICIAR,
            index::DISCIPLE_OF_THE_VAULT,
        ],
        &[],
        &[index::SCRAP_TRAWLER, index::MOX_SAPPHIRE],
        &[],
    );
    let trawler = kit::into_graveyard(&mut e, P0, index::SCRAP_TRAWLER);
    let mox = kit::into_graveyard(&mut e, P0, index::MOX_SAPPHIRE);
    let justiciar = kit::obj(&e, P0, index::MANDIBLE_JUSTICIAR);
    weld(&mut e, justiciar, trawler);
    kit::pass_once(&mut e);
    kit::pass_once(&mut e);
    // The Disciple's trigger is the only one: it asks for an opponent.
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        panic!("the Disciple triggers, got {:?}", e.pending());
    };
    assert_eq!(player_options, [P1]);
    kit::aim(&mut e, &[], &[P1]);
    assert_eq!(e.state().zones.list(ZoneLocation::Stack).len(), 1);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(kit::life(&e, P1), 19);
    assert_eq!(kit::zone_of(&e, trawler), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, justiciar), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, mox), Zone::Graveyard);
}

/// What the card decides as it enters is decided while the artifact is still
/// there (CR 614.12a): Sculpting Steel may copy the one that is sacrificed.
#[test]
fn a_returned_copy_may_copy_the_sacrificed_artifact() {
    let mut e = kit::game_now(
        SEED,
        &[welder(), index::THRAN_DYNAMO],
        &[],
        &[index::SCULPTING_STEEL],
        &[],
    );
    let steel = kit::into_graveyard(&mut e, P0, index::SCULPTING_STEEL);
    let dynamo = kit::obj(&e, P0, index::THRAN_DYNAMO);
    weld(&mut e, dynamo, steel);
    kit::resolve_with(&mut e, &[dynamo]);
    assert_eq!(kit::zone_of(&e, dynamo), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, steel), Zone::Battlefield);
    assert_eq!(
        e.state().object(steel).unwrap().characteristics().name,
        e.state().object(dynamo).unwrap().characteristics().name,
        "a copy of the Dynamo that has gone"
    );
}

/// "Permanents enter tapped" still applies as the Orb itself is sacrificed.
#[test]
fn a_sacrificed_orb_still_has_the_card_enter_tapped() {
    let mut e = kit::game_now(
        SEED,
        &[welder(), index::ORB_OF_DREAMS],
        &[],
        &[index::SOL_RING],
        &[],
    );
    let ring = kit::into_graveyard(&mut e, P0, index::SOL_RING);
    let orb = kit::obj(&e, P0, index::ORB_OF_DREAMS);
    weld(&mut e, orb, ring);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, orb), Zone::Graveyard);
    assert!(kit::tapped(&e, ring));
}

/// The artifact can't be sacrificed to an opponent's ability under Sigarda.
/// Both targets are legal, so the other half still happens (CR 101.3).
#[test]
fn an_artifact_that_cannot_be_sacrificed_does_not_hold_the_card_back() {
    let mut e = kit::game_now(
        SEED,
        &[welder()],
        &[index::SOL_RING, index::SIGARDA_HOST_OF_HERONS],
        &[],
        &[index::THRAN_DYNAMO],
    );
    let dynamo = kit::into_graveyard(&mut e, P1, index::THRAN_DYNAMO);
    let ring = kit::obj(&e, P1, index::SOL_RING);
    weld(&mut e, ring, dynamo);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ring), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, dynamo), Zone::Battlefield);
}

/// The card can't enter under Grafdigger's Cage. The sacrifice still happens,
/// even if it is the Cage that goes.
#[test]
fn a_card_that_cannot_enter_does_not_save_the_artifact() {
    for card in [index::SOL_RING, index::GRAFDIGGER_S_CAGE] {
        let mut e = kit::game_now(
            SEED,
            &[welder(), index::SOL_RING, index::GRAFDIGGER_S_CAGE],
            &[],
            &[index::ORNITHOPTER],
            &[],
        );
        let thopter = kit::into_graveyard(&mut e, P0, index::ORNITHOPTER);
        let gone = kit::obj(&e, P0, card);
        weld(&mut e, gone, thopter);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, gone), Zone::Graveyard);
        assert_eq!(kit::zone_of(&e, thopter), Zone::Graveyard);
        let thopter = e.state().object(thopter).unwrap();
        assert_eq!(thopter.kind, baylee_engine::object::ObjectKind::Card);
    }
}

/// Mox Diamond is put into the graveyard instead if no land is discarded. That
/// is how it enters, or doesn't; the sacrifice happens either way.
#[test]
fn a_card_that_turns_out_not_to_enter_does_not_save_the_artifact_either() {
    for discards in [true, false] {
        let mut e = kit::game_now(
            SEED,
            &[welder(), index::SOL_RING],
            &[],
            &[index::MOX_DIAMOND, index::FOREST],
            &[],
        );
        let diamond = kit::into_graveyard(&mut e, P0, index::MOX_DIAMOND);
        let land = in_hand(&e, P0, index::FOREST).unwrap();
        let ring = kit::obj(&e, P0, index::SOL_RING);
        weld(&mut e, ring, diamond);
        kit::pass_once(&mut e);
        kit::pass_once(&mut e);
        assert_eq!(kit::zone_of(&e, ring), Zone::Battlefield, "not yet");
        kit::drive(
            &mut e,
            if discards {
                std::slice::from_ref(&land)
            } else {
                &[]
            },
            discards,
            0,
        );
        let (place, hand) = if discards {
            (Zone::Battlefield, Zone::Graveyard)
        } else {
            (Zone::Graveyard, Zone::Hand)
        };
        assert_eq!(kit::zone_of(&e, diamond), place);
        assert_eq!(kit::zone_of(&e, land), hand);
        assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    }
}

/// An artifact can be sacrificed once: Caprichrome, returned for the Ring,
/// devours only what else there is.
#[test]
fn the_returned_card_cannot_devour_the_artifact_it_replaces() {
    let mut e = kit::game_now(
        SEED,
        &[welder(), index::SOL_RING, index::MOX_SAPPHIRE],
        &[],
        &[index::CAPRICHROME],
        &[],
    );
    let goat = kit::into_graveyard(&mut e, P0, index::CAPRICHROME);
    let ring = kit::obj(&e, P0, index::SOL_RING);
    let mox = kit::obj(&e, P0, index::MOX_SAPPHIRE);
    weld(&mut e, ring, goat);
    kit::pass_once(&mut e);
    kit::pass_once(&mut e);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("it may devour, got {:?}", e.pending());
    };
    assert_eq!(options, [mox]);
    kit::choose(&mut e, &[mox]);
    for gone in [ring, mox] {
        assert_eq!(kit::zone_of(&e, gone), Zone::Graveyard);
    }
    assert_eq!(counters_on(&e, goat, CounterKind::P1P1), 1);
}

/// A copy of the ability may get new targets, and its second one follows the
/// player its first one names now.
#[test]
fn a_copy_may_weld_for_another_player() {
    let mut e = kit::game_now(
        SEED,
        &[welder(), index::SOL_RING, index::RINGS_OF_BRIGHTHEARTH],
        &[index::MOX_SAPPHIRE],
        &[index::THRAN_DYNAMO],
        &[index::BASALT_MONOLITH],
    );
    let dynamo = kit::into_graveyard(&mut e, P0, index::THRAN_DYNAMO);
    let monolith = kit::into_graveyard(&mut e, P1, index::BASALT_MONOLITH);
    let ring = kit::obj(&e, P0, index::SOL_RING);
    let mox = kit::obj(&e, P1, index::MOX_SAPPHIRE);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    weld(&mut e, ring, dynamo);
    kit::resolve_with(&mut e, &[mox, monolith]);
    for (gone, back) in [(ring, dynamo), (mox, monolith)] {
        assert_eq!(kit::zone_of(&e, gone), Zone::Graveyard);
        assert_eq!(kit::zone_of(&e, back), Zone::Battlefield);
    }
}
