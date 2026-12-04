use super::*;
use crate::choice::{CastModeKind, NumberPrompt, TargetPrompt};
use crate::object::{Rider, Status};
use baylee_cards_dsl::{Filter, Modifier, ZoneRef, spell, static_ability};
use baylee_core::mana::ManaColor;

const SONG: u32 = 801_080;
const SINGER: u32 = 801_081;

static FIXED: &[AbilityDef] = &[
    spell!(&[Effect::draw(1)]),
    static_ability!(
        Filter::This,
        Modifier::HarmonizeCost(ManaCost::parse("{G}")),
        zone = ZoneRef::Graveyard
    ),
];

static VARIABLE: &[AbilityDef] = &[
    spell!(&[Effect::draw(1)]),
    static_ability!(
        Filter::This,
        Modifier::HarmonizeCost(ManaCost::parse("{X}{G}")),
        zone = ZoneRef::Graveyard
    ),
];

fn song_table(abilities: &'static [AbilityDef], power: i16) -> (Bench, ObjectId, ObjectId) {
    let song = card(
        SONG,
        face("Field Song", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        abilities,
    );
    let singer = card(
        SINGER,
        creature_face("Field Singer", "{1}{G}", power, 3),
        KeywordSet::EMPTY,
        &[],
    );
    let mut engine = bench(
        702_180,
        vec![song, singer],
        [Seat::with(&[SINGER]).holding(&[SONG]), Seat::default()],
    );
    to_main(&mut engine, me());
    let spell = the(&engine, ZoneLocation::Hand(me()), SONG);
    let creature = the(&engine, ZoneLocation::Battlefield, SINGER);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .unwrap();
    settle(&mut engine, me());
    assert!(
        engine
            .state
            .zones
            .contains(spell, ZoneLocation::Graveyard(me()))
    );
    engine.state.players[0].mana_pool.add(ManaColor::Green, 1);
    engine.refresh_offer();
    assert!(
        offer(&engine)
            .1
            .cast_ways
            .iter()
            .any(|(id, mode)| { *id == spell && matches!(mode.kind, CastModeKind::Harmonize(_)) })
    );
    (engine, spell, creature)
}

fn tap_for_harmonize(engine: &mut Bench, creature: ObjectId) {
    assert!(matches!(
        engine.pending(),
        Pending::ChooseTargets { options, min: 0, max: 1, reason: TargetPrompt::Harmonize { .. }, .. }
            if options.contains(&creature)
    ));
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![creature],
                players: vec![],
            },
        )
        .unwrap();
    assert!(
        engine
            .state
            .object(creature)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
}

#[test]
fn harmonize_taps_negative_power_with_no_generic_cost_and_exiles_on_departure() {
    for destination in [
        ZoneLocation::Graveyard(me()),
        ZoneLocation::Hand(me()),
        ZoneLocation::Library(me()),
    ] {
        let (mut engine, spell, creature) = song_table(FIXED, -2);
        engine
            .apply(me(), PlayerAction::CastSpell { card: spell })
            .unwrap();
        tap_for_harmonize(&mut engine, creature);
        let spell_obj = engine.state.object(spell).unwrap();
        assert!(spell_obj.riders.contains(&Rider::Harmonized));
        assert!(!spell_obj.riders.contains(&Rider::Flashback));
        engine
            .state
            .move_object(
                spell,
                destination,
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        assert!(
            engine
                .state
                .zones
                .contains(spell, ZoneLocation::Exile(me()))
        );
        assert!(
            !engine
                .state
                .object(spell)
                .unwrap()
                .riders
                .contains(&Rider::Harmonized)
        );
    }
}

#[test]
fn harmonize_uses_the_alternative_x_cost_and_retains_the_chosen_value() {
    let (mut engine, spell, creature) = song_table(VARIABLE, 3);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseNumber {
            reason: NumberPrompt::X,
            min: 0,
            max: 3,
            ..
        }
    ));
    engine.apply(me(), PlayerAction::ChooseNumber(3)).unwrap();
    tap_for_harmonize(&mut engine, creature);
    assert_eq!(engine.state.object(spell).unwrap().x_value, 3);
    settle(&mut engine, me());
    assert!(
        engine
            .state
            .zones
            .contains(spell, ZoneLocation::Exile(me()))
    );
}

#[test]
fn harmonize_offers_printed_and_granted_costs_and_allows_declining_the_tap() {
    let abilities = Box::leak(vec![FIXED[0], FIXED[1], VARIABLE[1]].into_boxed_slice());
    let (mut engine, spell, creature) = song_table(abilities, 3);
    let granted = crate::effects::EffectFilter::object(&engine.state, spell);
    engine
        .state
        .effects
        .register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: None,
            controller: me(),
            layer: baylee_cards_dsl::Layer::Ability,
            filter: granted,
            modifier: Modifier::GrantsHarmonizeManaCost,
            timestamp: 0,
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
            origin: crate::effects::EffectOrigin::Resolution,
        });
    engine.refresh_offer();
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .unwrap();
    let Pending::ChooseCastMode { options, .. } = engine.pending() else {
        panic!("each printable cost reaches the casting menu");
    };
    assert_eq!(options.len(), 3);
    assert!(options.iter().any(
        |option| option.kind == CastModeKind::Harmonize(None) && option.cost == ManaCost::ZERO
    ));
    assert!(
        options
            .iter()
            .any(|option| option.cost == ManaCost::parse("{X}{G}"))
    );
    let fixed = options
        .iter()
        .position(|option| option.cost == ManaCost::parse("{G}"))
        .unwrap();
    engine.apply(me(), PlayerAction::ChooseMode(fixed)).unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseTargets {
            min: 0,
            max: 1,
            reason: TargetPrompt::Harmonize { generic: 0 },
            ..
        }
    ));
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .unwrap();
    assert!(
        !engine
            .state
            .object(creature)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    settle(&mut engine, me());
    assert!(
        engine
            .state
            .zones
            .contains(spell, ZoneLocation::Exile(me()))
    );
}
