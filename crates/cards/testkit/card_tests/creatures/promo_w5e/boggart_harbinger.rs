//! `crates/cards/sets/2007/src/lrw/boggart_harbinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn boggart_harbinger() -> CardIndex {
    card_index("56508ae7-6013-4149-8935-96b8d5091baa")
}

#[test]
fn boggart_harbinger_tutors_goblin_to_top_of_library() {
    let (mut e, p0, _p1) =
        cr_start(Duel::new(SEED, swamp()).hand(0, &[boggart_harbinger(), festering_goblin()]));
    let gob = hand_to_library_top(&mut e, p0, festering_goblin());
    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, boggart_harbinger());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![gob]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(gob)
    );
}
