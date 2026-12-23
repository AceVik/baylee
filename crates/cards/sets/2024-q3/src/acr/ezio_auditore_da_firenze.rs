//! Ezio Auditore da Firenze — {1}{B} — Legendary Creature — Human Assassin
//! Oracle: Menace
//! Oracle: Assassin spells you cast have freerunning {B}{B}. (You may cast a spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
//! Oracle: Whenever Ezio deals combat damage to a player, you may pay {W}{U}{B}{R}{G} if that player has 10 or less life. When you do, that player loses the game.
//! Set: ACR #25 — Assassin's Creed | Scryfall ID: dae9ee75-30b8-4e24-af8b-031c816d3221 | Oracle ID: 3017ac79-37f1-4cc1-8efd-4add027618a2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ASSASSIN_SPELLS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ASSASSIN),
    Filter::ControlledByYou,
    Filter::InZone(ZoneRef::Stack),
]);

card!(
    index = index::EZIO_AUDITORE_DA_FIRENZE,
    oracle_id = "3017ac79-37f1-4cc1-8efd-4add027618a2",
    scryfall_id = "dae9ee75-30b8-4e24-af8b-031c816d3221",
    color_identity = ColorSet::from_slice(&[
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green
    ]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ezio Auditore da Firenze",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ASSASSIN],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(ASSASSIN_SPELLS, Modifier::GrantFreerunning(mana!("{B}{B}"))),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::LifeTotal(PlayerRel::DamagedPlayer),
                    op: AmountCmp::AtMost,
                    right: &Amount::Fixed(10)
                },
                then: &[Effect::PlayerMayPayManaThen {
                    player: PlayerRel::You,
                    cost: mana!("{W}{U}{B}{R}{G}"),
                    effects: &[Effect::ReflexiveTrigger {
                        when: ReflexiveWhen::Always,
                        once: true,
                        condition: None,
                        targets: None,
                        remember: TriggerRemember::EventObject,
                        effects: &[Effect::AsPlayer {
                            who: PlayerRel::DamagedPlayer,
                            effects: &[Effect::LoseGame]
                        }]
                    }]
                }],
                otherwise: &[]
            }]
        ),
    ],
);
