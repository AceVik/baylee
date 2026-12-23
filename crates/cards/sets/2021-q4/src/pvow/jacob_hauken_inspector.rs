//! Jacob Hauken, Inspector // Hauken's Insight — {1}{U} — Legendary Creature — Human Advisor // Legendary Enchantment
//! Oracle: {T}: Draw a card, then exile a card from your hand face down. You may look at that card for as long as it remains exiled. You may pay {4}{U}{U}. If you do, transform Jacob Hauken.
//! Oracle: At the beginning of your upkeep, exile the top card of your library face down. You may look at that card for as long as it remains exiled.
//! Oracle: Once during each of your turns, you may play a land or cast a spell from among the cards exiled with this permanent without paying its mana cost.
//! Set: VOW #65 — Innistrad: Crimson Vow | Scryfall ID: 6b4529c3-8edb-4909-b910-806450a39d2e | Oracle ID: 16d2a56a-7181-4ef3-866b-10dd8615d9e9
//! Face: Jacob Hauken, Inspector — {1}{U} — Legendary Creature — Human Advisor
//! Face: Hauken's Insight —  — Legendary Enchantment
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::JACOB_HAUKEN_INSPECTOR,
    oracle_id = "16d2a56a-7181-4ef3-866b-10dd8615d9e9",
    scryfall_id = "6b4529c3-8edb-4909-b910-806450a39d2e",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Jacob Hauken, Inspector",
            mana_cost = mana!("{1}{U}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ADVISOR],
            power = Some(0),
            toughness = Some(2),
            abilities = &[activated!(
                cost!(TapSelf),
                &[
                    Effect::draw(1),
                    Effect::CaptureAffected {
                        first: &[Effect::ChooseCardEx {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::Hand(PlayerRel::You),
                            filter: &Filter::Any,
                            min: 1,
                            max: Amount::Fixed(1),
                            reveal_chosen: false,
                            movement: ChooseMove::None,
                            not_chosen_movement: ChooseMove::None,
                            then: &[],
                            for_unchosen: &[]
                        }],
                        then: &[Effect::ExileFaceDown {
                            cards: HiddenCards::Defined(DefinedObjects::Remembered),
                            seen_by: HiddenSight::You
                        }]
                    },
                    Effect::PlayerMayPayManaThen {
                        player: PlayerRel::You,
                        cost: mana!("{4}{U}{U}"),
                        effects: &[Effect::SetState {
                            subject: StateSubject::Source,
                            transition: StateTransition::Transform,
                            if_cant: &[]
                        }]
                    }
                ]
            ),],
        ),
        face!(
            name = "Hauken's Insight",
            types = TypeSet::ENCHANTMENT,
            supertypes = SupertypeSet::LEGENDARY,
            abilities = &[
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::Upkeep,
                        whose: PlayerRel::You
                    },
                    &[Effect::ExileFaceDown {
                        cards: HiddenCards::Top {
                            library: PlayerRel::You,
                            count: Amount::Fixed(1)
                        },
                        seen_by: HiddenSight::You
                    }]
                ),
                // "Exiled with this permanent" counts what it exiled as a creature too.
                static_ability!(
                    Filter::Any,
                    Modifier::MayCastWithAltCost {
                        who: PlayerRel::You,
                        zones: AltCastZones::LinkedExile,
                        grant_zone_permission: true,
                        allow_lands: true,
                        with_flash: false,
                        max_mana_value: None,
                        once_per_turn: true,
                        price: AltCastPrice::Mana(ManaCost::ZERO)
                    },
                    condition = Some(Condition::YourTurn)
                ),
            ],
            castable_from_hand = false,
        ),
    ],
);
