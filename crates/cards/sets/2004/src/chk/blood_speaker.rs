//! Blood Speaker — {3}{B} — Creature — Ogre Shaman
//! Oracle: At the beginning of your upkeep, you may sacrifice this creature. If you do, search your library for a Demon card, reveal that card, put it into your hand, then shuffle.
//! Oracle: Whenever a Demon you control enters, return this card from your graveyard to your hand.
//! Set: CHK #103 — Champions of Kamigawa | Scryfall ID: f218bb94-d5a2-41f6-8bca-b689dcd09a43 | Oracle ID: 2659c0ea-9ae0-4be3-b9f7-5a38230815ad
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::HasSubtype(subtypes::creature::DEMON);

static TRIGGER2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DEMON),
    Filter::ControlledByYou,
]);

card!(
    index = index::BLOOD_SPEAKER,
    oracle_id = "2659c0ea-9ae0-4be3-b9f7-5a38230815ad",
    scryfall_id = "f218bb94-d5a2-41f6-8bca-b689dcd09a43",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Blood Speaker",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::OGRE, subtypes::creature::SHAMAN],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                cost: &CostPart::Sacrifice(&Filter::This),
                effect: &Effect::SearchLibrary {
                    filter: &SEARCH1,
                    finds: &[Find::HAND],
                    optional: false
                }
            }]
        ),
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER2),
            &[Effect::bounce(TargetSpec::ThisObject)],
            zone = TriggerZone::Graveyard
        ),
    ],
);
