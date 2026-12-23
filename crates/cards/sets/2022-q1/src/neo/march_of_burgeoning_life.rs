//! March of Burgeoning Life — {X}{G} — Instant
//! Oracle: As an additional cost to cast this spell, you may exile any number of green cards from your hand. This spell costs {2} less to cast for each card exiled this way.
//! Oracle: Choose target creature with mana value less than X. Search your library for a creature card with the same name as that creature, put it onto the battlefield tapped, then shuffle.
//! Set: NEO #201 — Kamigawa: Neon Dynasty | Scryfall ID: 0e223d99-408a-413d-abb1-cb2f11ae521d | Oracle ID: a81fd70c-c2bc-4863-97a0-facde86f024c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "Green cards from your hand".
static GREEN_CARD: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Green]));
/// "Creature with mana value less than X".
static BELOW_X: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CmcAtMostX,
    Filter::Not(&Filter::CmcExactlyX),
]);
/// "A creature card with the same name as that creature".
static SAME_NAME: Filter = Filter::And(&[Filter::CREATURE, Filter::SharesNameWithRemembered]);

card!(
    index = index::MARCH_OF_BURGEONING_LIFE,
    oracle_id = "a81fd70c-c2bc-4863-97a0-facde86f024c",
    scryfall_id = "0e223d99-408a-413d-abb1-cb2f11ae521d",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "March of Burgeoning Life",
        mana_cost = mana!("{X}{G}"),
        types = TypeSet::INSTANT,
        chosen_costs = &[ChosenCost::AnyNumber {
            each: CostPart::ExileFromHand(&GREEN_CARD),
            less: 2,
            copies: false,
        }],
    ),],
    abilities = &[spell!(
        &[Effect::RememberTargetsThen {
            then: &[
                Effect::SearchLibraryBeforeShuffle {
                    filter: &SAME_NAME,
                    finds: &[Find::BATTLEFIELD_TAPPED],
                    optional: false,
                },
                Effect::ShuffleLibrary {
                    who: PlayerRel::You
                },
            ],
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&BELOW_X)))
    ),],
);
