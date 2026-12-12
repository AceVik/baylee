use super::*;

fn subject(handle: &str) -> Subject {
    Subject {
        handle: handle.into(),
        guest: false,
        row: false,
        account: false,
    }
}

/// The card waits before it opens, is handed to the next name without
/// waiting again, stays across a gap between two rows and goes after it.
#[test]
fn a_card_waits_is_handed_on_and_outlasts_a_gap() {
    let (a, b) = (
        Entity::from_raw_u32(1).unwrap(),
        Entity::from_raw_u32(2).unwrap(),
    );
    let mut hover = PersonHover::default();
    hover.enter(a, subject("Alice#0001"), Vec2::ZERO);
    hover.tick(DWELL * 0.5);
    assert!(hover.shown.is_none(), "a pointer passing by opens nothing");
    hover.tick(DWELL * 0.6);
    assert_eq!(
        hover.shown.as_ref().map(|s| s.0.handle.as_str()),
        Some("Alice#0001")
    );
    let opened = hover.epoch;

    // Off the row for less than the grace, then onto the next one.
    hover.leave();
    hover.tick(GRACE * 0.5);
    assert_eq!(hover.epoch, opened, "a gap between rows takes nothing down");
    hover.enter(b, subject("Bob#0002"), Vec2::ZERO);
    hover.tick(0.001);
    assert_eq!(
        hover.shown.as_ref().map(|s| s.0.handle.as_str()),
        Some("Bob#0002")
    );
    assert_ne!(
        hover.epoch, opened,
        "the next name is handed the card at once"
    );
    let handed = hover.epoch;

    // The same person named by another node: nothing changes.
    hover.enter(a, subject("Bob#0002"), Vec2::ZERO);
    hover.tick(0.5);
    assert_eq!(hover.epoch, handed);

    hover.leave();
    hover.tick(GRACE + 0.01);
    assert!(hover.shown.is_none());
    assert!(hover.idle());
}

/// A press puts the card away, and the pointer still resting on the
/// name does not bring it back.
#[test]
fn a_press_puts_the_card_away() {
    let a = Entity::from_raw_u32(1).unwrap();
    let mut hover = PersonHover::default();
    hover.enter(a, subject("Alice#0001"), Vec2::ZERO);
    hover.tick(DWELL + 0.01);
    assert!(hover.shown.is_some());
    hover.dismiss();
    hover.tick(1.0);
    assert!(hover.shown.is_none());
}

/// Wherever its anchor is, the card stands inside the window; a row has
/// it beside it, on the side with room; a name near the window's foot
/// has it above.
#[test]
fn the_card_stands_inside_the_window_and_beside_a_row() {
    let canvas = Vec2::new(1280.0, 800.0);
    let size = Vec2::new(272.0, 170.0);
    // A drawer's row at the right edge: the card stands left of it,
    // growing out of its right edge.
    let row = Anchor::Box {
        centre: Vec2::new(1110.0, 300.0),
        size: Vec2::new(320.0, 44.0),
        row: true,
    };
    let at = standing(canvas, size, row);
    assert!((at.left + size.x + GAP - 950.0).abs() < 1e-3);
    assert_eq!(at.corner, Vec2::new(1.0, -1.0));
    // The same row at the left edge: right of it.
    let at = standing(
        canvas,
        size,
        Anchor::Box {
            centre: Vec2::new(170.0, 300.0),
            size: Vec2::new(320.0, 44.0),
            row: true,
        },
    );
    assert!((at.left - (330.0 + GAP)).abs() < 1e-3);
    assert!((at.corner.x + 1.0).abs() < 1e-6);
    // A name at the window's foot: above it, hanging from its bottom.
    let at = standing(canvas, size, Anchor::Point(Vec2::new(400.0, 780.0)));
    assert!(at.top.is_none() && at.bottom.is_some());
    assert!((at.corner.y - 1.0).abs() < 1e-6);
    // Everywhere: inside the edge.
    for x in [0.0, 300.0, 640.0, 1279.0] {
        for y in [0.0, 200.0, 799.0] {
            for row in [false, true] {
                for anchor in [
                    Anchor::Point(Vec2::new(x, y)),
                    Anchor::Box {
                        centre: Vec2::new(x, y),
                        size: Vec2::new(200.0, 40.0),
                        row,
                    },
                ] {
                    let at = standing(canvas, size, anchor);
                    assert!(at.left >= EDGE - 1e-3, "{anchor:?}");
                    assert!(at.left + size.x <= canvas.x - EDGE + 1e-3, "{anchor:?}");
                    if let Some(top) = at.top {
                        assert!(top >= EDGE - 1e-3, "{anchor:?}");
                    }
                    if let Some(bottom) = at.bottom {
                        assert!(bottom >= EDGE - 1e-3, "{anchor:?}");
                    }
                }
            }
        }
    }
}

/// The card grows out of the corner it hangs from and ends exactly in
/// place; the disc waits a beat and ends exactly at its size.
#[test]
fn the_card_ends_in_place_and_the_disc_at_its_size() {
    let done = held(motion::opening(1.0), Vec2::new(1.0, -1.0));
    assert!((done.scale - Vec2::ONE).length() < 1e-5);
    assert_eq!(
        done.translation,
        Val2::new(Val::Percent(0.0), Val::Percent(0.0))
    );
    let start = held(motion::opening(0.0), Vec2::new(1.0, -1.0));
    let Val::Percent(x) = start.translation.x else {
        panic!("a percentage of the card's own size");
    };
    assert!(x > 0.0, "the right edge stays: the card is pushed right");
    assert!(disc_scale(0.0).abs() < 1e-6);
    assert!(disc_scale(0.3).abs() < 1e-6);
    assert!((disc_scale(1.0) - 1.0).abs() < 1e-5);
}

