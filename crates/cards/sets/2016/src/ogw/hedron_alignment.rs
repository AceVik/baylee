//! Hedron Alignment — {2}{U} — Enchantment
//! Oracle: Hexproof
//! Oracle: At the beginning of your upkeep, you may reveal your hand. If you do, you win the game if you own a card named Hedron Alignment in exile, in your hand, in your graveyard, and on the battlefield.
//! Oracle: {1}{U}: Scry 1.
//! Set: OGW #57 — Oath of the Gatewatch | Scryfall ID: 7b3ec511-1b78-46e9-8ec2-fc09abd1b434 | Oracle ID: 7cdc9df9-ac6c-49c7-a521-921588696b17
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ALIGNMENT: Filter = Filter::And(&[
    Filter::Named("Hedron Alignment"),
    Filter::OwnedByYou,
    Filter::Not(&Filter::IsToken),
]);

static IN_EXILE: Amount = Amount::CountOf {
    filter: &ALIGNMENT,
    zone: ZoneSel::ExileAll,
};

static IN_HAND: Amount = Amount::CountOf {
    filter: &ALIGNMENT,
    zone: ZoneSel::HandYou,
};

static IN_GRAVEYARD: Amount = Amount::CountOf {
    filter: &ALIGNMENT,
    zone: ZoneSel::GraveyardYou,
};

static ON_THE_BATTLEFIELD: Amount = Amount::CountOf {
    filter: &ALIGNMENT,
    zone: ZoneSel::Battlefield,
};

card!(
    index = index::HEDRON_ALIGNMENT,
    oracle_id = "7cdc9df9-ac6c-49c7-a521-921588696b17",
    scryfall_id = "7b3ec511-1b78-46e9-8ec2-fc09abd1b434",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::HEXPROOF,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hedron Alignment",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[
                    Effect::RevealHand {
                        who: PlayerRel::You
                    },
                    Effect::IfCondition {
                        condition: Condition::All(&[
                            Condition::AmountAtLeast(IN_EXILE, 1),
                            Condition::AmountAtLeast(IN_HAND, 1),
                            Condition::AmountAtLeast(IN_GRAVEYARD, 1),
                            Condition::AmountAtLeast(ON_THE_BATTLEFIELD, 1)
                        ]),
                        then: &[Effect::WinGame],
                        otherwise: &[]
                    }
                ]
            }]
        ),
        activated!(cost!("{1}{U}"), &[Effect::scry(1)]),
    ],
);
