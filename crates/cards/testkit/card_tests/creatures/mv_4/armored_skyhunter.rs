//! `cards/creatures/mv_4/armored_skyhunter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn armored_skyhunter() -> CardIndex {
    card_index("b4dbbf56-d7df-4183-bb48-cfc6b4d0468f")
}

/// Skyhunter and Grizzly Bears out; our library's top six are a
/// Bonesplitter, a Holy Strength and four Forests. Skyhunter attacks and
/// the trigger asks which card to put onto the battlefield.
fn attacked() -> (
    Engine<RegistryLookup>,
    ObjectId,
    ObjectId,
    ObjectId,
    Vec<ObjectId>,
) {
    let mut e = lk::game(
        SEED,
        &[armored_skyhunter(), index::GRIZZLY_BEARS],
        &[],
        &[index::HOLY_STRENGTH, index::BONESPLITTER],
        &[],
    );
    let aura = hand_to(
        &mut e,
        lk::P0,
        index::HOLY_STRENGTH,
        ZoneLocation::Library(lk::P0),
    );
    let blade = hand_to(
        &mut e,
        lk::P0,
        index::BONESPLITTER,
        ZoneLocation::Library(lk::P0),
    );
    e.refresh_offer();
    let sky = lk::obj(&e, lk::P0, armored_skyhunter());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&sky));
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(sky, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(min, 0, "\"you may\"");
    assert_eq!(max, 1, "an Aura or Equipment card, one");
    (e, bears, blade, aura, options)
}

/// The bottom `n` cards of our library.
fn bottom(e: &Engine<RegistryLookup>, n: usize) -> Vec<ObjectId> {
    e.state()
        .zones
        .list(ZoneLocation::Library(lk::P0))
        .iter()
        .take(n)
        .copied()
        .collect()
}

/// "Whenever this creature attacks, look at the top six cards of your
/// library. You may put an Aura or Equipment card from among them onto the
/// battlefield. If an Equipment is put onto the battlefield this way, you
/// may attach it to a creature you control. Put the rest of those cards on
/// the bottom of your library in a random order."
#[test]
fn armored_skyhunter_puts_an_equipment_onto_the_battlefield_and_attaches_it() {
    let (mut e, bears, blade, aura, options) = attacked();
    assert!(
        options.contains(&blade) && options.contains(&aura),
        "{options:?}"
    );
    assert_eq!(options.len(), 2, "the Forests are neither: {options:?}");
    lk::drive(&mut e, &[blade, bears], true, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(lk::zone_of(&e, blade), Zone::Battlefield);
    assert_eq!(
        e.state().object(blade).and_then(|o| o.attached_to),
        Some(bears),
        "attached to the creature chosen"
    );
    assert_eq!(pt(&e, bears), (4, 2));
    assert!(
        bottom(&e, 5).contains(&aura),
        "the five not taken went to the bottom"
    );
}

/// The Equipment may also stay unattached.
#[test]
fn armored_skyhunter_may_leave_the_equipment_unattached() {
    let (mut e, bears, blade, _aura, _options) = attacked();
    lk::drive(&mut e, &[blade], true, 0);
    // The attach question: decline it.
    for _ in 0..4 {
        match e.pending().clone() {
            Pending::ChooseCards { player, .. } | Pending::ChooseTargets { player, .. } => {
                e.apply(player, PlayerAction::ChooseObjects { objects: vec![] })
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                e.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            _ => break,
        }
    }
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(lk::zone_of(&e, blade), Zone::Battlefield);
    assert_eq!(e.state().object(blade).and_then(|o| o.attached_to), None);
    assert_eq!(pt(&e, bears), (2, 2));
}

/// An Aura put onto the battlefield this way enchants what its controller
/// chooses as it enters (CR 303.4f); no Equipment, no attach question.
#[test]
fn armored_skyhunter_puts_an_aura_onto_the_battlefield_on_a_creature() {
    let (mut e, bears, blade, aura, _options) = attacked();
    lk::drive(&mut e, &[aura, bears], true, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(lk::zone_of(&e, aura), Zone::Battlefield);
    assert_eq!(
        e.state().object(aura).and_then(|o| o.attached_to),
        Some(bears)
    );
    assert_eq!(pt(&e, bears), (3, 4), "Holy Strength's +1/+2");
    assert!(
        bottom(&e, 5).contains(&blade),
        "the Equipment went to the bottom"
    );
}

/// Taking nothing puts all six on the bottom.
#[test]
fn armored_skyhunter_taking_nothing_bottoms_all_six() {
    let (mut e, _bears, blade, aura, _options) = attacked();
    lk::drive(&mut e, &[], true, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let six = bottom(&e, 6);
    assert!(six.contains(&blade) && six.contains(&aura), "{six:?}");
}
