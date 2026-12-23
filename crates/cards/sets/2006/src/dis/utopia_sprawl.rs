//! Utopia Sprawl — {G} — Enchantment — Aura
//! Oracle: Enchant Forest
//! Oracle: As this Aura enters, choose a color.
//! Oracle: Whenever enchanted Forest is tapped for mana, its controller adds an additional one mana of the chosen color.
//! Set: RVR #159 — Ravnica Remastered | Scryfall ID: 5ea568df-04a1-4012-98ec-ba75e189e0ca | Oracle ID: 00d8efa6-a2d9-4249-8da7-b45173675329
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_FOREST: Filter = Filter::HasSubtype(subtypes::land::FOREST);

card!(
    index = index::UTOPIA_SPRAWL,
    oracle_id = "00d8efa6-a2d9-4249-8da7-b45173675329",
    scryfall_id = "5ea568df-04a1-4012-98ec-ba75e189e0ca",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Utopia Sprawl",
        mana_cost = mana!("{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
        enter_modifiers = &[EnterModifier::ChooseColor],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&A_FOREST)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&A_FOREST)))
        ),
        triggered!(
            Trigger::TappedForMana {
                by: PlayerRel::EachPlayer,
                filter: &Filter::AttachedToBySource
            },
            &[Effect::AddManaChoiceFor {
                who: PlayerRel::ControllerOfEvent,
                source: ManaSource::Chosen,
                amount: Amount::Fixed(1),
                distribution: ManaDistribution::OneColor,
                restriction: None
            }]
        ),
    ],
);
