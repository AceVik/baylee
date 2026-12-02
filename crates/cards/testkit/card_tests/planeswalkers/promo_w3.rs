#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) mod ajani_adversary_of_tyrants;
pub(super) mod ajani_inspiring_leader;
pub(super) mod ajani_strength_of_the_pride;
pub(super) mod ajani_valiant_protector;
pub(super) mod ajani_wise_counselor;
pub(super) mod angrath_captain_of_chaos;
pub(super) mod angrath_the_flame_chained;
pub(super) mod chandra_novice_pyromancer;
pub(super) mod davriel_rogue_shadowmage;
pub(super) mod dovin_baan;
pub(super) mod dovin_hand_of_control;
pub(super) mod estrid_the_masked;
pub(super) mod garruk_cursed_huntsman;
pub(super) mod gideon_blackblade;
pub(super) mod gideon_martial_paragon;
pub(super) mod huatli_dinosaur_knight;
pub(super) mod huatli_radiant_champion;
pub(super) mod jace_ingenious_mind_mage;
pub(super) mod jace_wielder_of_mysteries;
pub(super) mod jaya_venerated_firemage;
pub(super) mod jiang_yanggu;
pub(super) mod liliana_death_s_majesty;
pub(super) mod liliana_death_wielder;
pub(super) mod liliana_the_necromancer;
pub(super) mod lord_windgrace;
pub(super) mod mu_yanling;
pub(super) mod mu_yanling_celestial_wind;
pub(super) mod nicol_bolas_god_pharaoh;
pub(super) mod nissa_genesis_mage;
pub(super) mod nissa_voice_of_zendikar;
pub(super) mod oko_the_trickster;
pub(super) mod rowan_fearless_sparkmage;
pub(super) mod saheeli_rai;
pub(super) mod sarkhan_dragonsoul;
pub(super) mod sarkhan_fireblood;
pub(super) mod sorin_vampire_lord;
pub(super) mod tamiyo_field_researcher;
pub(super) mod teferi_timebender;
pub(super) mod tezzeret_the_schemer;
pub(super) mod vivien_nature_s_avenger;
pub(super) mod vraska_regal_gorgon;
pub(super) mod vraska_relic_seeker;
pub(super) mod wrenn_and_six;

pub(super) fn cross_into_the_next_own_main(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let from = engine.state().turn.number;
    for _ in 0..200 {
        if engine.state().turn.number > from
            && matches!(engine.state().turn.phase, Phase::FirstMain)
            && engine.state().turn.active == seat
            && matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat)
        {
            return;
        }
        let (player, action) = answer_one(engine).expect("a rest on the way to the next turn");
        engine.apply(player, action).expect("the answer is legal");
    }
    panic!("never reached {seat:?}'s next main phase");
}

pub(super) fn add_loyalty(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    walker: ObjectId,
    delta: u16,
) {
    engine
        .dev_state_mut(seat)
        .expect("dev state")
        .object_mut(walker)
        .expect("walker exists")
        .counters
        .add(CounterKind::Loyalty, delta);
    engine.refresh_offer();
}

pub(super) fn float_mana(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    color: ManaColor,
    amount: u32,
) {
    engine.dev_state_mut(seat).expect("dev state").players[usize::from(seat.get())]
        .mana_pool
        .add(color, amount);
    engine.refresh_offer();
}

pub(super) fn target_objects(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    objects: &[ObjectId],
) {
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: vec![],
            },
        )
        .expect("choose target objects");
}

pub(super) fn target_player(engine: &mut Engine<RegistryLookup>, seat: PlayerId, target: PlayerId) {
    let action = if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
        PlayerAction::ChoosePlayer(target)
    } else {
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![target],
        }
    };
    engine.apply(seat, action).expect("choose target player");
}

pub(super) fn settle_with_answers(engine: &mut Engine<RegistryLookup>) {
    for _ in 0..200 {
        if stack_is_empty(engine) && matches!(engine.pending(), Pending::Priority { .. }) {
            return;
        }
        let (player, action) = answer_one(engine).expect("answer pending while settling");
        engine.apply(player, action).expect("legal answer");
    }
    panic!("never settled stack");
}
