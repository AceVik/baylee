//! `crates/cards/sets/2007/src/lrw/giant_harbinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn giant_harbinger() -> CardIndex {
    card_index("2445e58b-87ed-4ab2-8209-a5e1f566fba7")
}

fn brion_stoutarm() -> CardIndex {
    card_index("b816b3cc-ae4b-4fb7-8b1a-e01ab83459a3")
}

#[test]
fn giant_harbinger_tutors_giant_to_top_of_library() {
    let (mut e, p0, _p1) =
        cr_start(Duel::new(SEED, mountain()).hand(0, &[giant_harbinger(), brion_stoutarm()]));
    let giant = hand_to_library_top(&mut e, p0, brion_stoutarm());
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, giant_harbinger());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![giant]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(giant)
    );
}
