//! `crates/cards/sets/2005/src/rav/grozoth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn grozoth() -> CardIndex {
    card_index("8ecbc87e-a63e-4afc-b5eb-2fc3dcd685f5")
}

/// Grozoth ({6}{U}{U}{U} 9/9 Leviathan):
/// "Defender."
/// "When this creature enters, you may search your library for any number of
/// cards that have mana value 9, reveal them, put them into your hand, then
/// shuffle."
/// "{4}: This creature loses defender until end of turn."
/// "Transmute {1}{U}{U}."
#[test]
fn grozoth_etb_tutors_any_number_of_mv_9_cards_and_can_lose_defender() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[grozoth(), grozoth(), grozoth(), index::SHIVAN_DRAGON],
        &[],
    );
    let in_hand_grozoths = mine(&e, lk::P0, grozoth(), Zone::Hand);
    let lib_a = in_hand_grozoths[1];
    let lib_b = in_hand_grozoths[2];
    let dragon = in_hand(&e, lk::P0, index::SHIVAN_DRAGON).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [lib_a, lib_b, dragon] {
            state
                .move_object(
                    card,
                    ZoneLocation::Library(lk::P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
    }

    // Cast Grozoth -> ETB finds both MV 9 copies, excluding MV 6 Shivan Dragon.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 3), (ManaColor::Colorless, 6)],
    );
    cast_with_floating(&mut e, lk::P0, grozoth());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(min, 0);
    assert!(max >= 2, "may choose any number of MV 9 cards");
    assert!(options.contains(&lib_a) && options.contains(&lib_b));
    assert!(!options.contains(&dragon), "MV 6 Dragon excluded");
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![lib_a, lib_b],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, lib_a), Zone::Hand);
    assert_eq!(lk::zone_of(&e, lib_b), Zone::Hand);

    // Next turn: starts with Defender; ability 2 ({4}) removes Defender until EOT.
    let body = lk::obj(&e, lk::P0, grozoth());
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert!(keywords(&e, body).contains(KeywordSet::DEFENDER));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    lk::use_ability(&mut e, lk::P0, grozoth(), 2, &[], &[]);
    assert!(!keywords(&e, body).contains(KeywordSet::DEFENDER));

    lk::attack(&mut e, &[body]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 11, "9/9 Grozoth dealt 9 damage");

    reach_their_main_phase(&mut e, lk::P1);
    assert!(keywords(&e, body).contains(KeywordSet::DEFENDER));
}

#[test]
fn grozoth_transmutes_for_mv_9_card() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[grozoth(), grozoth(), index::SHIVAN_DRAGON],
        &[],
    );
    let target_mv9 = mine(&e, lk::P0, grozoth(), Zone::Hand)[1];
    let dragon = in_hand(&e, lk::P0, index::SHIVAN_DRAGON).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [target_mv9, dragon] {
            state
                .move_object(
                    card,
                    ZoneLocation::Library(lk::P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
    }

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, grozoth(), 0);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![target_mv9], "only MV 9 card matches");
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![target_mv9],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, target_mv9), Zone::Hand);
}
