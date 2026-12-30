//! Szarel, Genesis Shepherd as rules revision 7 holds it: its target had to be
//! the player's own, though the card does not say whose. Fixed in revision 8
//! (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::Another, Filter::Not(&Filter::IsToken)]);

static TARGET2: Filter = Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

card!(
    index = index::SZAREL_GENESIS_SHEPHERD,
    oracle_id = "1f3c3365-7dc8-47e1-b304-2a09aa229292",
    scryfall_id = "89b61123-b10f-4bcf-b5f9-1f302f9b22d1",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Szarel, Genesis Shepherd",
        mana_cost = mana!("{2}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::INSECT, subtypes::creature::DRUID],
        power = Some(2),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::PlayLandsFromGraveyard),
        triggered!(
            Trigger::Sacrificed {
                who: PlayerRel::You,
                filter: &TRIGGER1
            },
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::SourcePower
            }],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET2))),
            condition = Some(Condition::YourTurn)
        ),
    ],
);
