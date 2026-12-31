//! Miracle from rules revision 1 (CR 702.94a, b): the first card a player
//! draws in a turn is revealed as it is drawn, before the next card is, and
//! its reveal puts a trigger on the stack, which can be responded to and
//! which asks the cast as it resolves. Report 01a2357a: below the revision
//! an opponent's Metamorphosis Fanatic, drawn by a Timetwister, was cast for
//! its miracle cost several spells later, when the stack was first empty.
//!
//! The tests of the parent module play revision 0, which every record from
//! before the fix holds; these play the same cards at revision 1. Ported
//! from Codex's `codex/paper-miracle-reveal` (04.12.2026).

use super::*;
use baylee_core::generated::index::{ISLAND, METAMORPHOSIS_FANATIC, SWAMP, TIMETWISTER};
use baylee_core::preset::RULES_REVISION;

/// The parent's table (every library 60 Temporal Mastery) at rules
/// revision 1.
fn preset(seed: u64, hand0: Vec<CardIndex>, bf0: Vec<CardIndex>) -> GamePreset {
    let mut preset = super::preset(seed, hand0, bf0);
    preset.house_rules.rules_revision = RULES_REVISION;
    preset
}

fn revision(revision: u16) -> HouseRules {
    HouseRules {
        rules_revision: revision,
        ..HouseRules::default()
    }
}

/// A miracle "yes" the payment cannot follow is a "no": taken, the cast
/// reversed, and the engine just as a "no" leaves it.
///
/// Answering is part of casting, and a cast that cannot be completed is
/// illegal and reversed (CR 601.2, CR 734.1); the offer was the miracle's one
/// chance (CR 702.94a). The answer used to spend the offer before the cast
/// was tried and then refuse it, which no record could replay (r001 games
/// 1581, 3288, 3554); then it was refused with the offer left standing,
/// which a driver proposing "yes" again met as a question with no answer.
///
/// Nobody here has a land, so `{1}{U}` cannot be paid. Two engines from one
/// seed, one told yes and one told no, must come out the same in every
/// field.
#[test]
fn an_unpayable_miracle_yes_is_a_no() {
    let answered = |yes: bool| {
        let mut engine = Engine::new(&preset(11, vec![], vec![]), RegistryLookup).unwrap();
        keep_mulligans(&mut engine);
        for _ in 0..200 {
            match engine.pending().clone() {
                Pending::YesNo {
                    player,
                    prompt: crate::choice::YesNoPrompt::RevealForMiracle { .. },
                    ..
                } => {
                    engine.apply(player, PlayerAction::YesNo(true)).unwrap();
                }
                Pending::YesNo {
                    player,
                    prompt: crate::choice::YesNoPrompt::Miracle { card },
                    ..
                } => {
                    engine
                        .apply(player, PlayerAction::YesNo(yes))
                        .expect("an offered answer is taken");
                    assert!(
                        engine
                            .state()
                            .zones
                            .list(crate::zone::ZoneLocation::Hand(player))
                            .contains(&card),
                        "the miracle stays in hand (yes: {yes})"
                    );
                    return engine;
                }
                Pending::Priority { player, .. } => {
                    engine.apply(player, PlayerAction::PassPriority).unwrap();
                }
                Pending::ChooseAttackers { player, .. } => {
                    engine
                        .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                        .unwrap();
                }
                other => panic!("unexpected pending: {other:?}"),
            }
        }
        panic!("no miracle was offered");
    };
    let (yes, no) = (answered(true), answered(false));
    let differ = yes.fingerprint().differing(&no.fingerprint());
    assert!(
        differ.is_empty(),
        "an unpaid yes differs from a no in {differ:?}"
    );
}

/// Earn the first draw's offer without floating mana before it resolves.
fn draw_miracle(board: Vec<CardIndex>) -> (Engine<RegistryLookup>, ObjectId) {
    let mut engine = Engine::new(&preset(11, vec![], board), RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::Miracle { card },
                ..
            } if player == PlayerId::new(0) => return (engine, card),
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::RevealForMiracle { .. },
                ..
            } => {
                engine
                    .apply(player, PlayerAction::YesNo(player == PlayerId::new(0)))
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected before miracle: {other:?}"),
        }
    }
    panic!("no miracle offer");
}

