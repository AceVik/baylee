//! CR 903.9b where a spell's alternative cost returns a commander with
//! other permanents (Gush: "return two Islands you control to their owner's
//! hand"). The cast asks before anything is paid
//! (`WizardStage::CommanderCost`, `GameState::commander_to_ask_home`).
//!
//! From rules revision 4 the owners are asked in APNAP order (CR 101.4,
//! 616.1), and a commander that an exile replacement already sends to exile
//! is not asked at all: the replacement applies whichever comes first
//! (CR 616.1f, 614.5), so the commander is exiled and CR 903.9a's
//! state-based question follows. An owner who concedes while asked stays
//! out of the game when the cast is reversed (CR 104.3a, 800.4a). Below
//! revision 4 the owners were asked in the order the permanents were picked,
//! a yes overrode the exile, and the reversal took the concession back
//! (`COMPAT(rules_revision 3)`).
//!
//! Ported from Codex's `codex/paper-commander-return-cost` (04.12.2026),
//! whose own mechanism main had replaced by then (`eb663432ee`).

use super::*;
use crate::choice::{CastModeKind, ChoicePrompt, YesNoPrompt};
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_core::generated::index::LLANOWAR_ELVES;
use baylee_core::preset::RULES_REVISION;

const CASTER: PlayerId = PlayerId::new(0);
const OPPONENT: PlayerId = PlayerId::new(1);

fn gush() -> CardIndex {
    card_index("16d8ee99-8ec8-429f-9ba7-818a74b6f910")
}

fn ashaya() -> CardIndex {
    card_index("162572f2-1757-42e9-bd97-e6bd9a762c0e")
}

fn stormtide() -> CardIndex {
    card_index("131a7475-0b9e-46eb-9ade-fef1b9820184")
}

fn commander_on_casters_battlefield(
    engine: &mut Engine<RegistryLookup>,
    owner: PlayerId,
) -> ObjectId {
    let commander = commander_of(engine, owner);
    let state = engine.dev_state_mut(CASTER).expect("test capability");
    state.object_mut(commander).unwrap().kind = crate::object::ObjectKind::Permanent;
    state
        .move_object(
            commander,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    crate::resolve::gain_control(state, &[(commander, CASTER)]);
    commander
}

/// "If it would leave the battlefield, exile it instead of putting it
/// anywhere else" (unearth's replacement, CR 702.84a) on `commander`.
fn exile_if_it_would_leave(
    engine: &mut Engine<RegistryLookup>,
    controller: PlayerId,
    commander: ObjectId,
) {
    use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
    use baylee_cards_dsl::{Duration, Modifier};
    use baylee_core::ids::EffectId;

    let state = engine.dev_state_mut(CASTER).expect("test capability");
    let modifier = Modifier::ExileInsteadOfLeavingBattlefield;
    let timestamp = state.next_timestamp();
    state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: None,
        controller,
        origin: EffectOrigin::Resolution,
        layer: modifier.layer(),
        timestamp,
        duration: Duration::Indefinitely,
        filter: EffectFilter::object(state, commander),
        modifier,
    });
}

/// Ashaya makes the nontoken creature into a land and Stormtide makes that
/// land an Island. The return is legal due to the live layer projection.
fn choose_gush_returns(owner: PlayerId) -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    choose_gush_return_pair(owner, island(), false, RULES_REVISION)
}

fn choose_gush_return_pair(
    owner: PlayerId,
    first_return: CardIndex,
    exile_replacement: bool,
    revision: u16,
) -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    let mut engine = Duel::table(440, island(), 3)
        .commander(usize::from(owner.get()), &[katara()])
        .battlefield(
            usize::from(CASTER.get()),
            &[ashaya(), stormtide(), island()],
        )
        .hand(usize::from(CASTER.get()), &[gush()])
        .start();
    engine.state.rules_revision = revision;
    keep_mulligans(&mut engine);
    let commander = commander_on_casters_battlefield(&mut engine, owner);
    if exile_replacement {
        exile_if_it_would_leave(&mut engine, owner, commander);
    }
    reach_main_phase(&mut engine, CASTER);

    let first = on_battlefield(&engine, CASTER, first_return).expect("first chosen permanent");
    let spell = announce_gush_returns(&mut engine, [first, commander]);
    (engine, spell, commander, first)
}

