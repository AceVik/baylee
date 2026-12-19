//! `sorceries/mv_4/beseech_the_mirror.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn beseech() -> CardIndex {
    card_index("cbbe535b-12d6-4e6c-8b26-9220f06a1604")
}

/// Casts Beseech the Mirror with `wanted` in the library and a Sol Ring to
/// sacrifice, bargained or not, finds `wanted`, and stops at the next
/// question or the empty stack.
fn found(wanted: CardIndex, bargain: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_now(
        SEED,
        &[index::SOL_RING],
        &[index::HILL_GIANT],
        &[beseech(), wanted],
        &[],
    );
    let wanted = lk::put_on_top(&mut e, P0, wanted);
    let ring = lk::obj(&e, P0, index::SOL_RING);
    lk::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, P0, beseech());
    assert!(matches!(
        e.pending(),
        Pending::YesNo {
            prompt: baylee_engine::choice::YesNoPrompt::Bargain,
            ..
        }
    ));
    lk::yes_no(&mut e, bargain);
    if bargain {
        lk::drive(&mut e, &[ring], true, 0);
        assert_eq!(lk::zone_of(&e, ring), Zone::Graveyard);
    } else {
        assert_eq!(lk::zone_of(&e, ring), Zone::Battlefield);
    }
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![wanted],
        },
    )
    .expect("any card may be found");
    (e, wanted)
}

fn offered_free(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(
        e.pending(),
        Pending::ChooseCards {
            player: P0,
            options,
            prompt: baylee_engine::choice::ChoicePrompt::PlayFromExile,
            ..
        } if options == &[card]
    )
}

fn pick(e: &mut Engine<RegistryLookup>, cards: &[ObjectId]) {
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: cards.to_vec(),
        },
    )
    .unwrap();
}

/// Not bargained: the card goes to the hand and nothing is offered.
#[test]
fn beseech_the_mirror_puts_the_card_into_the_hand() {
    let (mut e, bears) = found(index::GRIZZLY_BEARS, false);
    assert!(!offered_free(&e, bears));
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
}

/// Bargained: the card lies face down in exile, known to its finder alone,
/// and is cast for nothing while Beseech resolves. Mana value 4 is allowed.
#[test]
fn beseech_the_mirror_bargained_casts_the_card_for_free() {
    let (mut e, giant) = found(index::HILL_GIANT, true);
    assert!(offered_free(&e, giant), "got {:?}", e.pending());
    let hidden = e.state().object(giant).unwrap();
    assert_eq!(hidden.zone, Zone::Exile);
    assert!(hidden.status.contains(Status::FACE_DOWN));
    assert_eq!(lk::pool_total(&e, P0), 0);
    pick(&mut e, &[giant]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
    assert!(
        !e.state()
            .object(giant)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
}

/// A free instant still chooses its target.
#[test]
fn beseech_the_mirror_bargained_casts_a_targeted_spell() {
    let (mut e, bolt) = found(index::LIGHTNING_BOLT, true);
    assert!(offered_free(&e, bolt));
    pick(&mut e, &[bolt]);
    lk::aim(&mut e, &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), 17);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Graveyard);
}

/// "You may": declined, the card goes to the hand. A spell of mana value 5
/// and a land are not offered at all.
#[test]
fn beseech_the_mirror_bargained_puts_an_uncast_card_into_the_hand() {
    let (mut e, bears) = found(index::GRIZZLY_BEARS, true);
    assert!(offered_free(&e, bears));
    pick(&mut e, &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);

    for wanted in [index::SERRA_ANGEL, index::STRIP_MINE] {
        let (mut e, card) = found(wanted, true);
        assert!(!offered_free(&e, card));
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, card), Zone::Hand);
        assert!(
            !e.state()
                .object(card)
                .unwrap()
                .status
                .contains(Status::FACE_DOWN),
            "face up again in the hand"
        );
    }
}
