//! Vaultborn Tyrant as rules revision 5 holds it: the token
//! copies the card in the graveyard and not the creature as it died. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[
        Filter::CREATURE,
        Filter::PowerAtLeast(4),
        Filter::Another,
        Filter::ControlledByYou,
    ]),
]);

static TRIGGER2: Filter = Filter::And(&[Filter::This, Filter::Not(&Filter::IsToken)]);

card!(
    index = index::VAULTBORN_TYRANT,
    oracle_id = "e8d0accc-b320-4c07-8a71-a09db860351e",
    scryfall_id = "62b3f560-262b-4bc3-9aef-535fd7082c28",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Vaultborn Tyrant",
        mana_cost = mana!("{5}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::gain_life(3), Effect::draw(1)]
        ),
        triggered!(
            Trigger::Dies(&TRIGGER2),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[CopyMod::AddType(TypeSet::ARTIFACT)],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }]
        ),
    ],
);
