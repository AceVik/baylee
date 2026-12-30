//! Spirit Bonds as rules revision 7 holds it: its target had to be the player's
//! own, though the card does not say whose. Fixed in revision 8
//! (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::IsToken),
    Filter::ControlledByYou,
]);

static TARGET2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::SPIRIT)),
    Filter::ControlledByYou,
]);

static COST3: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SPIRIT),
    Filter::ControlledByYou,
]);

card!(
    index = index::SPIRIT_BONDS,
    oracle_id = "f41ea1b5-2c31-43fa-b142-244add1efd35",
    scryfall_id = "aa2a3aaa-e78a-48cc-b7d3-7f65e467054c",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Spirit Bonds",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::PlayerMayPayManaThen {
                player: PlayerRel::You,
                cost: mana!("{W}"),
                effects: &[Effect::CreateToken {
                    token: &generated_tokens::SPIRIT_1_1_WHITE_FLYING
                }]
            }]
        ),
        activated!(
            cost!("{1}{W}", Sacrifice(&COST3)),
            &[Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::INDESTRUCTIBLE,
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&TARGET2))
        ),
    ],
);
