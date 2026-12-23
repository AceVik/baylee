//! The tab at a deck with warnings: where it stands with eight chairs in a
//! small window, and where its reasons open.

use super::*;
use crate::lobby::shell::Metrics;
use crate::shellkit::header::testing::bounds;
use crate::shellkit::{ShellMetrics, TextSize, Viewport};
use baylee_cardtext::{DeckWarning, Problem};
use baylee_client_core::lobby::{GameListing, GameSeat};
use bevy::window::{PrimaryWindow, WindowResolution};

const SIZE: Vec2 = Vec2::new(1280., 720.);

/// Eight chairs with a deck the table warns about, all the host's to change.
fn room(held: Held) -> LobbyState {
    let mut state = LobbyState::default();
    state.lobby.set_lang(Lang::De);
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "session".into(),
        username: Some("alice".into()),
    });
    let seat = |at: u32| GameSeat {
        seat: at,
        you: at == 0,
        host: at == 0,
        taken: true,
        kind: if at == 0 {
            SeatKind::Human
        } else {
            SeatKind::Ai
        },
        deck: "Ein ausgesprochen langer Name für ein Deck".into(),
        format: "commander".into(),
        deck_warning: Some(DeckWarning {
            format: "commander".into(),
            problems: vec![
                Problem::WrongSize {
                    have: 60,
                    need: 100,
                },
                Problem::Leaders { have: 0 },
                Problem::SideboardTooBig { have: 15, limit: 0 },
            ],
            catalog_missing: true,
            ..DeckWarning::default()
        }),
        ..GameSeat::default()
    };
    state
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
            id: "t".into(),
            state: "waiting".into(),
            yours: true,
            seats: (0..8).map(seat).collect(),
            ..GameSummary::default()
        }])));
    state.room_reasons = held;
    state
}

/// One chair as it stands: its tab, its deck field and its reasons where they
/// are open.
struct Drawn {
    seat: u32,
    tab: Rect,
    field: Rect,
    card: Rect,
    tip: Option<Rect>,
    /// Every line of the reasons.
    lines: Vec<Rect>,
}

fn lines_of(world: &World, inside: Entity) -> Vec<Rect> {
    let mut found = Vec::new();
    let mut next = vec![inside];
    while let Some(entity) = next.pop() {
        if world.get::<Text>(entity).is_some() {
            found.push(bounds(world, entity));
        }
        if let Some(children) = world.get::<Children>(entity) {
            next.extend(children.iter());
        }
    }
    found
}

fn drawn(held: Held) -> Vec<Drawn> {
    let (mut app, fonts) = crate::face::testing::layout_app();
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(1280, 720).with_scale_factor_override(1.),
            ..default()
        },
        PrimaryWindow,
    ));
    let state = room(held);
    let kit = Kit {
        fonts: &fonts,
        m: ShellMetrics::of(Viewport::desktop(SIZE.x, SIZE.y), TextSize::M),
        language: Lang::De,
    };
    let mut commands = app.world_mut().commands();
    let window = commands
        .spawn(Node {
            width: px_fixed(SIZE.x),
            height: px_fixed(SIZE.y),
            ..default()
        })
        .id();
    // The seats' column of the page: its right two thirds.
    let root = commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: px_fixed(12.),
            top: px_fixed(130.),
            width: px_fixed(850.),
            height: px_fixed(560.),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    commands.entity(window).add_child(root);
    let details = commands.spawn(Node::default()).id();
    super::super::grid::draw(
        &mut commands,
        root,
        details,
        &state,
        kit,
        Metrics::of(SIZE.x),
        0,
    );
    app.world_mut().flush();
    // Without a camera nothing at the root has a width to be laid out in.
    let world = app.world_mut();
    let mut tips = world.query_filtered::<Entity, With<controls::FloatingTooltip>>();
    let tips: Vec<_> = tips.iter(world).collect();
    world.entity_mut(window).add_children(&tips);
    app.add_systems(Update, controls::show_tooltips)
        .add_systems(
            PostUpdate,
            baylee_client_kit::tooltip::place_detail_tooltips
                .after(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::PostLayout),
        );
    for _ in 0..4 {
        app.update();
    }
    let world = app.world_mut();
    let mut tabs = world.query::<(Entity, &WarningTab, &Tooltip)>();
    let tabs: Vec<_> = tabs
        .iter(world)
        .map(|(e, t, tip)| (e, t.0, tip.0))
        .collect();
    let mut fields = world.query::<(Entity, &Press)>();
    let fields: Vec<_> = fields.iter(world).map(|(e, press)| (e, *press)).collect();
    let mut all: Vec<_> = tabs
        .into_iter()
        .map(|(tab, seat, tip)| {
            let opens = Press::Room(RoomPress::RoomDeckPicker(seat));
            let field = fields.iter().find(|(_, press)| *press == opens);
            let open = world.get::<Visibility>(tip) == Some(&Visibility::Visible);
            let mut card = tab;
            while world.get::<crate::social::window::RoomSeat>(card).is_none() {
                card = world.get::<ChildOf>(card).expect("a seat's tab").parent();
            }
            Drawn {
                seat,
                tab: bounds(world, tab),
                field: bounds(world, field.expect("the host picks every deck").0),
                card: bounds(world, card),
                tip: open.then(|| bounds(world, tip)),
                lines: lines_of(world, tip),
            }
        })
        .collect();
    all.sort_by_key(|chair| chair.seat);
    all
}

