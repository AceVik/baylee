//! The cards of the lists beside the pack: whoever has no mouse to point with
//! reads them large all the same.
use super::super::{
    desk::Spot,
    prints::{Pinned, Shown},
};
use super::acceptance::picking;
use super::journey::{enter, tab_to};
use super::*;
use crate::lobby::tests::front_keys::press_key;
use bevy::input::keyboard::Key;

/// The card that is shown large without a pointer over it.
fn large(app: &App) -> Option<Spot> {
    let (entity, _) = app.world().resource::<Pinned>().0?;
    app.world().get::<Shown>(entity).map(|shown| shown.0)
}

#[test]
fn the_pool_and_the_last_pick_are_read_by_the_keyboard() {
    let (mut app, _) = picking();
    for _ in 0..2 {
        let view = lobby(&app).draft.picking().unwrap();
        let card = slot(view.round, view.pick, 0);
        press(&mut app, Press::Draft(Action::Choose(card)));
        press(&mut app, Press::Draft(Action::Confirm));
        app.update();
    }
    for (id, spot) in [("last", Spot::Last), ("pool", Spot::Row(0))] {
        tab_to(&mut app, id);
        enter(&mut app);
        app.update();
        assert_eq!(large(&app), Some(spot));
        enter(&mut app);
        app.update();
        assert_eq!(large(&app), None, "{id}: Enter puts it down again");
        enter(&mut app);
        app.update();
        press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
        app.update();
        assert_eq!(large(&app), None, "{id}: so does Escape");
        assert!(lobby(&app).draft.open);
    }
}

#[test]
fn a_tap_reads_a_card_of_the_deck_that_stands_and_a_press_beside_puts_it_down() {
    use bevy::picking::{backend::HitData, events::PointerMove, pointer::PointerButton};
    let hit = || HitData::new(Entity::PLACEHOLDER, 0., None, None);
    let down = |entity: Entity| {
        crate::lobby::tests::aimed(
            entity,
            crate::test_pointer::Press {
                button: PointerButton::Primary,
                hit: hit(),
                count: 1,
            },
        )
    };
    let (mut app, mut data) = building(300);
    let view = data.current.as_mut().unwrap().view.as_mut().unwrap();
    view.ready[view.seat] = true;
    let kinds: std::collections::BTreeSet<_> = view.main.iter().copied().collect();
    answer(&mut app, What::Read, Ok(data));
    assert!(!super::super::builds(lobby(&app)), "the deck stands");
    let rows = actions(&mut app)
        .into_iter()
        .filter(|action| matches!(action, Action::Read(Spot::Row(_))))
        .count();
    assert_eq!(rows, kinds.len());
    let row = |app: &mut App, spot: Spot| {
        let mut shown = app.world_mut().query::<(Entity, &Shown)>();
        let found = shown.iter(app.world()).find(|(_, shown)| shown.0 == spot);
        found.expect("the row is there").0
    };
    let read = |app: &mut App| {
        press(app, Press::Draft(Action::Read(Spot::Row(1))));
        // A page drawn again in the same step has its card back in the next.
        for _ in 0..4 {
            app.update();
            if large(app).is_some() {
                break;
            }
        }
        assert_eq!(large(app), Some(Spot::Row(1)));
    };
    read(&mut app);
    // A mouse that moves on this row leaves it, one on the next does not.
    for (at, left) in [(1, Some(Spot::Row(1))), (2, None)] {
        let entity = row(&mut app, Spot::Row(at));
        let mouse = down(entity).pointer;
        let (hit, delta) = (hit(), Vec2::X);
        let moved = PointerMove {
            entity,
            pointer: mouse,
            hit,
            delta,
        };
        app.world_mut().write_message(moved);
        app.update();
        assert_eq!(large(&app), left);
    }
    read(&mut app);
    let elsewhere = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(down(elsewhere));
    app.update();
    assert_eq!(large(&app), None);
}

