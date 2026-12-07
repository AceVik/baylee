//! Thieves' Tools as rules revision 0 plays it: "can't be blocked as long as
//! its power is 3 or less" is a keyword granted in layer 6, so the equipped
//! creature's power is read before counters and pumps apply (report
//! 01a23c74, Tetsuko Umezawa's reading; fixed in revision 1). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THIEVES_TOOLS,
    oracle_id = "7fe361ef-a168-4847-92a2-21c1661aac06",
    scryfall_id = "7c3faae3-a117-4d59-bc19-c85ceffe6021",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Thieves' Tools",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{2}")),
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::TREASURE
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::AttachedToBySource,
                Filter::PowerAtMost(3)
            ]),
            Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)
        ),
    ],
);
