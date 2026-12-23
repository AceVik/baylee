//! The page laid out for real, under the lobby's own header, in the three
//! windows the design names: 1920 x 1080, 1280 x 720 and a phone held
//! sideways.
use super::super::prints::{Area, PackCard};
use super::*;
use crate::lobby::{Metrics, Scrolled, hub};
use crate::shellkit::{
    InputClass, ShellMetrics, TextSize, Viewport,
    controls::Kit,
    focus::Stop,
    header::testing::{bounds, layout_app},
};
use baylee_client_core::{Lang, prefs::Preferences};

const WINDOWS: [(f32, f32); 3] = [(1920., 1080.), (1280., 720.), (844., 390.)];

/// What the design allows a measure to differ.
const TOLERANCE: f32 = 6.;

struct Bench {
    app: App,
    fonts: crate::hud::UiFonts,
    state: LobbyState,
    window: Vec2,
    root: Option<Entity>,
    /// How much smaller than its canvas the page is drawn ([`Self::drawn_at`]).
    ui: f32,
}

impl Bench {
    fn new((width, height): (f32, f32), lang: Lang) -> Self {
        let (app, fonts) = layout_app();
        let mut state = LobbyState::default();
        state.lobby.set_lang(lang);
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "draft-test".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(vec![]));
        state.hub = Hub::Play;
        state.draft = Desk {
            open: true,
            asked: true,
            session: state.lobby.session_serial(),
            epoch: state.gateway_epoch,
            window: Vec2::new(width, height),
            ..default()
        };
        Self {
            app,
            fonts,
            state,
            window: Vec2::new(width, height),
            root: None,
            ui: 1.,
        }
    }

    /// Lays the page out in the pixels of a window that is `ui` times as large
    /// as the canvas.
    fn drawn_at(&mut self, ui: f32) {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        self.ui = ui;
        let world = self.app.world_mut();
        world.resource_mut::<UiScale>().0 = ui;
        world.spawn((
            bevy::ui::IsDefaultUiCamera,
            Camera {
                computed: ComputedCameraValues {
                    target_info: Some(RenderTargetInfo {
                        physical_size: (self.window * ui).round().as_uvec2(),
                        scale_factor: 1.,
                    }),
                    ..default()
                },
                ..default()
            },
        ));
    }

    fn phone(&self) -> bool {
        self.window.y < 500.
    }

    /// Draws the hub as the shell does and lays it out.
    fn draw(&mut self) {
        let mut view = Viewport::desktop(self.window.x, self.window.y);
        if self.phone() {
            view.input = InputClass::Touch;
        }
        let kit = Kit {
            fonts: &self.fonts,
            m: ShellMetrics::of(view, TextSize::M),
            language: self.state.lobby.lang(),
        };
        if let Some(root) = self.root.take() {
            self.app.world_mut().despawn(root);
        }
        let mut commands = self.app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: Val::Px(self.window.x),
                height: Val::Px(self.window.y),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        hub::table(
            &mut commands,
            root,
            &self.state,
            &self.fonts,
            Metrics::of(self.window.x),
            &Scrolled::default(),
            kit,
            &Preferences::default(),
            None,
            None,
        );
        self.root = Some(root);
        self.app.world_mut().flush();
        for _ in 0..3 {
            self.app.update();
        }
    }

    /// Draws it, takes the pack's room over as the client does, and draws it
    /// again.
    fn settle(&mut self) {
        self.draw();
        let mut areas = self.app.world_mut().query_filtered::<Entity, With<Area>>();
        let area = areas.single(self.app.world()).expect("the pack's room");
        self.state.draft.area = Some(self.rect(area).size());
        self.draw();
    }

    /// Where `entity` is drawn, in the canvas.
    fn rect(&self, entity: Entity) -> Rect {
        let drawn = bounds(self.app.world(), entity);
        Rect::from_corners(drawn.min / self.ui, drawn.max / self.ui)
    }

    fn at(&mut self, id: &str) -> Vec<Rect> {
        let mut stops = self.app.world_mut().query::<(Entity, &Stop)>();
        let mut found: Vec<_> = stops
            .iter(self.app.world())
            .filter(|(_, stop)| stop.id == id)
            .map(|(entity, stop)| (stop.item, entity))
            .collect();
        found.sort_unstable_by_key(|(item, _)| *item);
        found
            .into_iter()
            .map(|(_, entity)| self.rect(entity))
            .collect()
    }

    fn cards(&mut self) -> Vec<Rect> {
        let mut cards = self.app.world_mut().query::<(Entity, &PackCard)>();
        let mut found: Vec<_> = cards
            .iter(self.app.world())
            .map(|(entity, card)| (card.slot.index, entity))
            .collect();
        found.sort_unstable_by_key(|(index, _)| *index);
        found
            .into_iter()
            .map(|(_, entity)| self.rect(entity))
            .collect()
    }

    fn page(&self) -> Rect {
        Rect::from_corners(Vec2::ZERO, self.window)
    }
}

