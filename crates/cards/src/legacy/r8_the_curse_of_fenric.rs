//! The Curse of Fenric before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::MUTANT),
]);

static TARGET2: Filter = Filter::And(&[Filter::CREATURE, Filter::Named("Fenric")]);

card!(
    index = index::THE_CURSE_OF_FENRIC,
    oracle_id = "ef7fce1b-0d95-4f92-a8ad-09d9756fa0e4",
    scryfall_id = "0e399b70-d793-4833-8317-557fa98a611c",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "The Curse of Fenric",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[Effect::CaptureAffected {
                first: &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
                then: &[Effect::CreateTokensFor {
                    player: PlayerRel::RememberedController,
                    token: &generated_tokens::MUTANT_3_3_GREEN_DEATHTOUCH,
                    amount: Amount::Fixed(1)
                }]
            }],
            targets = Some(
                TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE))
                    .with_constraint(TargetConstraint::OnePerPlayer)
            )
        ),
        chapter!(
            2,
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::SetName("Fenric"),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSupertype(SupertypeSet::LEGENDARY),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddType(TypeSet::CREATURE),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::ReplaceCreatureTypes(subtypes::creature::HORROR),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::LoseAllAbilities,
                    Duration::Indefinitely
                ),
                Effect::continuous(&Filter::This, Modifier::SetPT(6, 6), Duration::Indefinitely)
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(
                &Filter::NONTOKEN_CREATURE
            )))
        ),
        chapter!(
            3,
            &[Effect::Fight {
                fighter: TargetSlot::First,
                foe: TargetSlot::Second
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET2)))
        ),
    ],
);
