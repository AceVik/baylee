//! Your Temple Is Under Attack as rules revision 0 plays it.
//! "You and target opponent each draw" is two instructions, the controller
//! drawing first (fixed in revision 1: one instruction, the active player
//! first, CR 121.2c). A verbatim copy of the definition from before the fix,
//! so a record from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::YOUR_TEMPLE_IS_UNDER_ATTACK,
    oracle_id = "f48f69c0-cca8-4f44-84cc-71e7cbbb9208",
    scryfall_id = "7ad8aa76-b643-4bd2-aaeb-036c1d50db54",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Your Temple Is Under Attack",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(&[Effect::PumpFilter {
                filter: &Filter::YOUR_CREATURE,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::INDESTRUCTIBLE,
                duration: Duration::UntilEndOfTurn
            }]),
            mode!(
                &[
                    Effect::draw(2),
                    Effect::DrawCardsFor {
                        amount: Amount::Fixed(2),
                        who: PlayerRel::Chosen
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
            )
        ]
    },],
);
