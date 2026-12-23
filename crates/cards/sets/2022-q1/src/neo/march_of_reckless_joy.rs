//! March of Reckless Joy — {X}{R} — Instant
//! Oracle: As an additional cost to cast this spell, you may exile any number of red cards from your hand. This spell costs {2} less to cast for each card exiled this way.
//! Oracle: Exile the top X cards of your library. You may play up to two of those cards until the end of your next turn.
//! Set: NEO #154 — Kamigawa: Neon Dynasty | Scryfall ID: 780e1bf1-e392-40f2-9e84-764dedc5fcd4 | Oracle ID: 3b3ecaf2-7e95-4b62-9bc0-a61985508808
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "Red cards from your hand".
static RED_CARD: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Red]));

card!(
    index = index::MARCH_OF_RECKLESS_JOY,
    oracle_id = "3b3ecaf2-7e95-4b62-9bc0-a61985508808",
    scryfall_id = "780e1bf1-e392-40f2-9e84-764dedc5fcd4",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "March of Reckless Joy",
        mana_cost = mana!("{X}{R}"),
        types = TypeSet::INSTANT,
        chosen_costs = &[ChosenCost::AnyNumber {
            each: CostPart::ExileFromHand(&RED_CARD),
            less: 2,
            copies: false,
        }],
    ),],
    abilities = &[spell!(&[Effect::ExileTopWithPermission {
        who: PlayerRel::You,
        count: Amount::X,
        permission: ExilePermission::play(PlayWindow::ThroughYourNextTurnUpTo(2)),
    }]),],
);
