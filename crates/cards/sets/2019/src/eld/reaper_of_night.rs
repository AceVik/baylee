//! Reaper of Night // Harvest Fear — {5}{B}{B} // {3}{B} — Creature — Specter // Sorcery — Adventure
//! Oracle: Whenever this creature attacks, if defending player has two or fewer cards in hand, it gains flying until end of turn.
//! Oracle: Target opponent discards two cards. (Then exile this card. You may cast the creature later from exile.)
//! Set: ELD #102 — Throne of Eldraine | Scryfall ID: 4dc774b4-3f70-4351-b1b8-8a0193cb3a50 | Oracle ID: d40e5a76-6c9a-47eb-b412-d3056cf36b3f
//! Face: Reaper of Night — {5}{B}{B} — Creature — Specter
//! Face: Harvest Fear — {3}{B} — Sorcery — Adventure
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "If defending player has two or fewer cards in hand."
const TWO_OR_FEWER: DefenderIs = DefenderIs::Compared {
    what: PlayerMeasure::CardsInHand,
    op: AmountCmp::AtMost,
    with: ComparedWith::Number(2),
};

card!(
    index = index::REAPER_OF_NIGHT,
    oracle_id = "d40e5a76-6c9a-47eb-b412-d3056cf36b3f",
    scryfall_id = "4dc774b4-3f70-4351-b1b8-8a0193cb3a50",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Reaper of Night",
            mana_cost = mana!("{5}{B}{B}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::SPECTER],
            power = Some(4),
            toughness = Some(5),
            abilities = &[triggered!(
                Trigger::Attacks(&Filter::This),
                &[Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FLYING,
                    duration: Duration::UntilEndOfTurn
                }],
                condition = Some(Condition::PlayerIs(
                    PlayerRel::DefendingPlayer,
                    TWO_OR_FEWER
                ))
            ),],
        ),
        face!(
            name = "Harvest Fear",
            mana_cost = mana!("{3}{B}"),
            types = TypeSet::SORCERY,
            subtypes = &[subtypes::spell::ADVENTURE],
            abilities = &[spell!(
                &[Effect::DiscardForPlayers {
                    who: PlayerRel::Chosen,
                    count: 2
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
            ),],
            adventure = true,
        ),
    ],
);
