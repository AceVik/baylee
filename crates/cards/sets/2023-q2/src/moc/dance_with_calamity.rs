//! Dance with Calamity — {7}{R} — Sorcery
//! Oracle: Shuffle your library. As many times as you choose, you may exile the top card of your library. If the total mana value of the cards exiled this way is 13 or less, you may cast any number of spells from among those cards without paying their mana costs.
//! Set: SOC #243 — Secrets of Strixhaven Commander | Scryfall ID: 69f34a40-30f8-4fdd-bb21-79171ba2f00d | Oracle ID: 615b4189-e800-408b-99e0-71ae7089b937
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static SPELL_AMONG_THEM: Filter = Filter::And(&[Filter::IsRemembered, Filter::NONLAND]);

card!(
    index = index::DANCE_WITH_CALAMITY,
    oracle_id = "615b4189-e800-408b-99e0-71ae7089b937",
    scryfall_id = "69f34a40-30f8-4fdd-bb21-79171ba2f00d",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dance with Calamity",
        mana_cost = mana!("{7}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::ShuffleLibrary {
            who: PlayerRel::You
        },
        Effect::CaptureAffected {
            first: &[Effect::RepeatProcess {
                effects: &[Effect::ExileTop {
                    who: PlayerRel::You,
                    count: Amount::Fixed(1)
                }],
                max_times: None,
                pre_condition: None,
                post_condition: None,
                optional: true,
                optional_before_first: true,
                per_pass_this_way: false
            }],
            then: &[Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::RememberedManaValue,
                    op: AmountCmp::AtMost,
                    right: &Amount::Fixed(13)
                },
                then: &[Effect::Play {
                    source: PlaySource::Zone {
                        zone: ZoneRef::Exile,
                        owner: PlayerRel::You
                    },
                    filter: &SPELL_AMONG_THEM,
                    controller: PlayerRel::You,
                    count: PlayCount::All,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }],
                otherwise: &[]
            }]
        }
    ]),],
);
