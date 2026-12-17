//! `cards/creatures/mv_6/godo_bandit_warlord.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn godo() -> CardIndex {
    card_index("f890d51a-dc90-4179-8423-4738a72a527c")
}

/// "When Godo enters, you may search your library for an Equipment card,
/// put it onto the battlefield, then shuffle."
#[test]
fn godo_puts_an_equipment_from_the_library_onto_the_battlefield_if_you_choose() {
    for take in [true, false] {
        let mut e = lk::game(SEED, &[], &[], &[godo(), index::BONESPLITTER], &[]);
        let blade = hand_to(
            &mut e,
            lk::P0,
            index::BONESPLITTER,
            ZoneLocation::Library(lk::P0),
        );
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
        cast_with_floating(&mut e, lk::P0, godo());
        // Godo resolves; its trigger asks whether to search.
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, take);
        if take {
            let Pending::ChooseCards { options, .. } = e.pending().clone() else {
                panic!(
                    "the search offers the library's Equipment: {:?}",
                    e.pending()
                );
            };
            assert!(options.contains(&blade), "{options:?}");
            assert!(
                options.iter().all(|&o| {
                    e.state().object(o).is_some_and(|c| {
                        c.characteristics()
                            .subtypes
                            .contains(baylee_core::generated::subtypes::artifact::EQUIPMENT)
                    })
                }),
                "only Equipment cards are offered: {options:?}"
            );
            lk::drive(&mut e, &[blade], true, 0);
        }
        lk::settle(&mut e);
        assert_eq!(
            on_battlefield(&e, lk::P0, index::BONESPLITTER).is_some(),
            take,
            "the Equipment is on the battlefield only when Godo's controller searched"
        );
        assert!(on_battlefield(&e, lk::P0, godo()).is_some());
    }
}

/// "Whenever Godo attacks for the first time each turn, untap it and all
/// Samurai you control. After this phase, there is an additional combat
/// phase."
#[test]
fn godo_untaps_itself_and_samurai_and_adds_one_combat_on_its_first_attack_only() {
    let mut e = lk::game(
        SEED,
        &[godo(), index::RONIN_HOUNDMASTER, index::GRIZZLY_BEARS],
        &[],
        &[],
        &[],
    );
    let godo_id = lk::obj(&e, lk::P0, godo());
    let samurai = lk::obj(&e, lk::P0, index::RONIN_HOUNDMASTER);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);

    lk::attack(&mut e, &[godo_id, samurai, bears]);
    // The trigger resolved in the declare attackers step.
    assert!(!lk::tapped(&e, godo_id), "Godo untaps itself");
    assert!(!lk::tapped(&e, samurai), "and the Samurai");
    assert!(
        lk::tapped(&e, bears),
        "but not a creature that is no Samurai"
    );
    lk::block(&mut e, &[]);

    // The additional combat phase: Godo and the Samurai may attack again,
    // the Bears may not.
    let able = lk::attackers_offered(&mut e);
    assert!(
        able.contains(&godo_id) && able.contains(&samurai),
        "{able:?}"
    );
    assert!(!able.contains(&bears), "{able:?}");
    lk::declare(&mut e, &[godo_id]);
    assert!(
        lk::tapped(&e, godo_id),
        "a second attack in the same turn does not trigger"
    );
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(
        e.state().per_turn.combat_phases.begun,
        2,
        "one additional combat phase, not two"
    );
}
