//! Radiant Grace // Radiant Restraints — {W} — Enchantment — Aura // Enchantment — Aura Curse
//! Oracle: Enchant creature
//! Oracle: Enchanted creature gets +1/+0 and has vigilance.
//! Oracle: When enchanted creature dies, return this card to the battlefield transformed under your control attached to target opponent.
//! Oracle: Enchant player
//! Oracle: Creatures enchanted player controls enter tapped.
//! Set: VOW #31 — Innistrad: Crimson Vow | Scryfall ID: 4a708243-42a1-4fa7-8b0b-9d5163da84bb | Oracle ID: 93cddbad-92ef-4b30-a0e7-981aee714bce
//! Face: Radiant Grace — {W} — Enchantment — Aura
//! Face: Radiant Restraints —  — Enchantment — Aura Curse
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANTED: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);
static THEIR_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByEnchantedPlayer]);

card!(
    index = index::RADIANT_GRACE,
    oracle_id = "93cddbad-92ef-4b30-a0e7-981aee714bce",
    scryfall_id = "4a708243-42a1-4fa7-8b0b-9d5163da84bb",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Radiant Grace",
            mana_cost = mana!("{W}"),
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::AURA],
            abilities = &[
                spell!(
                    &[Effect::AttachSelf {
                        target: TargetSpec::Object(&Filter::CREATURE)
                    }],
                    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
                ),
                static_ability!(ENCHANTED, Modifier::ModifyPT(1, 0)),
                static_ability!(ENCHANTED, Modifier::AddKeyword(KeywordSet::VIGILANCE)),
                triggered!(
                    Trigger::Dies(&Filter::AttachedToBySource),
                    &[Effect::ReturnSourceAttachedAs {
                        face: 1,
                        host: TargetSpec::AnyOpponent
                    }],
                    targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
                ),
            ],
        ),
        face!(
            name = "Radiant Restraints",
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
            abilities = &[
                spell!(
                    &[Effect::AttachSelf {
                        target: TargetSpec::AnyPlayer
                    }],
                    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
                ),
                AbilityDef::Replacement(ReplacementRule::EnterTapped(&THEIR_CREATURE)),
            ],
            castable_from_hand = false,
        ),
    ],
);
