//! Wave 2a promoted instant tests (`promo-inst-1`).

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::choice::NumberPrompt;

pub(super) const P0: PlayerId = PlayerId::new(0);
pub(super) const P1: PlayerId = PlayerId::new(1);

pub(super) fn hand_count(engine: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

pub(super) fn is_exiled(engine: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    lk::zone_of(engine, id) == Zone::Exile
}

#[track_caller]
pub(super) fn choose_player_or_target(engine: &mut Engine<RegistryLookup>, target: PlayerId) {
    match engine.pending().clone() {
        Pending::ChoosePlayer { player, options } => {
            assert!(
                options.contains(&target),
                "expected {target:?} in player options {options:?}"
            );
            engine
                .apply(player, PlayerAction::ChoosePlayer(target))
                .expect("choose target player");
        }
        Pending::ChooseTargets {
            player,
            player_options,
            ..
        } => {
            assert!(
                player_options.contains(&target),
                "expected {target:?} in player target options {player_options:?}"
            );
            engine
                .apply(
                    player,
                    PlayerAction::ChooseTargets {
                        objects: vec![],
                        players: vec![target],
                    },
                )
                .expect("choose player target");
        }
        other => panic!("expected ChoosePlayer or ChooseTargets, got {other:?}"),
    }
}

#[track_caller]
pub(super) fn choose_objects(engine: &mut Engine<RegistryLookup>, objects: &[ObjectId]) {
    let Pending::ChooseCards { player, .. } = engine.pending().clone() else {
        panic!("expected ChooseCards, got {:?}", engine.pending());
    };
    engine
        .apply(
            player,
            PlayerAction::ChooseObjects {
                objects: objects.to_vec(),
            },
        )
        .expect("choose cards");
}

#[track_caller]
pub(super) fn choose_face(engine: &mut Engine<RegistryLookup>, face_idx: usize) {
    let Pending::ChooseCastMode {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCastMode, got {:?}", engine.pending());
    };
    let slot = options
        .iter()
        .find(|o| o.kind == CastModeKind::Face(face_idx))
        .unwrap_or_else(|| panic!("expected Face({face_idx}) in {options:?}"));
    let idx = usize::try_from(slot.index).expect("mode slot index");
    engine
        .apply(player, PlayerAction::ChooseMode(idx))
        .expect("choose split face");
}

#[track_caller]
pub(super) fn cast_split_face(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    face_idx: usize,
) {
    cast_with_floating(engine, seat, card);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        choose_face(engine, face_idx);
    }
}

#[track_caller]
pub(super) fn cast_replicated(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    times: u32,
) {
    cast_with_floating(engine, seat, card);
    let Pending::ChooseNumber {
        player,
        min,
        max,
        reason,
    } = engine.pending().clone()
    else {
        panic!(
            "expected replicate ChooseNumber, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, seat);
    assert_eq!(min, 0);
    assert!(
        times <= max,
        "replicate count {times} exceeds offered max {max}"
    );
    assert!(
        matches!(reason, NumberPrompt::Replicate { .. }),
        "expected NumberPrompt::Replicate, got {reason:?}"
    );
    engine
        .apply(seat, PlayerAction::ChooseNumber(times))
        .expect("choose replicate count");
}

#[track_caller]
pub(super) fn splice_onto_arcane(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    host: CardIndex,
    splice_card: ObjectId,
) {
    cast_with_floating(engine, seat, host);
    let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::Splice,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChoicePrompt::Splice, got {:?}", engine.pending());
    };
    assert_eq!(player, seat);
    assert!(
        options.contains(&splice_card),
        "expected splice card {splice_card:?} in {options:?}"
    );
    engine
        .apply(
            seat,
            PlayerAction::ChooseObjects {
                objects: vec![splice_card],
            },
        )
        .expect("reveal splice card");
    while matches!(
        engine.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::Splice,
            ..
        }
    ) {
        engine
            .apply(seat, PlayerAction::ChooseObjects { objects: vec![] })
            .expect("stop splicing additional cards");
    }
}

#[track_caller]
pub(super) fn cast_flashback(engine: &mut Engine<RegistryLookup>, seat: PlayerId, card: ObjectId) {
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("start flashback cast");
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(engine, CastModeKind::Flashback);
        engine
            .apply(seat, PlayerAction::ChooseMode(slot))
            .expect("choose flashback mode");
    }
}

#[track_caller]
pub(super) fn activate_transmute(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: ObjectId,
) {
    engine
        .apply(
            seat,
            PlayerAction::ActivateAbility {
                source: card,
                ability_index: 0,
            },
        )
        .expect("activate transmute");
}

mod ancient_grudge;
mod barrel_down_sokenzan;
mod bound;
mod cerebral_vortex;
mod chant_of_vitu_ghazi;
mod charge_across_the_araba;
mod clutch_of_the_undercity;
mod death_of_a_thousand_stings;
mod dizzy_spell;
mod evermind;
mod gigadrowse;
mod glacial_ray;
mod hail_of_arrows;
mod hide;
mod hit;
mod hundred_talon_strike;
mod into_the_fray;
mod leap_of_flame;
mod muddle_the_mixture;
mod parallectric_feedback;
mod peel_from_reality;
mod plow_through_reito;
mod pulse_of_the_grid;
mod pyromatics;
mod quickchange;
mod schismotivate;
mod seeds_of_strength;
mod shred_memory;
mod spiritual_visit;
mod stand_together;
mod sudden_shock;
mod thunderheads;
mod to_arms;
mod toils_of_night_and_day;
mod torrent_of_stone;
mod veil_of_secrecy;
mod vital_surge;
mod wear_away;
mod weight_of_spires;
mod yamabushi_s_flame;
