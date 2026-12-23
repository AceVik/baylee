//! The Tarrasque — {6}{G}{G}{G} — Legendary Creature — Dinosaur
//! Oracle: The Tarrasque has haste and ward {10} as long as it was cast.
//! Oracle: Whenever The Tarrasque attacks, it fights target creature defending player controls.
//! Set: AFR #207 — Adventures in the Forgotten Realms | Scryfall ID: 8a26fa15-d81f-4152-ae33-e91aa276b3fc | Oracle ID: bfd66214-e576-4a7e-8559-4e4e51d56b98
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CAST_TARRASQUE: Filter = Filter::And(&[Filter::This, Filter::WasCast]);

static DEFENDERS_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByDefendingPlayer]);

card!(
    index = index::THE_TARRASQUE,
    oracle_id = "bfd66214-e576-4a7e-8559-4e4e51d56b98",
    scryfall_id = "8a26fa15-d81f-4152-ae33-e91aa276b3fc",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Tarrasque",
        mana_cost = mana!("{6}{G}{G}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(10),
        toughness = Some(10),
    ),],
    abilities = &[
        static_ability!(CAST_TARRASQUE, Modifier::AddKeyword(KeywordSet::HASTE)),
        static_ability!(
            CAST_TARRASQUE,
            Modifier::GrantTriggered {
                trigger: Trigger::Ward,
                effects: &[Effect::PlayerMayPayOr {
                    player: PlayerRel::ControllerOfTarget,
                    mana: Amount::Fixed(10),
                    effect: &Effect::CounterTargetSpellOrAbility
                }],
                target: None
            }
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::Fight {
                fighter: TargetSlot::This,
                foe: TargetSlot::First
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&DEFENDERS_CREATURE)))
        ),
    ],
);
