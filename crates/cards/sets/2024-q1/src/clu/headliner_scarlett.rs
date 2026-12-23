//! Headliner Scarlett — {3}{R} — Legendary Creature — Human Warlock
//! Oracle: Haste
//! Oracle: When Headliner Scarlett enters, creatures target player controls can't block this turn.
//! Oracle: At the beginning of your upkeep, exile the top card of your library face down. You may look at and play that card this turn.
//! Set: CLU #4 — Ravnica: Clue Edition | Scryfall ID: be77b98a-dd79-477c-8ab2-7ebf5637a89e | Oracle ID: f5420901-b5e6-4d54-b3e8-5f45e37f1fab
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HEADLINER_SCARLETT,
    oracle_id = "f5420901-b5e6-4d54-b3e8-5f45e37f1fab",
    scryfall_id = "be77b98a-dd79-477c-8ab2-7ebf5637a89e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::HASTE,
    faces = &[face!(
        name = "Headliner Scarlett",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARLOCK],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        // The chosen player is "you" for the sentence, so that a creature that comes
        // under their control later this turn can't block either (CR 611.2c).
        triggered!(
            Trigger::ETB,
            &[Effect::AsPlayer {
                who: PlayerRel::Chosen,
                effects: &[Effect::continuous(
                    &Filter::YOUR_CREATURE,
                    Modifier::CantBlock(&Filter::Any),
                    Duration::UntilEndOfTurn
                )]
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::CaptureAffected {
                first: &[Effect::ExileFaceDown {
                    cards: HiddenCards::Top {
                        library: PlayerRel::You,
                        count: Amount::Fixed(1)
                    },
                    seen_by: HiddenSight::You
                }],
                then: &[Effect::GrantRememberedExilePermission {
                    filter: &Filter::Any,
                    permission: ExilePermission::play(PlayWindow::ThisTurn)
                }]
            }]
        ),
    ],
);
