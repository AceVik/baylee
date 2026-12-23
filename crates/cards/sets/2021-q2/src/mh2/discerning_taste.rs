//! Discerning Taste — {2}{B} — Sorcery
//! Oracle: Look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard. You gain life equal to the greatest power among creature cards put into your graveyard this way.
//! Set: MH2 #82 — Modern Horizons 2 | Scryfall ID: 9f395828-9d6d-4ffa-be92-b681350031b0 | Oracle ID: 1896c513-ec48-4c8f-9acb-30bc6357fce2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static CREATURE_PUT_THERE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::IsRemembered,
    Filter::InZone(ZoneRef::Graveyard),
]);

/// Look at the top four cards, `away` of them go to the graveyard and what is
/// left goes to the hand.
const fn throw_away(away: u8) -> Effect {
    Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(4),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: away,
        max_pick: away,
        picked: PeekPickDest::Graveyard,
        rest: PeekRestDest::Hand,
        if_picked: &[],
    }
}

static ALL_BUT_ONE_OF_FOUR: [Effect; 1] = [throw_away(3)];
static ALL_BUT_ONE_OF_THREE: [Effect; 1] = [throw_away(2)];
static ALL_BUT_ONE_OF_TWO: [Effect; 1] = [throw_away(1)];

/// The only card there is goes to the hand.
static THE_LAST_CARD: [Effect; 1] = [Effect::PeekAndReveal {
    library: PlayerRel::You,
    count: Amount::Fixed(1),
    reveal_all: false,
    reveal_chosen: false,
    filter: &Filter::Any,
    min_pick: 1,
    max_pick: 1,
    picked: PeekPickDest::Hand,
    rest: PeekRestDest::Graveyard,
    if_picked: &[],
}];

card!(
    index = index::DISCERNING_TASTE,
    oracle_id = "1896c513-ec48-4c8f-9acb-30bc6357fce2",
    scryfall_id = "9f395828-9d6d-4ffa-be92-b681350031b0",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Discerning Taste",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        // The player names the cards for the graveyard, all but one, because those are
        // the ones the life is counted from; the one left over goes to the hand. A
        // library of fewer than four cards still gives one card to the hand.
        spell!(&[Effect::CaptureAffected {
            first: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::LibrarySize(PlayerRel::You), 4),
                then: &ALL_BUT_ONE_OF_FOUR,
                otherwise: &[Effect::IfCondition {
                    condition: Condition::AmountAtLeast(Amount::LibrarySize(PlayerRel::You), 3),
                    then: &ALL_BUT_ONE_OF_THREE,
                    otherwise: &[Effect::IfCondition {
                        condition: Condition::AmountAtLeast(Amount::LibrarySize(PlayerRel::You), 2),
                        then: &ALL_BUT_ONE_OF_TWO,
                        otherwise: &THE_LAST_CARD
                    }]
                }]
            }],
            then: &[Effect::GainLife {
                amount: Amount::GreatestPowerAmong(&CREATURE_PUT_THERE)
            }]
        }]),
    ],
);
