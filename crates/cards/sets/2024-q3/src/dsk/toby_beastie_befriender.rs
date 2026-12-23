//! Toby, Beastie Befriender — {2}{W} — Legendary Creature — Human Wizard
//! Oracle: When Toby enters, create a 4/4 white Beast creature token with "This token can't attack or block alone."
//! Oracle: As long as you control four or more creature tokens, creature tokens you control have flying.
//! Set: DSK #35 — Duskmourn: House of Horror | Scryfall ID: f33d3948-fe7b-4c3b-ab67-1022623fbb2b | Oracle ID: b4c27c89-fa50-4cf0-bf37-039732d16fef
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_CREATURE_TOKENS: Filter =
    Filter::And(&[Filter::CREATURE, Filter::IsToken, Filter::ControlledByYou]);

card!(
    index = index::TOBY_BEASTIE_BEFRIENDER,
    oracle_id = "b4c27c89-fa50-4cf0-bf37-039732d16fef",
    scryfall_id = "f33d3948-fe7b-4c3b-ab67-1022623fbb2b",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Toby, Beastie Befriender",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::BEAST_4_4_WHITE_LONELY
            }]
        ),
        static_ability!(
            YOUR_CREATURE_TOKENS,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::ControlCount(&YOUR_CREATURE_TOKENS, 4))
        ),
    ],
);
