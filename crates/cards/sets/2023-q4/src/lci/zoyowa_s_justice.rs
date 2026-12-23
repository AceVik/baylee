//! Zoyowa's Justice — {1}{R} — Instant
//! Oracle: The owner of target artifact or creature with mana value 1 or greater shuffles it into their library. Then that player discovers X, where X is its mana value. (They exile cards from the top of their library until they exile a nonland card with that mana value or less. They cast it without paying its mana cost or put it into their hand. They put the rest on the bottom in a random order.)
//! Set: LCI #173 — The Lost Caverns of Ixalan | Scryfall ID: 04839717-d2f9-481d-9d13-e4038dbcbb0e | Oracle ID: 17e11f0c-4ac7-4060-9e0b-27cd5c151e50
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static WORTH_SOMETHING: Filter =
    Filter::And(&[Filter::ARTIFACT_OR_CREATURE, Filter::CmcAtLeast(1)]);

card!(
    index = index::ZOYOWA_S_JUSTICE,
    oracle_id = "17e11f0c-4ac7-4060-9e0b-27cd5c151e50",
    scryfall_id = "04839717-d2f9-481d-9d13-e4038dbcbb0e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Zoyowa's Justice",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::ShuffleTargetsIntoOwnersLibraries,
            Effect::AsPlayer {
                who: PlayerRel::OwnerOfTarget,
                effects: &[Effect::DiscoverAmount {
                    mana_value: Amount::TargetCmc
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&WORTH_SOMETHING)))
    ),],
);
