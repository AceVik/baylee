//! Urza Assembles the Titans — {3}{W}{W} — Enchantment — Saga
//! Oracle: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
//! Oracle: I — Scry 4, then you may reveal the top card of your library. If a planeswalker card is revealed this way, put it into your hand.
//! Oracle: II — You may put a planeswalker card with mana value 6 or less from your hand onto the battlefield.
//! Oracle: III — You may activate the loyalty abilities of planeswalkers you control twice this turn rather than only once.
//! Set: DMU #37 — Dominaria United | Scryfall ID: 10a544d7-ead7-42fd-a35a-c1b672771d5b | Oracle ID: 0d406496-e1c3-4e1c-976c-618d5ad67d0b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_WALKER_OF_SIX: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::CmcAtMost(6)]);
static YOUR_PLANESWALKER: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);

card!(
    index = index::URZA_ASSEMBLES_THE_TITANS,
    oracle_id = "0d406496-e1c3-4e1c-976c-618d5ad67d0b",
    scryfall_id = "10a544d7-ead7-42fd-a35a-c1b672771d5b",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::READ_AHEAD,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Urza Assembles the Titans",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[
                Effect::scry(4),
                Effect::MayDo {
                    effects: &[Effect::RevealTopIf {
                        filter: &Filter::PLANESWALKER,
                        find: Find::HAND
                    }]
                }
            ]
        ),
        chapter!(
            2,
            &[Effect::PutFromHandOntoBattlefield {
                tapped: false,
                filter: &A_WALKER_OF_SIX,
                mana_value: None,
                optional: true
            }]
        ),
        chapter!(
            3,
            &[Effect::AddGlobalTempModifier {
                filter: &YOUR_PLANESWALKER,
                modifier: Modifier::Rule(StaticRule::LoyaltyTwice),
                duration: Duration::UntilEndOfTurn
            }]
        ),
    ],
);
