//! Moira and Teshar — {3}{W}{B} — Legendary Creature — Phyrexian Spirit Bird
//! Oracle: Flying
//! Oracle: Whenever you cast a historic spell, return target nonland permanent card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else. (Artifacts, legendaries, and Sagas are historic.)
//! Set: MOC #7 — March of the Machine Commander | Scryfall ID: 19d0acaa-bfbf-4155-a9b0-5b39c3c87361 | Oracle ID: 445ad01c-c899-424d-8666-ee7bb2a6e535
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_HISTORIC_SPELL: Filter = Filter::And(&[Filter::Historic, Filter::ControlledByYou]);

const PERMANENT_CARD: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::PLANESWALKER),
);

static RETURNABLE: Filter = Filter::And(&[Filter::NONLAND, PERMANENT_CARD]);

const RETURNED: TargetSpec = TargetSpec::CardInGraveyard(&RETURNABLE, PlayerRel::You);

card!(
    index = index::MOIRA_AND_TESHAR,
    oracle_id = "445ad01c-c899-424d-8666-ee7bb2a6e535",
    scryfall_id = "19d0acaa-bfbf-4155-a9b0-5b39c3c87361",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Moira and Teshar",
        mana_cost = mana!("{3}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::PHYREXIAN,
            subtypes::creature::SPIRIT,
            subtypes::creature::BIRD
        ],
        power = Some(4),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&YOUR_HISTORIC_SPELL),
        &[Effect::CaptureAffected {
            first: &[Effect::GraveyardToBattlefield {
                target: RETURNED,
                owner_control: false,
                counters: None
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[
                    Effect::ModifyEvent {
                        modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                        duration: Duration::Indefinitely
                    },
                    Effect::ModifyEvent {
                        modifier: Modifier::ExileInsteadOfLeavingBattlefield,
                        duration: Duration::Indefinitely
                    },
                    Effect::RegisterDelayedTrigger {
                        when: DelayedTriggerWhen::AtStep {
                            step: DelayedStep::EndStep,
                            whose: None,
                            this_turn_only: false,
                            recurring: false
                        },
                        condition: None,
                        targets: None,
                        remember: TriggerRemember::EventObject,
                        effects: &[Effect::exile(TargetSpec::EventObject)]
                    }
                ]
            }]
        }],
        targets = Some(TargetReq::one(RETURNED))
    ),],
);
