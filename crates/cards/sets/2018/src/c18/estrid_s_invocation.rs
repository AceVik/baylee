//! Estrid's Invocation — {2}{U} — Enchantment
//! Oracle: You may have this enchantment enter as a copy of an enchantment you control, except it has "At the beginning of your upkeep, you may exile this enchantment. If you do, return it to the battlefield under its owner's control."
//! Set: MH3 #269 — Modern Horizons 3 | Scryfall ID: 8920e7e4-d89e-4ff9-8922-27fdc2f8ed6e | Oracle ID: 7f5f10ee-6428-4053-8824-3bc70420ec2c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_ENCHANTMENT: Filter = Filter::And(&[Filter::ENCHANTMENT, Filter::ControlledByYou]);

/// Its own words, which every copy of it has too (CR 707.9a).
static BLINKS_AT_UPKEEP: AbilityDef = triggered!(
    Trigger::StepBegin {
        step: StepKind::Upkeep,
        whose: PlayerRel::You
    },
    &[Effect::MayDo {
        effects: &[Effect::MoveAndModify {
            subject: MoveSubject::Target(TargetSpec::ThisObject),
            expected_origin: Some(ZoneRef::Battlefield),
            blink: true,
            owner_control: true,
            tapped: false,
            face: None,
            counters: None,
            modifiers: &[],
            duration: Duration::Indefinitely,
            attach_source: false,
            when_source_leaves: None
        }]
    }]
);

card!(
    index = index::ESTRID_S_INVOCATION,
    oracle_id = "7f5f10ee-6428-4053-8824-3bc70420ec2c",
    scryfall_id = "8920e7e4-d89e-4ff9-8922-27fdc2f8ed6e",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Estrid's Invocation",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[AbilityDef::CopyOnEnter {
        target: TargetSpec::Object(&YOUR_ENCHANTMENT),
        mods: &[CopyMod::GrantAbility(&BLINKS_AT_UPKEEP)]
    },],
);