/// Stop with the revealed card in hand and its actual triggered ability on
/// the stack, before either player has passed priority on that ability.
fn revealed_miracle_trigger(counter: bool) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut setup = preset(11, vec![], vec![]);
    if counter {
        setup.seats[1].starting_hand = Some(vec![entry(card_index(
            "b3b00911-ece7-4484-bc36-f211ce72b6cc",
        ))]);
        setup.seats[1].starting_battlefield = vec![entry(island())];
    }
    let mut engine = Engine::new(&setup, RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    let player = PlayerId::new(0);
    let mut revealed = None;
    for _ in 0..400 {
        if let Some(card) = revealed
            && let Some(trigger) = engine
                .state()
                .zones
                .list(crate::zone::ZoneLocation::Stack)
                .iter()
                .copied()
                .find(|id| {
                    engine.state().object(*id).is_some_and(|object| {
                        object
                            .riders
                            .contains(&crate::object::Rider::MiracleTrigger)
                    })
                })
        {
            assert!(engine.state().hand_card_revealed(card));
            return (engine, card, trigger);
        }
        match engine.pending().clone() {
            Pending::YesNo {
                player: drawer,
                prompt: crate::choice::YesNoPrompt::RevealForMiracle { card },
                ..
            } => {
                if drawer == player {
                    assert!(!engine.state().hand_card_revealed(card));
                    revealed = Some(card);
                }
                engine
                    .apply(drawer, PlayerAction::YesNo(drawer == player))
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected before miracle trigger: {other:?}"),
        }
    }
    panic!("miracle trigger never reached the stack");
}

#[test]
fn revealed_miracle_remains_public_until_its_trigger_finishes() {
    let (mut engine, card, _) = revealed_miracle_trigger(false);
    for _ in 0..20 {
        assert!(engine.state().hand_card_revealed(card));
        match engine.pending().clone() {
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::Miracle { card: offered },
                ..
            } => {
                assert_eq!(offered, card);
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
                assert!(!engine.state().hand_card_revealed(card));
                assert_eq!(engine.state().object(card).unwrap().zone, Zone::Hand);
                return;
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected while resolving miracle: {other:?}"),
        }
    }
    panic!("the trigger did not offer its optional cast");
}

#[test]
fn miracle_trigger_cannot_cast_a_new_hand_incarnation() {
    let (mut engine, card, _) = revealed_miracle_trigger(false);
    let player = PlayerId::new(0);
    let version = engine.state().object(card).unwrap().version;
    let state = &mut engine.state;
    state
        .move_object(
            card,
            crate::zone::ZoneLocation::Exile(player),
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .unwrap();
    state
        .move_object(
            card,
            crate::zone::ZoneLocation::Hand(player),
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .unwrap();
    assert_ne!(engine.state().object(card).unwrap().version, version);
    assert!(!engine.state().hand_card_revealed(card));
    for _ in 0..20 {
        if engine.state().zones.stack_is_empty() {
            return;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("the old trigger must not offer a cast: {other:?}"),
        }
    }
    panic!("the old miracle trigger did not finish");
}

#[test]
fn stifle_counters_the_miracle_trigger_and_ends_the_reveal() {
    let (mut engine, card, trigger) = revealed_miracle_trigger(true);
    let opponent = PlayerId::new(1);
    for _ in 0..10 {
        if matches!(engine.pending(), Pending::Priority { player, .. } if *player == opponent) {
            break;
        }
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!("expected priority over the miracle trigger");
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    let stifle_index = card_index("b3b00911-ece7-4484-bc36-f211ce72b6cc");
    let stifle = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(opponent))
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .and_then(|object| object.card)
                .is_some_and(|printed| printed.index == stifle_index)
        })
        .expect("Stifle is in the opponent's hand");
    engine
        .apply(opponent, PlayerAction::CastSpell { card: stifle })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("Stifle must ask for an ability target");
    };
    assert!(options.contains(&trigger));
    engine
        .apply(
            opponent,
            PlayerAction::ChooseTargets {
                objects: vec![trigger],
                players: vec![],
            },
        )
        .unwrap();
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("Stifle must offer its mana payment");
    };
    engine
        .apply(
            opponent,
            PlayerAction::ActivateManaAbility {
                source: legal.mana_abilities[0],
            },
        )
        .unwrap();
    engine.apply(opponent, PlayerAction::PassPriority).unwrap();
    for _ in 0..20 {
        if engine.state().zones.stack_is_empty() {
            assert!(!engine.state().hand_card_revealed(card));
            assert_eq!(engine.state().object(card).unwrap().zone, Zone::Hand);
            return;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("countered miracle must not offer a cast: {other:?}"),
        }
    }
    panic!("Stifle did not finish");
}

