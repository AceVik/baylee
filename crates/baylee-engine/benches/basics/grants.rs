//! A board on which one creature gives every other a triggered ability, as
//! three instructions resolve and as all of it dies.

use super::{CardLookup, Engine, GamePreset, Pending, PlayerAction, card_index, preset};
use baylee_cards_dsl::{
    AbilityDef, Amount, CardDef, Cost, Effect, FaceDef, Filter, Modifier, Trigger, activated,
    static_ability, triggered,
};
use baylee_core::ids::{CardIndex, EffectId, ObjectId, PlayerId, PrintRef};
use baylee_core::preset::{DeckEntry, RULES_REVISION};
use baylee_core::types::TypeSet;
use baylee_engine::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use baylee_engine::zone::ZoneLocation;
use criterion::{BatchSize, Criterion};

const LORD: CardIndex = CardIndex::new(99_901);
const HAND: CardIndex = CardIndex::new(99_902);
const LIFE: &[Effect] = &[Effect::GainLife {
    amount: Amount::Fixed(1),
}];
const THREE: &[Effect] = &[LIFE[0], LIFE[0], LIFE[0]];
const WRATH: &[Effect] = &[Effect::destroy_all(&Filter::CREATURE)];
static LAST_WORDS: AbilityDef = triggered!(Trigger::Dies(&Filter::This), LIFE);
/// "Creatures you control have "When this creature dies, you gain 1 life.""
static LORDLY: CardDef = CardDef {
    index: LORD,
    faces: &[FaceDef {
        name: "Lord",
        types: TypeSet::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..FaceDef::DEFAULT
    }],
    abilities: &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::GrantTriggeredDefinition(&LAST_WORDS)
    )],
    ..CardDef::DEFAULT
};
/// "{0}: You gain 1 life. You gain 1 life. You gain 1 life." and "{0}: Destroy
/// all creatures."
static HANDY: CardDef = CardDef {
    index: HAND,
    faces: &[FaceDef {
        name: "Hand",
        types: TypeSet::ARTIFACT,
        ..FaceDef::DEFAULT
    }],
    abilities: &[activated!(Cost::FREE, THREE), activated!(Cost::FREE, WRATH)],
    ..CardDef::DEFAULT
};

struct WithLord;

impl CardLookup for WithLord {
    fn card(&self, index: CardIndex) -> Option<&'static CardDef> {
        match index {
            LORD => Some(&LORDLY),
            HAND => Some(&HANDY),
            _ => baylee_cards::by_index(index),
        }
    }
}

/// Seat 0 in its main phase with sixty vanilla creatures and what uses them.
fn board(lord: bool, individual: bool) -> (Engine<WithLord>, ObjectId) {
    let quiet = card_index("68954295-54e3-4303-a6bc-fc4547a4e3a3");
    let entry = |card| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card,
        print: PrintRef::new(0),
    };
    let mut preset: GamePreset = preset(42);
    preset.house_rules.rules_revision = RULES_REVISION;
    preset.seats[0].capabilities.dev_commands = individual;
    let mut cards = vec![entry(HAND)];
    cards.extend(lord.then(|| entry(LORD)));
    cards.extend((0..60).map(|_| entry(quiet)));
    preset.seats[0].starting_battlefield = cards;
    let mut engine = Engine::new(&preset, WithLord).expect("the game starts");
    while let Pending::Mulligan { player, .. } = engine.pending().clone() {
        let keep = PlayerAction::MulliganKeep;
        engine.apply(player, keep).expect("a hand is kept");
    }
    let field = engine.state().zones.list(ZoneLocation::Battlefield);
    let is_hand = |id: &&ObjectId| {
        let object = engine.state().object(**id).expect("on the battlefield");
        object.card.is_some_and(|card| card.index == HAND)
    };
    let hand = *field.iter().find(is_hand).expect("the Hand");
    if individual {
        let seat = PlayerId::new(0);
        let state = engine
            .dev_state_mut(seat)
            .expect("the bench may seed grants");
        let creatures = state
            .battlefield_seen()
            .filter(|id| *id != hand)
            .collect::<Vec<_>>();
        assert_eq!(creatures.len(), 60);
        for id in creatures {
            let timestamp = state.next_timestamp();
            state.effects.register(ContinuousEffect {
                id: EffectId::new(0),
                source: Some(hand),
                controller: seat,
                origin: EffectOrigin::Resolution,
                layer: baylee_cards_dsl::Layer::Ability,
                timestamp,
                duration: baylee_cards_dsl::Duration::Indefinitely,
                filter: EffectFilter::object(state, id),
                modifier: Modifier::GrantTriggeredDefinition(&LAST_WORDS),
            });
        }
        engine.refresh_offer();
    }
    (engine, hand)
}

pub fn bench(c: &mut Criterion) {
    for (ability_index, deed) in [(0, "three_instructions"), (1, "wrath_60")] {
        for (lord, individual, with) in [
            (false, false, "no_lord"),
            (true, false, "a_lord"),
            (false, true, "individual"),
        ] {
            let set_up = || board(lord, individual);
            c.bench_function(&format!("grants/{deed}/{with}"), |b| {
                b.iter_batched(
                    set_up,
                    |(mut engine, source)| {
                        let deed = PlayerAction::ActivateAbility {
                            source,
                            ability_index,
                        };
                        engine.apply(PlayerId::new(0), deed).expect("it is offered");
                        for _ in 0..2 {
                            let Pending::Priority { player, .. } = engine.pending().clone() else {
                                panic!("the ability waits for both to pass");
                            };
                            let pass = PlayerAction::PassPriority;
                            engine.apply(player, pass).expect("a pass");
                        }
                        engine
                    },
                    BatchSize::LargeInput,
                );
            });
        }
    }
}
