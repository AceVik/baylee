//! `crates/cards/sets/2004/src/chk/burr_grafter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn burr_grafter() -> CardIndex {
    card_index("eb527a7d-8957-4667-b50d-ed4398418664")
}

/// Burr Grafter ({3}{G} 2/2 Spirit):
/// "Sacrifice this creature: Target creature gets +2/+2 until end of turn."
/// "Soulshift 3 (When this creature dies, you may return target Spirit card with
/// mana value 3 or less from your graveyard to your hand.)"
#[test]
fn burr_grafter_sacrifices_to_pump_and_triggers_soulshift_three() {
    let mut e = lk::game(
        SEED,
        &[
            burr_grafter(),
            index::GRIZZLY_BEARS,
            index::HEARTH_KAMI,
            index::GIBBERING_KAMI,
        ],
        &[],
        &[],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let mv2_spirit = lk::obj(&e, lk::P0, index::HEARTH_KAMI);
    let mv4_spirit = lk::obj(&e, lk::P0, index::GIBBERING_KAMI);
    bury(&mut e, &[mv2_spirit, mv4_spirit]);

    // Ability 1 (activated): sacrifice Burr Grafter to pump Grizzly Bears (+2/+2).
    // Sacrificing kills Burr Grafter, triggering Soulshift 3 right on top of the stack.
    activate(&mut e, lk::P0, burr_grafter(), 1);
    lk::aim(&mut e, &[bears], &[]);

    // Soulshift 3 target menu offers MV <= 3 Spirit (Hearth Kami), excludes MV 4 Spirit.
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Soulshift 3 target choice, got {:?}", e.pending());
    };
    assert_eq!(options, vec![mv2_spirit]);
    assert!(!options.contains(&mv4_spirit), "MV 4 Spirit exceeds Soulshift 3");
    lk::aim(&mut e, &[mv2_spirit], &[]);

    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, burr_grafter()).is_some());
    assert!(in_hand(&e, lk::P0, index::HEARTH_KAMI).is_some());
    assert!(in_graveyard(&e, lk::P0, index::GIBBERING_KAMI).is_some());
    assert_eq!(pt(&e, bears), (4, 4), "sacrifice ability gave Bears +2/+2");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bears), (2, 2));
}
