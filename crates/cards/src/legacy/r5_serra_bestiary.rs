//! Serra Bestiary as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const ENCHANTED_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);

card!(
    index = index::SERRA_BESTIARY,
    oracle_id = "320d8f2b-005d-4769-80d2-f46d96afffe7",
    scryfall_id = "fdc856b2-c84a-41a1-835e-b8261f0a3fe8",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "'its activated abilities with {T} in their costs can't be activated' is not in Modifier (CantActivate forbids all activated abilities, not only those with {T} in the cost); the Aura only stops the enchanted creature attacking and blocking, and the upkeep sacrifice unless {W}{W} is paid works"
    ),
    faces = &[face!(
        name = "Serra Bestiary",
        mana_cost = mana!("{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You,
            },
            &[Effect::PlayerMayPayManaOr {
                player: PlayerRel::You,
                cost: mana!("{W}{W}"),
                effect: &Effect::SacrificeSelf,
            }]
        ),
        static_ability!(
            ENCHANTED_CREATURE,
            Modifier::AddKeyword(KeywordSet::CANT_ATTACK.union(KeywordSet::CANT_BLOCK))
        ),
        // NOT SUPPORTED: "its activated abilities with {T} in their costs can't be activated". `Modifier::CantActivate` forbids every activated ability of the creature, abilities without {T} in their costs included, which is more than printed, so the lock is left off: the enchanted creature can still use its {T} abilities.
    ],
);
