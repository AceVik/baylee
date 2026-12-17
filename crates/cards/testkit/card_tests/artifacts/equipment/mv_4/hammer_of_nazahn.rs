//! `cards/artifacts/equipment/mv_4/hammer_of_nazahn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn hammer_of_nazahn() -> CardIndex {
    card_index("e3955573-3db5-490e-903e-65e0172a9202")
}

fn attached_to(e: &Engine<RegistryLookup>, equipment: ObjectId) -> Option<ObjectId> {
    e.state().object(equipment).and_then(|o| o.attached_to)
}

/// "Whenever Hammer of Nazahn or another Equipment you control enters, you
/// may attach that Equipment to target creature you control." "Equipped
/// creature gets +2/+0 and has indestructible."
#[test]
fn hammer_of_nazahn_attaches_itself_as_it_enters_and_its_creature_survives_a_bolt() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::GOBLIN_PIKER],
        &[hammer_of_nazahn(), index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    cast_with_floating(&mut e, lk::P0, hammer_of_nazahn());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(
        options.contains(&bears),
        "a creature you control: {options:?}"
    );
    assert!(!options.contains(&theirs), "not theirs: {options:?}");
    lk::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    let hammer = lk::obj(&e, lk::P0, hammer_of_nazahn());
    assert_eq!(
        attached_to(&e, hammer),
        Some(bears),
        "the Hammer attached itself"
    );
    assert_eq!(pt(&e, bears), (4, 2), "+2/+0");

    // Indestructible: three damage on a 4/2 does not destroy it.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield, "indestructible");
}

/// The other half of the trigger: another Equipment entering under your
/// control, which you may also leave where it is. And Equip {4}.
#[test]
fn hammer_of_nazahn_offers_to_attach_another_equipment_and_equips_for_four() {
    for attach in [true, false] {
        let mut e = lk::game(
            SEED,
            &[hammer_of_nazahn(), index::GRIZZLY_BEARS],
            &[],
            &[index::BONESPLITTER],
            &[],
        );
        let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
        cast_with_floating(&mut e, lk::P0, index::BONESPLITTER);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[bears], &[]);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, attach);
        lk::settle(&mut e);
        let blade = lk::obj(&e, lk::P0, index::BONESPLITTER);
        assert_eq!(
            attached_to(&e, blade),
            attach.then_some(bears),
            "the other Equipment is attached only if its controller says so"
        );
        if !attach {
            // Equip {4}: exactly four floating mana pays it.
            let hammer = lk::obj(&e, lk::P0, hammer_of_nazahn());
            lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
            activate(&mut e, lk::P0, hammer_of_nazahn(), 0);
            lk::aim(&mut e, &[bears], &[]);
            lk::settle(&mut e);
            assert_eq!(attached_to(&e, hammer), Some(bears));
            assert_eq!(lk::pool_total(&e, lk::P0), 0, "Equip {{4}} took four");
            assert_eq!(pt(&e, bears), (4, 2));
        }
    }
}
