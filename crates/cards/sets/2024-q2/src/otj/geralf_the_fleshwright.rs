//! Geralf, the Fleshwright — {2}{U} — Legendary Creature — Human Warlock
//! Oracle: Whenever you cast a spell during your turn other than your first spell that turn, create a 2/2 blue and black Zombie Rogue creature token.
//! Oracle: Whenever a Zombie you control enters, put a +1/+1 counter on it for each other Zombie that entered the battlefield under your control this turn.
//! Set: OTJ #50 — Outlaws of Thunder Junction | Scryfall ID: afe3b678-b340-4c53-bbf6-19252a809d73 | Oracle ID: a62e6cf4-1adb-4c28-b24b-91287bb23e96
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_LATER_SPELL: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Not(&Filter::FirstMatchingSpellThisTurn(&Filter::Any)),
]);

static YOUR_ZOMBIE: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ZOMBIE),
    Filter::ControlledByYou,
]);

static A_ZOMBIE: Filter = Filter::HasSubtype(subtypes::creature::ZOMBIE);

// The Zombie that entered is one of the Zombies that entered this turn, so
// "each other" is all of them less one.
static OTHER_ZOMBIES_THIS_TURN: Amount = Amount::Difference {
    left: &Amount::EnteredThisTurn {
        filter: &A_ZOMBIE,
        from: None,
        to: ZoneRef::Battlefield,
        owner_or_ctrl: PlayerRel::You,
        exclude_source: false,
    },
    right: &Amount::Fixed(1),
};

card!(
    index = index::GERALF_THE_FLESHWRIGHT,
    oracle_id = "a62e6cf4-1adb-4c28-b24b-91287bb23e96",
    scryfall_id = "afe3b678-b340-4c53-bbf6-19252a809d73",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Geralf, the Fleshwright",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARLOCK],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&YOUR_LATER_SPELL),
            &[Effect::CreateToken {
                token: &generated_tokens::ZOMBIE_ROGUE_2_2_BLUE_BLACK
            }],
            condition = Some(Condition::YourTurn)
        ),
        triggered!(
            Trigger::EntersBattlefield(&YOUR_ZOMBIE),
            &[Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::P1P1,
                amount: OTHER_ZOMBIES_THIS_TURN
            }]
        ),
    ],
);
