//! Ward of Lights as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHOSEN_COLOR_NOT_THIS: Filter =
    Filter::And(&[Filter::OfSourceChosenColor, Filter::Not(&Filter::This)]);

card!(
    index = index::WARD_OF_LIGHTS,
    oracle_id = "edc05b33-2bfa-4692-bb3b-26b7cf111ce8",
    scryfall_id = "6d389daf-c7d8-4bd1-b4ea-5082f5d280c0",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "cast at sorcery speed only: the optional flash is not played, since nothing says that casting it any time a sorcery couldn't have been cast makes its controller sacrifice it at the beginning of the next cleanup step, and flash without that sacrifice would be stronger than printed; enchant creature, the color chosen as it enters and protection from that color (this Aura stays) are played",
    ),
    faces = &[face!(
        name = "Ward of Lights",
        mana_cost = mana!("{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
        enter_modifiers = &[EnterModifier::ChooseColor],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ProtectionFrom(&CHOSEN_COLOR_NOT_THIS)
        ),
    ],
);
