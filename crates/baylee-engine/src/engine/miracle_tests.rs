//! Miracle tests (CR 702.94): first-of-turn draw offers the miracle
//! cast; accepting casts at the miracle cost.

use super::*;
use baylee_core::ids::{CardIndex, PrintRef};
use baylee_core::preset::{
    AIProfile, DeckEntry, Finish, FormatId, GamePreset, PrintInfo, SeatController, SeatSpec,
};

struct RegistryLookup;
impl CardLookup for RegistryLookup {
    fn card(&self, index: CardIndex) -> Option<&'static baylee_cards_dsl::CardDef> {
        baylee_cards::by_index(index)
    }
}

fn card_index(oracle_id: &str) -> CardIndex {
    baylee_cards::by_oracle_id(oracle_id)
        .expect("card exists")
        .index
}

fn island() -> CardIndex {
    card_index("b2c6aa39-2d2a-459c-a555-fb48ba993373")
}
fn brainstorm() -> CardIndex {
    card_index("36cd2364-d113-47d1-b2c4-b088d9eb88dd")
}
fn temporal_mastery() -> CardIndex {
    card_index("5c58b8e6-c572-461e-893e-a8c05f20ba17")
}

fn entry(card: CardIndex) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card,
        print: PrintRef::new(0),
    }
}