/// The door shows what a set is about before anything was pressed, by its own
/// cards, and an older gateway that names none leaves the place out.
#[test]
fn a_sealed_pool_opens_the_builder_at_phone_size_without_a_pick() {
    let mut app = desk();
    crate::lobby::tests::sized(&mut app, 844.);
    let mut windows = app.world_mut().query::<&mut Window>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution.set(844., 390.);
    }
    let set = baylee_draft::draft_sets(|_| true)
        .sets
        .into_iter()
        .find(baylee_cards::draft::DraftSet::full_size)
        .unwrap();
    let source = DraftSource::Sealed { set: set.code };
    let draft = Draft::new(&source, vec![false, true], 7).unwrap();
    let mut data = table(&draft);
    let current = data.current.as_mut().unwrap();
    current.room.product = Some(draft.product(&source));
    current.seconds_left = Some(600);
    current.opponent = None;
    answer(&mut app, What::Read, Ok(data));
    app.update();
    let state = lobby(&app);
    assert!(super::super::builds(state));
    let view = state.draft.view().unwrap();
    assert!(view.pack.is_empty());
    assert_eq!(view.pool.len(), 6 * usize::from(set.size));
    assert_eq!(state.draft.edit.main(), view.main);
    assert_eq!(state.draft.edit.main().len(), 40);
}

#[test]
fn limited_products_require_the_right_number_of_sets_and_chairs() {
    use super::super::desk::SetCode;
    use baylee_cards::draft::ProductKind;

    let pod = Pod::default();
    let mut app = desk_at(Some(&pod));
    crate::lobby::tests::sized(&mut app, 844.);
    for _ in 0..4 {
        app.update();
    }
    let state = lobby(&app);
    let codes: Vec<_> = state
        .draft
        .sets(state)
        .into_iter()
        .filter(|set| set.full_size())
        .take(3)
        .map(|set| SetCode::of(&set.code).unwrap())
        .collect();
    assert_eq!(codes.len(), 3);
    let source = |app: &App| {
        let state = lobby(app);
        state.draft.product(state).map(|p| p.0)
    };
    press(&mut app, Press::Draft(Action::Set(codes[0])));
    press(
        &mut app,
        Press::Draft(Action::Product(Some(ProductKind::Sealed))),
    );
    press(&mut app, Press::Draft(Action::Seats(3)));
    app.update();
    assert_eq!(
        source(&app),
        Some(DraftSource::Sealed {
            set: codes[0].as_str().into()
        })
    );
    assert_eq!(lobby(&app).draft.seats(), 3);
    press(
        &mut app,
        Press::Draft(Action::Product(Some(ProductKind::Chaos))),
    );
    assert_eq!(source(&app), Some(DraftSource::Chaos { sets: None }));
    assert_eq!(lobby(&app).draft.seats(), 4);
    for &code in &codes {
        assert!(!matches!(
            source(&app),
            Some(DraftSource::Chaos { sets: Some(_) })
        ));
        press(&mut app, Press::Draft(Action::Set(code)));
        press(&mut app, Press::Draft(Action::Mix(code)));
        app.update();
    }
    assert!(matches!(
        source(&app),
        Some(DraftSource::Chaos { sets: Some(_) })
    ));
    press(&mut app, Press::Draft(Action::RandomSets));
    assert_eq!(source(&app), Some(DraftSource::Chaos { sets: None }));
}

#[test]
fn the_door_opens_with_the_newest_set_and_some_of_its_cards() {
    let pod = Pod::default();
    let mut app = desk_at(Some(&pod));
    crate::lobby::tests::sized(&mut app, 1280.);
    for _ in 0..4 {
        app.update();
    }
    let fan = |app: &mut App| {
        let mut shown = app.world_mut().query::<&Shown>();
        shown.iter(app.world()).count()
    };
    let state = lobby(&app);
    let newest = state.draft.sets(state)[0].clone();
    assert_eq!(state.draft.chosen_set(), Some(&newest));
    assert_eq!(fan(&mut app), newest.faces.len());
    tab_to(&mut app, "fan");
    enter(&mut app);
    app.update();
    assert_eq!(large(&app), Some(Spot::Fan(0)));
    press(&mut app, Press::Draft(Action::Create));
    app.update();
    let asked = pod.asked();
    let Some(DraftRequest::Create { source, .. }) = asked.first() else {
        panic!("{asked:?}");
    };
    assert_eq!(*source, DraftSource::Booster { set: newest.code });

    let pod = Pod::default();
    pod.older();
    let mut app = desk_at(Some(&pod));
    crate::lobby::tests::sized(&mut app, 1280.);
    for _ in 0..4 {
        app.update();
    }
    assert_eq!(fan(&mut app), 0);
    assert_eq!(lobby(&app).draft.chosen_set().unwrap().code, "FEM");
}
