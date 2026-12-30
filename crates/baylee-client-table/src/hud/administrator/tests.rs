//! The hands of a followed table: where they stand at every table size, what
//! redraws them, and what the switch takes away.

use super::*;
use crate::DuelPhase;
use baylee_client_core::administrator::Told;
use baylee_client_core::test_support::{ViewBuilder, printed, statics};
use baylee_core::color::ColorSet;
use baylee_core::ids::{CardIndex, PrintRef};
use baylee_core::types::TypeSet;
use baylee_view::{AdministratorView, AskedSeat, CardIdentity};
use std::sync::Arc;

/// Every window the hands are laid out in: a phone lying down, then desktops.
const WINDOWS: [(u32, u32); 4] = [(844, 390), (1280, 720), (1920, 1080), (2560, 1440)];

fn card(slot: u32, name: &str) -> HiddenCard {
    HiddenCard {
        id: ObjectId::new(slot, 0),
        card: Some(CardIdentity {
            index: CardIndex::new(1),
            face: 0,
            print: PrintRef::new(3),
        }),
        token: None,
        name: name.into(),
        mana_value: 1,
        colors: ColorSet::default(),
        types: TypeSet::INSTANT,
        commander: false,
    }
}

/// The blank on the table of [`followed`], which is really "Turned Down".
pub(crate) fn blank() -> ObjectId {
    ObjectId::new(90, 0)
}

/// The first card in the hand of `seat`.
pub(crate) fn held(seat: u8) -> ObjectId {
    ObjectId::new(1000 * (u32::from(seat) + 1), 0)
}

/// What an administrator is told of a table of `seats`, with `hand` cards in
/// every hand but the first seat's `first`.
pub(crate) fn told(seats: u8, hand: u32, first: u32) -> Told {
    let seat = |seat: u8| {
        let base = held(seat).slot();
        let count = if seat == 0 { first } else { hand };
        let cards = |from: u32, count: u32, name: &str| {
            (0..count)
                .map(|n| card(base + from + n, &format!("{name} {n}")))
                .collect()
        };
        HiddenSeat {
            role: None,
            player: PlayerId::new(seat),
            hand: cards(0, count, "Held"),
            library: cards(100, 99, "Drawn"),
            sideboard: cards(300, 15, "Swapped"),
        }
    };
    let view = AdministratorView {
        seq: 1,
        seats: (0..seats).map(seat).collect(),
        face_down: vec![card(blank().slot(), "Turned Down")],
        asked: vec![AskedSeat {
            player: PlayerId::new(1),
            waited_ms: 754_000,
        }],
    };
    Told::Cards {
        view: Arc::new(view),
        prints: None,
    }
}

/// A table of `seats` that an administrator follows unseen.
pub(crate) fn followed(seats: u8, hand: u32) -> Duel {
    let mut duel = watched(seats);
    duel.hear_hidden(told(seats, hand, hand), 0.0);
    duel
}

/// The same table as a spectator watches it, with a permanent lying face down
/// on it.
pub(crate) fn watched(seats: u8) -> Duel {
    let mut roster = statics(8);
    let named = roster.seats[0].clone();
    roster.seats = (0..seats)
        .map(|seat| {
            let mut identity = named.clone();
            identity.player = PlayerId::new(seat);
            identity.display_name = format!("Somebody with a long name {seat}#1234");
            identity
        })
        .collect();
    let mut turned = printed(blank().slot(), 1, "", 1);
    (turned.card, turned.rules) = (None, None);
    let mut duel = Duel {
        statics: Some(roster),
        watching: true,
        ..Duel::default()
    };
    duel.receive_view(
        ViewBuilder::new(seats)
            .with_battlefield(1, [turned])
            .build(),
    );
    crate::rebuild_board(&mut duel);
    duel
}

