//! CR 903.9b where a cost returns a commander to its owner's hand: an
//! activated ability's cost (Wirewood Symbiote's "Return an Elf you
//! control"), ninjutsu's unblocked attacker, a spell's additional cost
//! (Arctic Merfolk's kicker) and an attack's (Floodtide Serpent). A cost is
//! paid outside a resolution, so the activation, the cast or the attack
//! asks the owner before anything is paid
//! (`GameState::commander_to_ask_home`); from rules revision 1 only, and
//! below it the commander went to the hand unasked.

use super::*;
use crate::choice::{ChoicePrompt, YesNoPrompt};
use crate::event::Cause;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_core::generated::index::{
    ARCTIC_MERFOLK, COURSER_OF_KRUPHIX, FLOODTIDE_SERPENT, LLANOWAR_ELVES, NINJA_OF_THE_DEEP_HOURS,
    WIREWOOD_SYMBIOTE,
};
use baylee_core::preset::RULES_REVISION;

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

/// The answers each test plays: revision 0 (no question), and yes and no at
/// the current revision.
const CASES: [(u16, Option<bool>); 3] = [
    (0, None),
    (RULES_REVISION, Some(true)),
    (RULES_REVISION, Some(false)),
];

fn asks(engine: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(engine.pending(), Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::CommanderReplace { card: found, to_library: false },
        ..
    } if *found == card)
}

/// The commander put onto the battlefield under its owner, as if cast.
fn onto_the_battlefield(engine: &mut Engine<RegistryLookup>, card: ObjectId) {
    if let Some(object) = engine.state.object_mut(card) {
        object.kind = crate::object::ObjectKind::Permanent;
        object.set_controller(ME);
    }
    engine
        .state
        .move_object(
            card,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    engine.refresh_offer();
}

/// The commander's zone once its owner answered, or once nobody was asked.
fn answered(engine: &mut Engine<RegistryLookup>, card: ObjectId, answer: Option<bool>) {
    match answer {
        None => {
            assert!(!asks(engine, card), "nothing is asked below revision 1");
            assert_eq!(zone_of(engine, card), Zone::Hand);
        }
        Some(yes) => {
            assert!(asks(engine, card), "got {:?}", engine.pending());
            assert_eq!(
                zone_of(engine, card),
                Zone::Battlefield,
                "nothing is paid before the answer"
            );
            engine.apply(ME, PlayerAction::YesNo(yes)).unwrap();
            assert_eq!(
                zone_of(engine, card),
                if yes { Zone::Command } else { Zone::Hand }
            );
        }
    }
    assert!(
        engine.state.commander_redirect.is_empty(),
        "the payment spent the answer"
    );
}

/// Wirewood Symbiote returns an Elf it is told to: the commander, here.
#[test]
fn a_commander_an_ability_cost_returns_may_go_to_the_command_zone() {
    for (revision, answer) in CASES {
        let mut engine = Duel::new(7101, forest())
            .commander(0, &[LLANOWAR_ELVES])
            .battlefield(0, &[WIREWOOD_SYMBIOTE])
            .start();
        engine.state.rules_revision = revision;
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, ME);
        let card = commander_of(&engine, ME);
        onto_the_battlefield(&mut engine, card);
        let symbiote = on_battlefield(&engine, ME, WIREWOOD_SYMBIOTE).unwrap();

        engine
            .apply(
                ME,
                PlayerAction::ActivateAbility {
                    source: symbiote,
                    ability_index: 0,
                },
            )
            .unwrap();
        engine
            .apply(
                ME,
                PlayerAction::ChooseTargets {
                    objects: vec![symbiote],
                    players: vec![],
                },
            )
            .unwrap();
        assert!(matches!(
            engine.pending(),
            Pending::ChooseCards { prompt: ChoicePrompt::CostReturn, options, .. }
                if options.contains(&card)
        ));
        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![card],
                },
            )
            .unwrap();
        answered(&mut engine, card, answer);
        pass_until(&mut engine, |e| at_rest(e, ME));
    }
}

