//! Leonardo da Vinci — {2}{U} — Legendary Creature — Human Artificer
//! Oracle: {3}{U}{U}: Until end of turn, Thopters you control have base power and toughness X/X, where X is the number of cards in your hand.
//! Oracle: {2}{U}, {T}: Draw a card, then discard a card. If the discarded card was an artifact card, exile it from your graveyard. If you do, create a token that's a copy of it, except it's a 0/2 Thopter artifact creature with flying in addition to its other types.
//! Set: ACR #20 — Assassin's Creed | Scryfall ID: 283d04a5-3639-42de-b940-ffa7e609e527 | Oracle ID: 92a287a0-b3cc-4040-a530-fb71510cfc67
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_THOPTER: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::THOPTER),
    Filter::ControlledByYou,
]);

static ARTIFACT_CARD_IN_GRAVEYARD: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::InZone(ZoneRef::Graveyard)]);

card!(
    index = index::LEONARDO_DA_VINCI,
    oracle_id = "92a287a0-b3cc-4040-a530-fb71510cfc67",
    scryfall_id = "283d04a5-3639-42de-b940-ffa7e609e527",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Leonardo da Vinci",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            cost!("{3}{U}{U}"),
            &[Effect::SetPTByCountFilter {
                filter: &YOUR_THOPTER,
                power: PtCount::CardsInHand(PlayerRel::You),
                toughness: PtCount::CardsInHand(PlayerRel::You),
                duration: Duration::UntilEndOfTurn
            }]
        ),
        activated!(
            cost!("{2}{U}", TapSelf),
            &[
                Effect::draw(1),
                Effect::CaptureAffected {
                    first: &[Effect::DiscardForPlayers {
                        who: PlayerRel::You,
                        count: 1
                    }],
                    then: &[Effect::ForEachRemembered {
                        filter: &ARTIFACT_CARD_IN_GRAVEYARD,
                        effects: &[Effect::CaptureAffected {
                            first: &[Effect::exile(TargetSpec::EventObject)],
                            then: &[Effect::ForEachRemembered {
                                filter: &Filter::Any,
                                effects: &[Effect::CreateTokenCopy {
                                    target: TargetSpec::EventObject,
                                    controller: PlayerRel::You,
                                    amount: Amount::Fixed(1),
                                    mods: &[
                                        CopyMod::AddType(
                                            TypeSet::ARTIFACT.union(TypeSet::CREATURE)
                                        ),
                                        CopyMod::AddSubtype(subtypes::creature::THOPTER),
                                        CopyMod::SetPT(0, 2),
                                        CopyMod::AddKeyword(KeywordSet::FLYING)
                                    ],
                                    tapped: false,
                                    attacking: false,
                                    haste_until_eot: false,
                                    cleanup: CopyCleanup::None
                                }]
                            }]
                        }]
                    }]
                }
            ]
        ),
    ],
);
