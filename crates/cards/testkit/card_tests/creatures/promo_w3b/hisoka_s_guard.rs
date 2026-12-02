//! `crates/cards/sets/2004/src/chk/hisoka_s_guard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn hisoka_s_guard() -> CardIndex {
    card_index("6136f019-da8f-471e-9ac5-41e535aa8a21")
}

/// Hisoka's Guard ({1}{U} 1/1 Human Wizard):
/// "You may choose not to untap this creature during your untap step."
/// "{1}{U}, {T}: Another target creature you control has shroud for as long as
/// this creature remains tapped."
#[test]
fn hisoka_s_guard_grants_shroud_while_kept_tapped_and_ends_on_untap() {
    let mut e = lk::game(
        SEED,
        &[hisoka_s_guard(), index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    let guard = lk::obj(&e, lk::P0, hisoka_s_guard());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, hisoka_s_guard(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears));
    assert!(!options.contains(&guard), "must target another creature");
    assert!(
        !options.contains(&zombies),
        "must target a creature you control"
    );
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, guard));
    assert!(keywords(&e, bears).contains(KeywordSet::SHROUD));

    // Next untap step: choose to keep Hisoka's Guard tapped -> Bears keeps shroud.
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LeaveTapped,
                ..
            }
        )
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![guard],
        },
    )
    .unwrap();
    reach_main_phase(&mut e, lk::P0);
    assert!(lk::tapped(&e, guard));
    assert!(
        keywords(&e, bears).contains(KeywordSet::SHROUD),
        "shroud persists while Hisoka's Guard stays tapped"
    );

    // Following untap step: allow Hisoka's Guard to untap -> shroud ends.
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LeaveTapped,
                ..
            }
        )
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    reach_main_phase(&mut e, lk::P0);
    assert!(!lk::tapped(&e, guard));
    assert!(
        !keywords(&e, bears).contains(KeywordSet::SHROUD),
        "shroud ends once Hisoka's Guard untaps"
    );
}
