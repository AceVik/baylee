//! Tezzeret, Betrayer of Flesh — {2}{U}{U} — Legendary Planeswalker — Tezzeret
//! Oracle: The first activated ability of an artifact you activate each turn costs {2} less to activate.
//! Oracle: +1: Draw two cards. Then discard two cards unless you discard an artifact card.
//! Oracle: −2: Target artifact becomes an artifact creature. If it isn't a Vehicle, it has base power and toughness 4/4.
//! Oracle: −6: You get an emblem with "Whenever an artifact you control becomes tapped, draw a card."
//! Set: MKC #120 — Murders at Karlov Manor Commander | Scryfall ID: 35f30004-13e0-42c1-9842-eea52793fcfc | Oracle ID: 5dedd5a9-bc5d-47bb-9ae1-7d683843d041
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NO_VEHICLE: Filter = Filter::Not(&Filter::HasSubtype(subtypes::artifact::VEHICLE));

card!(
    index = index::TEZZERET_BETRAYER_OF_FLESH,
    oracle_id = "5dedd5a9-bc5d-47bb-9ae1-7d683843d041",
    scryfall_id = "35f30004-13e0-42c1-9842-eea52793fcfc",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tezzeret, Betrayer of Flesh",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::TEZZERET],
        loyalty = Some(4)
    )],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::FirstActivatedAbilityEachTurnCostLess {
                who: PlayerRel::You,
                source_filter: &Filter::And(&[
                    Filter::ARTIFACT,
                    Filter::InZone(ZoneRef::Battlefield)
                ]),
                target_filter: &Filter::Any,
                amount: 2,
                your_turn_only: false
            }
        ),
        loyalty!(
            1,
            &[
                Effect::draw(2),
                Effect::PlayerMayPayCostOr {
                    player: PlayerRel::You,
                    cost: &CostPart::Discard(&Filter::ARTIFACT),
                    effect: &Effect::DiscardForPlayers {
                        who: PlayerRel::You,
                        count: 2
                    }
                }
            ]
        ),
        loyalty!(
            -2,
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddType(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
                    Duration::Indefinitely
                ),
                Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TargetSpec::Object(&Filter::Any),
                        filter: &NO_VEHICLE
                    },
                    then: &[Effect::continuous(
                        &Filter::This,
                        Modifier::SetPT(4, 4),
                        Duration::Indefinitely
                    )],
                    otherwise: &[]
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)))
        ),
        loyalty!(
            -6,
            &[Effect::CreateEmblem {
                abilities: &[triggered!(
                    Trigger::BecomesTapped(&Filter::YOUR_ARTIFACT),
                    &[Effect::draw(1)],
                    zone = TriggerZone::Command
                )]
            }]
        )
    ],
);
