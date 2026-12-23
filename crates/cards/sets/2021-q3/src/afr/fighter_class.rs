//! Fighter Class — {R}{W} — Enchantment — Class
//! Oracle: (Gain the next level as a sorcery to add its ability.)
//! Oracle: When this Class enters, search your library for an Equipment card, reveal it, put it into your hand, then shuffle.
//! Oracle: {1}{R}{W}: Level 2
//! Oracle: Equip abilities you activate cost {2} less to activate.
//! Oracle: {3}{R}{W}: Level 3
//! Oracle: Whenever a creature you control attacks, up to one target creature blocks it this combat if able.
//! Set: AFR #222 — Adventures in the Forgotten Realms | Scryfall ID: d54a8329-b940-42c9-8ace-1d74407d14cb | Oracle ID: 8a280ba8-6b7b-46dd-9c2b-6d0027cfff30
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static LEVEL_THREE: AbilityDef = triggered!(
    Trigger::Attacks(&Filter::YOUR_CREATURE),
    &[Effect::MustBlockIfAble {
        blocker: TargetSpec::Object(&Filter::CREATURE),
        attacker: TargetSpec::EventObject,
        this_combat_only: true
    }],
    targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
);

card!(
    index = index::FIGHTER_CLASS,
    oracle_id = "8a280ba8-6b7b-46dd-9c2b-6d0027cfff30",
    scryfall_id = "d54a8329-b940-42c9-8ace-1d74407d14cb",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fighter Class",
        mana_cost = mana!("{R}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::CLASS],
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibrary {
                filter: &Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
                finds: &[Find::HAND],
                optional: false
            }]
        ),
        activated!(
            cost!("{1}{R}{W}"),
            &[Effect::SetClassLevel(2)],
            timing = ActivationTiming::SorcerySpeed,
            condition = Some(Condition::ClassLevelExactly(1))
        ),
        static_ability!(
            Filter::ControlledByYou,
            Modifier::EquipCostsLess(2),
            condition = Some(Condition::ClassLevelAtLeast(2))
        ),
        activated!(
            cost!("{3}{R}{W}"),
            &[Effect::SetClassLevel(3)],
            timing = ActivationTiming::SorcerySpeed,
            condition = Some(Condition::ClassLevelExactly(2))
        ),
        static_ability!(
            Filter::This,
            Modifier::GrantTriggeredDefinition(&LEVEL_THREE),
            condition = Some(Condition::ClassLevelAtLeast(3))
        ),
    ],
);
