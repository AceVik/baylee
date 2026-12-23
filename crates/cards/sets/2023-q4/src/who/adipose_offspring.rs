//! Adipose Offspring — {3}{W} — Creature — Alien
//! Oracle: Emerge {5}{W} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
//! Oracle: When this creature enters, create a 2/2 white Alien creature token. If this creature's emerge cost was paid, instead create X of those tokens, where X is the sacrificed creature's toughness.
//! Set: WHO #10 — Doctor Who | Scryfall ID: 68f91092-b679-46c1-9f0c-3b286ee1d02f | Oracle ID: 1e21e57e-3bc9-41a8-9746-57b583a5ad63
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ADIPOSE_OFFSPRING,
    oracle_id = "1e21e57e-3bc9-41a8-9746-57b583a5ad63",
    scryfall_id = "68f91092-b679-46c1-9f0c-3b286ee1d02f",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Adipose Offspring",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ALIEN],
        power = Some(2),
        toughness = Some(2),
        emerge = Some(Emerge::creature(mana!("{5}{W}"))),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::IfCondition {
            condition: Condition::SourceMatches(&Filter::Emerged),
            then: &[Effect::CreateTokenN {
                token: &generated_tokens::ALIEN_2_2_WHITE,
                amount: Amount::SacrificedToughness
            }],
            otherwise: &[Effect::CreateToken {
                token: &generated_tokens::ALIEN_2_2_WHITE
            }]
        }]
    )],
);
