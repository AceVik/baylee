//! `cards/creatures/lgn/willbender.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn willbender() -> CardIndex {
    card_index("0aae277e-e58e-4115-b5fd-0459451e17ec")
}

/// Willbender ({1}{U} 1/2 Human Wizard):
/// "Morph {1}{U}"
/// "When this creature is turned face up, change the target of target spell
/// or ability with a single target."
#[test]
fn willbender_morph_redirects_single_target_spell_to_opponent() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[willbender()],
        &[lightning_bolt()],
    );
    let bears = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, willbender());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let bender = lk::obj(&e, lk::P0, willbender());

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[bears], &[]);

    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let bolt_spell = on_stack(&e, lightning_bolt()).unwrap();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: bender,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[bolt_spell], &[]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, bender), (1, 2));
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
