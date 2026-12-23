//! Ratadrabik of Urborg as rules revision 5 holds it: the token
//! copies the card in the graveyard and not the creature as it died. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::RATADRABIK_OF_URBORG,
    oracle_id = "b3ab43f2-4f2b-4439-9254-0110ce443fdb",
    scryfall_id = "9315812d-03e8-4eb4-a693-e7adf281f7fb",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ratadrabik of Urborg",
        mana_cost = mana!("{2}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::WIZARD],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 2 },
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::ZOMBIE),
                Filter::ControlledByYou,
                Filter::Another
            ]),
            Modifier::AddKeyword(KeywordSet::VIGILANCE)
        ),
        triggered!(
            Trigger::Dies(&TRIGGER1),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[
                    CopyMod::AddSubtype(subtypes::creature::ZOMBIE),
                    CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY),
                    CopyMod::SetPT(2, 2),
                    CopyMod::AddColor(ColorSet::from_slice(&[Color::Black]))
                ],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }]
        ),
    ],
);
