//! Back for More — {4}{B}{G} — Instant
//! Oracle: Return target creature card from your graveyard to the battlefield. When you do, it fights up to one target creature you don't control. (Each deals damage equal to its power to the other.)
//! Set: IKO #177 — Ikoria: Lair of Behemoths | Scryfall ID: 3fc7210c-da23-4cec-9195-4de75587f40f | Oracle ID: 670df8be-21cd-49d8-92e3-d7cc38b256d6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_YOURS: Filter = f!(not_yours CREATURE);
static BACK_IN_PLAY: Filter = Filter::InZone(ZoneRef::Battlefield);

card!(
    index = index::BACK_FOR_MORE,
    oracle_id = "670df8be-21cd-49d8-92e3-d7cc38b256d6",
    scryfall_id = "3fc7210c-da23-4cec-9195-4de75587f40f",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Back for More",
        mana_cost = mana!("{4}{B}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                owner_control: false,
                counters: None
            }],
            then: &[Effect::IfCondition {
                condition: Condition::RememberedMatches(&BACK_IN_PLAY),
                then: &[Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Always,
                    once: true,
                    condition: None,
                    targets: Some(TargetReq::up_to_one(TargetSpec::Object(&NOT_YOURS))),
                    remember: TriggerRemember::FirstTarget,
                    effects: &[Effect::Fight {
                        fighter: TargetSlot::EventObject,
                        foe: TargetSlot::First
                    }]
                }],
                otherwise: &[]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        )))
    ),],
);
