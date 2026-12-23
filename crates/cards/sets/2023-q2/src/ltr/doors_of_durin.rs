//! Doors of Durin — {3}{R}{G} — Legendary Artifact
//! Oracle: Whenever you attack, scry 2, then you may reveal the top card of your library. If a creature card is revealed this way, put it onto the battlefield tapped and attacking. Until your next turn, it gains trample if you control a Dwarf and hexproof if you control an Elf.
//! Set: LTR #199 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: 8ebd8813-4aaf-48bf-9243-3ec4099b8372 | Oracle ID: d82c77a1-2b81-415d-9f18-47e059c15e01
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_DWARF: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DWARF),
    Filter::ControlledByYou,
]);
static AN_ELF: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ELF),
    Filter::ControlledByYou,
]);

card!(
    index = index::DOORS_OF_DURIN,
    oracle_id = "d82c77a1-2b81-415d-9f18-47e059c15e01",
    scryfall_id = "8ebd8813-4aaf-48bf-9243-3ec4099b8372",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Doors of Durin",
        mana_cost = mana!("{3}{R}{G}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[triggered!(
        Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
        &[
            Effect::scry(2),
            Effect::MayDo {
                effects: &[Effect::RevealTop {
                    player: PlayerRel::You,
                    count: Amount::Fixed(1),
                    filter: &Filter::CREATURE,
                    if_matches: &[Effect::CaptureAffected {
                        first: &[Effect::PutOntoBattlefieldAttacking {
                            subject: DefinedObjects::Spec(TargetSpec::EventObject),
                            owner_control: false,
                            tapped: true
                        }],
                        then: &[
                            Effect::IfCondition {
                                condition: Condition::ControlCount(&A_DWARF, 1),
                                then: &[Effect::PumpFilter {
                                    filter: &Filter::IsRemembered,
                                    controlled_by: None,
                                    power: Amount::Fixed(0),
                                    toughness: Amount::Fixed(0),
                                    keywords: KeywordSet::TRAMPLE,
                                    duration: Duration::UntilYourNextTurn
                                }],
                                otherwise: &[]
                            },
                            Effect::IfCondition {
                                condition: Condition::ControlCount(&AN_ELF, 1),
                                then: &[Effect::PumpFilter {
                                    filter: &Filter::IsRemembered,
                                    controlled_by: None,
                                    power: Amount::Fixed(0),
                                    toughness: Amount::Fixed(0),
                                    keywords: KeywordSet::HEXPROOF,
                                    duration: Duration::UntilYourNextTurn
                                }],
                                otherwise: &[]
                            }
                        ]
                    }],
                    otherwise: &[]
                }]
            }
        ]
    ),],
);
