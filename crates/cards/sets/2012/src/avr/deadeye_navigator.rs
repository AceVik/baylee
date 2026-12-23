//! Deadeye Navigator — {4}{U}{U} — Creature — Spirit
//! Oracle: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
//! Oracle: As long as Deadeye Navigator is paired with another creature, each of those creatures has "{1}{U}: Exile this creature, then return it to the battlefield under your control."
//! Set: INR #59 — Innistrad Remastered | Scryfall ID: 4f0791b5-fdb4-4378-8fd3-7e7367ffc05c | Oracle ID: ebef6d84-b724-4a84-bcde-8eb6dc06717d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DEADEYE_NAVIGATOR,
    oracle_id = "ebef6d84-b724-4a84-bcde-8eb6dc06717d",
    scryfall_id = "4f0791b5-fdb4-4378-8fd3-7e7367ffc05c",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::SOULBOND,
    faces = &[face!(
        name = "Deadeye Navigator",
        mana_cost = mana!("{4}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[static_ability!(
        Filter::SOULBOND_PAIR,
        Modifier::GrantActivated {
            cost: cost!("{1}{U}"),
            effects: &[Effect::ExileSelfReturnAsFace {
                face: 0,
                owner_control: false
            }],
            mana_ability: false
        },
        condition = Some(Condition::IsPaired)
    ),],
);
