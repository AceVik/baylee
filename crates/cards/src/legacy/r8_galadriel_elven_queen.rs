//! Galadriel, Elven-Queen before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ELF),
]);

card!(
    index = index::GALADRIEL_ELVEN_QUEEN,
    oracle_id = "b97a11c2-7119-4399-9565-bf69520d3988",
    scryfall_id = "8fa46d54-563d-4b5c-9c69-5ab37dd529b3",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Galadriel, Elven-Queen",
        mana_cost = mana!("{2}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::NOBLE],
        power = Some(4),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[Effect::Vote {
            options: &[
                VoteOption {
                    name: "Dominion",
                    effects: &[
                        Effect::RingTemptsYou,
                        Effect::ChooseCardEx {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::Battlefield,
                            filter: &Filter::YOUR_RING_BEARER,
                            min: 1,
                            max: Amount::Fixed(1),
                            reveal_chosen: false,
                            movement: ChooseMove::None,
                            not_chosen_movement: ChooseMove::None,
                            then: &[Effect::AddCounterFilter {
                                filter: &Filter::Reference,
                                kind: CounterKind::P1P1,
                                amount: Amount::Fixed(1)
                            }],
                            for_unchosen: &[]
                        }
                    ]
                },
                VoteOption {
                    name: "Guidance",
                    effects: &[Effect::draw(1)]
                }
            ],
            outcome: VoteOutcome::MajorityOrTied { tied_option: 1 },
            secret: false
        }],
        condition = Some(Condition::AmountAtLeast(
            Amount::EnteredThisTurn {
                filter: &COUNT1,
                from: None,
                to: ZoneRef::Battlefield,
                owner_or_ctrl: PlayerRel::You,
                exclude_source: true
            },
            1
        ))
    ),],
);