/// Deck of 60 Temporal Mastery: every draw is the miracle card.
fn preset(seed: u64, hand0: Vec<CardIndex>, bf0: Vec<CardIndex>) -> GamePreset {
    let deck: Vec<DeckEntry> = (0..60).map(|_| entry(temporal_mastery())).collect();
    let mk = |hand: Vec<CardIndex>, bf: Vec<CardIndex>| SeatSpec {
        controller: SeatController::Ai(AIProfile::default()),
        capabilities: baylee_core::preset::SeatCapabilities::default(),
        deck: deck.clone(),
        sideboard: vec![],
        commanders: vec![],
        starting_life: None,
        starting_hand: Some(hand.into_iter().map(entry).collect()),
        starting_battlefield: bf.into_iter().map(entry).collect(),
        emblems: vec![],
        team: None,
    };
    GamePreset {
        rules: baylee_core::card_metadata::RulesMetadata::default(),
        format: FormatId::Freeform,
        seed,
        house_rules: HouseRules::default(),
        modifiers: vec![],
        prints: vec![PrintInfo {
            scryfall_id: uuid::Uuid::nil(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }],
        seats: vec![mk(hand0, bf0), mk(vec![], vec![])],
    }
}

fn keep_mulligans(engine: &mut Engine<RegistryLookup>) {
    for _ in 0..2 {
        match engine.pending().clone() {
            Pending::Mulligan { player, .. } => {
                engine.apply(player, PlayerAction::MulliganKeep).unwrap();
            }
            other => panic!("expected mulligan, got {other:?}"),
        }
    }
}

#[test]
fn an_ordinary_first_draw_stays_in_the_record_hash_through_draw_priority() {
    use super::testkit::{Duel, pass_until};
    use crate::zone::ZoneLocation;

    let mut engine = Duel::new(3, island()).start();
    super::testkit::keep_mulligans(&mut engine);
    assert!(engine.state.first_draws.is_empty());
    pass_until(&mut engine, |engine| {
        engine.state.turn.step == Step::Draw && matches!(engine.pending(), Pending::Priority { .. })
    });
    let player = engine.state.turn.active;
    let &drawn = engine
        .state
        .zones
        .list(ZoneLocation::Hand(player))
        .last()
        .unwrap();
    assert_eq!(engine.state.first_draws.len(), 1);
    assert_eq!(engine.state.first_draws.front(), Some(&(player, drawn)));
    assert!(engine.state.pending_miracle.is_empty());

    let mut without_draw = engine.state.clone();
    without_draw.first_draws.clear();
    assert_ne!(engine.state.snapshot_hash(), without_draw.snapshot_hash());

    engine.apply(player, PlayerAction::PassPriority).unwrap();
    assert_eq!(engine.state.turn.step, Step::Draw);
    assert_eq!(engine.state.first_draws.front(), Some(&(player, drawn)));
    let other = engine.decision_actor().unwrap();
    assert_ne!(other, player);
    engine.apply(other, PlayerAction::PassPriority).unwrap();
    assert_ne!(engine.state.turn.step, Step::Draw);
    assert!(engine.state.first_draws.is_empty());
}

fn brainstorm_setup_action(
    engine: &Engine<RegistryLookup>,
    legal: &crate::choice::LegalActions,
) -> PlayerAction {
    // Only make mana in the two steps where the fixture can spend it.
    if let Some(&source) = legal
        .mana_abilities
        .first()
        .filter(|_| matches!(engine.state().turn.step, Step::Draw | Step::Main))
    {
        return PlayerAction::ActivateManaAbility { source };
    }
    let card = legal
        .castable
        .iter()
        .find(|id| engine.state().object(**id).unwrap().card.unwrap().index == brainstorm());
    card.map_or(PlayerAction::PassPriority, |&card| {
        PlayerAction::CastSpell { card }
    })
}

#[test]
#[allow(clippy::too_many_lines)] // scenario script — step-by-step readability
fn first_draw_of_turn_offers_miracle_and_casts_at_miracle_cost() {
    // p0: island on the battlefield, Brainstorm in hand; the deck is all
    // Temporal Mastery, so the first Brainstorm draw is the miracle card.
    let mut engine = Engine::new(
        &preset(5, vec![brainstorm()], vec![island(), island(), island()]),
        RegistryLookup,
    )
    .unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    let mut guard = 0;
    // Drive to p0 priority, tap the island, cast Brainstorm.
    loop {
        guard += 1;
        assert!(guard < 400, "no brainstorm window");
        match engine.pending().clone() {
            Pending::Priority { player, legal } if player == p0 => {
                let action = brainstorm_setup_action(&engine, &legal);
                engine.apply(player, action).unwrap();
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
            Pending::DiscardChoice { player, count } => {
                let hand: Vec<_> = engine
                    .state()
                    .zones
                    .list(crate::zone::ZoneLocation::Hand(player))
                    .clone();
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: hand[..count as usize].to_vec(),
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: options[..2.min(options.len())].to_vec(),
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseCastMode { player, .. } => {
                engine.apply(player, PlayerAction::ChooseMode(0)).unwrap();
            }
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::Miracle { .. },
                ..
            } if player == p0 => {
                // Accept the miracle: the wizard starts and the spell
                // resolves at the miracle cost {1}{U}.
                engine.apply(player, PlayerAction::YesNo(true)).unwrap();
                break;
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
            other => panic!("unexpected pending: {other:?}"),
        }
    }
    // The miracle cast resolved: an extra turn is queued and the card is
    // exiled after resolution.
    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 400, "miracle cast never resolved");
        if !engine.state().extra_turns.is_empty() {
            break;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                // Brainstorm put-back: keep the first two.
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: options[..2.min(options.len())].to_vec(),
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseCastMode { player, .. } => {
                engine.apply(player, PlayerAction::ChooseMode(0)).unwrap();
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
            other => panic!("unexpected pending: {other:?}"),
        }
    }
}

#[test]
fn declining_miracle_keeps_the_card_in_hand() {
    let mut engine = Engine::new(
        &preset(9, vec![brainstorm()], vec![island()]),
        RegistryLookup,
    )
    .unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 400, "no miracle offer");
        match engine.pending().clone() {
            Pending::Priority { player, legal } if player == p0 => {
                let action = brainstorm_setup_action(&engine, &legal);
                engine.apply(player, action).unwrap();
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
            Pending::DiscardChoice { player, count } => {
                let hand: Vec<_> = engine
                    .state()
                    .zones
                    .list(crate::zone::ZoneLocation::Hand(player))
                    .clone();
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: hand[..count as usize].to_vec(),
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: options[..2.min(options.len())].to_vec(),
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseCastMode { player, .. } => {
                engine.apply(player, PlayerAction::ChooseMode(0)).unwrap();
            }
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::Miracle { card },
                ..
            } if player == p0 => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
                // The declined card stays in hand.
                assert!(
                    engine
                        .state()
                        .zones
                        .list(crate::zone::ZoneLocation::Hand(p0))
                        .contains(&card),
                    "declined miracle card stays in hand"
                );
                return;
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
            other => panic!("unexpected pending: {other:?}"),
        }
    }
}

/// A miracle cost with an `{X}` in it announces X, as the mana cost would.
///
/// The miracle cost is paid "rather than its mana cost" (CR 702.94a), which
/// makes it an alternative cost, and a spell whose cost has an X has it
/// announced as part of casting (CR 107.3a). The miracle wizard used to start
/// at the target step, so Entreat the Dead's `{X}{B}{B}` was cast for X = 0,
/// asked for no targets and brought nobody back — and nothing failed, because
/// the only test the card had casts it from hand.
///
/// Every card in both libraries is an Entreat the Dead, so the first draw of
/// seat 0's turn is one; seat 1's offers on the way are declined.
#[test]
fn a_miracle_cost_with_an_x_asks_for_x() {
    cast_x_miracle(false);
    cast_x_miracle(true);
}

#[allow(clippy::too_many_lines)] // scenario script — step-by-step readability
fn cast_x_miracle(pay: bool) {
    use crate::engine::testkit::{
        Duel, keep_mulligans, on_battlefield, pass_until, stack_is_empty, tap_all_mana,
    };
    let entreat = card_index("2de6c3d9-1759-40a2-99c6-8cbe17b4bcdd");
    let swamp = card_index("56719f6a-1a6c-4c0a-8d21-18f7d7350b68");
    let elves = card_index("68954295-54e3-4303-a6bc-fc4547a4e3a3");
    let spider = card_index("906cba93-3dac-4720-a482-987cf1b4e786");
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(44, entreat)
        .battlefield(0, &[swamp, swamp, swamp, swamp, elves, spider])
        .start();
    keep_mulligans(&mut engine);

    // Two creature cards in seat 0's graveyard for the Entreat to find.
    let buried = [
        on_battlefield(&engine, p0, elves).expect("the Elves are seated"),
        on_battlefield(&engine, p0, spider).expect("the Spider is seated"),
    ];
    {
        let state = engine
            .dev_state_mut(p0)
            .expect("the harness may set boards up");
        for id in buried {
            crate::sba::destroy(state, id);
        }
    }

    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 200, "seat 0 was never offered a miracle");
        match engine.pending().clone() {
            Pending::YesNo {
                player,
                prompt: crate::choice::YesNoPrompt::Miracle { .. },
                ..
            } if player == p0 => {
                engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
                break;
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
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected pending: {other:?}"),
        }
    }

    let Pending::ChooseNumber { min, max, .. } = engine.pending().clone() else {
        panic!(
            "a miracle cost's {{X}} has to be asked about: {:?}",
            engine.pending()
        )
    };
    assert_eq!(min, 0, "X may always be nothing");
    assert!(
        max >= 2,
        "four Swamps pay {{X}}{{B}}{{B}} for X = 2: max = {max}"
    );
    engine
        .apply(p0, PlayerAction::ChooseNumber(2))
        .expect("X = 2 is inside the range the engine just offered");

    let Pending::ChooseTargets {
        min, max, options, ..
    } = engine.pending().clone()
    else {
        panic!("X = 2 asks for two targets, got {:?}", engine.pending())
    };
    assert_eq!((min, max), (2, 2), "exactly X targets (CR 601.2c)");
    assert!(
        buried.iter().all(|b| options.contains(b)),
        "both creature cards in the graveyard are on offer: {options:?}"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: buried.to_vec(),
                players: vec![],
            },
        )
        .expect("two targets, and X was announced as two");
    assert_eq!(
        engine.payment_window(),
        Some((
            p0,
            baylee_core::mana::ManaPayment::Fixed("{2}{B}{B}".parse().unwrap())
        ))
    );
    assert!(
        engine.cast_wizard.is_none(),
        "mana choices must not see the spell wizard"
    );
    if !pay {
        let Some(PaymentWindow {
            suspended: PaymentContinuation::Miracle { wizard, .. },
            ..
        }) = &engine.mana_window
        else {
            panic!("miracle continuation")
        };
        let card = wizard.card;
        engine.apply(p0, PlayerAction::PassPriority).unwrap();
        assert_eq!(engine.state().object(card).unwrap().zone, Zone::Hand);
        assert_eq!(engine.state().object(card).unwrap().x_value, 0);
        assert!(
            buried
                .iter()
                .all(|id| engine.state().object(*id).unwrap().zone == Zone::Graveyard)
        );
        assert_eq!(engine.payment_window(), None);
        return;
    }
    tap_all_mana(&mut engine, p0);
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        on_battlefield(&engine, p0, elves).is_some()
            && on_battlefield(&engine, p0, spider).is_some(),
        "both creatures came back: the miracle was cast for the X it announced"
    );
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
