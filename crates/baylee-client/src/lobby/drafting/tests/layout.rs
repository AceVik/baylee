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
use baylee_client_core::{Lang, i18n::Phrase};
use baylee_client_kit::elide::{ElideText, elide_cells};

/// The canvases: two desktops', and that of a phone of 844 by 390 points.
const WINDOWS: [(f32, f32); 3] = [(1920., 1080.), (1280., 720.), (1039., 480.)];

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
    text: TextSize,
}

impl Bench {
    fn new((width, height): (f32, f32), lang: Lang) -> Self {
        let (mut app, fonts) = layout_app();
        app.add_systems(
            PostUpdate,
            elide_cells.after(bevy::ui::UiSystems::PostLayout),
        );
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
            text: TextSize::M,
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
            m: ShellMetrics::of(view, self.text),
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

    /// Where the words `text` stand, from the top.
    fn words(&mut self, text: &str) -> Vec<Rect> {
        let mut texts = self.app.world_mut().query::<(Entity, &Text)>();
        let found: Vec<_> = texts
            .iter(self.app.world())
            .filter(|(_, held)| held.0 == text)
            .map(|(entity, _)| entity)
            .collect();
        let mut rects: Vec<_> = found.into_iter().map(|entity| self.rect(entity)).collect();
        rects.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
        rects
    }

    /// Every line that may be cut still says something: a cell that takes its
    /// width from its own words shrinks with every cut until only the
    /// ellipsis is left.
    fn lines_are_read(&mut self) {
        for _ in 0..12 {
            self.app.update();
        }
        let mut lines = self.app.world_mut().query::<(&Text, &ElideText)>();
        let mut seen = 0;
        for (text, line) in lines.iter(self.app.world()) {
            seen += 1;
            let left = text.0.chars().count();
            let whole = line.full().chars().count();
            assert!(
                text.0 == line.full() || left >= whole.min(8),
                "{:?} is left of {:?} at {}",
                text.0,
                line.full(),
                self.window
            );
        }
        assert!(seen > 0, "nothing on this page can be cut");
    }

    /// A table of results before the first match.
    fn stand(&mut self, seats: usize) {
        let row = |seat: usize| baylee_cards::draft::DraftStanding {
            seat,
            place: 1,
            wins: 0,
            losses: 0,
            draws: 0,
            matches: Vec::new(),
        };
        self.state.draft.board.rows.rows = (0..seats).map(row).collect();
    }

    /// The list of sets of this build, as its gateway sends it.
    fn shelf(&mut self) {
        let sets = baylee_draft::draft_sets(|_| true);
        let bytes = serde_json::to_vec(&sets).unwrap();
        assert!(self.state.draft.shelf.answered(&bytes));
        self.state.draft.data.doors = true;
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
        [(235., 329.), (235., 329.)],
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
        bench.shelf();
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

/// The picture of a pack's card stands over the column beside the pack, and
/// covered the edge of the last card of the upper row by a few pixels.
#[test]
fn the_large_picture_leaves_every_card_of_the_pack_free() {
    use crate::lobby::preview::{beside_at, last_edge, place_within};
    let ui = 390. / 720.;
    for (window, ui) in [
        (Vec2::new(844. / ui, 720.), ui),
        (Vec2::new(1280., 720.), 1.),
        (Vec2::new(1920., 1080.), 1.),
    ] {
        for size in [15, 14, 11, 8, 5] {
            let mut bench = Bench::new(window.into(), Lang::De);
            if ui < 1. {
                bench.drawn_at(ui);
            }
            let mut data = pack(&DraftSource::Baylee { set: None });
            let view = data.current.as_mut().unwrap().view.as_mut().unwrap();
            view.pack.truncate(size);
            bench.state.draft.apply(data, None);
            bench.settle();
            let cards = bench.cards();
            let world = bench.app.world_mut();
            let mut areas = world.query_filtered::<Entity, With<Area>>();
            let area = areas.single(world).unwrap();
            let area = bench.rect(area);
            let last = last_edge(area, cards.iter().copied());
            for card in &cards {
                let (at, most) = beside_at(*card, Some((area, last)), window);
                let shown = place_within(at, most, window);
                assert!(within(bench.page(), shown), "{window}, {size}: {shown:?}");
                assert!(shown.height() >= 380., "{window}, {size}: {shown:?}");
                let free = cards.iter().all(|card| card.intersect(shown).is_empty());
                assert!(
                    free,
                    "{window}, {size} cards: {shown:?} over one of {cards:?}"
                );
            }
        }
    }
}

/// "30th Anniversary Edition2022", then "… 2022": the longest name of a set
/// stands whole over its year.
#[test]
fn a_long_name_has_its_line_to_itself() {
    for window in WINDOWS {
        let mut bench = Bench::new(window, Lang::De);
        bench.shelf();
        bench.draw();
        bench.lines_are_read();
        let name = bench.words("30th Anniversary Edition");
        let pack = bench.words("2022 · 15 Karten · Draft-Booster");
        assert!(!name.is_empty() && !pack.is_empty(), "{window:?}");
        assert!(pack[0].min.y >= name[0].max.y - 2., "{name:?} {pack:?}");
    }
}

/// Long names of drafts and players, on every page that shows them.
#[test]
fn long_names_give_way_and_are_still_read() {
    let long = "The Unabridged Cube of Everything We Ever Played";
    let who = "Bartholomew the Long-Winded#0042";
    for window in WINDOWS {
        let mut bench = Bench::new(window, Lang::De);
        bench.shelf();
        bench.state.draft.data.rooms = vec![DraftRoom {
            id: "open".into(),
            name: long.into(),
            seats: 8,
            players: vec![who.into(); 3],
            product: None,
            locked: true,
        }];
        if window.1 < 800. {
            bench.state.draft.door.tab = Tab::Pods;
        }
        bench.draw();
        bench.lines_are_read();
        assert_eq!(bench.at("pods").len(), 1, "{window:?}: the draft to join");

        let mut draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false; 2], 42).unwrap();
        let named = |draft: &Draft| {
            let mut data = table(draft);
            let room = &mut data.current.as_mut().unwrap().room;
            room.name = long.into();
            room.players = vec![who.into(); 2];
            data
        };
        let mut waiting = named(&draft);
        waiting.current.as_mut().unwrap().view = None;
        bench.state.draft.apply(waiting, None);
        bench.draw();
        bench.lines_are_read();
        for _ in 0..9 {
            draft.timeout();
        }
        bench.state.draft.apply(named(&draft), None);
        bench.settle();
        // A phone's pack has no name on it that is ever cut.
        if !bench.phone() {
            bench.lines_are_read();
        }
        while draft.phase() != DraftPhase::Complete {
            draft.timeout();
        }
        bench.state.draft.apply(named(&draft), None);
        bench.stand(2);
        bench.draw();
        bench.lines_are_read();
    }
}

/// The chosen set's cards stand over its buttons, inside their column, and a
/// low window has the buttons alone.
#[test]
fn the_fan_leaves_the_door_its_buttons() {
    for window in WINDOWS {
        let mut bench = Bench::new(window, Lang::De);
        bench.shelf();
        bench.state.draft.newest = SetCode::of("DRK");
        bench.draw();
        let fan = bench.at("fan");
        if window.1 < 500. {
            assert!(fan.is_empty());
            continue;
        }
        assert_eq!(fan.len(), 5, "{window:?}");
        let (list, create) = (bench.at("sets")[0], bench.at("create")[0]);
        assert!(create.max.y < window.1 - 40., "{window:?}: {create:?}");
        for card in fan {
            assert!(card.min.x > list.max.x && card.max.x < window.0, "{card:?}");
            assert!(card.max.y < create.min.y, "{window:?}: {card:?}");
            assert!(card.width() > 100., "{window:?}: {card:?}");
        }
    }
}

/// The password box of a new pod, the question for a locked one's and the way
/// to the list of friends stand in every window.
#[test]
fn the_doors_fit_every_window() {
    for (window, text) in WINDOWS
        .into_iter()
        .flat_map(|window| [(window, TextSize::M), (window, TextSize::Xl)])
    {
        let whole = Rect::from_corners(Vec2::ZERO, window.into());
        let mut bench = Bench::new(window, Lang::De);
        bench.text = text;
        bench.shelf();
        bench.state.draft.newest = SetCode::of("DRK");
        bench.state.draft.door.sheet = true;
        bench.draw();
        // The client takes the number of columns over from the page it drew.
        let mut places = bench.app.world_mut().query::<&super::super::page::Place>();
        bench.state.draft.single = places.single(bench.app.world()).unwrap().single;
        bench.draw();
        let (password, create) = (bench.at("password")[0], bench.at("create")[0]);
        assert!(
            within(whole, password) && within(whole, create),
            "{window:?} {text:?}: {password:?} {create:?}"
        );
        assert!(password.max.y <= create.min.y, "{window:?}: {password:?}");
        assert!(password.width() > 150., "{window:?}: {password:?}");
        bench.lines_are_read();

        bench.state.draft.data.rooms = vec![DraftRoom {
            id: "pod".into(),
            name: "Dominaria".into(),
            seats: 8,
            players: vec!["Ben".into(), "Kira".into()],
            product: None,
            locked: true,
        }];
        let door = &mut bench.state.draft.door;
        door.sheet = false;
        door.tab = Tab::Pods;
        door.asks = Some(("pod".into(), "Dominaria".into()));
        let why = Phrase::DraftAskInvite.text(Lang::De);
        door.refused = Some(("pod".into(), why.into()));
        bench.draw();
        for stop in ["password", "cancel", "open"] {
            assert!(within(whole, bench.at(stop)[0]), "{window:?}: {stop}");
        }
        assert!(within(whole, bench.words(why)[0]), "{window:?}");
        bench.lines_are_read();

        let mut waiting =
            table(&Draft::new(&DraftSource::Baylee { set: None }, vec![false; 8], 1).unwrap());
        let current = waiting.current.as_mut().unwrap();
        current.view = None;
        current.room.seats = 8;
        current.room.locked = true;
        bench.state.draft.apply(waiting, None);
        bench.state.draft.door = super::super::desk::Door::default();
        bench.draw();
        assert!(within(whole, bench.at("friends")[0]), "{window:?}");
        bench.lines_are_read();
    }
}

/// The largest text step has rows as high as its words in the pool, in the
/// list of sets and in the table of results.
#[test]
fn rows_grow_with_the_text() {
    let heights = |text: TextSize| {
        let mut bench = Bench::new(WINDOWS[0], Lang::De);
        bench.text = text;
        bench.shelf();
        bench.draw();
        let tile = bench.at("sets")[0].height();
        let mut draft =
            Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 42).unwrap();
        for _ in 0..8 {
            draft.timeout();
        }
        bench.state.draft.apply(table(&draft), None);
        bench.settle();
        let row = bench.at("pool")[0].height();
        (tile, row)
    };
    let (usual, large) = (heights(TextSize::M), heights(TextSize::Xl));
    assert!(large.0 > usual.0 * 1.2 && large.1 > usual.1 * 1.2);
}

