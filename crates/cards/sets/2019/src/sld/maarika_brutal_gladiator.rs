//! Maarika, Brutal Gladiator — {2}{B}{R}{G} — Legendary Creature — Human Warrior
//! Oracle: Maarika, Brutal Gladiator must be blocked if able.
//! Oracle: As long as it's your turn, Maarika has indestructible.
//! Oracle: Whenever Maarika deals damage to a creature, if that creature was dealt excess damage this turn, that creature's controller sacrifices a noncreature, nonland permanent.
//! Set: SLX #15 — Universes Within | Scryfall ID: 86123ab7-ee60-4ef2-8467-1ad420213eb1 | Oracle ID: a46f9f5c-775c-470d-8935-9556e1bbb23d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NONCREATURE_NONLAND_PERMANENT: Filter = Filter::And(&[
    Filter::Not(&Filter::CREATURE),
    Filter::Not(&Filter::HasType(TypeSet::LAND)),
]);

card!(
    index = index::MAARIKA_BRUTAL_GLADIATOR,
    oracle_id = "a46f9f5c-775c-470d-8935-9556e1bbb23d",
    scryfall_id = "86123ab7-ee60-4ef2-8467-1ad420213eb1",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Maarika, Brutal Gladiator",
        mana_cost = mana!("{2}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(7),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::MustBeBlockedByAtLeastIfAble(1)),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE),
            condition = Some(Condition::YourTurn)
        ),
        // What was dealt excess damage this turn stays so for the turn, so
        // asking as it triggers is asking twice (CR 603.4).
        triggered!(
            Trigger::DealsDamageToObject {
                source: &Filter::This,
                recipient: &Filter::And(&[Filter::CREATURE, Filter::DealtExcessDamageThisTurn]),
            },
            &[Effect::SacrificeFilter {
                who: PlayerRel::ControllerOfEvent,
                filter: &NONCREATURE_NONLAND_PERMANENT,
            }]
        ),
    ],
);