fn announce_gush_returns(engine: &mut Engine<RegistryLookup>, islands: [ObjectId; 2]) -> ObjectId {
    let spell = in_hand(engine, CASTER, gush());
    engine
        .apply(CASTER, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if let Pending::ChooseCastMode { options, .. } = engine.pending() {
        let alternative = options
            .iter()
            .position(|option| option.kind == CastModeKind::Alternative(0))
            .expect("returning Islands is a legal alternative");
        engine
            .apply(CASTER, PlayerAction::ChooseMode(alternative))
            .unwrap();
    }
    for object in islands {
        assert!(
            matches!(
                engine.pending(),
                Pending::ChooseCards { player, prompt: ChoicePrompt::CostReturn, options, .. }
                    if *player == CASTER && options.contains(&object)
            ),
            "got {:?}",
            engine.pending()
        );
        engine
            .apply(
                CASTER,
                PlayerAction::ChooseObjects {
                    objects: vec![object],
                },
            )
            .unwrap();
    }
    spell
}

fn assert_owner_asked(engine: &Engine<RegistryLookup>, owner: PlayerId, commander: ObjectId) {
    assert!(
        matches!(
            engine.pending_for(owner),
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::CommanderReplace { card, to_library: false },
                ..
            }) if *player == owner && *card == commander
        ),
        "got {:?}",
        engine.pending()
    );
}

#[test]
fn leaving_the_commander_return_unchanged_pays_gush_and_puts_it_in_hand() {
    let (mut engine, spell, commander, island) = choose_gush_returns(CASTER);
    assert_owner_asked(&engine, CASTER, commander);
    assert_eq!(zone_of(&engine, commander), Zone::Battlefield);
    assert_eq!(zone_of(&engine, island), Zone::Battlefield);

    engine.apply(CASTER, PlayerAction::YesNo(false)).unwrap();

    assert_eq!(zone_of(&engine, spell), Zone::Stack);
    assert!(engine.state().object(spell).unwrap().alt_cast);
    assert_eq!(zone_of(&engine, commander), Zone::Hand);
    assert_eq!(zone_of(&engine, island), Zone::Hand);
}

#[test]
fn the_borrowed_commanders_owner_can_redirect_it_without_unpaying_gush() {
    let (mut engine, spell, commander, island) = choose_gush_returns(OPPONENT);
    assert_owner_asked(&engine, OPPONENT, commander);
    assert!(engine.pending_for(CASTER).is_none());
    // The owner is shown nothing of the caster's spell, still in their hand.
    assert!(engine.announced_spell_context(OPPONENT).is_none());
    assert!(engine.decision_context().source.is_none());
    assert!(engine.apply(CASTER, PlayerAction::YesNo(true)).is_err());
    assert_eq!(zone_of(&engine, commander), Zone::Battlefield);
    assert_eq!(zone_of(&engine, island), Zone::Battlefield);
    let start = engine.journal().entries().len();

    engine.apply(OPPONENT, PlayerAction::YesNo(true)).unwrap();

    assert_eq!(zone_of(&engine, spell), Zone::Stack);
    assert!(engine.state().object(spell).unwrap().alt_cast);
    assert!(
        engine
            .state()
            .zones
            .contains(commander, ZoneLocation::Command(OPPONENT))
    );
    assert!(
        engine
            .state()
            .zones
            .contains(island, ZoneLocation::Hand(CASTER))
    );
    assert!(
        !engine.journal().entries()[start..]
            .iter()
            .any(|entry| matches!(
                entry.event,
                GameEvent::ZoneChanged { object, to: Zone::Hand, .. } if object == commander
            ))
    );
}

/// The commander's owner concedes while asked. The commander leaves with
/// them (CR 800.4a), so Gush's cost can no longer be paid and the cast is
/// reversed without returning the Island. From revision 4 the reversal
/// keeps the concession (`Engine::rewind_cast`). Below it, the rewind to
/// the start of the cast took the concession back too
/// (`COMPAT(rules_revision 3)`).
#[test]
fn a_departing_commander_owner_leaves_no_partial_return_and_keeps_their_loss() {
    let (mut engine, spell, commander, island) = choose_gush_returns(OPPONENT);
    assert_owner_asked(&engine, OPPONENT, commander);

    engine.apply(OPPONENT, PlayerAction::Concede).unwrap();

    assert!(engine.state().has_left(OPPONENT));
    assert_eq!(zone_of(&engine, spell), Zone::Hand);
    assert_eq!(zone_of(&engine, island), Zone::Battlefield);
    assert!(engine.state().object(commander).is_none());
    assert!(matches!(engine.pending(), Pending::Priority { player, .. } if *player == CASTER));
}

