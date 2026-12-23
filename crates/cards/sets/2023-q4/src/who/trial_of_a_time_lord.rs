//! Trial of a Time Lord — {1}{W}{W} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! Oracle: I, II, III — Exile target nontoken creature an opponent controls until this Saga leaves the battlefield.
//! Oracle: IV — Starting with you, each player votes for innocent or guilty. If guilty gets more votes, the owner of each card exiled with this Saga puts that card on the bottom of their library.
//! Set: WHO #29 — Doctor Who | Scryfall ID: 52b68ed3-0d26-4334-8d0c-2d28ced8ee4c | Oracle ID: a5425d4f-cd6c-4240-89a4-dd13e0e1a95f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DEFENDANT: Filter = Filter::And(&[Filter::NONTOKEN_CREATURE, Filter::ControlledByOpponent]);

card!(
    index = index::TRIAL_OF_A_TIME_LORD,
    oracle_id = "a5425d4f-cd6c-4240-89a4-dd13e0e1a95f",
    scryfall_id = "52b68ed3-0d26-4334-8d0c-2d28ced8ee4c",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Trial of a Time Lord",
        mana_cost = mana!("{1}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapters!(
            &[1, 2, 3],
            &[Effect::exile_until(
                TargetSpec::Object(&DEFENDANT),
                ExileUntil::SourceLeavesBattlefield
            )],
            targets = Some(TargetReq::one(TargetSpec::Object(&DEFENDANT)))
        ),
        chapter!(
            4,
            &[Effect::Vote {
                options: &[
                    VoteOption {
                        name: "Innocent",
                        effects: &[]
                    },
                    VoteOption {
                        name: "Guilty",
                        // Nobody chooses among the cards: all of them go, and each
                        // owner orders their own.
                        effects: &[Effect::ChooseCardEx {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::LinkedExile,
                            filter: &Filter::Any,
                            min: 0,
                            max: Amount::Fixed(0),
                            reveal_chosen: false,
                            movement: ChooseMove::None,
                            not_chosen_movement: ChooseMove::BottomOfLibraryChosenOrder,
                            then: &[],
                            for_unchosen: &[]
                        }]
                    }
                ],
                outcome: VoteOutcome::MajorityOrTied { tied_option: 0 },
                secret: false
            }]
        ),
    ],
);