/// The button stands where the table's rows begin, right over them.
#[test]
fn the_next_match_stands_at_the_head_of_the_table() {
    let mut bench = Bench::new(WINDOWS[0], Lang::En);
    let mut draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false; 2], 42).unwrap();
    while draft.phase() != DraftPhase::Complete {
        draft.timeout();
    }
    bench.state.draft.apply(table(&draft), None);
    bench.stand(2);
    bench.draw();
    let play = bench.at("play")[0];
    let (rank, name) = (bench.words("Rank")[0], bench.words("Player")[0]);
    let next = bench.words("Your match: AI 2")[0];
    assert!(
        (next.min.x - (name.min.x - 76.)).abs() < 80.,
        "{next:?} {name:?}"
    );
    assert!(rank.min.y - play.max.y < 24., "{play:?} {rank:?}");
    assert!(play.min.x < name.max.x + 200., "{play:?} {name:?}");
    let legend = bench.words("W won · L lost · D drawn · – not played")[0];
    assert!(legend.min.y - bench.words("AI 2")[0].max.y < 40.);
}

/// A set's cards come over the network: more than there is room for, one twice
/// and one this client has never heard of draw a smaller fan or none.
#[test]
fn a_fan_draws_only_cards_this_client_knows() {
    let mut bench = Bench::new(WINDOWS[0], Lang::En);
    let mut sets = baylee_draft::draft_sets(|_| true);
    let unknown = baylee_core::ids::CardIndex::new(u32::MAX - 1);
    let dark = sets.sets.iter_mut().find(|set| set.code == "DRK").unwrap();
    let real = dark.faces[0];
    for (named, drawn) in [
        (vec![unknown; 5], 0),
        (vec![real, unknown, real, unknown], 0),
        (vec![real, unknown, real, real], 3),
    ] {
        let dark = sets.sets.iter_mut().find(|set| set.code == "DRK").unwrap();
        dark.faces = named;
        let bytes = serde_json::to_vec(&sets).unwrap();
        assert!(bench.state.draft.shelf.answered(&bytes));
        bench.state.draft.newest = SetCode::of("DRK");
        bench.draw();
        assert_eq!(bench.at("fan").len(), drawn);
    }
    let dark = sets.sets.iter_mut().find(|set| set.code == "DRK").unwrap();
    dark.faces = vec![real; 6];
    let bytes = serde_json::to_vec(&sets).unwrap();
    assert!(
        !bench.state.draft.shelf.answered(&bytes),
        "too many at once"
    );
}