#[test]
fn below_revision_4_the_cast_rewind_took_the_concession_back() {
    let (mut engine, spell, commander, island) =
        choose_gush_return_pair(OPPONENT, island(), false, 3);
    assert_owner_asked(&engine, OPPONENT, commander);

    engine.apply(OPPONENT, PlayerAction::Concede).unwrap();

    assert!(!engine.state().has_left(OPPONENT));
    assert_eq!(zone_of(&engine, spell), Zone::Hand);
    assert_eq!(zone_of(&engine, island), Zone::Battlefield);
    assert_eq!(zone_of(&engine, commander), Zone::Battlefield);
}

/// An exile replacement on the commander wins in either order: applied
/// first, the move is no longer to a hand (CR 903.9b does not apply);
/// applied after CR 903.9b's redirect, it still replaces leaving the
/// battlefield (CR 616.1f, 614.5). So nobody is asked before the payment,
/// the commander is exiled and its owner gets CR 903.9a's question.
#[test]
fn an_exile_replacement_sends_a_returned_commander_to_exile_unasked() {
    let (engine, spell, commander, island) =
        choose_gush_return_pair(OPPONENT, island(), true, RULES_REVISION);

    assert_eq!(zone_of(&engine, spell), Zone::Stack);
    assert_eq!(zone_of(&engine, commander), Zone::Exile);
    assert_eq!(zone_of(&engine, island), Zone::Hand);
    assert!(
        matches!(
            engine.pending_for(OPPONENT),
            Some(Pending::YesNo {
                player: OPPONENT,
                prompt: YesNoPrompt::CommanderZone { card },
                ..
            }) if *card == commander
        ),
        "got {:?}",
        engine.pending()
    );
}

/// `COMPAT(rules_revision 3)`: below revision 4 the owner was asked and a
/// yes sent the commander to the command zone past the exile replacement.
#[test]
fn below_revision_4_an_exile_bound_commander_was_asked_and_went_home() {
    let (mut engine, spell, commander, island) =
        choose_gush_return_pair(OPPONENT, island(), true, 3);
    assert_owner_asked(&engine, OPPONENT, commander);

    engine.apply(OPPONENT, PlayerAction::YesNo(true)).unwrap();

    assert_eq!(zone_of(&engine, spell), Zone::Stack);
    assert_eq!(zone_of(&engine, commander), Zone::Command);
    assert_eq!(zone_of(&engine, island), Zone::Hand);
}

/// The same rule where a resolution returns the commander: Unsummon on a
/// commander that would be exiled instead of leaving the battlefield. From
/// revision 4 the owner is not asked and the commander is exiled; below it
/// the owner was asked and a yes sent it home (`COMPAT(rules_revision 3)`).
#[test]
fn an_exile_replacement_also_wins_over_a_bounce_spell() {
    use baylee_core::generated::index::UNSUMMON;

    for revision in [3, RULES_REVISION] {
        let mut engine = Duel::new(443, island())
            .commander(0, &[katara()])
            .hand(0, &[UNSUMMON])
            .start();
        engine.state.rules_revision = revision;
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, CASTER);
        let commander = commander_on_casters_battlefield(&mut engine, CASTER);
        exile_if_it_would_leave(&mut engine, CASTER, commander);
        super::draw::float(&mut engine, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut engine, CASTER, UNSUMMON);
        engine
            .apply(
                CASTER,
                PlayerAction::ChooseTargets {
                    objects: vec![commander],
                    players: vec![],
                },
            )
            .unwrap();
        pass_until(&mut engine, |e| {
            zone_of(e, commander) != Zone::Battlefield
                || matches!(
                    e.pending(),
                    Pending::YesNo {
                        prompt: YesNoPrompt::CommanderReplace { .. },
                        ..
                    }
                )
        });
        if revision >= 4 {
            assert_eq!(zone_of(&engine, commander), Zone::Exile);
            assert!(
                matches!(
                    engine.pending(),
                    Pending::YesNo {
                        player: CASTER,
                        prompt: YesNoPrompt::CommanderZone { card },
                        ..
                    } if *card == commander
                ),
                "got {:?}",
                engine.pending()
            );
        } else {
            assert_owner_asked(&engine, CASTER, commander);
            engine.apply(CASTER, PlayerAction::YesNo(true)).unwrap();
            assert_eq!(zone_of(&engine, commander), Zone::Command);
        }
    }
}