/// Ninjutsu returns the unblocked commander and puts the ninja in its place.
#[test]
fn a_commander_ninjutsu_returns_may_go_to_the_command_zone() {
    for (revision, answer) in CASES {
        let mut engine = Duel::new(7102, forest())
            .commander(0, &[katara()])
            .hand(0, &[NINJA_OF_THE_DEEP_HOURS])
            .life(1, 40)
            .start();
        engine.state.rules_revision = revision;
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, ME);
        let card = commander_of(&engine, ME);
        onto_the_battlefield(&mut engine, card);
        let ninja = in_hand(&engine, ME, NINJA_OF_THE_DEEP_HOURS);

        // Summoning sick this turn: the attack is next turn's.
        run_along(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { player: ME, attackers, .. }
                if attackers.contains(&card))
        });
        engine
            .apply(
                ME,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(card, baylee_core::ids::Defender::Player(THEM))],
                },
            )
            .unwrap();
        run_along(&mut engine, |e| {
            e.state().turn.step == crate::turn::Step::DeclareBlockers
                && matches!(e.pending(), Pending::Priority { player: ME, .. })
        });
        engine.state.players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Blue, 2);
        engine.refresh_offer();
        engine
            .apply(
                ME,
                PlayerAction::ActivateAbility {
                    source: ninja,
                    ability_index: 0,
                },
            )
            .unwrap();
        assert!(matches!(
            engine.pending(),
            Pending::ChooseCards { prompt: ChoicePrompt::CostReturn, options, .. }
                if options.contains(&card)
        ));
        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![card],
                },
            )
            .unwrap();
        answered(&mut engine, card, answer);
    }
}

/// Arctic Merfolk's kicker returns a creature its caster controls: the
/// commander, here.
#[test]
fn a_commander_a_spells_kicker_returns_may_go_to_the_command_zone() {
    for (revision, answer) in CASES {
        let mut engine = Duel::new(7103, forest())
            .commander(0, &[katara()])
            .hand(0, &[ARCTIC_MERFOLK])
            .start();
        engine.state.rules_revision = revision;
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, ME);
        let card = commander_of(&engine, ME);
        onto_the_battlefield(&mut engine, card);
        engine.state.players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Blue, 2);
        engine.refresh_offer();
        let merfolk = in_hand(&engine, ME, ARCTIC_MERFOLK);
        engine
            .apply(ME, PlayerAction::CastSpell { card: merfolk })
            .unwrap();
        for _ in 0..10 {
            match engine.pending().clone() {
                Pending::YesNo {
                    prompt: YesNoPrompt::Kicker,
                    ..
                } => engine.apply(ME, PlayerAction::YesNo(true)).unwrap(),
                Pending::ChooseCastMode { options, .. } => {
                    let kicked = options
                        .iter()
                        .position(|o| o.kind == crate::choice::CastModeKind::Kicked)
                        .expect("a kicked mode");
                    engine.apply(ME, PlayerAction::ChooseMode(kicked)).unwrap();
                }
                Pending::ChooseCards {
                    prompt: ChoicePrompt::CostReturn,
                    options,
                    ..
                } => {
                    assert!(options.contains(&card));
                    engine
                        .apply(
                            ME,
                            PlayerAction::ChooseObjects {
                                objects: vec![card],
                            },
                        )
                        .unwrap();
                    break;
                }
                other => panic!("unexpected while kicking: {other:?}"),
            }
        }
        answered(&mut engine, card, answer);
        assert_eq!(zone_of(&engine, merfolk), Zone::Stack);
        pass_until(&mut engine, |e| at_rest(e, ME));
    }
}

/// Floodtide Serpent attacks only if its controller returns an enchantment
/// they control: the commander, an enchantment creature, here. The cost is
/// paid as attackers are declared (CR 508.1h), and its question comes first.
#[test]
fn a_commander_an_attack_cost_returns_may_go_to_the_command_zone() {
    for (revision, answer) in CASES {
        let mut engine = Duel::new(7104, forest())
            .commander(0, &[COURSER_OF_KRUPHIX])
            .battlefield(0, &[FLOODTIDE_SERPENT])
            .start();
        engine.state.rules_revision = revision;
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, ME);
        let card = commander_of(&engine, ME);
        onto_the_battlefield(&mut engine, card);
        let serpent = on_battlefield(&engine, ME, FLOODTIDE_SERPENT).unwrap();

        run_along(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { player: ME, attackers, .. }
                if attackers.contains(&serpent))
        });
        engine
            .apply(
                ME,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(serpent, baylee_core::ids::Defender::Player(THEM))],
                },
            )
            .unwrap();
        assert!(matches!(
            engine.pending(),
            Pending::ChooseCards { prompt: ChoicePrompt::CostReturn, options, .. }
                if options.contains(&card)
        ));
        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![card],
                },
            )
            .unwrap();
        answered(&mut engine, card, answer);
        assert!(
            engine
                .state()
                .combat
                .attackers()
                .iter()
                .any(|a| a.creature == serpent),
            "the serpent attacks"
        );
    }
}