#[test]
fn granted_miracle_stifle_can_target_its_own_resolving_trigger() {
    let player = PlayerId::new(0);
    let stifle = card_index("b3b00911-ece7-4484-bc36-f211ce72b6cc");
    let lorehold = card_index("61a41cf1-60cc-45ba-aa98-493c14e87d9d");
    let mut engine =
        Engine::new(&preset(11, vec![stifle], vec![lorehold]), RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    let card = engine.state().zones.list(ZoneLocation::Hand(player))[0];
    engine
        .state
        .move_object(
            card,
            ZoneLocation::Library(player),
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .unwrap();
    for _ in 0..400 {
        match engine.pending().clone() {
            Pending::YesNo {
                player: drawer,
                prompt: crate::choice::YesNoPrompt::RevealForMiracle { card: drawn },
                ..
            } => {
                engine
                    .apply(
                        drawer,
                        PlayerAction::YesNo(drawer == player && drawn == card),
                    )
                    .unwrap();
            }
            Pending::YesNo {
                player: caster,
                prompt: crate::choice::YesNoPrompt::Miracle { card: drawn },
                ..
            } if drawn == card => {
                let trigger = engine
                    .state()
                    .zones
                    .list(ZoneLocation::Stack)
                    .last()
                    .copied()
                    .unwrap();
                assert!(
                    engine
                        .state()
                        .object(trigger)
                        .unwrap()
                        .riders
                        .contains(&crate::object::Rider::MiracleTrigger)
                );
                engine.state.players[usize::from(player.get())]
                    .mana_pool
                    .add(baylee_core::mana::ManaColor::Colorless, 2);
                engine.apply(caster, PlayerAction::YesNo(true)).unwrap();
                let Pending::ChooseTargets { options, .. } = engine.pending() else {
                    panic!(
                        "Stifle needs a target while miracle resolves: {:?}",
                        engine.pending()
                    );
                };
                assert!(
                    options.contains(&trigger),
                    "the resolving trigger is still on the stack"
                );
                return;
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected before Stifle miracle: {other:?}"),
        }
    }
    panic!("granted Stifle was never offered");
}

#[test]
fn miracle_uses_mana_made_after_accepting_and_survives_a_color_question() {
    let petal = card_index("32e5339e-9e4f-46f8-b305-f9d6d3ba8bb5");
    let (mut engine, card) = draw_miracle(vec![island(), petal]);
    let player = PlayerId::new(0);
    let debt = Some((
        player,
        baylee_core::mana::ManaPayment::Fixed("{1}{U}".parse().unwrap()),
    ));
    assert_eq!(engine.state.players[0].mana_pool.total(), 0);
    engine.apply(player, PlayerAction::YesNo(true)).unwrap();
    assert_eq!(engine.payment_window(), debt);
    assert_eq!(engine.announced_cast(player), Some(card));
    assert_eq!(
        engine.announced_spell_context(player),
        Some((card, Some(0)))
    );
    assert_eq!(engine.announced_spell_context(PlayerId::new(1)), None);
    assert_eq!(engine.announced_cast(PlayerId::new(1)), None);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("mana window")
    };
    assert!(legal.castable.is_empty() && legal.lands.is_empty());
    assert!(engine.cast_wizard.is_none());
    engine
        .apply(
            player,
            PlayerAction::ActivateManaAbility {
                source: legal.mana_abilities[0],
            },
        )
        .unwrap();
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("mana window after tap")
    };
    let (source, ability_index) = legal
        .abilities
        .iter()
        .copied()
        .find(|(id, _)| engine.state.object(*id).unwrap().card.unwrap().index == petal)
        .expect("Lotus Petal is still offered");
    engine
        .apply(
            player,
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        )
        .unwrap();
    assert!(matches!(engine.pending(), Pending::ChooseColor { .. }));
    assert_eq!(engine.cancellable_cast(player), None);
    assert!(engine.apply(player, PlayerAction::CancelCast).is_err());
    assert_eq!(engine.payment_window(), debt);
    assert_eq!(engine.announced_cast(player), Some(card));
    assert_eq!(
        engine.announced_spell_context(player),
        Some((card, Some(0)))
    );
    assert_eq!(engine.announced_spell_context(PlayerId::new(1)), None);
    assert_eq!(engine.announced_cast(PlayerId::new(1)), None);
    engine
        .apply(
            player,
            PlayerAction::ChooseColor(baylee_core::mana::ManaColor::Blue),
        )
        .unwrap();
    assert_eq!(engine.state.players[0].mana_pool.total(), 2);
    engine.apply(player, PlayerAction::PassPriority).unwrap();
    assert_eq!(engine.payment_window(), None);
    assert_eq!(engine.announced_cast(player), None);
    assert_eq!(engine.announced_spell_context(player), None);
    assert_eq!(engine.state.object(card).unwrap().zone, Zone::Stack);
    assert_eq!(engine.state.players[0].mana_pool.total(), 0);
    for _ in 0..10 {
        if !engine.state.extra_turns.is_empty() {
            break;
        }
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!("spell priority")
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    assert!(!engine.state.extra_turns.is_empty());
    assert_eq!(engine.state.object(card).unwrap().zone, Zone::Exile);
}

/// A short payment casts nothing, and what was made for it is given back
/// (CR 734.1): the Island tapped in the window untaps and its mana leaves
/// the pool. It used to float until the step ended, the Island tapped.
#[test]
fn a_short_miracle_payment_keeps_the_card_and_does_not_repeat_the_offer() {
    for make_mana in [false, true] {
        let (mut engine, card) = draw_miracle(vec![island()]);
        let player = PlayerId::new(0);
        engine.apply(player, PlayerAction::YesNo(true)).unwrap();
        let Pending::Priority { legal, .. } = engine.pending().clone() else {
            panic!("mana window")
        };
        let land = legal.mana_abilities[0];
        if make_mana {
            engine
                .apply(player, PlayerAction::ActivateManaAbility { source: land })
                .unwrap();
            assert_eq!(engine.state.players[0].mana_pool.total(), 1);
        }
        engine.apply(player, PlayerAction::PassPriority).unwrap();
        assert_eq!(engine.payment_window(), None);
        assert_eq!(engine.state.object(card).unwrap().zone, Zone::Hand);
        assert_eq!(engine.state.players[0].mana_pool.total(), 0);
        assert!(
            !engine
                .state
                .object(land)
                .unwrap()
                .status
                .contains(crate::object::Status::TAPPED),
            "the Island is untapped"
        );
        assert!(matches!(engine.pending(), Pending::Priority { .. }));
        assert!(engine.state.extra_turns.is_empty());
    }
}

/// Manabarbs: "Whenever a player taps a land for mana, this enchantment
/// deals 1 damage to that player." The Island tapped in the window triggers
/// it, and the trigger waits in the queue, because nobody gets priority in a
/// payment window. A window closed short reverses the tap, and no ability
/// triggers from an action that is undone (CR 734.1): nothing goes on the
/// stack and no damage is dealt. The control half pays in full, and the
/// same tap's trigger reaches the stack.
#[test]
fn a_short_miracle_payment_drops_what_its_taps_triggered() {
    let manabarbs = card_index("0f1afedd-c60f-454f-b84a-c8117aec0128");
    for pay in [false, true] {
        let board = if pay {
            vec![island(), island(), manabarbs]
        } else {
            vec![island(), manabarbs]
        };
        let (mut engine, card) = draw_miracle(board);
        let player = PlayerId::new(0);
        let miracle_trigger = *engine.state.zones.list(ZoneLocation::Stack).last().unwrap();
        assert!(
            engine
                .state
                .object(miracle_trigger)
                .unwrap()
                .riders
                .contains(&crate::object::Rider::MiracleTrigger)
        );
        engine.apply(player, PlayerAction::YesNo(true)).unwrap();
        let Pending::Priority { legal, .. } = engine.pending().clone() else {
            panic!("mana window")
        };
        let islands = legal.mana_abilities.clone();
        for &source in &islands {
            engine
                .apply(player, PlayerAction::ActivateManaAbility { source })
                .unwrap();
        }
        assert_eq!(
            engine.state.zones.list(ZoneLocation::Stack).as_slice(),
            &[miracle_trigger],
            "Manabarbs triggers wait while the miracle cast is being paid for"
        );
        engine.apply(player, PlayerAction::PassPriority).unwrap();
        let stack = engine.state.zones.list(ZoneLocation::Stack);
        assert!(
            !stack.contains(&miracle_trigger),
            "the miracle trigger has finished"
        );
        let barbs_on_stack = stack
            .iter()
            .filter(|id| engine.state.object(**id).is_some_and(|o| o.card.is_none()))
            .count();
        if pay {
            assert_eq!(engine.state.object(card).unwrap().zone, Zone::Stack);
            assert_eq!(barbs_on_stack, 2, "each Island's tap triggered it");
        } else {
            assert_eq!(engine.state.object(card).unwrap().zone, Zone::Hand);
            assert_eq!(barbs_on_stack, 0, "the undone tap triggered nothing");
            assert!(engine.trigger_queue.is_empty());
            assert_eq!(engine.state.players[0].life, 20);
        }
    }
}

/// A window in which a mana ability did more than tap and add is left as
/// it stands: Lotus Petal was sacrificed for its mana and cannot come back
/// as the object it was (CR 400.7), and CR 734.1 lets the player reverse
/// their mana abilities without making them. Its mana floats, as every
/// short payment's did before the reversal.
#[test]
fn a_short_miracle_payment_after_a_sacrifice_gives_nothing_back() {
    let petal = card_index("32e5339e-9e4f-46f8-b305-f9d6d3ba8bb5");
    let (mut engine, card) = draw_miracle(vec![petal]);
    let player = PlayerId::new(0);
    engine.apply(player, PlayerAction::YesNo(true)).unwrap();
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("mana window")
    };
    let (source, ability_index) = legal
        .abilities
        .iter()
        .copied()
        .find(|(id, _)| engine.state.object(*id).unwrap().card.unwrap().index == petal)
        .expect("Lotus Petal is offered");
    engine
        .apply(
            player,
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        )
        .unwrap();
    engine
        .apply(
            player,
            PlayerAction::ChooseColor(baylee_core::mana::ManaColor::Blue),
        )
        .unwrap();
    assert_eq!(engine.state.players[0].mana_pool.total(), 1);

    engine.apply(player, PlayerAction::PassPriority).unwrap();
    assert_eq!(engine.payment_window(), None);
    assert_eq!(engine.state.object(card).unwrap().zone, Zone::Hand);
    assert_eq!(
        engine.state.object(source).unwrap().zone,
        Zone::Graveyard,
        "the Petal stays sacrificed"
    );
    assert_eq!(
        engine.state.players[0].mana_pool.total(),
        1,
        "and its mana stays in the pool"
    );
}

#[test]
fn miracle_payment_answers_are_part_of_the_replay_snapshot() {
    let (mut engine, _) = draw_miracle(vec![island()]);
    engine
        .apply(PlayerId::new(0), PlayerAction::YesNo(true))
        .unwrap();
    let before = engine.snapshot_hash();
    let Some(PaymentWindow {
        suspended: PaymentContinuation::Miracle { wizard, .. },
        ..
    }) = &mut engine.mana_window
    else {
        panic!("miracle continuation")
    };
    // No board field changes: the held answers themselves must be compared.
    wizard.chosen_player = Some(PlayerId::new(1));
    assert_ne!(before, engine.snapshot_hash());
}

/// The opening hand is drawn before the first turn (CR 103.5), so none of
/// its cards is the first card drawn "this turn" (CR 702.94a): an opening
/// hand of Temporal Mastery was offered a miracle cast in the first upkeep.
/// The first draw of a turn still is (the draw step's, past turn 1).
#[test]
fn an_opening_hand_card_is_not_a_miracle() {
    let mut preset = preset(5, vec![], vec![island()]);
    preset.seats[0].starting_hand = None;
    preset.house_rules.starting_player = Some(0);
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    assert!(engine.state().miracle_draws.is_empty());
    assert!(engine.state().pending_miracle.is_empty());
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    assert_eq!(
        engine
            .state()
            .zones
            .list(crate::zone::ZoneLocation::Hand(p0))
            .len(),
        7,
        "the opening hand was drawn"
    );
    let mut offered_on = Vec::new();
    for _ in 0..400 {
        if engine.state().turn.number > 3 {
            break;
        }
        match engine.pending().clone() {
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::RevealForMiracle { .. },
                ..
            } => {
                offered_on.push(engine.state().turn.number);
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(
                        player,
                        PlayerAction::DeclareAttackers {
                            attackers: Vec::new(),
                        },
                    )
                    .unwrap();
            }
            Pending::DiscardChoice { player, count } => {
                let hand = engine
                    .state()
                    .zones
                    .list(crate::zone::ZoneLocation::Hand(player))
                    .clone();
                let objects = hand[..usize::from(count)].to_vec();
                engine
                    .apply(player, PlayerAction::ChooseObjects { objects })
                    .unwrap();
            }
            other => panic!("unexpected question {other:?}"),
        }
    }
    assert!(
        !offered_on.contains(&1),
        "an opening-hand card was offered as a miracle on turn 1: {offered_on:?}"
    );
    assert!(
        offered_on.contains(&2) && offered_on.contains(&3),
        "each later turn's first draw is still a miracle: {offered_on:?}"
    );
}