/// Whether `inner` stands inside `outer`, but for a rounded pixel.
fn within(outer: Rect, inner: Rect) -> bool {
    let outer = outer.inflate(1.);
    outer.contains(inner.min) && outer.contains(inner.max)
}

fn apart(rects: &[Rect]) -> bool {
    rects.iter().enumerate().all(|(at, one)| {
        rects[at + 1..]
            .iter()
            .all(|two| one.intersect(*two).size().min_element() <= 1.)
    })
}

fn pack(source: &DraftSource) -> DraftLobby {
    let draft = Draft::new(source, vec![false, true], 42).unwrap();
    let mut data = table(&draft);
    data.current.as_mut().unwrap().seconds_left = None;
    data
}

#[test]
fn every_card_of_a_pack_has_the_size_the_design_gives_it() {
    let baylee = DraftSource::Baylee { set: None };
    let edition = DraftSource::Edition { set: "DRK".into() };
    let wanted = [
        [(200., 280.), (260., 363.)],
        [(124., 173.), (190., 266.)],
        [(188., 262.), (188., 262.)],
    ];
    for (window, sizes) in WINDOWS.into_iter().zip(wanted) {
        for ((source, count), size) in [(&baylee, 15), (&edition, 8)].into_iter().zip(sizes) {
            let mut bench = Bench::new(window, Lang::De);
            bench.state.draft.apply(pack(source), None);
            bench.state.draft.clock = Some(42.);
            bench.settle();
            let cards = bench.cards();
            assert_eq!(cards.len(), count);
            assert!(apart(&cards), "{window:?}: cards cover each other");
            for card in &cards {
                let off = (card.size() - Vec2::from(size)).abs().max_element();
                assert!(
                    off <= TOLERANCE,
                    "{window:?}, {count} cards: {:?} where the design has {size:?}",
                    card.size()
                );
            }
            let page = bench.page();
            if bench.phone() {
                let whole = cards.iter().filter(|card| within(page, **card)).count();
                assert_eq!(whole, 4, "four cards and a piece of the fifth");
            } else {
                assert!(cards.iter().all(|card| within(page, *card)), "{window:?}");
                let last = cards.last().unwrap();
                let row: Vec<_> = cards
                    .iter()
                    .filter(|card| (card.min.y - last.min.y).abs() < 1.)
                    .collect();
                let first = cards.first().unwrap();
                let full: Vec<_> = cards
                    .iter()
                    .filter(|card| (card.min.y - first.min.y).abs() < 1.)
                    .collect();
                let middle = |row: &[&Rect]| f32::midpoint(row[0].min.x, row[row.len() - 1].max.x);
                assert!(
                    (middle(&row) - middle(&full)).abs() <= 1.,
                    "a short last row stands in the middle"
                );
            }
            // Nothing stands over the button that takes the card.
            let pick = bench.at("pick");
            assert_eq!(pick.len(), 1);
            assert!(within(page, pick[0]), "{window:?}: {:?}", pick[0]);
            assert!(
                cards.iter().all(|card| card.max.y <= pick[0].min.y + 1.),
                "{window:?}: a card reaches the button"
            );
        }
    }
}

