//! Tyvar the Bellicose — {2}{B}{G} — Legendary Creature — Elf Warrior
//! Oracle: Whenever one or more Elves you control attack, they gain deathtouch until end of turn.
//! Oracle: Each creature you control has "Whenever a mana ability of this creature resolves, put a number of +1/+1 counters on it equal to the amount of mana this creature produced. This ability triggers only once each turn."
//! Set: MAT #48 — March of the Machine: The Aftermath | Scryfall ID: 01a543f0-72fe-4a30-a4a0-356971c1c68a | Oracle ID: a21d321b-2172-4577-a05b-399a019e3448
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_ELVES: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::HasSubtype(subtypes::creature::ELF),
]);
static GROWS_WITH_ITS_MANA: AbilityDef = triggered!(
    Trigger::ManaAbilityResolves(&Filter::This),
    &[Effect::AddCounterSource {
        kind: CounterKind::P1P1,
        amount: Amount::EventAmount
    }],
    once_per_turn = true
);

card!(
    index = index::TYVAR_THE_BELLICOSE,
    oracle_id = "a21d321b-2172-4577-a05b-399a019e3448",
    scryfall_id = "01a543f0-72fe-4a30-a4a0-356971c1c68a",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tyvar the Bellicose",
        mana_cost = mana!("{2}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::WARRIOR],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::AtOnce {
                what: AtOnce::Attack(AttackedTargetKind::Any),
                filter: &YOUR_ELVES
            },
            &[Effect::RepeatEachObject {
                zone: ZoneSel::Battlefield,
                filter: &Filter::Any,
                only_found: true,
                then: &[Effect::PumpEventObject {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::DEATHTOUCH,
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        ),
        static_ability!(
            Filter::YOUR_CREATURE,
            Modifier::GrantTriggeredDefinition(&GROWS_WITH_ITS_MANA)
        ),
    ],
);
