//! Sentinel's Mark — {1}{W} — Enchantment — Aura
//! Oracle: Flash
//! Oracle: Enchant creature
//! Oracle: Enchanted creature gets +1/+2 and has vigilance.
//! Oracle: Addendum — When this Aura enters, if you cast it during your main phase, enchanted creature gains lifelink until end of turn.
//! Set: RNA #20 — Ravnica Allegiance | Scryfall ID: e6f4f661-ee4b-4fa5-99c4-106731d117ce | Oracle ID: ac34bc09-ba8a-4bfb-bc45-e9c3e4d7bdc0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// Entering in a main phase of yours, having been cast by you, is being cast in
/// it: a phase does not end with the spell still on the stack.
static CAST_IN_YOUR_MAIN_PHASE: Condition = Condition::All(&[
    Condition::SourceWasCastByYou,
    Condition::YourTurn,
    Condition::Not(&Condition::BeforeStep(StepKind::FirstMain)),
    Condition::BeforeStep(StepKind::End),
    Condition::Not(&Condition::DuringCombat),
]);

card!(
    index = index::SENTINEL_S_MARK,
    oracle_id = "ac34bc09-ba8a-4bfb-bc45-e9c3e4d7bdc0",
    scryfall_id = "e6f4f661-ee4b-4fa5-99c4-106731d117ce",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sentinel's Mark",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 2)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::VIGILANCE)
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::PumpFilter {
                filter: &Filter::AttachedToBySource,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::LIFELINK,
                duration: Duration::UntilEndOfTurn
            }],
            condition = Some(CAST_IN_YOUR_MAIN_PHASE)
        ),
    ],
);
