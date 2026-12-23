//! Mul Daya Channelers — {1}{G}{G} — Creature — Elf Druid Shaman
//! Oracle: Play with the top card of your library revealed.
//! Oracle: As long as the top card of your library is a creature card, this creature gets +3/+3.
//! Oracle: As long as the top card of your library is a land card, this creature has "{T}: Add two mana of any one color."
//! Set: ROE #198 — Rise of the Eldrazi | Scryfall ID: 5d362c3b-f9e1-476b-b5fd-d1292bbc257c | Oracle ID: d3daca53-d40e-4537-a16a-f1e97333bc87
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MUL_DAYA_CHANNELERS,
    oracle_id = "d3daca53-d40e-4537-a16a-f1e97333bc87",
    scryfall_id = "5d362c3b-f9e1-476b-b5fd-d1292bbc257c",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mul Daya Channelers",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::ELF,
            subtypes::creature::DRUID,
            subtypes::creature::SHAMAN
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::RevealLibraryTop),
        static_ability!(
            Filter::This,
            Modifier::ModifyPT(3, 3),
            condition = Some(Condition::TopCardOfYourLibrary(&Filter::CREATURE))
        ),
        static_ability!(
            Filter::This,
            Modifier::GrantActivated {
                cost: Cost::TAP,
                effects: &[Effect::mana_choice_dynamic(
                    ALL_MANA_COLORS,
                    Amount::Fixed(2)
                )],
                mana_ability: true
            },
            condition = Some(Condition::TopCardOfYourLibrary(&Filter::LAND))
        ),
    ],
);
