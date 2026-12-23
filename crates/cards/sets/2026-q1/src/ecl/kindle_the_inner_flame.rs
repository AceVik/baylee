//! Kindle the Inner Flame — {3}{R} — Kindred Sorcery — Elemental
//! Oracle: Create a token that's a copy of target creature you control, except it has haste and "At the beginning of the end step, sacrifice this token."
//! Oracle: Flashback—{1}{R}, Behold three Elementals. (You may cast this card from your graveyard for its flashback cost. Then exile it. To behold an Elemental, choose an Elemental you control or reveal an Elemental card from your hand.)
//! Set: ECL #147 — Lorwyn Eclipsed | Scryfall ID: 9a2adcea-f6b1-4611-b8b8-f19fdee2c571 | Oracle ID: c7ca6371-73bb-4717-a148-0804b8f4c1e6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ELEMENTAL: Filter = Filter::HasSubtype(subtypes::creature::ELEMENTAL);

card!(
    index = index::KINDLE_THE_INNER_FLAME,
    oracle_id = "c7ca6371-73bb-4717-a148-0804b8f4c1e6",
    scryfall_id = "9a2adcea-f6b1-4611-b8b8-f19fdee2c571",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kindle the Inner Flame",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::KINDRED.union(TypeSet::SORCERY),
        subtypes = &[subtypes::creature::ELEMENTAL],
        flashback = Some(mana!("{1}{R}")),
        flashback_parts = &[
            CostPart::Behold(&ELEMENTAL),
            CostPart::Behold(&ELEMENTAL),
            CostPart::Behold(&ELEMENTAL)
        ]
    )],
    abilities = &[spell!(
        &[Effect::CreateTokenCopyOfTarget {
            mods: &[
                CopyMod::AddKeyword(KeywordSet::HASTE),
                CopyMod::GrantAbility(&triggered!(
                    Trigger::StepBegin {
                        step: StepKind::End,
                        whose: PlayerRel::EachPlayer
                    },
                    &[Effect::SacrificeSelf]
                ))
            ],
            sacrifice_at_next_end_step: false
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    )],
);