/// Teferi, Time Raveler ("Each opponent can cast spells only any time they
/// could cast a sorcery") stops a Miracle cast during the draw step: the
/// miracle trigger is on the stack and it is not a main phase (CR 307.5,
/// 608.2g, 702.94a).
#[test]
fn opponents_teferi_time_raveler_forbids_casting_a_miracle_in_the_draw_step() {
    let teferi = card_index("ae7604bb-4818-45a3-960c-cf3d83f15964");
    let mut setup = preset(5, vec![], vec![island(), island()]);
    setup.seats[0].starting_hand = None;
    setup.seats[1].starting_battlefield = vec![entry(teferi)];
    setup.house_rules.starting_player = Some(0);
    let mut engine = Engine::new(&setup, RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    for _ in 0..400 {
        if engine.state().turn.number > 3 {
            break;
        }
        match engine.pending().clone() {
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::Miracle { .. },
                ..
            } if player == p0 => {
                panic!("seat 0 was offered a miracle under opponent's Teferi, Time Raveler");
            }
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::RevealForMiracle { .. },
                ..
            } => {
                engine
                    .apply(player, PlayerAction::YesNo(player == p0))
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(
                        player,
                        PlayerAction::DeclareAttackers {
                            attackers: Vec::new(),
                        },
                    )
                    .unwrap();
            }
            Pending::DiscardChoice { player, count } => {
                let hand = engine
                    .state()
                    .zones
                    .list(crate::zone::ZoneLocation::Hand(player))
                    .clone();
                let objects = hand[..usize::from(count)].to_vec();
                engine
                    .apply(player, PlayerAction::ChooseObjects { objects })
                    .unwrap();
            }
            other => panic!("unexpected question {other:?}"),
        }
    }
    assert!(engine.state().turn.number > 3);
}

