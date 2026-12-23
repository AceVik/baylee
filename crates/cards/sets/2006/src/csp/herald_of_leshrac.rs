//! Herald of Leshrac — {6}{B} — Creature — Avatar
//! Oracle: Flying
//! Oracle: Cumulative upkeep—Gain control of a land you don't control. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Oracle: This creature gets +1/+1 for each land you control but don't own.
//! Oracle: When this creature leaves the battlefield, each player gains control of each land they own that you control.
//! Set: CSP #62 — Coldsnap | Scryfall ID: ad6080b1-b032-4172-8594-4d894a60a80d | Oracle ID: ed9e39ad-996c-4a68-8d11-e1c7d35f556c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHERS_LAND: Filter = Filter::And(&[Filter::LAND, Filter::Not(&Filter::ControlledByYou)]);
static BORROWED_LAND: Filter = Filter::And(&[
    Filter::LAND,
    Filter::ControlledByYou,
    Filter::Not(&Filter::OwnedByYou),
]);
const ENOUGH_LANDS: Condition = Condition::AmountCompare {
    left: &Amount::CountOf {
        filter: &ANOTHERS_LAND,
        zone: ZoneSel::Battlefield,
    },
    op: AmountCmp::AtLeast,
    right: &Amount::CountersOnSource(counters::AGE),
};

card!(
    index = index::HERALD_OF_LESHRAC,
    oracle_id = "ed9e39ad-996c-4a68-8d11-e1c7d35f556c",
    scryfall_id = "ad6080b1-b032-4172-8594-4d894a60a80d",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Herald of Leshrac",
        mana_cost = mana!("{6}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::AVATAR],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        // The whole price is paid at once or not at all (CR 702.24a).
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::AddCounter {
                    kind: counters::AGE,
                    amount: Amount::Fixed(1)
                },
                Effect::IfCondition {
                    condition: ENOUGH_LANDS,
                    then: &[Effect::ChooseOne {
                        choices: &[
                            Effect::Repeat {
                                times: Amount::CountersOnSource(counters::AGE),
                                effects: &[Effect::ChooseCardEx {
                                    chooser: PlayerRel::You,
                                    zone: ChooseZone::Battlefield,
                                    filter: &ANOTHERS_LAND,
                                    min: 1,
                                    max: Amount::Fixed(1),
                                    reveal_chosen: false,
                                    movement: ChooseMove::None,
                                    not_chosen_movement: ChooseMove::None,
                                    then: &[Effect::GainControlEx {
                                        target: TargetSpec::EventObject,
                                        to: PlayerRel::You,
                                        duration: Duration::Indefinitely,
                                        untap: false,
                                        haste_until_eot: false
                                    }],
                                    for_unchosen: &[]
                                }]
                            },
                            Effect::SacrificeSelf
                        ]
                    }],
                    otherwise: &[Effect::SacrificeSelf]
                }
            ],
            condition = Some(Condition::SourceMatches(&Filter::InZone(
                ZoneRef::Battlefield
            )))
        ),
        static_ability!(
            Filter::This,
            Modifier::ModifyPTByCount(PtCount::OnBattlefield(&BORROWED_LAND))
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::ForEachMatching {
                filter: &Filter::YOUR_LAND,
                effects: &[Effect::GainControlEx {
                    target: TargetSpec::EventObject,
                    to: PlayerRel::OwnerOfEvent,
                    duration: Duration::Indefinitely,
                    untap: false,
                    haste_until_eot: false
                }]
            }]
        ),
    ],
);
