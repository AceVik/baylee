//! The tests of the `promo_w3c` creatures, one module per card.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

pub(super) fn through_multiblock_combat(e: &mut Engine<RegistryLookup>) {
    for _ in 0..200 {
        if matches!(e.state().turn.phase, Phase::SecondMain)
            && matches!(e.pending(), Pending::Priority { .. })
        {
            return;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseNumber {
                player, min, max, ..
            } => {
                let assign = 2_u32.clamp(min, max);
                e.apply(player, PlayerAction::ChooseNumber(assign)).unwrap();
            }
            other => panic!("unexpected during multiblock combat: {other:?}"),
        }
    }
    panic!("never reached second main");
}

mod ageless_entity;
mod akki_blizzard_herder;
mod auriok_glaivemaster;
mod chittering_rats;
mod chromescale_drake;
mod drooling_ogre;
mod emissary_of_despair;
mod emissary_of_hope;
mod fangren_firstborn;
mod furnace_dragon;
mod goblin_archaeologist;
mod greater_harvester;
mod karstoderm;
mod leonin_battlemage;
mod mephitic_ooze;
mod nagao_bound_by_honor;
mod neurok_prodigy;
mod nezumi_bone_reader;
mod nezumi_cutthroat;
mod nezumi_ronin;
mod numai_outcast;
mod orochi_ranger;
mod pain_kami;
mod painwracker_oni;
mod pristine_angel;
mod quicksilver_behemoth;
mod rag_dealer;
mod ronin_houndmaster;
mod rootrunner;
mod samurai_enforcers;
mod samurai_of_the_pale_curtain;
mod scavenging_scarab;
mod scuttling_death;
mod shimatsu_the_bloodcloaked;
mod silent_chant_zubera;
mod soratami_mirror_mage;
mod soratami_seer;
mod sosuke_son_of_seshiro;
mod tel_jilad_wolf;
mod thief_of_hope;
mod thousand_legged_kami;
mod vedalken_engineer;
mod venerable_kumo;
mod villainous_ogre;
mod vine_kami;
