//! Wan Shi Tong, Librarian as rules revision 5 holds it: The ability triggered
//! even when an opponent searched another player's library. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WAN_SHI_TONG_LIBRARIAN,
    oracle_id = "2bace3ea-7d28-4a1c-857a-d3c3a1c11b59",
    scryfall_id = "e20da6b5-1057-4a28-9e85-07de714e262f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLASH
        .union(KeywordSet::FLYING)
        .union(KeywordSet::VIGILANCE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wan Shi Tong, Librarian",
        mana_cost = mana!("{X}{U}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::BIRD, subtypes::creature::SPIRIT],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::AddCounterSource {
                    kind: CounterKind::P1P1,
                    amount: Amount::X,
                },
                Effect::DrawCards {
                    amount: Amount::Half {
                        base: &Amount::X,
                        round_up: false,
                    },
                },
            ],
        ),
        triggered!(
            Trigger::SearchesLibrary(PlayerRel::Opponent),
            &[
                Effect::AddCounterSource {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1),
                },
                Effect::draw(1),
            ],
        ),
    ],
);