/// The client's own layout over the hands, in a window `size` big.
fn laid_out(duel: Duel, size: (u32, u32)) -> App {
    bevy::tasks::IoTaskPool::get_or_init(Default::default);
    let (mut app, fonts) = crate::face::testing::layout_app();
    let textures = {
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        CardTextures::new(&mut images, 1 << 20)
    };
    app.world_mut().spawn(Window {
        resolution: bevy::window::WindowResolution::new(size.0, size.1)
            .with_scale_factor_override(1.0),
        ..default()
    });
    app.world_mut().spawn((
        HudRoot,
        Node {
            // Without a camera there is no viewport to take a percentage of.
            width: px(size.0),
            height: px(size.1),
            ..default()
        },
    ));
    app.insert_resource(textures)
        .insert_resource(duel)
        .insert_resource(fonts)
        .init_resource::<crate::settings::ClientSettings>()
        .add_systems(Update, (sync, run_the_clocks, light_the_hovered).chain());
    for _ in 0..3 {
        app.update();
    }
    app
}

fn rect(world: &World, entity: Entity) -> Rect {
    let node = world.get::<ComputedNode>(entity).expect("a node");
    let at = world.get::<UiGlobalTransform>(entity).expect("a place");
    Rect::from_center_size(at.translation, node.size())
}

fn inside(outer: Rect, inner: Rect) -> bool {
    // Two places are each rounded to a pixel.
    let outer = outer.inflate(1.1);
    outer.contains(inner.min) && outer.contains(inner.max)
}

fn places(app: &mut App) -> Vec<(PlayerId, Entity)> {
    let mut query = app.world_mut().query::<(Entity, &DockSeat)>();
    let mut places: Vec<_> = query
        .iter(app.world())
        .map(|(entity, seat)| (seat.player, entity))
        .collect();
    places.sort_unstable();
    places
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut query = app.world_mut().query_filtered::<(), With<C>>();
    query.iter(app.world()).count()
}

/// From two seats to eight, on a phone and on a desk: every hand stands in the
/// room under the shelf, on nobody else's place, with every card inside it, and
/// its head has the name, the clock and the library's button side by side.
#[test]
fn every_hand_stands_in_its_place_at_every_table() {
    for size in WINDOWS {
        for seats in 2..=8 {
            for hand in [0, 7, 14] {
                let mut app = laid_out(followed(seats, hand), size);
                let said = format!("{seats} seats, {hand} cards, {size:?}");
                let places = places(&mut app);
                assert_eq!(places.len(), usize::from(seats), "{said}");
                assert_eq!(
                    count::<DockCard>(&mut app),
                    usize::from(seats) * hand as usize,
                    "{said}"
                );
                #[allow(clippy::cast_precision_loss)] // a window's size
                let (width, height) = (size.0 as f32, size.1 as f32);
                let room = Rect::new(0.0, height - ROOM, width, height);
                let world = app.world();
                for (at, (_, place)) in places.iter().enumerate() {
                    let mine = rect(world, *place);
                    assert!(inside(room, mine), "{said}: {mine:?}");
                    for (_, other) in &places[..at] {
                        let shared = mine.intersect(rect(world, *other));
                        assert!(shared.is_empty(), "{said}: two hands overlap");
                    }
                    let parts = world.get::<Children>(*place).expect("a head and cards");
                    for part in parts.iter() {
                        let it = rect(world, part);
                        assert!(inside(mine, it), "{said}: {it:?} stands out of {mine:?}");
                    }
                    let head = world.get::<Children>(parts[0]).expect("a head");
                    let row: Vec<Rect> = head.iter().map(|it| rect(world, it)).collect();
                    for pair in row.windows(2) {
                        assert!(pair[0].max.x <= pair[1].min.x + 0.6, "{said}: {row:?}");
                    }
                    assert!(row[1].width() >= 60.0, "{said}: no room for a name");
                    let library = row.last().expect("the library's button");
                    assert!(
                        library.width() >= 44.0 && library.height() >= 20.0,
                        "{said}"
                    );
                }
            }
        }
    }
}

