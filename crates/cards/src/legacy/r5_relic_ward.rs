//! Relic Ward as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RELIC_WARD,
    oracle_id = "c6321de2-80b0-4679-93cf-97df75344e97",
    scryfall_id = "f0459667-b7da-43bd-b981-0e515432d147",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "enchants an artifact and gives it shroud, cast at sorcery speed only; casting it as though it had flash, with the sacrifice at the next cleanup step when it is cast at a time a sorcery couldn't have been cast, is not supported (flash is left off, since without the sacrifice it would be stronger than printed)"
    ),
    faces = &[face!(
        name = "Relic Ward",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::ARTIFACT),
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT))),
        ),
        static_ability!(
            Filter::And(&[Filter::ARTIFACT, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::SHROUD),
        ),
    ],
);
