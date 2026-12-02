//! `cards/creatures/promo_w6f/scuttlemutt.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};

fn scuttlemutt() -> CardIndex {
    card_index("564c785b-c2fb-4857-a5bf-a14ae2cf6c93")
}

/// Scuttlemutt ({3} 2/2 Artifact Creature — Scarecrow):
/// "{T}: Add one mana of any color."
/// "{T}: Target creature becomes the color or colors of your choice until end of turn."
#[test]
fn scuttlemutt_taps_for_any_color_mana_or_recolors_target_creature_until_eot() {
    // Ability 0: mana ability adding one mana of any color without using the stack.
    let mut e = lk::game(SEED, &[scuttlemutt()], &[], &[], &[]);
    let mutt = lk::obj(&e, lk::P0, scuttlemutt());
    assert_eq!(pt(&e, mutt), (2, 2));
    assert!(types(&e, mutt).contains(TypeSet::ARTIFACT));

    activate(&mut e, lk::P0, scuttlemutt(), 0);
    let Pending::ChooseColor { player, options } = e.pending().clone() else {
        panic!(
            "expected ChooseColor for mana ability, got {:?}",
            e.pending()
        );
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options.len(), 5);
    e.apply(player, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    assert!(stack_is_empty(&e));
    assert!(lk::tapped(&e, mutt));
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Red), 1);

    // Ability 1: target creature becomes chosen color(s) until end of turn.
    let mut e2 = lk::game(SEED, &[scuttlemutt()], &[grizzly_bears()], &[], &[]);
    let mutt2 = lk::obj(&e2, lk::P0, scuttlemutt());
    let opp_bear = lk::obj(&e2, lk::P1, grizzly_bears());
    assert_eq!(
        e2.state()
            .object(opp_bear)
            .unwrap()
            .characteristics()
            .colors,
        ColorSet::of(Color::Green)
    );

    activate(&mut e2, lk::P0, scuttlemutt(), 1);
    lk::aim(&mut e2, &[opp_bear], &[]);
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let wanted = ColorSet::of(Color::Blue).union(ColorSet::of(Color::White));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e2.pending().clone()
    else {
        unreachable!();
    };
    let idx = options
        .iter()
        .find(|o| o.kind == CastModeKind::Colors(wanted))
        .expect("Blue+White combination offered")
        .index;
    e2.apply(
        player,
        PlayerAction::ChooseMode(usize::try_from(idx).unwrap()),
    )
    .unwrap();
    lk::settle(&mut e2);

    assert!(lk::tapped(&e2, mutt2));
    assert_eq!(
        e2.state()
            .object(opp_bear)
            .unwrap()
            .characteristics()
            .colors,
        wanted
    );

    reach_their_main_phase(&mut e2, lk::P1);
    assert_eq!(
        e2.state()
            .object(opp_bear)
            .unwrap()
            .characteristics()
            .colors,
        ColorSet::of(Color::Green)
    );
}
