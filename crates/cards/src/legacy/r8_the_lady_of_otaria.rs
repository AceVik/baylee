//! The Lady of Otaria as rules revision 8 holds it: Only the selected cards are
//! revealed. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A verbatim copy
//! of the definition from before the fix, so a record from before it replays
//! with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DWARF),
    Filter::ControlledByYou,
]);

static COUNT2: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByYou, Filter::OwnedByYou]);

static DIG3: Filter = Filter::HasSubtype(subtypes::creature::DWARF);

card!(
    index = index::THE_LADY_OF_OTARIA,
    oracle_id = "1ea4f882-6872-4d9e-9532-5ba2bf848d00",
    scryfall_id = "d96a5a00-22a7-4a7b-a7e2-5c055a8384ba",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "The Lady of Otaria",
        mana_cost = mana!("{3}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::AVATAR],
        power = Some(5),
        toughness = Some(5),
        alternative_costs = &[AlternativeCost {
            cost: cost!(TapN {
                filter: &COST1,
                count: 3
            }),
            condition: AltCondition::Always
        }],
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer
        },
        &[Effect::PeekAndReveal {
            library: PlayerRel::You,
            count: Amount::Fixed(4),
            reveal_all: false,
            reveal_chosen: true,
            filter: &DIG3,
            min_pick: 0,
            max_pick: u8::MAX,
            picked: PeekPickDest::Hand,
            rest: PeekRestDest::BottomOfLibrary { random: true },
            if_picked: &[]
        }],
        condition = Some(Condition::AmountAtLeast(
            Amount::EnteredThisTurn {
                filter: &COUNT2,
                from: Some(ZoneRef::Battlefield),
                to: ZoneRef::Graveyard,
                owner_or_ctrl: PlayerRel::EachPlayer,
                exclude_source: false
            },
            1
        ))
    ),],
);
