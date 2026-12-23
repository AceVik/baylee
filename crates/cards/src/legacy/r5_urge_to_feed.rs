//! Urge to Feed as rules revision 5 holds it: it takes in objects with the type
//! that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TAP_CHOICE1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
    Filter::ControlledByYou,
    Filter::Untapped,
]);

card!(
    index = index::URGE_TO_FEED,
    oracle_id = "c9f2f0ae-5869-43dc-a225-4dfe3d37c166",
    scryfall_id = "6f56b179-dedf-44fc-952a-dec22f30af49",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Urge to Feed",
        mana_cost = mana!("{B}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::NegXFixed(3),
                toughness: Amount::NegXFixed(3),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &TAP_CHOICE1,
                    min: 0,
                    max: Amount::Fixed(255),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::TapEventObject],
                    for_unchosen: &[]
                }],
                then: &[Effect::AddCounterFilter {
                    filter: &Filter::IsRemembered,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
