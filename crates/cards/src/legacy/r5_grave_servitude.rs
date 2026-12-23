//! Grave Servitude as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANTED_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);

card!(
    index = index::GRAVE_SERVITUDE,
    oracle_id = "6f54e7ea-bb87-4ce0-96b6-4fc82605ed2a",
    scryfall_id = "fbe072da-0524-492b-af3d-7c2600e915ab",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Partial(
        "enchants target creature, giving it +3/-1 and making it black, but only at sorcery speed: flash is left off because its drawback (the Aura is sacrificed at the beginning of the next cleanup step if cast when a sorcery couldn't have been cast) cannot be said, and flash without it would be stronger than printed",
    ),
    faces = &[face!(
        name = "Grave Servitude",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
        static_ability!(ENCHANTED_CREATURE, Modifier::ModifyPT(3, -1)),
        static_ability!(
            ENCHANTED_CREATURE,
            Modifier::SetColor(ColorSet::from_slice(&[Color::Black])),
        ),
    ],
);
