//! Hela, Mistress of Darkness // Dark Tutor — {4}{B}{B} — Legendary Creature — God Sorcerer Villain // Sorcery — Vengeance
//! Oracle: Whenever a player loses life during your turn, you may create that many tapped 2/2 black Zombie creature tokens. Do this only once each turn.
//! Oracle: (Cast only from your graveyard. Then exile it.)
//! Oracle: Search your library for a card, put it into your hand or graveyard, then shuffle. You lose 3 life.
//! Set: MDD #106 — Marvel: Darkhold Destiny | Scryfall ID: 7750d4bb-0463-43fd-bdf3-a14271cace20 | Oracle ID: 203f6f4a-1cf5-4ddc-b60f-676832eeff6b
//! Face: Hela, Mistress of Darkness — {4}{B}{B} — Legendary Creature — God Sorcerer Villain
//! Face: Dark Tutor — {1}{B}{B} — Sorcery — Vengeance
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THE_CARD_FOUND: Filter = Filter::InZone(ZoneRef::Library);

card!(
    index = index::HELA_MISTRESS_OF_DARKNESS,
    oracle_id = "203f6f4a-1cf5-4ddc-b60f-676832eeff6b",
    scryfall_id = "7750d4bb-0463-43fd-bdf3-a14271cace20",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Hela, Mistress of Darkness",
            mana_cost = mana!("{4}{B}{B}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[
                subtypes::creature::GOD,
                subtypes::creature::SORCERER,
                subtypes::creature::VILLAIN
            ],
            power = Some(6),
            toughness = Some(6),
            abilities = &[triggered!(
                Trigger::LosesLife(PlayerRel::EachPlayer),
                &[Effect::MayDoOnceEachTurn {
                    effects: &[Effect::CreateTokenModified {
                        token: &generated_tokens::ZOMBIE_2_2_BLACK,
                        amount: Amount::EventAmount,
                        tapped: true,
                        haste: false
                    }]
                }],
                condition = Some(Condition::YourTurn)
            )],
        ),
        face!(
            name = "Dark Tutor",
            mana_cost = mana!("{1}{B}{B}"),
            types = TypeSet::SORCERY,
            subtypes = &[subtypes::spell::VENGEANCE],
            aftermath = true,
            abilities = &[spell!(&[
                Effect::CaptureAffected {
                    first: &[Effect::SearchAndReveal {
                        library: PlayerRel::You,
                        graveyard: false,
                        filter: &Filter::Any,
                        count: SearchCount::Of(1),
                        distinct: SearchDistinct::Nothing,
                        reveal: false
                    }],
                    then: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &THE_CARD_FOUND,
                        min: 0,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::Hand,
                        not_chosen_movement: ChooseMove::Graveyard,
                        then: &[],
                        for_unchosen: &[]
                    }]
                },
                Effect::ShuffleLibrary {
                    who: PlayerRel::You
                },
                Effect::LoseLife {
                    amount: Amount::Fixed(3),
                    target: PlayerRel::You
                }
            ])],
            castable_from_hand = false,
        ),
    ],
);
