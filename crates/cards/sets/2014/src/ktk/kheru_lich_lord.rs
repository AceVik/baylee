//! Kheru Lich Lord — {3}{B}{G}{U} — Creature — Zombie Wizard
//! Oracle: At the beginning of your upkeep, you may pay {2}{B}. If you do, return a creature card at random from your graveyard to the battlefield. It gains flying, trample, and haste. Exile that card at the beginning of your next end step. If it would leave the battlefield, exile it instead of putting it anywhere else.
//! Set: KTK #182 — Khans of Tarkir | Scryfall ID: e7fbca8d-34a3-4df1-986a-36fca142a758 | Oracle ID: 7e4cbfd1-2393-4643-bc05-022d06b30210
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KHERU_LICH_LORD,
    oracle_id = "7e4cbfd1-2393-4643-bc05-022d06b30210",
    scryfall_id = "e7fbca8d-34a3-4df1-986a-36fca142a758",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kheru Lich Lord",
        mana_cost = mana!("{3}{B}{G}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::WIZARD],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::PlayerMayPayManaThen {
            player: PlayerRel::You,
            cost: mana!("{2}{B}"),
            effects: &[Effect::ChooseCardConstrained {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::You),
                filter: &Filter::CREATURE,
                min: 1,
                max: Amount::Fixed(1),
                at_random: true,
                distinct_names: false,
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: false },
                then: &[
                    Effect::ModifyEvent {
                        modifier: Modifier::AddKeyword(
                            KeywordSet::FLYING
                                .union(KeywordSet::TRAMPLE)
                                .union(KeywordSet::HASTE)
                        ),
                        duration: Duration::Indefinitely
                    },
                    Effect::ModifyEvent {
                        modifier: Modifier::ExileInsteadOfLeavingBattlefield,
                        duration: Duration::Indefinitely
                    },
                    Effect::RegisterDelayedTrigger {
                        when: DelayedTriggerWhen::AtStep {
                            step: DelayedStep::EndStep,
                            whose: Some(PlayerRel::You),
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
        }]
    ),],
);
