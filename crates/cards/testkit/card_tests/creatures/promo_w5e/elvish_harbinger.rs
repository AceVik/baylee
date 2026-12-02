//! `crates/cards/sets/2007/src/lrw/elvish_harbinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn elvish_harbinger() -> CardIndex {
    card_index("28ddc23c-5b0b-4747-9a33-6845acf27bec")
}

#[test]
fn elvish_harbinger_tutors_elf_on_top_and_adds_any_color() {
    let (mut e, p0, p1) =
        cr_start(Duel::new(SEED, forest()).hand(0, &[elvish_harbinger(), llanowar_elves()]));
    let elf = hand_to_library_top(&mut e, p0, llanowar_elves());
    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, elvish_harbinger());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![elf]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(elf)
    );

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, elvish_harbinger(), 0);
    if matches!(e.pending(), Pending::ChooseColor { .. }) {
        e.apply(p0, PlayerAction::ChooseColor(ManaColor::Black))
            .unwrap();
    }
    assert_eq!(
        e.state().players[0].mana_pool.available(ManaColor::Black),
        1
    );
}
