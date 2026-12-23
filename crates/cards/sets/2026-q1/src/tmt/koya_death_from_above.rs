//! Koya, Death from Above — {2}{W} — Legendary Creature — Mutant Ninja Bird
//! Oracle: Flying
//! Oracle: When Koya enters, exile up to one other target creature. At the beginning of the next end step, you may pay {3}{B}. If you don't, return that card to the battlefield under its owner's control.
//! Set: TMT #11 — Teenage Mutant Ninja Turtles | Scryfall ID: 7a4f1ccc-2225-4cd0-abef-0eb7a8eae9cf | Oracle ID: e7cd87d4-028c-49d9-9416-69f57e7dfec5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KOYA_DEATH_FROM_ABOVE,
    oracle_id = "e7cd87d4-028c-49d9-9416-69f57e7dfec5",
    scryfall_id = "7a4f1ccc-2225-4cd0-abef-0eb7a8eae9cf",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Koya, Death from Above",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::MUTANT,
            subtypes::creature::NINJA,
            subtypes::creature::BIRD
        ],
        power = Some(2),
        toughness = Some(1)
    )],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::exile(TargetSpec::Object(&Filter::ANOTHER_CREATURE)),
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachExiledThisWay,
                effects: &[Effect::PlayerMayPayManaOr {
                    player: PlayerRel::You,
                    cost: mana!("{3}{B}"),
                    effect: &Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: true,
                        tapped: false,
                        face: None,
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }
                }]
            }
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(
            &Filter::ANOTHER_CREATURE
        )))
    )],
);
