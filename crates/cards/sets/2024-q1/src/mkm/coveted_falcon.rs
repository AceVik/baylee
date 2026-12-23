//! Coveted Falcon — {1}{U}{U} — Artifact Creature — Bird
//! Oracle: Flying
//! Oracle: Whenever this creature attacks, gain control of target permanent you own but don't control.
//! Oracle: Disguise {1}{U}
//! Oracle: When this creature is turned face up, target opponent gains control of any number of target permanents you control. Draw a card for each one they gained control of this way.
//! Set: MKM #48 — Murders at Karlov Manor | Scryfall ID: bc936987-d58b-4e7c-870f-379bcae77727 | Oracle ID: 4c495e94-3194-47c7-8129-dd0a0f915daa
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOURS_ELSEWHERE: Filter =
    Filter::And(&[Filter::OwnedByYou, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::COVETED_FALCON,
    oracle_id = "4c495e94-3194-47c7-8129-dd0a0f915daa",
    scryfall_id = "bc936987-d58b-4e7c-870f-379bcae77727",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Coveted Falcon",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::BIRD],
        power = Some(1),
        toughness = Some(4),
        disguise = Some(mana!("{1}{U}")),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::GainControlEx {
                target: TargetSpec::Object(&YOURS_ELSEWHERE),
                to: PlayerRel::You,
                duration: Duration::Permanent,
                untap: false,
                haste_until_eot: false
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&YOURS_ELSEWHERE)))
        ),
        triggered!(
            Trigger::TurnedFaceUp,
            &[
                Effect::WithSecondTarget(&[Effect::GainControlEx {
                    target: TargetSpec::Object(&Filter::ControlledByYou),
                    to: PlayerRel::FirstTargetPlayerOrController,
                    duration: Duration::Permanent,
                    untap: false,
                    haste_until_eot: false
                }]),
                Effect::DrawCards {
                    amount: Amount::ThisWay(ThisWay::ControlChanged)
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
            second_targets = Some(TargetReq::up_to(
                TargetSpec::Object(&Filter::ControlledByYou),
                255
            ))
        ),
    ],
);
