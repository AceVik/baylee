//! Conformer Shuriken as rules revision 2 holds it: its +1/+1 counter line
//! followed the ability's target instead of going on the card itself. The
//! reader has written the source since Nurturing Pixie's rule (06.12.2026);
//! this file was not regenerated until the full run of 17.12.2026. Fixed in
//! revision 3 (`COMPAT(rules_revision 3)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByDefendingPlayer]);

static GRANTED_TRIGGER_2: AbilityDef = triggered!(
    Trigger::Attacks(&Filter::This),
    &[
        Effect::TapTarget,
        Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Difference {
                left: &Amount::TargetPower,
                right: &Amount::SourcePower
            }
        }
    ],
    targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
);

card!(
    index = index::CONFORMER_SHURIKEN,
    oracle_id = "8e7681ba-6412-4165-b374-5636feec216d",
    scryfall_id = "019615fa-4bec-41e8-9c4c-2c6f91bdefb2",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Conformer Shuriken",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{2}")),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_2)
        ),
    ],
);
