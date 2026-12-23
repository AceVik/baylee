//! Snort as rules revision 5 holds it: a player who may not draw is
//! asked too. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy
//! of the definition from before the fix, so a record from before it replays with
//! the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SNORT,
    oracle_id = "ab94985c-5a3e-42c7-be10-29c5b638346b",
    scryfall_id = "46f1179d-6e48-46ed-ab41-abddace7b5d4",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Snort",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{5}{R}")),
    ),],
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
                amount: Amount::Fixed(5),
                who: PlayerRel::RememberedPlayer
            },
            Effect::DealDamage {
                amount: Amount::Fixed(5),
                target: TargetSpec::Player(PlayerRel::RememberedOpponent)
            }
        ]
    }]),],
);
