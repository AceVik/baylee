//! Graf Rats — {1}{B} — Creature — Rat
//! Oracle: At the beginning of combat on your turn, if you both own and control this creature and a creature named Midnight Scavengers, exile them, then meld them into Chittering Host.
//! Set: INR #113 — Innistrad Remastered | Scryfall ID: f830ede6-ddbf-49b9-80cd-e3dbeccbf208 | Oracle ID: 852edc00-9d98-427c-9869-7d0c8c121118
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK3: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::ControlledByYou,
    Filter::OwnedByYou,
]);

static CHECK4: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::OwnedByYou,
    Filter::Named("Midnight Scavengers"),
]);

card!(
    index = index::GRAF_RATS,
    oracle_id = "852edc00-9d98-427c-9869-7d0c8c121118",
    scryfall_id = "f830ede6-ddbf-49b9-80cd-e3dbeccbf208",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Graf Rats",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::RAT],
        power = Some(2),
        toughness = Some(1),
        meld_partner = Some("Midnight Scavengers"),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[Effect::MeldPair {
            source_name: "Graf Rats",
            partner_name: "Midnight Scavengers",
            partner_types: TypeSet::CREATURE,
            require_attacking: false,
            enters_tapped: false,
            enters_attacking: false,
            melded: &tokens::CHITTERING_HOST
        }],
        condition = Some(Condition::All(&[
            Condition::SourceMatches(&CHECK3),
            Condition::ControlCount(&CHECK4, 1)
        ]))
    ),],
);
