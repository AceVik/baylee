//! Kogla and Yidaro — {2}{R}{R}{G}{G} — Legendary Creature — Ape Dinosaur Turtle
//! Oracle: When Kogla and Yidaro enters, choose one —
//! Oracle: • It gains trample and haste until end of turn.
//! Oracle: • It fights target creature you don't control.
//! Oracle: {2}{R}{G}, Discard this card: Destroy up to one target artifact or enchantment. Shuffle this card into your library from your graveyard, then draw a card.
//! Set: MOM #244 — March of the Machine | Scryfall ID: b760ebdf-bea6-4c43-a187-4a02ebf95ebf | Oracle ID: fe8c2b7e-f80d-4acb-a976-edcf436a78a9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NOT_YOURS: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::ControlledByYou)]);

static ARTIFACT_OR_ENCHANTMENT: Filter =
    Filter::HasType(TypeSet::ARTIFACT.union(TypeSet::ENCHANTMENT));

card!(
    index = index::KOGLA_AND_YIDARO,
    oracle_id = "fe8c2b7e-f80d-4acb-a976-edcf436a78a9",
    scryfall_id = "b760ebdf-bea6-4c43-a187-4a02ebf95ebf",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kogla and Yidaro",
        mana_cost = mana!("{2}{R}{R}{G}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::APE,
            subtypes::creature::DINOSAUR,
            subtypes::creature::TURTLE
        ],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[
        modal_triggered!(
            Trigger::ETB,
            &[
                mode!(&[Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::TRAMPLE.union(KeywordSet::HASTE),
                    duration: Duration::UntilEndOfTurn
                }]),
                mode!(
                    &[Effect::Fight {
                        fighter: TargetSlot::This,
                        foe: TargetSlot::First
                    }],
                    targets = Some(TargetReq::one(TargetSpec::Object(&NOT_YOURS)))
                )
            ]
        ),
        activated!(
            cost!("{2}{R}{G}", DiscardSelf),
            &[
                Effect::destroy(TargetSpec::Object(&ARTIFACT_OR_ENCHANTMENT)),
                Effect::ShuffleGraveyardMatchingIntoLibrary {
                    who: PlayerRel::You,
                    filter: &Filter::This
                },
                Effect::draw(1)
            ],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(
                &ARTIFACT_OR_ENCHANTMENT
            ))),
            zone = ActivationZone::Hand
        ),
    ],
);
