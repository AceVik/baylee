//! March of Swirling Mist — {X}{U} — Instant
//! Oracle: As an additional cost to cast this spell, you may exile any number of blue cards from your hand. This spell costs {2} less to cast for each card exiled this way.
//! Oracle: Up to X target creatures phase out. (While they're phased out, they're treated as though they don't exist. Each one phases in before its controller untaps during their next untap step.)
//! Set: NEO #61 — Kamigawa: Neon Dynasty | Scryfall ID: 100171d8-7436-44c8-b4cb-0101ffa05c25 | Oracle ID: debc69ea-372a-4720-838a-16856cd50b07
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "Blue cards from your hand".
static BLUE_CARD: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Blue]));

card!(
    index = index::MARCH_OF_SWIRLING_MIST,
    oracle_id = "debc69ea-372a-4720-838a-16856cd50b07",
    scryfall_id = "100171d8-7436-44c8-b4cb-0101ffa05c25",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "March of Swirling Mist",
        mana_cost = mana!("{X}{U}"),
        types = TypeSet::INSTANT,
        chosen_costs = &[ChosenCost::AnyNumber {
            each: CostPart::ExileFromHand(&BLUE_CARD),
            less: 2,
            copies: false,
        }],
    ),],
    abilities = &[spell!(
        &[Effect::PhaseOut {
            target: Some(TargetSpec::Object(&Filter::CREATURE))
        }],
        targets = Some(TargetReq::up_to_x(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
