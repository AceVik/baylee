//! CR 903.9b where a choice has already been made when the commander would
//! move: a tutor that finds it for its owner's hand, and a put-back that
//! chooses it from the hand for the library. From rules revision 1 the owner
//! is asked before anything moves (`resolve::answers::ask_commander_for_selection`);
//! below it the card went where the effect said, unasked.

use super::draw::{float, table_at};
use super::*;
use crate::choice::YesNoPrompt;
use crate::event::Cause;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_core::generated::index::{BRAINSTORM, DEMONIC_TUTOR};
use baylee_core::preset::RULES_REVISION;

const ME: PlayerId = PlayerId::new(0);

fn asks(engine: &Engine<RegistryLookup>, card: ObjectId, to_library: bool) -> bool {
    matches!(engine.pending(), Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::CommanderReplace { card: found, to_library: lib },
        ..
    } if *found == card && *lib == to_library)
}

fn offered(engine: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(engine.pending(), Pending::ChooseCards { player: ME, options, .. }
        if options.contains(&card))
}

/// Demonic Tutor finds the commander tucked into its owner's library: from
/// revision 1 the owner may send it to the command zone instead of the hand;
/// below it, it goes to the hand unasked (`COMPAT(rules_revision 1)`).
#[test]
fn a_commander_a_tutor_finds_may_go_to_the_command_zone() {
    for (revision, answer) in [
        (0, None),
        (RULES_REVISION, Some(true)),
        (RULES_REVISION, Some(false)),
    ] {
        let mut engine = table_at(
            Duel::new(4417, forest()).hand(0, &[DEMONIC_TUTOR]),
            revision,
        );
        let card = commander_of(&engine, ME);
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Library(ME),
                ZonePosition::Bottom,
                Cause::Effect,
            )
            .unwrap();
        float(
            &mut engine,
            &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
        );
        cast_with_floating(&mut engine, ME, DEMONIC_TUTOR);
        pass_until(&mut engine, |e| offered(e, card));
        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![card],
                },
            )
            .unwrap();
        match answer {
            None => assert_eq!(zone_of(&engine, card), Zone::Hand),
            Some(yes) => {
                assert!(asks(&engine, card, false), "revision {revision}");
                assert_eq!(zone_of(&engine, card), Zone::Library);
                engine.apply(ME, PlayerAction::YesNo(yes)).unwrap();
                assert_eq!(
                    zone_of(&engine, card),
                    if yes { Zone::Command } else { Zone::Hand }
                );
            }
        }
        pass_until(&mut engine, |e| at_rest(e, ME));
    }
}

/// Brainstorm puts the commander back from its owner's hand: from revision
/// 1 the owner may send it to the command zone instead of the library, and
/// the other card chosen still goes on top; below it, it goes on top
/// unasked (`COMPAT(rules_revision 1)`).
#[test]
fn a_commander_put_back_from_the_hand_may_go_to_the_command_zone() {
    for (revision, answer) in [
        (0, None),
        (RULES_REVISION, Some(true)),
        (RULES_REVISION, Some(false)),
    ] {
        let mut engine = table_at(
            Duel::new(4418, forest()).hand(0, &[BRAINSTORM, forest()]),
            revision,
        );
        let card = commander_of(&engine, ME);
        let land = in_hand(&engine, ME, forest());
        engine
            .state
            .move_object(
                card,
                ZoneLocation::Hand(ME),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        float(&mut engine, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut engine, ME, BRAINSTORM);
        pass_until(&mut engine, |e| offered(e, card) && offered(e, land));
        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![land, card],
                },
            )
            .unwrap();
        if revision >= 9 {
            engine
                .apply(
                    ME,
                    PlayerAction::Arrange {
                        piles: vec![vec![card, land]],
                    },
                )
                .unwrap();
        }
        let on_top = |e: &Engine<RegistryLookup>| {
            e.state
                .zones
                .list(ZoneLocation::Library(ME))
                .last()
                .copied()
        };
        match answer {
            None => {
                assert_eq!(zone_of(&engine, card), Zone::Library);
                assert_eq!(on_top(&engine), Some(card));
            }
            Some(yes) => {
                assert!(asks(&engine, card, true), "revision {revision}");
                assert_eq!(zone_of(&engine, card), Zone::Hand);
                assert_eq!(zone_of(&engine, land), Zone::Hand, "nothing moved yet");
                engine.apply(ME, PlayerAction::YesNo(yes)).unwrap();
                assert_eq!(zone_of(&engine, land), Zone::Library);
                if yes {
                    assert_eq!(zone_of(&engine, card), Zone::Command);
                    assert_eq!(on_top(&engine), Some(land));
                } else {
                    assert_eq!(on_top(&engine), Some(card));
                }
            }
        }
        pass_until(&mut engine, |e| at_rest(e, ME));
    }
}
