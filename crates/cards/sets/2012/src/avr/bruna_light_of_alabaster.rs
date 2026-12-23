//! Bruna, Light of Alabaster — {3}{W}{W}{U} — Legendary Creature — Angel
//! Oracle: Flying, vigilance
//! Oracle: Whenever Bruna attacks or blocks, you may attach to it any number of Auras on the battlefield and you may put onto the battlefield attached to it any number of Aura cards that could enchant it from your graveyard and/or hand.
//! Set: C18 #170 — Commander 2018 | Scryfall ID: 58c56bad-68ed-4328-a7ea-c528b58dc2fd | Oracle ID: e8f213eb-58db-4fab-bd0b-2acfd0a86ac3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static AURA: Filter = Filter::HasSubtype(subtypes::enchantment::AURA);

card!(
    index = index::BRUNA_LIGHT_OF_ALABASTER,
    oracle_id = "e8f213eb-58db-4fab-bd0b-2acfd0a86ac3",
    scryfall_id = "58c56bad-68ed-4328-a7ea-c528b58dc2fd",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING.union(KeywordSet::VIGILANCE),
    faces = &[face!(
        name = "Bruna, Light of Alabaster",
        mana_cost = mana!("{3}{W}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ANGEL],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        // Cards of both zones are one choice; an Aura that can't enchant Bruna stays
        // where it is (CR 303.4i).
        triggered!(
            Trigger::AnyOf(&[
                Trigger::Attacks(&Filter::This),
                Trigger::Blocks(&Filter::This)
            ]),
            &[
                Effect::AttachChosen {
                    filter: &AURA,
                    to: TargetSpec::ThisObject,
                    max: Amount::Fixed(99),
                    optional: true
                },
                Effect::CaptureAffected {
                    first: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::AnyOf(&[
                            ChooseZone::Hand(PlayerRel::You),
                            ChooseZone::Graveyard(PlayerRel::You)
                        ]),
                        filter: &AURA,
                        min: 0,
                        max: Amount::Fixed(99),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[]
                    }],
                    then: &[Effect::PutOntoBattlefieldAttached {
                        subject: DefinedObjects::Remembered,
                        host: AttachHost::Spec(TargetSpec::ThisObject),
                        owner_control: false,
                        tapped: false
                    }]
                }
            ]
        ),
    ],
);