/// A card drawn redraws one hand. The others stay the entities they were, so
/// the card somebody is reading in one of them stays under the pointer.
#[test]
fn only_the_hand_that_changed_is_drawn_again() {
    let mut app = laid_out(followed(4, 7), (1280, 720));
    let before = places(&mut app);
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.hear_hidden(told(4, 7, 8), 1.0);
    app.update();
    let after = places(&mut app);
    assert_ne!(before[0], after[0], "the hand that drew");
    assert_eq!(before[1..], after[1..]);
    assert_eq!(count::<DockCard>(&mut app), 4 * 7 + 1);
}

/// With the switch thrown nothing of it stands, and thrown back it is there
/// again. Whoever is no administrator has never had one.
#[test]
fn the_switch_takes_every_hand_away() {
    let mut app = laid_out(followed(3, 7), (1280, 720));
    assert_eq!(count::<HandsDock>(&mut app), 1);
    for shown in [0, 1] {
        assert!(app.world_mut().resource_mut::<Duel>().see_as_a_spectator());
        app.update();
        assert_eq!(count::<HandsDock>(&mut app), shown);
        assert_eq!(count::<DockCard>(&mut app), 21 * shown);
        let duel = app.world().resource::<Duel>();
        assert_eq!(duel.hidden_card(held(0)).is_some(), shown == 1);
    }
    let mut spectator = watched(3);
    assert!(!spectator.see_as_a_spectator());
    let mut app = laid_out(spectator, (1280, 720));
    assert_eq!(count::<HandsDock>(&mut app), 0);
}

/// The clock goes on between two frames and the seat nobody asks has none.
#[test]
fn the_asked_seats_clock_says_how_long() {
    let mut app = laid_out(followed(2, 1), (1280, 720));
    let mut query = app.world_mut().query::<(&AskedClock, &Text)>();
    let said: Vec<_> = query
        .iter(app.world())
        .map(|(of, text)| (of.0, text.0.clone()))
        .collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0].0, PlayerId::new(1));
    assert!(said[0].1.starts_with("12:3"), "{said:?}");
    let mut hints = app.world_mut().query_filtered::<&Hint, With<AskedClock>>();
    let hint = hints.single(app.world()).expect("one hint");
    assert!(hint.0.contains("12:3"), "{hint:?}");
}

/// The room under the shelf, which a spectator's table keeps folded, opens for
/// the hands and folds with the switch; a phone keeps the table's height until
/// the tab is pressed.
#[test]
fn the_hands_open_the_room_a_spectators_table_keeps_folded() {
    let opened = |duel: Duel, (width, height)| {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::prefs::Prefs>()
            .insert_resource(State::new(DuelPhase::Playing))
            .insert_resource(duel)
            .add_systems(Update, crate::hud::hand_drawer::slide_the_hand);
        app.world_mut().spawn(Window {
            resolution: bevy::window::WindowResolution::new(width, height),
            ..default()
        });
        app.update();
        app.world().resource::<Duel>().hand_drawn_open
    };
    let desk = (1280, 720);
    assert!(opened(followed(4, 7), desk));
    let mut switched = followed(4, 7);
    switched.see_as_a_spectator();
    assert!(!opened(switched, desk));
    assert!(!opened(watched(4), desk));

    let phone = (844, 390);
    assert!(!opened(followed(4, 7), phone));
    let mut pressed = followed(4, 7);
    pressed.toggle_hand_drawer();
    assert!(opened(pressed, phone));
}

/// The button over a hand opens its library and shuts it again, and at a table
/// as a spectator sees it a press opens nothing.
#[test]
fn a_library_opens_from_its_button_and_shuts_again() {
    let library = BrowseZone::Library(PlayerId::new(1));
    let press = MenuAction::OpenHidden(library);
    let mut duel = followed(2, 3);
    crate::input::menu_click(&mut duel, press, false);
    assert!(duel.browser.is_open() && duel.browser.shows(library));
    crate::input::menu_click(&mut duel, press, false);
    assert!(!duel.browser.is_open());

    let mut spectator = followed(2, 3);
    spectator.see_as_a_spectator();
    crate::input::menu_click(&mut spectator, press, false);
    assert!(!spectator.browser.is_open());
}