// ---- the report: a draw in another player's turn (01a2357a) ----------

type Game = Engine<crate::engine::testkit::RegistryLookup>;

/// Answers what nobody in these games wants: passes, declares nobody, and
/// says no to every yes-or-no question, every miracle among them.
fn decline(engine: &mut Game) {
    match engine.pending().clone() {
        Pending::Priority { player, .. } => {
            engine.apply(player, PlayerAction::PassPriority).unwrap();
        }
        Pending::ChooseAttackers { player, .. } => {
            engine
                .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                .unwrap();
        }
        Pending::ChooseBlockers { player, .. } => {
            engine
                .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                .unwrap();
        }
        Pending::YesNo { player, .. } => {
            engine.apply(player, PlayerAction::YesNo(false)).unwrap();
        }
        other => panic!("unexpected question: {other:?}"),
    }
}

fn miracle_question(pending: &Pending) -> Option<(PlayerId, ObjectId)> {
    match *pending {
        Pending::YesNo {
            player,
            prompt:
                crate::choice::YesNoPrompt::Miracle { card }
                | crate::choice::YesNoPrompt::RevealForMiracle { card },
            ..
        } => Some((player, card)),
        _ => None,
    }
}

/// Seat 0 holds Timetwister over three Islands and seat 1 has two Swamps;
/// every library is Metamorphosis Fanatic (miracle {1}{B}). Played, every
/// miracle on the way declined, to seat 0's second turn, precombat main,
/// the stack empty: seat 0 has drawn this turn, seat 1 has not.
fn twister_table(rules_revision: u16) -> Game {
    let mut engine = crate::engine::testkit::Duel::new(23, METAMORPHOSIS_FANATIC)
        .hand(0, &[TIMETWISTER])
        .battlefield(0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(1, &[SWAMP, SWAMP])
        .house_rules(revision(rules_revision))
        .start();
    crate::engine::testkit::keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    for _ in 0..200 {
        let state = engine.state();
        if state.turn.number == 3
            && state.turn.phase == Phase::FirstMain
            && state.zones.stack_is_empty()
            && matches!(engine.pending(), Pending::Priority { player, .. } if *player == p0)
        {
            assert_eq!(engine.state().per_turn.draws[1], 0, "seat 1 has not drawn");
            return engine;
        }
        decline(&mut engine);
    }
    panic!("seat 0's second main phase never came");
}

fn hand_len(engine: &Game, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// The report's game at revision 1: seat 1's first draw of the turn is the
/// first card seat 0's Timetwister makes it draw. Seat 1 is asked whether
/// to reveal it as it is drawn, before its second card is (CR 702.94a);
/// the reveal's trigger goes on the stack once the Timetwister is done, and
/// seat 0 may respond to it; the cast is asked only as that trigger
/// resolves, and once it has left the stack nothing is offered again, also
/// not for the six other Fanatics drawn this turn.
#[test]
fn an_opponents_miracle_drawn_by_timetwister_is_revealed_as_it_is_drawn() {
    let mut engine = twister_table(RULES_REVISION);
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    crate::engine::testkit::cast_from_hand(&mut engine, p0, TIMETWISTER);
    let twister = crate::engine::testkit::on_stack(&engine, TIMETWISTER).expect("cast");
    let mut questions = Vec::new();
    for _ in 0..4 {
        if miracle_question(engine.pending()).is_some() {
            break;
        }
        decline(&mut engine);
    }
    let Some(Pending::YesNo {
        player,
        prompt: crate::choice::YesNoPrompt::RevealForMiracle { card },
        source: None,
    }) = Some(engine.pending().clone())
    else {
        panic!(
            "the reveal is asked as the card is drawn: {:?}",
            engine.pending()
        )
    };
    questions.push(card);
    assert_eq!(player, p1, "the drawing player is asked");
    assert_eq!(
        hand_len(&engine, p1),
        1,
        "asked before the instruction's second card is drawn"
    );
    assert_eq!(
        engine.state().object(twister).map(|o| o.zone),
        Some(Zone::Stack),
        "the Timetwister is still resolving"
    );
    assert!(
        engine.information_pending_for(p0).is_none(),
        "the question is the drawing player's alone"
    );
    assert!(!engine.state().hand_card_revealed(card));
    engine.apply(p1, PlayerAction::YesNo(true)).unwrap();

    // The Timetwister is done: seven cards drawn, the trigger on the
    // stack, the card revealed, and seat 0 holds priority over it.
    let Pending::Priority { player, .. } = engine.pending().clone() else {
        panic!("priority over the trigger: {:?}", engine.pending())
    };
    assert_eq!(player, p0, "the active player may respond to the trigger");
    assert_eq!(hand_len(&engine, p1), 7);
    let stack = engine.state().zones.list(ZoneLocation::Stack).clone();
    let [trigger] = stack.as_slice() else {
        panic!("the miracle trigger alone is on the stack: {stack:?}")
    };
    let trigger_object = engine.state().object(*trigger).expect("on the stack");
    assert!(
        trigger_object
            .riders
            .contains(&crate::object::Rider::MiracleTrigger)
    );
    assert_eq!(trigger_object.controller, p1);
    assert!(
        engine.state().hand_card_revealed(card),
        "revealed (CR 702.94b)"
    );

    // Both pass: the trigger resolves and asks the cast.
    for _ in 0..4 {
        if miracle_question(engine.pending()).is_some() {
            break;
        }
        decline(&mut engine);
    }
    assert!(
        matches!(engine.pending(), Pending::YesNo {
            player,
            prompt: crate::choice::YesNoPrompt::Miracle { card: asked },
            ..
        } if *player == p1 && *asked == card),
        "the trigger asks the cast as it resolves: {:?}",
        engine.pending()
    );
    questions.push(card);
    engine.apply(p1, PlayerAction::YesNo(false)).unwrap();
    assert!(engine.state().zones.stack_is_empty(), "the trigger is done");
    assert!(!engine.state().hand_card_revealed(card), "and its reveal");
    assert_eq!(
        engine.state().object(card).map(|o| o.zone),
        Some(Zone::Hand)
    );

    // Nothing more this turn, though seat 1 holds seven Fanatics.
    while engine.state().turn.number == 3 {
        if let Some((_, asked)) = miracle_question(engine.pending()) {
            questions.push(asked);
        }
        decline(&mut engine);
    }
    assert_eq!(questions, [card, card], "one reveal and one cast, no more");
}

/// The same game at revision 0, as every record before the fix played it:
/// nobody is asked anything while the Timetwister resolves, and seat 1 is
/// offered the reveal and cast at once only when a priority round ends on
/// the empty stack, after seat 0 has passed (`offer_miracle`).
#[test]
fn below_revision_1_the_miracle_is_offered_at_the_next_empty_stack() {
    let mut engine = twister_table(0);
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    crate::engine::testkit::cast_from_hand(&mut engine, p0, TIMETWISTER);
    // Both pass: the Timetwister resolves whole, asking nothing.
    for seat in [p0, p1] {
        assert!(
            matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat),
            "{:?}",
            engine.pending()
        );
        engine.apply(seat, PlayerAction::PassPriority).unwrap();
    }
    assert_eq!(hand_len(&engine, p1), 7, "the Timetwister has resolved");
    assert!(engine.state().zones.stack_is_empty());
    assert!(engine.state().miracle_draws.is_empty());
    let [(drawer, card)] = engine
        .state()
        .pending_miracle
        .iter()
        .copied()
        .collect::<Vec<_>>()[..]
    else {
        panic!(
            "seat 1's first draw waits: {:?}",
            engine.state().pending_miracle
        )
    };
    assert_eq!(drawer, p1);
    assert!(!engine.state().hand_card_revealed(card));
    // Seat 0 holds priority on the empty stack and could cast on; the offer
    // waits for the round to end.
    assert!(
        matches!(engine.pending(), Pending::Priority { player, .. } if *player == p0),
        "{:?}",
        engine.pending()
    );
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    assert!(
        matches!(engine.pending(), Pending::Priority { player, .. } if *player == p1),
        "{:?}",
        engine.pending()
    );
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    assert!(
        matches!(engine.pending(), Pending::YesNo {
            player,
            prompt: crate::choice::YesNoPrompt::Miracle { card: asked },
            ..
        } if *player == p1 && *asked == card),
        "offered once the round ended on the empty stack: {:?}",
        engine.pending()
    );
    engine.apply(p1, PlayerAction::YesNo(false)).unwrap();
    while engine.state().turn.number == 3 {
        assert!(
            miracle_question(engine.pending()).is_none(),
            "{:?}",
            engine.pending()
        );
        decline(&mut engine);
    }
}

/// Brainstorm draws three, and the first is the turn's first draw: it is
/// asked about before the second is drawn, the reveal's trigger waits for
/// the Brainstorm to finish (its put-back included), and the cast it asks
/// is paid in a mana window and resolves (Temporal Mastery's extra turn).
#[test]
#[allow(clippy::too_many_lines)] // scenario script — step-by-step readability
fn a_reveal_inside_a_resolution_triggers_once_the_resolution_is_done() {
    let p0 = PlayerId::new(0);
    let mut table = preset(5, vec![brainstorm()], vec![island(), island(), island()]);
    table.house_rules.starting_player = Some(0);
    let mut engine = Engine::new(&table, RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    // Turn 1, seat 0's, which skips its draw (CR 103.8a): play to its main
    // phase, nothing drawn yet.
    for _ in 0..200 {
        let state = engine.state();
        if state.turn.active == p0
            && state.turn.phase == Phase::FirstMain
            && state.per_turn.draws[0] == 0
            && matches!(engine.pending(), Pending::Priority { player, .. } if *player == p0)
        {
            break;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected question: {other:?}"),
        }
    }
    assert_eq!(engine.state().per_turn.draws[0], 0, "seat 0 has not drawn");
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: legal.mana_abilities[0],
            },
        )
        .unwrap();
    let storm = *engine
        .state()
        .zones
        .list(ZoneLocation::Hand(p0))
        .iter()
        .find(|id| engine.state().object(**id).unwrap().card.unwrap().index == brainstorm())
        .expect("Brainstorm in hand");
    engine
        .apply(p0, PlayerAction::CastSpell { card: storm })
        .unwrap();
    for _ in 0..4 {
        if !matches!(engine.pending(), Pending::Priority { .. }) {
            break;
        }
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            unreachable!()
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    let Pending::YesNo {
        prompt: crate::choice::YesNoPrompt::RevealForMiracle { card },
        ..
    } = engine.pending().clone()
    else {
        panic!("the first card is asked about: {:?}", engine.pending())
    };
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).as_slice(),
        &[card],
        "before the second card is drawn"
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    // The put-back: two cards, not the revealed one.
    let Pending::ChooseCards { options, min, .. } = engine.pending().clone() else {
        panic!("Brainstorm's put-back: {:?}", engine.pending())
    };
    assert!(engine.state().hand_card_revealed(card));
    let triggered = |engine: &Engine<RegistryLookup>| {
        engine
            .state()
            .zones
            .list(ZoneLocation::Stack)
            .iter()
            .any(|id| {
                engine
                    .state()
                    .object(*id)
                    .is_some_and(|o| o.riders.contains(&crate::object::Rider::MiracleTrigger))
            })
    };
    assert!(
        !triggered(&engine),
        "the trigger waits for the Brainstorm to finish"
    );
    let back: Vec<_> = options
        .iter()
        .copied()
        .filter(|id| *id != card)
        .take(usize::from(min))
        .collect();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: back.clone(),
            },
        )
        .unwrap();
    assert!(matches!(engine.pending(), Pending::Arrange { .. }));
    assert!(!triggered(&engine), "the put-back is still in progress");
    engine
        .apply(p0, PlayerAction::Arrange { piles: vec![back] })
        .unwrap();
    let stack = engine.state().zones.list(ZoneLocation::Stack).clone();
    let [trigger] = stack.as_slice() else {
        panic!("the trigger alone is on the stack: {stack:?}")
    };
    assert!(
        engine
            .state()
            .object(*trigger)
            .unwrap()
            .riders
            .contains(&crate::object::Rider::MiracleTrigger)
    );
    for _ in 0..4 {
        if matches!(engine.pending(), Pending::YesNo { .. }) {
            break;
        }
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!("{:?}", engine.pending())
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    assert!(matches!(engine.pending(), Pending::YesNo {
        prompt: crate::choice::YesNoPrompt::Miracle { card: asked },
        ..
    } if *asked == card));
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    // Two Islands pay {1}{U} in the window the cast opens.
    for _ in 0..2 {
        let Pending::Priority { legal, .. } = engine.pending().clone() else {
            panic!("the mana window: {:?}", engine.pending())
        };
        engine
            .apply(
                p0,
                PlayerAction::ActivateManaAbility {
                    source: legal.mana_abilities[0],
                },
            )
            .unwrap();
    }
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    assert_eq!(
        engine.state().object(card).map(|o| o.zone),
        Some(Zone::Stack)
    );
    for _ in 0..10 {
        if !engine.state().extra_turns.is_empty() {
            break;
        }
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!("{:?}", engine.pending())
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    assert!(
        !engine.state().extra_turns.is_empty(),
        "Temporal Mastery resolved"
    );
}

/// A reveal declined leaves the card hidden in hand with no trigger, and
/// the card is never asked about again, not even at an empty stack.
#[test]
fn a_declined_reveal_is_never_asked_again() {
    let mut engine = twister_table(RULES_REVISION);
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    crate::engine::testkit::cast_from_hand(&mut engine, p0, TIMETWISTER);
    for _ in 0..4 {
        if miracle_question(engine.pending()).is_some() {
            break;
        }
        decline(&mut engine);
    }
    let Some((player, card)) = miracle_question(engine.pending()) else {
        panic!("{:?}", engine.pending())
    };
    assert_eq!(player, p1);
    engine.apply(p1, PlayerAction::YesNo(false)).unwrap();
    assert!(engine.state().zones.stack_is_empty(), "no trigger");
    assert!(!engine.state().hand_card_revealed(card));
    while engine.state().turn.number == 3 {
        assert!(
            miracle_question(engine.pending()).is_none(),
            "{:?}",
            engine.pending()
        );
        decline(&mut engine);
    }
}

/// A miracle drawn while a spell is being cast: Lich turns Pristine
/// Talisman's life into a draw inside Mind Stone's payment window. The
/// reveal is asked as the card is drawn, but a yes reveals it, and puts its
/// trigger on the stack, only once the cast is complete (CR 121.8): the
/// trigger then sits above the Mind Stone. Ported from Codex's
/// commander-draw tests without the commander.
#[test]
fn a_reveal_said_yes_to_during_a_cast_waits_for_the_cast() {
    use crate::engine::testkit::{basic_forest, in_hand, on_battlefield, reach_main_phase};
    use baylee_core::generated::index::{LICH, MIND_STONE, PRISTINE_TALISMAN, TEMPORAL_MASTERY};

    let me = PlayerId::new(0);
    for reveal in [false, true] {
        let mut engine = crate::engine::testkit::Duel::new(1218, basic_forest())
            .battlefield(0, &[LICH, PRISTINE_TALISMAN])
            .hand(0, &[MIND_STONE, TEMPORAL_MASTERY])
            .house_rules(revision(RULES_REVISION))
            .start();
        crate::engine::testkit::keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, me);
        assert_eq!(engine.state().per_turn.draws[0], 0, "turn 1 skips the draw");
        let spell = in_hand(&engine, me, MIND_STONE).expect("Mind Stone in hand");
        let miracle = in_hand(&engine, me, TEMPORAL_MASTERY).expect("the miracle in hand");
        let talisman = on_battlefield(&engine, me, PRISTINE_TALISMAN).expect("the Talisman");
        engine
            .state
            .move_object(
                miracle,
                ZoneLocation::Library(me),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        engine.state.players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Colorless, 1);
        engine.refresh_offer();
        let journal_before = engine.state.journal.len();
        let revealed_in_journal = |e: &Game| {
            e.state.journal.entries()[journal_before..]
                .iter()
                .any(|entry| {
                    matches!(&entry.event, GameEvent::Revealed { player, cards }
                        if *player == me && cards.contains(&miracle))
                })
        };
        engine
            .apply(me, PlayerAction::CastSpell { card: spell })
            .unwrap();
        assert!(engine.payment_window().is_some(), "{{2}} is short by one");
        engine
            .apply(
                me,
                PlayerAction::ActivateAbility {
                    source: talisman,
                    ability_index: 0,
                },
            )
            .unwrap();
        assert!(
            matches!(engine.pending(), Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::RevealForMiracle { card },
                ..
            } if *player == me && *card == miracle),
            "the life gain became the turn's first draw: {:?}",
            engine.pending()
        );
        assert!(engine.payment_window().is_some(), "asked inside the window");
        engine.apply(me, PlayerAction::YesNo(reveal)).unwrap();
        assert!(engine.payment_window().is_some(), "still paying");
        assert!(
            !engine.state().hand_card_revealed(miracle),
            "not yet (CR 121.8)"
        );
        assert!(!revealed_in_journal(&engine));

        engine.apply(me, PlayerAction::PassPriority).unwrap();
        assert_eq!(
            engine.state().object(spell).map(|o| o.zone),
            Some(Zone::Stack)
        );
        assert_eq!(engine.state().hand_card_revealed(miracle), reveal);
        assert_eq!(revealed_in_journal(&engine), reveal);
        let stack = engine.state().zones.list(ZoneLocation::Stack);
        assert_eq!(stack.len(), 1 + usize::from(reveal), "{stack:?}");
        assert_eq!(stack.first(), Some(&spell), "the trigger above the spell");
    }
}
