//! Ace's Baseball Bat — {2} — Legendary Artifact — Equipment
//! Oracle: Equipped creature gets +3/+0.
//! Oracle: As long as equipped creature is attacking, it has first strike and must be blocked by a Dalek if able.
//! Oracle: Equip legendary creature {1}
//! Oracle: Equip {3}
//! Set: WHO #170 — Doctor Who | Scryfall ID: 5f1132b6-9db6-440c-9e0a-fae6c157e8a3 | Oracle ID: 3f47ec32-4ee9-4bc0-96f2-310a939cb973
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static LEGENDARY: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
]);

card!(
    index = index::ACE_S_BASEBALL_BAT,
    oracle_id = "3f47ec32-4ee9-4bc0-96f2-310a939cb973",
    scryfall_id = "5f1132b6-9db6-440c-9e0a-fae6c157e8a3",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ace's Baseball Bat",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(3, 0)),
        static_ability!(
            Filter::And(&[Filter::AttachedToBySource, Filter::Attacking]),
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE)
        ),
        static_ability!(
            Filter::And(&[Filter::AttachedToBySource, Filter::Attacking]),
            Modifier::Rule(StaticRule::InCombat(CombatRule::BlockedByOneOf(
                &Filter::HasSubtype(subtypes::creature::DALEK)
            )))
        ),
        activated!(
            cost!("{1}"),
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&LEGENDARY)
            }],
            timing = ActivationTiming::SorcerySpeed,
            target = Some(TargetSpec::Object(&LEGENDARY))
        ),
        equip!("{3}"),
    ],
);
