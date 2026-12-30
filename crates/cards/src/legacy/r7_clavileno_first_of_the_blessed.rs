//! Clavileño, First of the Blessed as rules revision 7 holds it: its target had
//! to be the player's own, though the card does not say whose. Fixed in revision
//! 8 (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it holds.
//! Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
    Filter::ControlledByYou,
    Filter::Attacking,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::DEMON)),
]);

static GRANTED_TRIGGER_2: AbilityDef = triggered!(
    Trigger::Dies(&Filter::This),
    &[
        Effect::draw(1),
        Effect::CreateTokenModified {
            token: &generated_tokens::VAMPIRE_DEMON_4_3_WHITE_BLACK_FLYING,
            amount: Amount::Fixed(1),
            tapped: true,
            haste: false
        }
    ]
);

card!(
    index = index::CLAVILENO_FIRST_OF_THE_BLESSED,
    oracle_id = "2b62a716-7831-4c76-8f2d-b99b04e33350",
    scryfall_id = "9f55b648-b1ec-407a-a0c7-7647755793d1",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Clavileño, First of the Blessed",
        mana_cost = mana!("{1}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::CLERIC],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::AddSubtype(subtypes::creature::DEMON),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_2),
                Duration::Indefinitely
            )
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
