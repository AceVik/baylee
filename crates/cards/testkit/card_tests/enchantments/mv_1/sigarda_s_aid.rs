//! `cards/enchantments/mv_1/sigarda_s_aid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

fn sigarda_s_aid() -> CardIndex {
    card_index("4f5f2792-0cc4-4caa-b798-2ee9597f2524")
}

/// Our beginning of combat, holding priority with mana for anything, with
/// or without Sigarda's Aid out.
fn at_combat(with_aid: bool) -> Engine<RegistryLookup> {
    let board: &[CardIndex] = if with_aid {
        &[sigarda_s_aid(), index::GRIZZLY_BEARS]
    } else {
        &[index::GRIZZLY_BEARS]
    };
    let mut e = lk::game(
        SEED,
        board,
        &[index::GOBLIN_PIKER],
        &[
            index::BONESPLITTER,
            index::HOLY_STRENGTH,
            index::SAVANNAH_LIONS,
        ],
        &[],
    );
    lk::to_step(&mut e, lk::P0, Step::CombatBegin);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 3), (ManaColor::Colorless, 3)],
    );
    e
}

/// "You may cast Aura and Equipment spells as though they had flash."
#[test]
fn sigarda_s_aid_gives_auras_and_equipment_flash_and_nothing_else() {
    let e = at_combat(true);
    assert!(
        lk::castable(&e, lk::P0, index::BONESPLITTER),
        "an Equipment"
    );
    assert!(lk::castable(&e, lk::P0, index::HOLY_STRENGTH), "an Aura");
    assert!(
        !lk::castable(&e, lk::P0, index::SAVANNAH_LIONS),
        "a creature still waits for a main phase"
    );
    let without = at_combat(false);
    assert!(
        !lk::castable(&without, lk::P0, index::BONESPLITTER),
        "without the Aid an Equipment is cast as a sorcery"
    );
}

/// "Whenever an Equipment you control enters, you may attach it to target
/// creature you control."
#[test]
fn sigarda_s_aid_attaches_an_entering_equipment_to_your_creature_if_you_choose() {
    for attach in [true, false] {
        let mut e = at_combat(true);
        let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
        let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
        cast_with_floating(&mut e, lk::P0, index::BONESPLITTER);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert!(options.contains(&bears), "{options:?}");
        assert!(
            !options.contains(&theirs),
            "a creature you control: {options:?}"
        );
        lk::aim(&mut e, &[bears], &[]);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, attach);
        lk::settle(&mut e);
        let blade = lk::obj(&e, lk::P0, index::BONESPLITTER);
        assert_eq!(
            e.state().object(blade).and_then(|o| o.attached_to),
            attach.then_some(bears)
        );
        assert_eq!(pt(&e, bears), if attach { (4, 2) } else { (2, 2) });
    }
}
