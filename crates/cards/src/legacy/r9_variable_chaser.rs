//! Variable Chaser // Arc of Fortune as rules revision 9 holds it: a player who
//! can't draw that many cards may still choose to. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::VARIABLE_CHASER,
    oracle_id = "67c603cc-ad66-4a1c-8386-5901c9c01bfb",
    scryfall_id = "e3afedb1-bf9d-4e31-9700-433514cc29b1",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Variable Chaser",
            mana_cost = mana!("{2}{U}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
            power = Some(2),
            toughness = Some(3),
            enter_modifiers = &[EnterModifier::Prepared],
            keywords = KeywordSet::FLYING.union(KeywordSet::PROWESS),
        ),
        face!(
            name = "Arc of Fortune",
            mana_cost = mana!("{2}{U}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(&[Effect::CaptureAffected {
                first: &[Effect::AskPlayers {
                    players: PlayerRel::EachPlayer,
                    needs: AskNeeds::Nothing
                }],
                then: &[
                    Effect::DiscardHand {
                        who: PlayerRel::RememberedPlayer
                    },
                    Effect::DrawCardsFor {
                        amount: Amount::Fixed(7),
                        who: PlayerRel::RememberedPlayer
                    }
                ]
            }]),],
        ),
    ],
    abilities = &[AbilityDef::Prepared {
        card: index::VARIABLE_CHASER,
        face: 1
    },],
);
