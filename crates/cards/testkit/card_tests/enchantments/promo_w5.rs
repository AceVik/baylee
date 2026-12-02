//! Shared helpers and card handles for Wave 5 enchantment promotion tests.
pub use super::*;

pub fn ashenmoor_gouger() -> CardIndex {
    card_index("eaedc09f-43b8-42db-a645-0ac3baf1de12")
}

pub fn azorius_guildmage() -> CardIndex {
    card_index("16f61f69-cdde-4b6c-b855-c74db9038ceb")
}

pub fn colossification() -> CardIndex {
    card_index("05c5ee65-651b-4bfb-b57f-305026507135")
}

pub fn coral_commando() -> CardIndex {
    card_index("03ce2235-50d9-4f67-b588-166b9b37c664")
}

pub fn dauthi_marauder() -> CardIndex {
    card_index("cb754749-a769-4c9c-b62b-4972dfc5069f")
}

pub fn lash_out() -> CardIndex {
    card_index("398d57bb-4653-4652-aa42-7cea4317be0a")
}

pub fn lightning_helix() -> CardIndex {
    card_index("800c258a-cfc4-4a54-a667-065ea8dea69e")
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

pub fn sprout() -> CardIndex {
    card_index("424c6f5e-b386-47e9-b3fe-25b263097d40")
}

pub fn hand_count(engine: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

pub fn in_exile(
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

pub fn w5_cast_aura(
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

pub fn w5_aim_player(engine: &mut Engine<RegistryLookup>, seat: PlayerId, target: PlayerId) {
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

pub fn w5_answer_may(engine: &mut Engine<RegistryLookup>, seat: PlayerId, yes: bool) {
    pass_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = engine.pending().clone() else {
        panic!("expected YesNo choice")
    };
    assert_eq!(player, seat);
    engine
        .apply(seat, PlayerAction::YesNo(yes))
        .expect("answer YesNo choice");
}

pub fn w5_advance_to_turn_main(engine: &mut Engine<RegistryLookup>, turn: u32, seat: PlayerId) {
    pass_until(engine, |e| {
        e.state().turn.number >= turn
            && e.state().turn.active == seat
            && e.state().turn.phase == Phase::PrecombatMain
    });
}

pub fn w5_activate_granted(engine: &mut Engine<RegistryLookup>, seat: PlayerId, source: ObjectId) {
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

pub fn w5_cascade_offer(engine: &mut Engine<RegistryLookup>) -> ObjectId {
    pass_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
    match engine.pending().clone() {
        Pending::YesNo {
            prompt: YesNoPrompt::CastWithoutPaying { card },
            ..
        } => card,
        other => panic!("expected cascade offer, got {other:?}"),
    }
}

pub fn w5_tokens(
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

mod angelic_benediction;
mod ardent_plea;
mod armored_ascension;
mod auramancer_s_guise;
mod banewasp_affliction;
mod biting_tether;
mod blowfly_infestation;
mod boon_reflection;
mod circle_of_affliction;
mod cloven_casting;
mod cradle_of_vitality;
mod cream_of_the_crop;
mod crumbling_ashes;
mod daily_regimen;
mod declaration_of_naught;
mod dragon_appeasement;
mod dust_corona;
mod elder_mastery;
mod elemental_mastery;
mod fists_of_the_demigod;
mod glory_of_warfare;
mod greater_auramancy;
mod helm_of_the_ghastlord;
mod hostile_realm;
mod idle_thoughts;
mod life_and_limb;
mod mayael_s_aria;
mod memory_erosion;
mod mighty_emergence;
mod necrogenesis;
mod ooze_garden;
mod power_of_fire;
mod predatory_advantage;
mod prismatic_omen;
mod prison_term;
mod protective_bubble;
mod raking_canopy;
mod recumbent_bliss;
mod runed_halo;
mod sigil_of_the_nayan_gods;
mod soaring_hope;
mod steel_of_the_godhead;
mod stormcaller_s_boon;
mod sylvan_echoes;
mod thought_reflection;
mod utopia_vow;
mod vampiric_link;
mod vicious_shadows;
