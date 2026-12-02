//! The tests of the Wave 6 creatures under `creatures/promo_w6e/`, one module per card.

#[allow(clippy::wildcard_imports)]
use super::*;

mod apothecary_initiate;
mod ashenmoor_cohort;
mod ashenmoor_gouger;
mod ashenmoor_liege;
mod augury_adept;
mod ballynock_cohort;
mod blazethorn_scarecrow;
mod cenn_s_tactician;
mod chameleon_colossus;
mod everbark_shaman;
mod fencer_clique;
mod fendeep_summoner;
mod fertilid;
mod festercreep;
mod final_sting_faerie;
mod fire_juggler;
mod frogtosser_banneret;
mod heritage_druid;
mod ink_dissolver;
mod inspired_sprite;
mod kithkin_zephyrnaut;
mod leaf_crowned_elder;
mod lightning_crafter;
mod lunk_errant;
mod maralen_of_the_mornsong;
mod mosquito_guard;
mod mudbutton_clanger;
mod nevermaker;
mod nightshade_schemers;
mod offalsnout;
mod overbeing_of_myth;
mod preeminent_captain;
mod pyroclast_consul;
mod rage_forger;
mod sensation_gorger;
mod spitebellows;
mod squeaking_pie_grubfellows;
mod stinkdrinker_bandit;
mod stonehewer_giant;
mod stonybrook_banneret;
mod sunflare_shaman;
mod supreme_exemplar;
mod unstoppable_ash;
mod vengeful_firebrand;
mod walker_of_the_grove;
mod wandering_graybeard;
mod waterspout_weavers;
mod winnower_patrol;
mod wolf_skull_shaman;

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

pub(super) fn kinship_upkeep(
    e: &mut Engine<RegistryLookup>,
    p0: PlayerId,
    p1: PlayerId,
    top_card: ObjectId,
) {
    reach_their_main_phase(e, p1);
    pass_until(e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(e, p0, vec![top_card]);
    pass_until(e, stack_is_empty);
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