/// A resolution that bounces two players' commanders at once (an overloaded
/// Cyclonic Rift) asks their owners in APNAP order too (CR 101.4, 616.1).
/// Seat 2's commander entered first, so it moves first. Below revision 4
/// its owner was asked first (`COMPAT(rules_revision 3)`).
#[test]
fn a_mass_bounce_asks_the_commanders_owners_in_turn_order() {
    const THIRD: PlayerId = PlayerId::new(2);
    let rift = card_index("d75b9c82-1b49-4c3e-a1b5-aeef57d6644b");
    for revision in [3, RULES_REVISION] {
        let mut engine = Duel::table(444, island(), 3)
            .commander(1, &[katara()])
            .commander(2, &[LLANOWAR_ELVES])
            .hand(0, &[rift])
            .start();
        engine.state.rules_revision = revision;
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, CASTER);
        let theirs = [THIRD, OPPONENT].map(|owner| {
            let commander = commander_of(&engine, owner);
            let state = engine.dev_state_mut(CASTER).expect("test capability");
            state.object_mut(commander).unwrap().kind = crate::object::ObjectKind::Permanent;
            state
                .move_object(
                    commander,
                    ZoneLocation::Battlefield,
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
            (owner, commander)
        });
        super::draw::float(&mut engine, &[(ManaColor::Blue, 7)]);
        cast_with_floating(&mut engine, CASTER, rift);
        let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
            panic!("expected the mode choice, got {:?}", engine.pending())
        };
        let overload = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Mode(1)))
            .expect("the overload mode");
        engine
            .apply(CASTER, PlayerAction::ChooseMode(overload))
            .unwrap();
        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::YesNo {
                    prompt: YesNoPrompt::CommanderReplace { .. },
                    ..
                }
            )
        });
        let order = if revision >= 4 {
            [theirs[1], theirs[0]]
        } else {
            theirs
        };
        for (owner, commander) in order {
            assert_owner_asked(&engine, owner, commander);
            assert_eq!(zone_of(&engine, commander), Zone::Battlefield);
            engine.apply(owner, PlayerAction::YesNo(true)).unwrap();
        }
        for (_, commander) in theirs {
            assert_eq!(
                zone_of(&engine, commander),
                Zone::Command,
                "revision {revision}"
            );
        }
    }
}

#[test]
fn the_return_batch_looks_back_before_ashaya_leaves_with_the_other_island() {
    use baylee_core::generated::subtypes;
    use baylee_core::types::TypeSet;

    let (mut engine, spell, commander, ashaya) =
        choose_gush_return_pair(CASTER, ashaya(), false, RULES_REVISION);
    assert_owner_asked(&engine, CASTER, commander);

    engine.apply(CASTER, PlayerAction::YesNo(true)).unwrap();

    assert_eq!(zone_of(&engine, spell), Zone::Stack);
    assert_eq!(zone_of(&engine, ashaya), Zone::Hand);
    assert_eq!(zone_of(&engine, commander), Zone::Command);
    let before = engine
        .state()
        .last_known_characteristics(commander)
        .unwrap();
    assert!(before.types.contains(TypeSet::LAND));
    assert!(before.subtypes.contains(subtypes::land::ISLAND));
    assert!(
        !engine
            .state()
            .object(commander)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::LAND)
    );
}

/// Two owners make their CR 903.9b choices for one payment: the active
/// player first, then the others in turn order (CR 101.4), whatever order
/// the permanents were picked in. Below revision 4 they were asked in pick
/// order (`COMPAT(rules_revision 3)`).
#[test]
fn multiple_commanders_ask_their_owners_in_turn_order_before_any_return() {
    for revision in [3, RULES_REVISION] {
        let mut engine = Duel::table(441, island(), 3)
            .commander(0, &[katara()])
            .commander(1, &[LLANOWAR_ELVES])
            .battlefield(0, &[ashaya(), stormtide()])
            .hand(0, &[gush()])
            .start();
        engine.state.rules_revision = revision;
        keep_mulligans(&mut engine);
        let mine = commander_on_casters_battlefield(&mut engine, CASTER);
        let theirs = commander_on_casters_battlefield(&mut engine, OPPONENT);
        reach_main_phase(&mut engine, CASTER);

        let spell = announce_gush_returns(&mut engine, [theirs, mine]);
        let (first, second) = if revision >= 4 {
            ((CASTER, mine, false), (OPPONENT, theirs, true))
        } else {
            ((OPPONENT, theirs, true), (CASTER, mine, false))
        };
        assert_owner_asked(&engine, first.0, first.1);
        engine.apply(first.0, PlayerAction::YesNo(first.2)).unwrap();
        assert_owner_asked(&engine, second.0, second.1);
        assert_eq!(zone_of(&engine, mine), Zone::Battlefield);
        assert_eq!(zone_of(&engine, theirs), Zone::Battlefield);
        engine
            .apply(second.0, PlayerAction::YesNo(second.2))
            .unwrap();

        assert_eq!(zone_of(&engine, spell), Zone::Stack, "revision {revision}");
        assert!(
            engine
                .state()
                .zones
                .contains(mine, ZoneLocation::Hand(CASTER))
        );
        assert!(
            engine
                .state()
                .zones
                .contains(theirs, ZoneLocation::Command(OPPONENT))
        );
    }
}

