//! Satoru Umezawa — {1}{U}{B} — Legendary Creature — Human Ninja
//! Oracle: Whenever you activate a ninjutsu ability, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. This ability triggers only once each turn.
//! Oracle: Each creature card in your hand has ninjutsu {2}{U}{B}.
//! Set: NEO #234 — Kamigawa: Neon Dynasty | Scryfall ID: 8887f26d-b097-4fbc-9c48-bdc656409a32 | Oracle ID: ed1d21ba-ddfe-4f82-9e37-93f9e2c7ba33
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NINJUTSU: AbilityDef = activated!(
    cost!("{2}{U}{B}", ReturnUnblockedAttacker),
    &[Effect::PutNinjutsuOntoBattlefield],
    zone = ActivationZone::Hand,
    condition = Some(Condition::InCombatAfterBlockers)
);

card!(
    index = index::SATORU_UMEZAWA,
    oracle_id = "ed1d21ba-ddfe-4f82-9e37-93f9e2c7ba33",
    scryfall_id = "8887f26d-b097-4fbc-9c48-bdc656409a32",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Satoru Umezawa",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::NINJA],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellOrAbility {
                who: PlayerRel::You,
                spell: None,
                ability: Some(ActivatedUse {
                    source: &Filter::Any,
                    loyalty: None,
                    mana: None,
                    with_x: false,
                    kind: Some(ActivatedAbilityKind::Ninjutsu)
                })
            },
            &[Effect::LookAtTopPick {
                count: Amount::Fixed(3),
                pick: 1,
                random: false
            }],
            once_per_turn = true
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::OwnedByYou]),
            Modifier::GrantActivatedDefinition(&NINJUTSU)
        ),
    ],
);
