//! Shared helpers and card handles for Wave 6 enchantment promotion tests.
pub use super::*;

pub fn azure_mage() -> CardIndex {
    card_index("bbf9fd47-10e1-4749-b06f-4fe72200afc7")
}

pub fn bonesplitter() -> CardIndex {
    card_index("452e3f5f-ce17-4682-966b-5cc100210aee")
}

pub fn coral_commando() -> CardIndex {
    card_index("03ce2235-50d9-4f67-b588-166b9b37c664")
}

pub fn hexdrinker() -> CardIndex {
    card_index("69bc2afd-9f53-47f2-b9c8-f12732784e10")
}

pub fn mind_rot() -> CardIndex {
    card_index("ad44cf74-b717-48fb-9fa2-77512024d76a")
}

pub fn prodigal_sorcerer() -> CardIndex {
    card_index("5e961d15-5972-4e4b-9385-1cd7cd7c6bbe")
}

pub fn putrefy() -> CardIndex {
    card_index("9b271430-f53d-42d6-a547-2f286dd9bcb6")
}

pub fn shock() -> CardIndex {
    card_index("a9d288b8-cdc1-4e55-a0c9-d6edfc95e65d")
}

pub fn w6_hand_count(engine: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

pub fn w6_in_exile(
    engine: &Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
) -> Option<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Exile(seat))
        .iter()
        .copied()
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == card))
        })
}

pub fn w6_cast_aura(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    aura: CardIndex,
    target: ObjectId,
) -> ObjectId {
    cast_from_hand(engine, seat, aura);
    aim_at(engine, seat, target);
    pass_until(engine, stack_is_empty);
    engine
        .state()
        .battlefield_view()
        .into_iter()
        .find(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == seat
                    && o.attached_to == Some(target)
                    && o.card.is_some_and(|c| c.index == aura)
            })
        })
        .expect("resolved Aura attached to target")
}

pub fn w6_aim_player(engine: &mut Engine<RegistryLookup>, seat: PlayerId, target: PlayerId) {
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player, .. } = engine.pending().clone() else {
        panic!("expected player target choice")
    };
    assert_eq!(player, seat);
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![target],
            },
        )
        .expect("choose player target");
}

pub fn w6_answer_may(engine: &mut Engine<RegistryLookup>, seat: PlayerId, yes: bool) {
    pass_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = engine.pending().clone() else {
        panic!("expected YesNo choice")
    };
    assert_eq!(player, seat);
    engine
        .apply(seat, PlayerAction::YesNo(yes))
        .expect("answer YesNo choice");
}

pub fn w6_advance_to_turn_main(engine: &mut Engine<RegistryLookup>, turn: u32, seat: PlayerId) {
    pass_until(engine, |e| {
        e.state().turn.number >= turn
            && e.state().turn.active == seat
            && e.state().turn.phase == Phase::PrecombatMain
    });
}

pub fn w6_activate_granted(engine: &mut Engine<RegistryLookup>, seat: PlayerId, source: ObjectId) {
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority");
    };
    let (_, ability_index) = legal
        .abilities
        .iter()
        .copied()
        .find(|(id, idx)| *id == source && baylee_engine::choice::granted_slot(*idx).is_some())
        .expect("granted ability offered on source");
    engine
        .apply(
            seat,
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        )
        .expect("activate granted ability");
}

pub fn w6_tokens(
    engine: &Engine<RegistryLookup>,
    seat: PlayerId,
    subtype: baylee_core::ids::SubtypeId,
) -> Vec<ObjectId> {
    engine
        .state()
        .battlefield_view()
        .into_iter()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == seat
                    && !o.is_card()
                    && o.characteristics().subtypes.contains(subtype)
            })
        })
        .collect()
}

mod baneful_omen;
mod bear_umbra;
mod beastmaster_ascension;
mod boar_umbra;
mod canopy_cover;
mod cast_through_time;
mod claws_of_valakut;
mod crab_umbra;
mod curse_of_wizardry;
mod dark_tutelage;
mod demonic_appetite;
mod domestication;
mod drake_umbra;
mod eel_umbra;
mod eland_umbra;
mod eldrazi_conscription;
mod electropotence;
mod furnace_celebration;
mod hyena_umbra;
mod ice_cage;
mod inexorable_tide;
mod jace_s_erasure;
mod khalni_heart_expedition;
mod leyline_of_anticipation;
mod leyline_of_sanctity;
mod leyline_of_vitality;
mod liliana_s_caress;
mod luminous_wake;
mod lurking_predators;
mod mammoth_umbra;
mod mark_of_asylum;
mod mire_blight;
mod predatory_urge;
mod primal_cocoon;
mod quag_sickness;
mod quest_for_pure_flame;
mod quest_for_the_gemblades;
mod quest_for_the_holy_relic;
mod relic_putrescence;
mod sanguine_bond;
mod snake_umbra;
mod soul_stair_expedition;
mod spider_umbra;
mod splinter_twin;
mod tempered_steel;
mod time_of_heroes;
mod training_grounds;
mod volition_reins;
mod zektar_shrine_expedition;
