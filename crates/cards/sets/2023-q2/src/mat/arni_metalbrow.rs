//! Arni Metalbrow — {2}{R} — Legendary Creature — Human Berserker
//! Oracle: Whenever a creature you control attacks or enters attacking, you may pay {1}{R}. If you do, you may put a creature card with mana value less than that creature's mana value from your hand onto the battlefield tapped and attacking.
//! Set: MAT #16 — March of the Machine: The Aftermath | Scryfall ID: aeb3069f-5f5a-4e11-8a63-46399eb85a95 | Oracle ID: d799e58a-0032-4df8-a77f-0d824ec15214
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENTERS_ATTACKING: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Attacking]);
static A_CHEAPER_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CmcAtMostAmount(&Amount::EventManaValue),
    Filter::Not(&Filter::CmcEqualsAmount(&Amount::EventManaValue)),
]);

card!(
    index = index::ARNI_METALBROW,
    oracle_id = "d799e58a-0032-4df8-a77f-0d824ec15214",
    scryfall_id = "aeb3069f-5f5a-4e11-8a63-46399eb85a95",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Arni Metalbrow",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::BERSERKER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::AnyOf(&[
            Trigger::Attacks(&Filter::YOUR_CREATURE),
            Trigger::EntersBattlefield(&ENTERS_ATTACKING)
        ]),
        &[Effect::PlayerMayPayManaThen {
            player: PlayerRel::You,
            cost: mana!("{1}{R}"),
            effects: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Hand(PlayerRel::You),
                filter: &A_CHEAPER_CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::PutOntoBattlefieldAttacking {
                    subject: DefinedObjects::Found,
                    owner_control: false,
                    tapped: true
                }],
                for_unchosen: &[]
            }]
        }]
    ),],
);
