//! `cards/sets/2006/src/tsp/nightshade_assassin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn nightshade_assassin() -> CardIndex {
    card_index("370c5e5f-709b-415b-9b65-3f224d6ef1c7")
}

#[test]
fn nightshade_assassin_reveals_black_cards_to_shrink_target_until_eot() {
    let mut e = lk::game(
        SEED,
        &[],
        &[shivan_dragon()],
        &[
            nightshade_assassin(),
            index::CARRION_FEEDER,
            ravenous_chupacabra(),
            forest(),
        ],
        &[],
    );
    let dragon = lk::obj(&e, lk::P1, shivan_dragon());
    let feeder = in_hand(&e, lk::P0, index::CARRION_FEEDER).unwrap();
    let chup = in_hand(&e, lk::P0, ravenous_chupacabra()).unwrap();
    let green_land = in_hand(&e, lk::P0, forest()).unwrap();

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, nightshade_assassin());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[dragon], &[]);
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
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(!options.contains(&green_land), "colorless land excluded");
    assert!(options.contains(&feeder) && options.contains(&chup));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![feeder, chup],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let assassin = lk::obj(&e, lk::P0, nightshade_assassin());
    assert!(keywords(&e, assassin).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(pt(&e, dragon), (3, 3), "-2/-2 until end of turn");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, dragon), (5, 5));
}

#[test]
fn nightshade_assassin_casts_via_madness_for_one_black() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[nightshade_assassin(), index::PRYING_EYES],
        &[],
    );
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 6), (ManaColor::Black, 2)],
    );
    cast_with_floating(&mut e, lk::P0, index::PRYING_EYES);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { min: 2, max: 2, .. })
    });
    let assassin_card = in_hand(&e, lk::P0, nightshade_assassin()).unwrap();
    let other = e
        .state()
        .zones
        .list(ZoneLocation::Hand(lk::P0))
        .iter()
        .copied()
        .find(|id| *id != assassin_card)
        .unwrap();
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![assassin_card, other],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::Madness { card },
                ..
            } if *card == assassin_card
        )
    });
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, nightshade_assassin()).is_some());
    assert_eq!(pt(&e, bear), (2, 2));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}