/// The pool beside the pack keeps to its rail, and what a finger has to hit
/// is as large as a finger.
#[test]
fn the_pool_keeps_to_its_rail_and_a_phone_has_room_for_a_finger() {
    for window in WINDOWS {
        for lang in Lang::ALL {
            let mut bench = Bench::new(window, lang);
            let mut draft =
                Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 42).unwrap();
            for _ in 0..20 {
                draft.timeout();
            }
            bench.state.draft.apply(table(&draft), None);
            bench.state.draft.clock = Some(42.);
            bench.settle();
            let page = bench.page();
            let cards = bench.cards();
            for id in ["leave", "pick", "pool-sheet", "order"] {
                for rect in bench.at(id) {
                    assert!(within(page, rect), "{window:?} {lang:?}: {id} at {rect:?}");
                    if bench.phone() {
                        assert!(
                            rect.size().min_element() >= 43.,
                            "{lang:?}: {id} is {:?}",
                            rect.size()
                        );
                    }
                }
            }
            let rows = bench.at("pool");
            assert_eq!(rows.is_empty(), bench.phone(), "{window:?}");
            for row in rows {
                assert!(row.min.x >= 0. && row.max.x <= page.max.x + 1.);
                assert!(cards.iter().all(|card| card.max.x <= row.min.x + 1.));
            }
        }
    }
}

/// The sets stand in even tiles: three, two or one beside each other.
#[test]
fn the_sets_stand_in_even_tiles() {
    for (window, columns) in WINDOWS.into_iter().zip([3, 2, 1]) {
        let mut bench = Bench::new(window, Lang::De);
        let sets = baylee_draft::draft_sets(|_| true);
        assert!(
            bench
                .state
                .draft
                .shelf
                .answered(&serde_json::to_vec(&sets).unwrap())
        );
        bench.state.draft.door.tab = Tab::Baylee;
        bench.draw();
        let tiles = bench.at("sets");
        assert!(tiles.len() > 6, "{} tiles", tiles.len());
        let first = tiles[0];
        let row = tiles
            .iter()
            .filter(|tile| (tile.min.y - first.min.y).abs() < 1.)
            .count();
        assert_eq!(row, columns, "{window:?}");
        for tile in &tiles {
            assert!((tile.size() - first.size()).abs().max_element() <= 1.);
        }
        let shown: Vec<_> = tiles
            .iter()
            .copied()
            .filter(|tile| tile.min.y < window.1)
            .take(12)
            .collect();
        assert!(apart(&shown));
        // Two columns of the page: the choice beside the list, not on it.
        if columns > 1 {
            let create = bench.at("create");
            assert_eq!(create.len(), 1);
            assert!(create[0].min.x >= first.max.x);
            assert!(create[0].max.y <= window.1 + 1.);
        }
    }
}

/// The chosen card said so by an outline, which every stop's keyboard ring
/// took the place of: the card only stood six pixels higher.
#[test]
fn the_chosen_card_has_a_ring_round_it() {
    use super::super::pack::Ring;
    let mut bench = Bench::new(WINDOWS[1], Lang::En);
    let data = pack(&DraftSource::Baylee { set: None });
    bench.state.draft.apply(data, None);
    bench.state.draft.card = Some(3);
    bench.settle();
    let card = bench.cards()[3];
    let mut rings = bench
        .app
        .world_mut()
        .query_filtered::<(Entity, &BorderColor), With<Ring>>();
    let (ring, color) = rings.single(bench.app.world()).expect("one ring");
    assert_eq!(*color, BorderColor::all(crate::shellkit::tokens::ACCENT));
    let drawn = bench.rect(ring);
    assert!((drawn.min - (card.min - 3.)).abs().max_element() <= 1.);
    assert!((drawn.max - (card.max + 3.)).abs().max_element() <= 1.);
}

/// A native client draws a window of 844 x 390 as a canvas 720 high, only
/// smaller, and every width is rounded to a pixel there. The rows of the
/// pack broke one card early, and three rows ran over the page's head.
#[test]
fn a_canvas_drawn_smaller_keeps_the_rows_of_the_pack() {
    let ui = 390. / 720.;
    for size in 5..=15 {
        let mut bench = Bench::new((844. / ui, 720.), Lang::De);
        bench.drawn_at(ui);
        let mut data = pack(&DraftSource::Baylee { set: None });
        let view = data.current.as_mut().unwrap().view.as_mut().unwrap();
        view.pack.truncate(size);
        bench.state.draft.apply(data, None);
        bench.state.draft.clock = Some(42.);
        bench.settle();
        let cards = bench.cards();
        assert_eq!(cards.len(), size);
        assert!(apart(&cards));
        let (head, foot) = (bench.at("leave")[0], bench.at("pick")[0]);
        // Two real pixels, which is what two rows can lose to rounding.
        let slack = 2. / ui;
        for card in &cards {
            assert!(
                card.min.y >= head.max.y - slack && card.max.y <= foot.min.y + slack,
                "{size}: {card:?} between {head:?} and {foot:?}"
            );
        }
    }
}
