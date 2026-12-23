//! Emrakul, the World Anew — {12} — Legendary Creature — Eldrazi
//! Oracle: When you cast this spell, gain control of all creatures target player controls.
//! Oracle: Flying, protection from spells and from permanents that were cast this turn
//! Oracle: When Emrakul leaves the battlefield, sacrifice all creatures you control.
//! Oracle: Madness—Pay six {C}.
//! Set: MH3 #6 — Modern Horizons 3 | Scryfall ID: b914bfd9-5be3-4459-a68a-9b3ea2747bbc | Oracle ID: 33300e69-29f6-41e4-92ab-82d8b018b217
// IMPLEMENTED — A permanent that was cast this turn also entered this turn, for the stack is
// empty before a turn ends.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHOSEN_PLAYERS: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);
static CAST_THIS_TURN: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::EnteredThisTurn,
    Filter::WasCast,
]);

card!(
    index = index::EMRAKUL_THE_WORLD_ANEW,
    oracle_id = "33300e69-29f6-41e4-92ab-82d8b018b217",
    scryfall_id = "b914bfd9-5be3-4459-a68a-9b3ea2747bbc",
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Emrakul, the World Anew",
        mana_cost = mana!("{12}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELDRAZI],
        power = Some(12),
        toughness = Some(12),
        madness = Some(cost!("{C}{C}{C}{C}{C}{C}")),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&Filter::This),
            &[Effect::GainControlAllEx {
                filter: &CHOSEN_PLAYERS,
                to: PlayerRel::You,
                duration: Duration::Permanent,
                untap: false,
                haste_until_eot: false
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        static_ability!(
            Filter::This,
            Modifier::ProtectionFrom(&Filter::InZone(ZoneRef::Stack))
        ),
        static_ability!(Filter::This, Modifier::ProtectionFrom(&CAST_THIS_TURN)),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::SacrificeAll {
                filter: &Filter::YOUR_CREATURE
            }]
        ),
    ],
);
