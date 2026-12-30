//! Growth Cycle as rules revision 8 holds it: The count included other players'
//! graveyards. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static COUNT1: Filter = Filter::Named("Growth Cycle");

card!(
    index = index::GROWTH_CYCLE,
    oracle_id = "ec714e79-10ec-43ea-a0ff-f8c9083fe015",
    scryfall_id = "1e619121-f2e8-4da5-8652-a2b5dae2e55c",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Growth Cycle",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::PumpTarget {
                power: Amount::Times {
                    base: &Amount::CountOf {
                        filter: &COUNT1,
                        zone: ZoneSel::GraveyardAll
                    },
                    factor: 2
                },
                toughness: Amount::Times {
                    base: &Amount::CountOf {
                        filter: &COUNT1,
                        zone: ZoneSel::GraveyardAll
                    },
                    factor: 2
                },
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
