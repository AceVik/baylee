//! The tests of the Wave 5 creatures under `creatures/promo_w5e/`, one module per card.

#[allow(clippy::wildcard_imports)]
use super::*;

mod adder_staff_boggart;
mod aethersnipe;
mod benthicore;
mod bog_hoodlums;
mod boggart_forager;
mod boggart_harbinger;
mod boggart_mob;
mod briarhorn;
mod brion_stoutarm;
mod burrenton_forge_tender;
mod ceaseless_searblades;
mod changeling_berserker;
mod changeling_hero;
mod changeling_titan;
mod cloudgoat_ranger;
mod cloudthresher;
mod dawnfluke;
mod doran_the_siege_tower;
mod dreamspoiler_witches;
mod elvish_branchbender;
mod elvish_eulogist;
mod elvish_harbinger;
mod faerie_harbinger;
mod faultgrinder;
mod galepowder_mage;
mod giant_harbinger;
mod glarewielder;
mod glen_elendra_pranksters;
mod goatnapper;
mod hamletback_goliath;
mod horde_of_notions;
mod hunter_of_eyeblights;
mod immaculate_magistrate;
mod incandescent_soulstoke;
mod ingot_chewer;
mod inner_flame_acolyte;
mod jagged_scar_archers;
mod kithkin_harbinger;
mod lairwatch_giant;
mod masked_admirers;
mod merrow_harbinger;
mod mirror_entity;
mod mournwhelk;
mod nath_of_the_gilt_leaf;
mod nath_s_elite;
mod nightshade_stinger;
mod nova_chaser;
mod oaken_brawler;
mod whip_spine_drake;

pub(super) fn cr_start(duel: Duel) -> (Engine<RegistryLookup>, PlayerId, PlayerId) {
    let mut e = duel.start();
    keep_mulligans(&mut e);
    let p0 = PlayerId::new(0);
    reach_main_phase(&mut e, p0);
    (e, p0, PlayerId::new(1))
}

pub(super) fn float_all_mana(e: &mut Engine<RegistryLookup>, seat: PlayerId, amount: u32) {
    let pool =
        &mut e.dev_state_mut(seat).expect("dev state").players[usize::from(seat.get())].mana_pool;
    for color in ManaColor::ALL {
        pool.add(color, amount);
    }
    e.refresh_offer();
}

#[track_caller]
pub(super) fn choose_targets(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    objects: Vec<ObjectId>,
    players: Vec<PlayerId>,
) {
    assert!(
        matches!(e.pending(), Pending::ChooseTargets { .. }),
        "expected ChooseTargets, got {:?}",
        e.pending()
    );
    e.apply(seat, PlayerAction::ChooseTargets { objects, players })
        .unwrap();
}

#[track_caller]
pub(super) fn choose_objects(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    objects: Vec<ObjectId>,
) {
    assert!(
        matches!(e.pending(), Pending::ChooseCards { .. }),
        "expected ChooseCards, got {:?}",
        e.pending()
    );
    e.apply(seat, PlayerAction::ChooseObjects { objects })
        .unwrap();
}

pub(super) fn settle_clash(e: &mut Engine<RegistryLookup>) {
    for _ in 0..100 {
        if stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }) {
            return;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::ClashBottom { .. },
                ..
            } => {
                e.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            other => panic!("unexpected clash prompt: {other:?}"),
        }
    }
    panic!("clash failed to settle");
}

pub(super) fn cross_turn(e: &mut Engine<RegistryLookup>, p0: PlayerId, p1: PlayerId) {
    reach_their_main_phase(e, p1);
    reach_their_main_phase(e, p0);
}

pub(super) fn finish_combat(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |eng| {
        eng.state().turn.phase == Phase::SecondMain && stack_is_empty(eng)
    });
}
