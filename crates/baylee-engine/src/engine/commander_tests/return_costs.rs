//! Commander replacement during the simultaneous return of a spell's costs.

use super::*;
use crate::choice::{CastModeKind, ChoicePrompt, YesNoPrompt};
use crate::zone::{Zone, ZoneLocation, ZonePosition};

const CASTER: PlayerId = PlayerId::new(0);
const OPPONENT: PlayerId = PlayerId::new(1);

fn gush() -> CardIndex {
    card_index("16d8ee99-8ec8-429f-9ba7-818a74b6f910")
}

fn ashaya() -> CardIndex {
    card_index("162572f2-1757-42e9-bd97-e6bd9a762c0e")
}

/// Ashaya makes the nontoken creature into a land and Stormtide makes that
/// land an Island. The return is legal due to the live layer projection.
fn choose_gush_returns(owner: PlayerId) -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    choose_gush_return_pair(owner, island(), false)
}

fn choose_gush_return_pair(
    owner: PlayerId,
    first_return: CardIndex,
    exile_replacement: bool,
) -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    let stormtide = card_index("131a7475-0b9e-46eb-9ade-fef1b9820184");
    let mut engine = Duel::table(440, island(), 3)
        .commander(usize::from(owner.get()), &[katara()])
        .battlefield(usize::from(CASTER.get()), &[ashaya(), stormtide, island()])
        .hand(usize::from(CASTER.get()), &[gush()])
        .start();
    keep_mulligans(&mut engine);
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
    crate::resolve::gain_control(state, &[(commander, CASTER)]);
    if exile_replacement {
        use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
        use baylee_cards_dsl::{Duration, Modifier};
        use baylee_core::ids::EffectId;

        let modifier = Modifier::ExileInsteadOfLeavingBattlefield;
        let timestamp = state.next_timestamp();
        state.effects.register(ContinuousEffect {
            id: EffectId::new(0),
            source: None,
            controller: owner,
            origin: EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration: Duration::Indefinitely,
            filter: EffectFilter::object(state, commander),
            modifier,
        });
    }
    reach_main_phase(&mut engine, CASTER);

    let first = on_battlefield(&engine, CASTER, first_return).expect("first chosen permanent");
    let spell = in_hand(&engine, CASTER, gush());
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
    for object in [first, commander] {
        assert!(matches!(
            engine.pending(),
            Pending::ChooseCards { player, prompt: ChoicePrompt::CostReturn, options, .. }
                if *player == CASTER && options.contains(&object)
        ));
        engine
            .apply(
                CASTER,
                PlayerAction::ChooseObjects {
                    objects: vec![object],
                },
            )
            .unwrap();
    }
    (engine, spell, commander, first)
}

fn assert_owner_asked(engine: &Engine<RegistryLookup>, owner: PlayerId, commander: ObjectId) {
    assert!(matches!(
        engine.pending_for(owner),
        Some(Pending::YesNo {
            player,
            prompt: YesNoPrompt::CommanderReplace { card, to_library: false },
            ..
        }) if *player == owner && *card == commander
    ));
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
fn the_controller_orders_replacements_before_the_owner_redirects() {
    for ask_owner_first in [false, true] {
        let (mut engine, spell, commander, island) =
            choose_gush_return_pair(OPPONENT, island(), true);
        assert!(matches!(
            engine.pending_for(CASTER),
            Some(Pending::YesNo {
                player: CASTER,
                prompt: YesNoPrompt::CommanderReturnOrder { permanent },
                ..
            }) if *permanent == commander
        ));
        assert!(engine.pending_for(OPPONENT).is_none());

        engine
            .apply(CASTER, PlayerAction::YesNo(ask_owner_first))
            .unwrap();
        if ask_owner_first {
            assert_owner_asked(&engine, OPPONENT, commander);
            assert_eq!(zone_of(&engine, commander), Zone::Battlefield);
            assert_eq!(zone_of(&engine, island), Zone::Battlefield);
            engine.apply(OPPONENT, PlayerAction::YesNo(true)).unwrap();
        }

        assert_eq!(zone_of(&engine, spell), Zone::Stack);
        assert_eq!(zone_of(&engine, commander), Zone::Exile);
        assert_eq!(zone_of(&engine, island), Zone::Hand);
        assert!(matches!(
            engine.pending_for(OPPONENT),
            Some(Pending::YesNo {
                player: OPPONENT,
                prompt: YesNoPrompt::CommanderZone { card },
                ..
            }) if *card == commander
        ));
    }
}

#[test]
fn the_return_batch_looks_back_before_ashaya_leaves_with_the_other_island() {
    use baylee_core::generated::subtypes;
    use baylee_core::types::TypeSet;

    let (mut engine, spell, commander, ashaya) = choose_gush_return_pair(CASTER, ashaya(), false);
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
