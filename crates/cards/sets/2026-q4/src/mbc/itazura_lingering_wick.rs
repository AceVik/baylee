//! Itazura, Lingering Wick — {2}{U}{R} — Legendary Creature — Spirit
//! Oracle: At the beginning of your upkeep, exile the top three cards of your library. Each opponent secretly chooses a number 0 or greater. Then those numbers are revealed. Choose an opponent with the highest number. Itazura deals that much damage to them, then they may cast a spell from among those cards without paying its mana cost. You put a card from among them that wasn't cast this way into your hand.
//! Set: MBC #41 — Mystery Booster Commander Edition | Scryfall ID: 414c5fd9-e1be-4b82-9aec-85c19ca0f480 | Oracle ID: 55b45ac9-9ce7-4d17-9efb-3c0c51482950
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EXILED_SPELL: Filter = Filter::And(&[Filter::IsRemembered, Filter::NONLAND]);

card!(
    index = index::ITAZURA_LINGERING_WICK,
    oracle_id = "55b45ac9-9ce7-4d17-9efb-3c0c51482950",
    scryfall_id = "414c5fd9-e1be-4b82-9aec-85c19ca0f480",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Itazura, Lingering Wick",
        mana_cost = mana!("{2}{U}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(1),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::CaptureAffected {
            first: &[Effect::ExileTop {
                who: PlayerRel::You,
                count: Amount::Fixed(3)
            }],
            then: &[
                Effect::SecretChooseNumbers(SecretNumberChoice {
                    players: PlayerRel::EachOpponent,
                    min: Amount::Fixed(0),
                    max: Amount::Fixed(u32::MAX),
                    remember_highest: true,
                    on_each: &[],
                    // The tied opponents share one number: it is kept once.
                    on_highest: &[Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::ResolutionAccumulatedNumber,
                            op: AmountCmp::Equal,
                            right: &Amount::Fixed(0)
                        },
                        then: &[Effect::AccumulateChosenNumber],
                        otherwise: &[]
                    }],
                    on_lowest: &[],
                    on_not_lowest: &[],
                    on_matched: &[],
                    on_unmatched: &[]
                }),
                Effect::ChoosePlayerEx {
                    chooser: PlayerRel::You,
                    filter: PlayerFilter::Remembered(PlayerRel::EachOpponent),
                    random: false,
                    remember: false,
                    if_none: &[],
                    then: &[
                        Effect::DealDamage {
                            amount: Amount::ResolutionAccumulatedNumber,
                            target: TargetSpec::Player(PlayerRel::Chosen)
                        },
                        Effect::Play {
                            source: PlaySource::Zone {
                                zone: ZoneRef::Exile,
                                owner: PlayerRel::You
                            },
                            filter: &EXILED_SPELL,
                            controller: PlayerRel::Chosen,
                            count: PlayCount::One,
                            cost: PlayCostMode::WithoutPayingManaCost,
                            cast_only: true,
                            copy: false,
                            exile_instead_of_graveyard: false,
                            optional: true
                        }
                    ]
                },
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::Any,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::Hand,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }
            ]
        }]
    ),],
);
