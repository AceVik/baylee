//! Curse of Misfortunes — {4}{B} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: At the beginning of your upkeep, you may search your library for a Curse card that doesn't have the same name as a Curse attached to enchanted player, put it onto the battlefield attached to that player, then shuffle.
//! Set: DKA #56 — Dark Ascension | Scryfall ID: c531d218-ff1c-4333-a19d-446d709b1e28 | Oracle ID: b03c7c8d-8206-45cd-8ead-8f7b35c03a7a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CURSE: Filter = Filter::HasSubtype(subtypes::enchantment::CURSE);
static CURSES_ON_THEM: Filter =
    Filter::And(&[CURSE, Filter::AttachedToPlayer(PlayerRel::EnchantedPlayer)]);
static OTHER_CURSE: Filter = Filter::And(&[
    CURSE,
    Filter::Not(&Filter::SharesNameWithPermanent(&CURSES_ON_THEM)),
]);

card!(
    index = index::CURSE_OF_MISFORTUNES,
    oracle_id = "b03c7c8d-8206-45cd-8ead-8f7b35c03a7a",
    scryfall_id = "c531d218-ff1c-4333-a19d-446d709b1e28",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of Misfortunes",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::AnyPlayer
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::SearchAndReveal {
                        library: PlayerRel::You,
                        graveyard: false,
                        filter: &OTHER_CURSE,
                        count: SearchCount::Of(1),
                        distinct: SearchDistinct::Nothing,
                        reveal: false
                    }],
                    then: &[
                        Effect::PutOntoBattlefieldAttached {
                            subject: DefinedObjects::Remembered,
                            host: AttachHost::Spec(TargetSpec::Player(PlayerRel::EnchantedPlayer)),
                            owner_control: false,
                            tapped: false
                        },
                        Effect::ShuffleLibrary {
                            who: PlayerRel::You
                        }
                    ]
                }]
            }]
        ),
    ],
);
