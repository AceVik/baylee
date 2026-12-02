//! Zero-gate promotion tests for Wave 4 enchantments (`promo_ench.json`, 50 cards).

#[allow(clippy::wildcard_imports)] // shared enchantment vocabulary
use super::*;

pub(super) fn shock() -> CardIndex {
    card_index("a9d288b8-cdc1-4e55-a0c9-d6edfc95e65d")
}

pub(super) fn snow_covered_plains() -> CardIndex {
    card_index("ac8cc74d-43b4-4118-bba0-dfa8b9c04d45")
}

pub(super) fn snow_covered_swamp() -> CardIndex {
    card_index("d8239a86-7184-4005-ba1e-2dddcd756c47")
}

pub(super) fn dryad_arbor() -> CardIndex {
    card_index("e996cd67-739c-40f4-b276-0042acf26c71")
}

pub(super) fn dauthi_marauder() -> CardIndex {
    card_index("cb754749-a769-4c9c-b62b-4972dfc5069f")
}

pub(super) fn prodigal_sorcerer() -> CardIndex {
    card_index("5e961d15-5972-4e4b-9385-1cd7cd7c6bbe")
}

pub(super) fn coral_commando() -> CardIndex {
    card_index("03ce2235-50d9-4f67-b588-166b9b37c664")
}

pub(super) fn ohran_frostfang() -> CardIndex {
    card_index("b99ada26-9a61-4175-9fb8-15a106960220")
}

pub(super) fn life_of(engine: &Engine<RegistryLookup>, seat: PlayerId) -> i32 {
    engine.state().players[usize::from(seat.get())].life
}

pub(super) fn hand_count(engine: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

pub(super) fn in_exile(
    engine: &Engine<RegistryLookup>,
    owner: PlayerId,
    card: CardIndex,
) -> Option<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Exile(owner))
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == card))
        })
}

pub(super) fn granted_ability_on(engine: &Engine<RegistryLookup>, host: ObjectId) -> Option<u32> {
    priority_offer(engine)
        .abilities
        .iter()
        .find_map(|&(src, idx)| (src == host).then_some(idx))
}

pub(super) fn cast_aura_on(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    aura: CardIndex,
    target: ObjectId,
) -> ObjectId {
    cast_from_hand(engine, seat, aura);
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("aura targets permanent");
    pass_until(engine, stack_is_empty);
    on_battlefield(engine, seat, aura).expect("aura resolved onto battlefield")
}

pub(super) fn settle_leyline_start(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    put_on_battlefield: bool,
) {
    keep_mulligans(engine);
    pass_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::OpeningHandBattlefield,
                ..
            } if *player == seat
        )
    });
    engine
        .apply(seat, PlayerAction::YesNo(put_on_battlefield))
        .expect("answer opening hand leyline prompt");
}

pub(super) fn answer_may_pay(engine: &mut Engine<RegistryLookup>, seat: PlayerId, accept: bool) {
    engine
        .apply(seat, PlayerAction::YesNo(accept))
        .expect("answer optional mana payment");
    if accept && matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat) {
        tap_all_mana(engine, seat);
        engine
            .apply(seat, PlayerAction::PassPriority)
            .expect("settle mana payment window");
    }
}

pub(super) fn next_turn_main(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    let start_turn = engine.state().turn.number;
    pass_until(engine, |e| {
        e.state().turn.number > start_turn
            && e.state().turn.active == seat
            && e.state().turn.phase == Phase::FirstMain
    });
}

mod anthem_of_rakdos;
mod aspect_of_mongoose;
mod barren_glory;
mod beastmaster_s_magemark;
mod bound_in_silence;
mod cover_of_winter;
mod cryptwailing;
mod debtors_knell;
mod earth_surge;
mod eyes_of_the_wisent;
mod faerie_tauntings;
mod fallen_ideal;
mod fatal_attraction;
mod fencer_s_magemark;
mod fool_s_demise;
mod freyalise_s_radiance;
mod gelid_shackles;
mod ghitu_firebreathing;
mod grave_peril;
mod hissing_miasma;
mod hypervolt_grasp;
mod leaden_fists;
mod leyline_of_lifeforce;
mod leyline_of_lightning;
mod leyline_of_singularity;
mod leyline_of_the_void;
mod lignify;
mod lumithread_field;
mod merrow_commerce;
mod militia_s_pride;
mod nihilistic_glee;
mod oblivion_ring;
mod pentarch_ward;
mod petrified_plating;
mod phyrexian_etchings;
mod pillory_of_the_sleepless;
mod promise_of_bunrei;
mod proper_burial;
mod pyromancer_s_swath;
mod reverence;
mod rime_transfusion;
mod seed_the_land;
mod shielding_plax;
mod snake_cult_initiation;
mod spirit_loop;
mod take_possession;
mod taste_for_mayhem;
mod temporal_isolation;
mod verdant_embrace;
mod witch_s_mist;