/// The card is a popover of the kit's: it falls the shadow a popover
/// falls, and the person's tint is one layer of light over it, never in
/// its place.
#[test]
fn the_card_falls_a_popovers_shadow_under_the_persons_light() {
    let hue = Color::srgb(0.8, 0.4, 0.2);
    let kit = surfaces::elevation_popover().0;
    let card = lit(hue).0;
    assert_eq!(card.len(), kit.len() + 1);
    assert_eq!(card[..kit.len()], kit[..]);
    let light = card.last().expect("the tint's layer");
    assert_eq!(light.color, hue.with_alpha(0.16));
    assert_eq!(light.y_offset, Val::Px(0.0), "light, not a second shadow");
    // The band at the card's top rounds itself inside the card's border.
    const { assert!(RADIUS > 1.0 && PAD >= 12.0) };
}

/// A name is one line and bounded, whatever it holds.
#[test]
fn a_name_is_one_bounded_line() {
    assert_eq!(bounded("Alice"), "Alice");
    assert_eq!(bounded("Al\nice\u{7}"), "Alice");
    let long = bounded(&"x".repeat(200));
    assert_eq!(long.chars().count(), NAME_CHARS);
    assert!(long.ends_with('…'));
}

/// A standing card whose friend goes offline says so where it stands,
/// drawn anew without opening again (the live test of 19.11.2026 saw
/// "In the lobby" beside a row that said Offline); while nothing
/// changes it is left alone.
#[test]
fn a_standing_card_is_drawn_anew_where_it_stands_when_its_words_change() {
    use baylee_client_core::social::{ChatPrefs, Me, Social};
    use baylee_protocol::social::{Down, Friend, Person, Place, Presence, Snapshot};

    use crate::social::OsEntropy;

    let bob = |status| {
        Down::Snapshot(Snapshot {
            friends: vec![Friend {
                person: Person {
                    handle: "Bob#0012".into(),
                    tag: "0012".into(),
                    guest: false,
                },
                since: 0,
                presence: Presence {
                    status,
                    place: Some(Place::Lobby),
                },
            }],
            ..Snapshot::default()
        })
    };
    let me = Me {
        tag: "af03".into(),
        handle: "Alice#af03".into(),
        guest: false,
        gateway: "http://127.0.0.1:1".into(),
    };
    let (mut social, _) =
        Social::start(me, None, None, ChatPrefs::default(), 1_000, &mut OsEntropy);
    let _ = social.on_frame(bob(Shown::Online), 1_000, &mut OsEntropy);
    let mut app = App::new();
    app.init_resource::<Time>()
        .insert_resource(UiFonts::default())
        .insert_resource(SocialHost {
            machine: Some(social),
            ..SocialHost::default()
        })
        .insert_resource(PersonHover {
            shown: Some((subject("Bob#0012"), None)),
            epoch: 1,
            ..PersonHover::default()
        })
        .add_systems(Update, stand);
    let panels = |app: &mut App| {
        let mut query = app.world_mut().query::<(Entity, &PersonPanel)>();
        query
            .iter(app.world())
            .map(|(entity, panel)| {
                (
                    entity,
                    panel.t,
                    panel.at,
                    panel.said.presence.as_ref().map(|(shown, _)| *shown),
                )
            })
            .collect::<Vec<_>>()
    };
    app.update();
    let first = panels(&mut app);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].3, Some(Shown::Online));

    let _ = app
        .world_mut()
        .resource_mut::<SocialHost>()
        .machine
        .as_mut()
        .expect("a machine")
        .on_frame(bob(Shown::Offline), 2_000, &mut OsEntropy);
    app.update();
    let second = panels(&mut app);
    assert_eq!(second.len(), 1, "one card, not two");
    assert_ne!(second[0].0, first[0].0, "drawn anew");
    assert_eq!(second[0].3, Some(Shown::Offline));
    assert!((second[0].1 - 1.0).abs() < f32::EPSILON, "not opened again");
    assert_eq!(second[0].2, first[0].2, "where it stood");

    app.update();
    let third = panels(&mut app);
    assert_eq!(third.len(), 1);
    assert_eq!(third[0].0, second[0].0, "left alone while nothing changes");

    check_table_profile(&mut app);
}

/// Reuse the same friend's visibility and presence in a seat hover without
/// spawning a second person card.
fn check_table_profile(app: &mut App) {
    let mut table = App::new();
    table
        .init_resource::<UiFonts>()
        .insert_resource(app.world_mut().remove_resource::<SocialHost>().unwrap())
        .add_systems(Update, seat_profile);
    let slot = table
        .world_mut()
        .spawn(crate::hud::hint::seat::Profile("Bob#0012".into()))
        .id();
    table.update();
    let world = table.world_mut();
    let rows = world.get::<Children>(slot).unwrap().to_vec();
    let offline = super::super::drawer::place_words(Shown::Offline, None, Lang::En);
    assert!(
        rows.iter()
            .any(|id| world.get::<Text>(*id).is_some_and(|t| t.0 == offline))
    );
    assert_eq!(world.query::<&PersonPanel>().iter(world).count(), 0);
    table.update();
    assert_eq!(
        &**table.world().get::<Children>(slot).unwrap(),
        rows.as_slice()
    );
}