#[test]
fn every_warned_deck_has_its_tab_at_the_same_place_of_its_field() {
    let chairs = drawn(None);
    assert_eq!(chairs.len(), 8);
    for Drawn {
        seat,
        tab,
        field,
        tip,
        ..
    } in &chairs
    {
        assert!(tip.is_none(), "nobody asked for seat {seat}'s reasons");
        assert!(
            (tab.min.x - field.min.x).abs() < 1.5,
            "{seat}: {tab:?} {field:?}"
        );
        assert!(
            (tab.center().y - field.center().y).abs() < 1.5,
            "{seat}: {tab:?} {field:?}"
        );
        assert!(tab.width() >= 28., "{seat}: {tab:?}");
        assert!(
            (tab.height() - field.height()).abs() < 1.5,
            "{seat}: {tab:?} {field:?}"
        );
        assert!(
            tab.width() < field.width() * 0.35,
            "{seat}: {tab:?} {field:?}"
        );
    }
}

#[test]
fn kept_reasons_stay_inside_the_window_and_leave_their_tab_free() {
    for held in [0, 3, 4, 7] {
        for Drawn {
            seat,
            tab,
            card,
            tip,
            lines,
            ..
        } in drawn(Some((held, TooltipHold::Open)))
        {
            assert_eq!(tip.is_some(), seat == held, "only the one kept is open");
            let Some(tip) = tip else { continue };
            assert!(tip.min.cmpge(Vec2::ZERO).all(), "{seat}: {tip:?}");
            assert!(tip.max.cmple(SIZE).all(), "{seat}: {tip:?}");
            assert!(
                tip.height() > 80.,
                "{seat}: every reason has its line, {tip:?}"
            );
            assert!(tip.intersect(tab).is_empty(), "{seat}: {tip:?} {tab:?}");
            // Under its own seat: from its left edge, and on the right half of
            // the window to its right one.
            let off = if matches!(seat, 3 | 4) {
                tip.max.x - card.max.x
            } else {
                tip.min.x - card.min.x
            };
            assert!(off.abs() < 1.5, "{seat}: {tip:?} {card:?}");
            // The deck, four reasons, and that it may be played.
            assert_eq!(lines.len(), 6, "{seat}");
            for line in lines {
                let inside = tip.contains(line.min) && tip.contains(line.max);
                assert!(inside, "{seat}: {line:?} runs out of {tip:?}");
            }
        }
    }
}

/// In the deck list the same plate stands at a deck that does not fit.
#[test]
fn the_deck_list_marks_a_deck_that_does_not_fit_with_the_same_plate() {
    use crate::lobby::deck_picker::{StatusBadge, TileConfig, deck_tile};
    let plates = |standing: &str, badge: Option<char>| {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(SIZE.x, SIZE.y), TextSize::M),
            language: Lang::De,
        };
        let deck = client_core::lobby::DeckSummary {
            name: "Mosaik".into(),
            format: "standard".into(),
            legality: client_core::lobby::DeckLegality {
                standing: standing.into(),
                problems: Vec::new(),
            },
            ..default()
        };
        deck_tile(
            &mut app.world_mut().commands(),
            kit,
            Lang::De,
            &deck,
            TileConfig {
                selected: false,
                enabled: true,
                press: Press::Room(RoomPress::RoomDeck(0, 0, 0)),
                disabled_hint: None,
                league: None,
                extra_badge: badge.map(|icon| StatusBadge {
                    icon: Some(icon),
                    text: "Commander-Tisch".into(),
                    color: tokens::GOLD,
                }),
                compact: true,
            },
        );
        app.world_mut().flush();
        let world = app.world_mut();
        let mut grounds = world.query::<(&BackgroundColor, &Children)>();
        grounds
            .iter(world)
            .filter(|(ground, _)| ground.0 == tokens::GOLD)
            .count()
    };
    assert_eq!(plates("legal", None), 0);
    assert_eq!(plates("illegal", None), 1);
    assert_eq!(plates("legal", Some(parts::WARNING)), 1);
}

/// It fades and comes back once in its time, never away; with motion reduced
/// it stands.
#[test]
fn the_triangle_breathes_and_stands_still_with_reduced_motion() {
    assert!((breath(0.0, false) - 1.0).abs() < 1e-4);
    assert!((breath(BREATH / 2.0, false) - LEAST).abs() < 1e-4);
    assert!((breath(BREATH, false) - 1.0).abs() < 1e-4);

    let mut app = App::new();
    app.insert_resource(crate::prefs::Prefs::default());
    let mut clock = Time::<Real>::default();
    // The first one only starts it.
    clock.update_with_duration(std::time::Duration::ZERO);
    clock.update_with_duration(std::time::Duration::from_secs_f32(BREATH / 2.0));
    app.insert_resource(clock);
    install(&mut app);
    let glyph = app.world_mut().spawn(TextColor(tokens::OPAQUE)).id();
    app.world_mut().spawn(Breathes).add_child(glyph);
    let seen = |app: &mut App| {
        app.update();
        app.world().get::<TextColor>(glyph).unwrap().0.alpha()
    };
    assert!(seen(&mut app) < 0.6);
    let mut prefs = app.world_mut().resource_mut::<crate::prefs::Prefs>();
    prefs.edit().reduce_motion = true;
    assert!((seen(&mut app) - 1.0).abs() < 1e-4);
}
