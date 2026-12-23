//! Vanille, Cheerful l'Cie — {3}{G} — Legendary Creature — Human Cleric
//! Oracle: When Vanille enters, mill two cards, then return a permanent card from your graveyard to your hand.
//! Oracle: At the beginning of your first main phase, if you both own and control Vanille and a creature named Fang, Fearless l'Cie, you may pay {3}{B}{G}. If you do, exile them, then meld them into Ragnarok, Divine Deliverance.
//! Set: FIN #211 — Final Fantasy | Scryfall ID: 91226c1a-63a0-494e-bcf0-77c2d6f49213 | Oracle ID: 577725ae-290f-4081-8352-3317521a096f
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRAVE_CHOICE3: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);

static CHECK4: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::ControlledByYou,
    Filter::OwnedByYou,
]);

static CHECK5: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::OwnedByYou,
    Filter::Named("Fang, Fearless l'Cie"),
]);

card!(
    index = index::VANILLE_CHEERFUL_L_CIE,
    oracle_id = "577725ae-290f-4081-8352-3317521a096f",
    scryfall_id = "91226c1a-63a0-494e-bcf0-77c2d6f49213",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vanille, Cheerful l'Cie",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(2),
        meld_partner = Some("Fang, Fearless l'Cie"),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::Mill {
                    amount: Amount::Fixed(2),
                    target: PlayerRel::You
                },
                Effect::ChooseFromYourGraveyard {
                    filter: &GRAVE_CHOICE3,
                    destination: SearchDest::Hand,
                    tapped: false,
                    optional: false
                }
            ]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::FirstMain,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayManaThen {
                player: PlayerRel::You,
                cost: mana!("{3}{B}{G}"),
                effects: &[Effect::MeldPair {
                    source_name: "Vanille, Cheerful l'Cie",
                    partner_name: "Fang, Fearless l'Cie",
                    partner_types: TypeSet::CREATURE,
                    require_attacking: false,
                    enters_tapped: false,
                    enters_attacking: false,
                    melded: &tokens::RAGNAROK_DIVINE_DELIVERANCE
                }]
            }],
            condition = Some(Condition::All(&[
                Condition::SourceMatches(&CHECK4),
                Condition::ControlCount(&CHECK5, 1)
            ]))
        ),
    ],
);
