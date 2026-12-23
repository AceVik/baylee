//! Case File Auditor — {2}{W} — Creature — Human Detective
//! Oracle: When this creature enters and whenever you solve a Case, look at the top six cards of your library. You may reveal an enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! Oracle: You may spend mana as though it were mana of any color to cast Case spells.
//! Set: MKM #7 — Murders at Karlov Manor | Scryfall ID: 70a52038-9d1c-4be1-8dbe-6f0ee916ba94 | Oracle ID: 8c612741-2b30-43b3-bd3f-7df19662d298
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CASES: Filter = Filter::HasSubtype(subtypes::enchantment::CASE);

card!(
    index = index::CASE_FILE_AUDITOR,
    oracle_id = "8c612741-2b30-43b3-bd3f-7df19662d298",
    scryfall_id = "70a52038-9d1c-4be1-8dbe-6f0ee916ba94",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Case File Auditor",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::DETECTIVE],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::AnyOf(&[
                Trigger::ETB,
                Trigger::Performs {
                    action: KeywordAction::SolveCase,
                    who: PlayerRel::You,
                    filter: &Filter::Any
                },
            ]),
            &[Effect::LookAtTopFind {
                found: Find::HAND,
                count: 6,
                filter: &Filter::ENCHANTMENT,
                random: true
            }]
        ),
        static_ability!(
            Filter::Any,
            Modifier::SpendManaOn {
                filter: &CASES,
                spells: true,
                abilities: false,
                from: None,
                any_type: false
            }
        ),
    ],
);
