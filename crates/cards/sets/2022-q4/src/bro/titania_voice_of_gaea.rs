//! Titania, Voice of Gaea — {1}{G}{G} — Legendary Creature — Elemental
//! Oracle: Reach
//! Oracle: Whenever one or more land cards are put into your graveyard from anywhere, you gain 2 life.
//! Oracle: At the beginning of your upkeep, if there are four or more land cards in your graveyard and you both own and control Titania, Voice of Gaea and a land named Argoth, Sanctum of Nature, exile them, then meld them into Titania, Gaea Incarnate.
//! Set: BRO #193 — The Brothers' War | Scryfall ID: deeb6a21-23b0-44f1-b70e-5899bb9d4a84 | Oracle ID: 42bccda5-1754-4619-b94f-7a72f934a718
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER2: Filter = Filter::And(&[
    Filter::LAND,
    Filter::OwnedByYou,
    Filter::Not(&Filter::IsToken),
]);

static CHECK3: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::ControlledByYou,
    Filter::OwnedByYou,
]);

static CHECK4: Filter = Filter::And(&[
    Filter::LAND,
    Filter::ControlledByYou,
    Filter::OwnedByYou,
    Filter::Named("Argoth, Sanctum of Nature"),
]);

card!(
    index = index::TITANIA_VOICE_OF_GAEA,
    oracle_id = "42bccda5-1754-4619-b94f-7a72f934a718",
    scryfall_id = "deeb6a21-23b0-44f1-b70e-5899bb9d4a84",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::REACH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Titania, Voice of Gaea",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(3),
        toughness = Some(4),
        meld_partner = Some("Argoth, Sanctum of Nature"),
    ),],
    abilities = &[
        triggered!(
            Trigger::ChangesZoneAll {
                origin: None,
                destination: Some(ZoneRef::Graveyard),
                filter: &TRIGGER2,
                exclude_self: false
            },
            &[Effect::gain_life(2)]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::MeldPair {
                source_name: "Titania, Voice of Gaea",
                partner_name: "Argoth, Sanctum of Nature",
                partner_types: TypeSet::LAND,
                require_attacking: false,
                enters_tapped: false,
                enters_attacking: false,
                melded: &tokens::TITANIA_GAEA_INCARNATE
            }],
            condition = Some(Condition::All(&[
                Condition::SourceMatches(&CHECK3),
                Condition::ControlCount(&CHECK4, 1),
                Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &Filter::LAND,
                        zone: ZoneSel::GraveyardOf(PlayerRel::You)
                    },
                    4
                )
            ]))
        ),
    ],
);
