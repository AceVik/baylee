//! Jon Irenicus, Shattered One — {2}{U}{B} — Legendary Creature — Elf Wizard
//! Oracle: At the beginning of your end step, target opponent gains control of up to one target creature you control. Put two +1/+1 counters on it and tap it. It's goaded for the rest of the game and it gains "This creature can't be sacrificed." (It attacks each combat if able and attacks a player other than you if able.)
//! Oracle: Whenever a creature you own but don't control attacks, you draw a card.
//! Set: CLB #278 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: bfddb61e-986f-4557-819d-d6c0ca85c74a | Oracle ID: c5c19d6e-16d5-4d24-be2d-c63646bdf00c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static LENT: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::OwnedByYou,
    Filter::Not(&Filter::ControlledByYou),
]);

card!(
    index = index::JON_IRENICUS_SHATTERED_ONE,
    oracle_id = "c5c19d6e-16d5-4d24-be2d-c63646bdf00c",
    scryfall_id = "bfddb61e-986f-4557-819d-d6c0ca85c74a",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jon Irenicus, Shattered One",
        mana_cost = mana!("{2}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::WIZARD],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::WithSecondTarget(&[
                Effect::GainControlEx {
                    target: TargetSpec::Object(&Filter::YOUR_CREATURE),
                    to: PlayerRel::FirstTargetPlayerOrController,
                    duration: Duration::Indefinitely,
                    untap: false,
                    haste_until_eot: false
                },
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(2)
                },
                Effect::TapTarget,
                Effect::ModifyTargets {
                    modifier: Modifier::Goaded,
                    duration: Duration::Indefinitely
                },
                Effect::ModifyTargets {
                    modifier: Modifier::GrantStatic {
                        filter: &Filter::This,
                        modifier: &Modifier::CantBeSacrificed {
                            opponents_only: false
                        }
                    },
                    duration: Duration::Indefinitely
                }
            ])],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
            second_targets = Some(TargetReq::up_to_one(TargetSpec::Object(
                &Filter::YOUR_CREATURE
            )))
        ),
        triggered!(Trigger::Attacks(&LENT), &[Effect::draw(1)]),
    ],
);
