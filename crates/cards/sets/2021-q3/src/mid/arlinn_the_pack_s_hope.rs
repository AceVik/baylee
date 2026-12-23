//! Arlinn, the Pack's Hope // Arlinn, the Moon's Fury — {2}{R}{G} — Legendary Planeswalker — Arlinn // Legendary Planeswalker — Arlinn
//! Oracle: Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//! Oracle: +1: Until your next turn, you may cast creature spells as though they had flash, and each creature you control enters with an additional +1/+1 counter on it.
//! Oracle: −3: Create two 2/2 green Wolf creature tokens.
//! Oracle: Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
//! Oracle: +2: Add {R}{G}.
//! Oracle: 0: Until end of turn, Arlinn becomes a 5/5 Werewolf creature with trample, indestructible, and haste.
//! Set: MID #211 — Innistrad: Midnight Hunt | Scryfall ID: 50d4b0df-a1d8-494f-a019-70ce34161320 | Oracle ID: f227ce07-7e96-4a36-ab7c-9be6e777d649
//! Face: Arlinn, the Pack's Hope — {2}{R}{G} — Legendary Planeswalker — Arlinn
//! Face: Arlinn, the Moon's Fury —  — Legendary Planeswalker — Arlinn
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ARLINN_THE_PACK_S_HOPE,
    oracle_id = "f227ce07-7e96-4a36-ab7c-9be6e777d649",
    scryfall_id = "50d4b0df-a1d8-494f-a019-70ce34161320",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Arlinn, the Pack's Hope",
            mana_cost = mana!("{2}{R}{G}"),
            types = TypeSet::PLANESWALKER,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::planeswalker::ARLINN],
            loyalty = Some(4),
            keywords = KeywordSet::DAYBOUND,
            abilities = &[
                loyalty!(
                    1,
                    &[
                        Effect::continuous(
                            &Filter::Any,
                            Modifier::GrantFlash {
                                who: PlayerRel::You,
                                filter: &Filter::CREATURE
                            },
                            Duration::UntilYourNextTurn
                        ),
                        Effect::continuous(
                            &Filter::YOUR_CREATURE,
                            Modifier::AdditionalCounterOnEntryByCount {
                                kind: CounterKind::P1P1,
                                count: PtCount::Fixed(1)
                            },
                            Duration::UntilYourNextTurn
                        ),
                    ]
                ),
                loyalty!(
                    -3,
                    &[Effect::CreateTokenN {
                        token: &generated_tokens::WOLF_2_2_GREEN,
                        amount: Amount::Fixed(2)
                    }]
                ),
            ],
        ),
        face!(
            name = "Arlinn, the Moon's Fury",
            types = TypeSet::PLANESWALKER,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::planeswalker::ARLINN],
            loyalty = Some(4),
            castable_from_hand = false,
            keywords = KeywordSet::NIGHTBOUND,
            abilities = &[
                loyalty!(
                    2,
                    &[
                        Effect::mana(ManaColor::Red, 1),
                        Effect::mana(ManaColor::Green, 1)
                    ]
                ),
                loyalty!(
                    0,
                    &[
                        Effect::continuous(
                            &Filter::This,
                            Modifier::BecomeTypes {
                                types: TypeSet::CREATURE,
                                subtypes: &[subtypes::creature::WEREWOLF]
                            },
                            Duration::UntilEndOfTurn
                        ),
                        Effect::continuous(
                            &Filter::This,
                            Modifier::SetPT(5, 5),
                            Duration::UntilEndOfTurn
                        ),
                        Effect::continuous(
                            &Filter::This,
                            Modifier::AddKeyword(
                                KeywordSet::TRAMPLE
                                    .union(KeywordSet::INDESTRUCTIBLE)
                                    .union(KeywordSet::HASTE)
                            ),
                            Duration::UntilEndOfTurn
                        ),
                    ]
                ),
            ],
        ),
    ],
);