#[test]
fn the_return_question_waits_until_the_casts_mana_window_closes() {
    let sphere = card_index("09c96077-3804-4f12-a613-5bebc5e0413f");
    let mut engine = Duel::table(442, island(), 3)
        .commander(1, &[katara()])
        .battlefield(0, &[ashaya(), stormtide(), island()])
        .battlefield(2, &[sphere])
        .hand(0, &[gush()])
        .start();
    engine.state.rules_revision = RULES_REVISION;
    keep_mulligans(&mut engine);
    let commander = commander_on_casters_battlefield(&mut engine, OPPONENT);
    reach_main_phase(&mut engine, CASTER);
    let land = on_battlefield(&engine, CASTER, island()).expect("mana for the tax");

    let spell = announce_gush_returns(&mut engine, [commander, land]);
    assert!(matches!(
        engine.pending(),
        Pending::Priority { player: CASTER, .. }
    ));
    assert!(engine.pending_for(OPPONENT).is_none());
    engine
        .apply(
            CASTER,
            PlayerAction::PayWindow {
                steps: vec![crate::choice::PaymentStep::ActivateManaAbility { source: land }],
            },
        )
        .unwrap();
    assert_owner_asked(&engine, OPPONENT, commander);
    assert_eq!(zone_of(&engine, land), Zone::Battlefield);

    engine.apply(OPPONENT, PlayerAction::YesNo(true)).unwrap();

    assert_eq!(zone_of(&engine, spell), Zone::Stack);
    assert_eq!(zone_of(&engine, land), Zone::Hand);
    assert_eq!(zone_of(&engine, commander), Zone::Command);
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
}

/// The owner concedes after the caster made mana for the cast in its
/// payment window. The cast is reversed (CR 601.2h, 734.1) and the
/// concession stays (CR 104.3a). The mana the window made is given back as
/// well: the land is untapped and nothing floats.
#[test]
fn a_concession_after_the_mana_window_gives_the_window_back() {
    let sphere = card_index("09c96077-3804-4f12-a613-5bebc5e0413f");
    let mut engine = Duel::table(445, island(), 3)
        .commander(1, &[katara()])
        .battlefield(0, &[ashaya(), stormtide(), island(), island()])
        .battlefield(2, &[sphere])
        .hand(0, &[gush()])
        .start();
    engine.state.rules_revision = RULES_REVISION;
    keep_mulligans(&mut engine);
    let commander = commander_on_casters_battlefield(&mut engine, OPPONENT);
    reach_main_phase(&mut engine, CASTER);
    let islands: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.map(|c| c.index) == Some(island()))
        })
        .collect();
    let [returned, mana] = islands[..] else {
        panic!("two Islands, got {islands:?}")
    };

    let spell = announce_gush_returns(&mut engine, [commander, returned]);
    engine
        .apply(
            CASTER,
            PlayerAction::PayWindow {
                steps: vec![crate::choice::PaymentStep::ActivateManaAbility { source: mana }],
            },
        )
        .unwrap();
    assert_owner_asked(&engine, OPPONENT, commander);
    assert!(
        engine
            .state()
            .object(mana)
            .unwrap()
            .status
            .contains(crate::object::Status::TAPPED)
    );

    engine.apply(OPPONENT, PlayerAction::Concede).unwrap();

    assert!(engine.state().has_left(OPPONENT));
    assert_eq!(zone_of(&engine, spell), Zone::Hand);
    assert_eq!(zone_of(&engine, returned), Zone::Battlefield);
    assert!(
        !engine
            .state()
            .object(mana)
            .unwrap()
            .status
            .contains(crate::object::Status::TAPPED),
        "the window's land is untapped again"
    );
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
}
