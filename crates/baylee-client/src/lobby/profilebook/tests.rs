use super::facts::Facts;
use super::{Ask, Chapter, Kind, Lead, Mount, Place, Reading, keys, places, samples};
use crate::hud::UiFonts;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::Fit;
use bevy::prelude::*;

/// To the left comes the next leaf, as a page is turned; a list pushed up or
/// down and a finger that only trembled turn none.
#[test]
fn a_finger_drawn_sideways_turns_a_leaf() {
    let turned = |x, y| super::swipe(Vec2::new(x, y));
    assert_eq!(turned(-80.0, 12.0), Some(1));
    assert_eq!(turned(80.0, -12.0), Some(-1));
    assert_eq!(turned(-80.0, 70.0), None, "a list pushed down");
    assert_eq!(turned(-30.0, 0.0), None, "a finger that trembled");
}

fn spread(w: f32, h: f32) -> Mount {
    let fit = Fit::of((w, h), (w, h)).expect("the home covers this window");
    Mount::spread(Kind::Home, &fit, 1.0)
}

fn book(facts: &Facts, mount: &Mount, lang: Lang) -> Vec<Place> {
    opened(facts, mount, lang, mount.kind == Kind::Page)
}

/// The same, with what cuts the lists down folded away or laid open.
fn opened(facts: &Facts, mount: &Mount, lang: Lang, folded: bool) -> Vec<Place> {
    let fonts = UiFonts::default();
    let mut pen = super::pen::Pen::on(&fonts, lang, mount);
    pen.folded = folded;
    places(facts, &|_| None, &pen, mount)
}

fn all() -> Vec<Facts> {
    vec![
        samples::own(),
        samples::veteran(),
        samples::templates(),
        samples::filed(),
        samples::visitor(),
        samples::unshown(),
        samples::refused(),
        samples::newcomer(),
        samples::nobody(true),
        samples::nobody(false),
    ]
}

#[test]
fn everything_written_lies_on_a_page_in_every_window_and_language() {
    let mounts = [
        spread(1920.0, 1080.0),
        spread(1366.0, 768.0),
        spread(3440.0, 1440.0),
        Mount::page((844.0, 390.0), Vec2::ZERO, 3.0),
        Mount::page((390.0, 844.0), Vec2::ZERO, 3.0),
        Mount::page((1024.0, 600.0), Vec2::new(40.0, 0.0), 2.0),
    ];
    for facts in all() {
        for mount in &mounts {
            for lang in Lang::ALL {
                let places = opened(&facts, mount, lang, false);
                let places = [places, book(&facts, mount, lang)].concat();
                assert!(!places.is_empty());
                for place in &places {
                    assert!(
                        !place.lines.is_empty() || places.len() == 1,
                        "an empty leaf in {:?}",
                        place.chapter
                    );
                    for line in &place.lines {
                        let column = &mount.columns[line.column];
                        let foot = (line.y + line.h) * mount.s;
                        assert!(
                            foot <= column.height() + 1.0,
                            "{:?} leaf {} runs {foot} of {}",
                            place.chapter,
                            place.leaf,
                            column.height()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_book_has_the_chapters_its_reader_may_see() {
    let mount = spread(1920.0, 1080.0);
    let chapters = |facts: &Facts| {
        let mut all: Vec<Chapter> = book(facts, &mount, Lang::En)
            .iter()
            .map(|p| p.chapter)
            .collect();
        all.dedup();
        all
    };
    let own = [
        Chapter::Overview,
        Chapter::Ranked,
        Chapter::Decks,
        Chapter::Awards,
        Chapter::Games,
    ];
    assert_eq!(chapters(&samples::own()), own);
    // A player whose games Central shows, and one whose it does not.
    let mut visitor = samples::visitor();
    assert_eq!(chapters(&visitor), own);
    visitor.story = super::facts::Story::default();
    assert_eq!(chapters(&visitor), own);
    let guest = [Chapter::Overview, Chapter::Decks, Chapter::Games];
    assert_eq!(chapters(&samples::nobody(true)), guest);
    // Every chapter has its bookmark, and only the look opens a sheet.
    let marks = |facts: &Facts| super::leaves::marks(facts);
    assert_eq!(marks(&samples::own()), Chapter::ALL);
    assert_eq!(marks(&samples::nobody(false)), guest);
    assert_eq!(marks(&samples::refused()), [Chapter::Overview]);
}

#[cfg(feature = "dev-control")]
#[test]
fn each_played_season_gets_its_own_spread_and_covers_have_no_library_entry() {
    let mount = spread(1366.0, 768.0);
    for (name, seasons, decks) in [
        ("visitor", 6, 9),
        ("visitor-one", 1, 1),
        ("visitor-ru", 6, 40),
    ] {
        let facts = samples::named(name).unwrap();
        assert!(facts.library.is_empty() && facts.shelf.decks.is_empty());
        assert!(
            facts
                .decks
                .iter()
                .all(|d| d.index.is_none() && d.played.is_none())
        );
        assert_eq!(facts.decks.len(), decks);
        for lang in Lang::ALL {
            let leaves = book(&facts, &mount, lang);
            let ranks: Vec<_> = leaves
                .iter()
                .filter(|p| p.chapter == Chapter::Ranked)
                .collect();
            assert_eq!(ranks.len(), seasons);
            for (i, p) in ranks.iter().enumerate() {
                assert!(p.lines.iter().all(|line| line.block / 2 == i));
            }
            assert!(
                leaves
                    .iter()
                    .filter(|p| p.chapter == Chapter::Decks)
                    .all(|p| p.on.is_some())
            );
        }
    }
}

#[cfg(feature = "dev-control")]
#[test]
fn answering_another_chapter_keeps_the_games_leaf() {
    let mount = spread(1440.0, 900.0);
    let waiting = samples::named("visitor-loading").unwrap();
    let ready = samples::named("visitor").unwrap();
    let before = book(&waiting, &mount, Lang::De);
    let after = book(&ready, &mount, Lang::De);
    let last = before
        .iter()
        .rfind(|p| p.chapter == Chapter::Games)
        .unwrap();
    assert!(last.leaf > 0);
    let now = &after[super::leaves::same(&after, last)];
    assert_eq!((now.chapter, now.leaf), (Chapter::Games, last.leaf));
    assert_eq!(now.lines, last.lines);
    for leaf in book(
        &ready,
        &Mount::page((844.0, 390.0), Vec2::ZERO, 2.0),
        Lang::De,
    ) {
        assert!(leaf.heads.windows(2).all(|pair| pair[0] != pair[1]));
    }
}

/// A page stands on its own paper: inside the rim, in one column or two, with
/// letters no smaller than the design's least.
#[test]
fn a_small_window_gets_one_page_with_room_to_read() {
    for (w, h, columns) in [
        (390.0, 844.0, 1),
        (360.0, 640.0, 1),
        (844.0, 390.0, 2),
        (1100.0, 560.0, 2),
    ] {
        let mount = Mount::page((w, h), Vec2::ZERO, 2.0);
        assert_eq!(mount.columns.len(), columns, "{w} x {h}");
        for column in &mount.columns {
            assert!(column.x0 >= 0.0 && column.x1 <= mount.window.0);
            assert!(column.width() >= 300.0, "{w} x {h}: {}", column.width());
            assert!(column.height() >= 150.0);
        }
        assert!((0.70..=1.0).contains(&mount.s));
    }
}

/// The interface shrinks as a whole in a small window, the page to be read
/// does not: on the screen it stands exactly where it would unshrunk.
#[test]
fn a_page_keeps_its_size_where_the_interface_shrinks() {
    let plain = Mount::page((844.0, 390.0), Vec2::ZERO, 2.0);
    let ui = 0.5;
    let small = Mount::filling((844.0 / ui, 390.0 / ui), Vec2::ZERO, 1.0, ui);
    assert!((small.s * ui - plain.s).abs() < 1e-4);
    assert!((small.point * ui - 1.0).abs() < 1e-4);
    assert_eq!(small.columns.len(), plain.columns.len());
    for (a, b) in small.columns.iter().zip(&plain.columns) {
        assert!((a.x0 * ui - b.x0).abs() < 0.01 && (a.x1 * ui - b.x1).abs() < 0.01);
        assert!((a.y0 * ui - b.y0).abs() < 0.01 && (a.y1 * ui - b.y1).abs() < 0.01);
    }
    let flows = |m: &Mount| m.columns[0].height() / m.s;
    assert!((flows(&small) - flows(&plain)).abs() < 0.1);
}

fn reading(facts: Facts) -> Reading {
    let mount = spread(1920.0, 1080.0);
    let places = book(&facts, &mount, Lang::En);
    let mut reading = Reading {
        mount: Some(mount),
        places,
        facts,
        ..Reading::default()
    };
    reading.turner.lay(0);
    reading
}

#[test]
fn a_bookmark_leads_to_its_chapter_and_the_last_one_to_its_sheet() {
    #[derive(Resource)]
    struct Pressed(Lead);
    let mut app = App::new();
    app.add_message::<Ask>()
        .insert_resource(reading(samples::own()))
        .insert_resource(Pressed(Lead::Go(Chapter::Awards, None)))
        .add_systems(
            Update,
            |mut reading: ResMut<Reading>, lead: Res<Pressed>, mut asks: MessageWriter<Ask>| {
                reading.follow(&lead.0, true, &mut asks);
            },
        );
    app.update();
    assert_eq!(app.world().resource::<Reading>().chapter(), Chapter::Awards);
    app.world_mut().resource_mut::<Pressed>().0 = Lead::Go(Chapter::Look, None);
    app.update();
    assert_eq!(app.world().resource::<Reading>().chapter(), Chapter::Awards);
    let asks: Vec<Ask> = app
        .world_mut()
        .resource_mut::<Messages<Ask>>()
        .drain()
        .collect();
    assert_eq!(asks, [Ask::Sheet(Chapter::Look)]);
}

#[test]
fn escape_goes_to_the_chapters_first_leaf_and_then_out_of_a_book_over_a_page() {
    let mut app = App::new();
    let mut open = reading(samples::own());
    let last = open.places.len() - 1;
    let deep = open.places.iter().rposition(|p| p.leaf > 0).unwrap_or(last);
    let first = open.places[deep].leaf == 0;
    open.turner.lay(deep);
    open.over = true;
    app.add_message::<Ask>().insert_resource(open).add_systems(
        Update,
        |mut reading: ResMut<Reading>, mut asks: MessageWriter<Ask>| {
            reading.escape(true, &mut asks);
        },
    );
    if !first {
        app.update();
        let reading = app.world().resource::<Reading>();
        assert_eq!(reading.place().map(|p| p.leaf), Some(0));
        assert!(app.world().resource::<Messages<Ask>>().is_empty());
    }
    app.update();
    let asks: Vec<Ask> = app
        .world_mut()
        .resource_mut::<Messages<Ask>>()
        .drain()
        .collect();
    assert_eq!(asks, [Ask::Close]);
}

/// The paper's shader is WGSL once its import is taken in, and writes with
/// the pages' own ink.
#[test]
fn the_paper_shader_compiles() {
    let source = include_str!("leaf.wesl");
    let input = "struct UiVertexOutput { @location(0) uv: vec2<f32>, \
        @builtin(position) position: vec4<f32> };\n";
    let painting = include_str!("../home/painting.wesl");
    crate::cardmat::testing::check_wgsl(source, &format!("{input}{painting}"));
    let ink = super::pen::INK.to_linear();
    let ink = format!("{:.4}, {:.4}, {:.4}", ink.red, ink.green, ink.blue);
    assert!(source.contains(&ink), "{ink}");
}

/// "All 1" never stands beside nothing: a rank is an honour too.
#[test]
fn somebody_with_a_rank_and_no_medal_shows_the_rank() {
    let fonts = UiFonts::default();
    let mount = spread(1920.0, 1080.0);
    let pen = super::pen::Pen::on(&fonts, Lang::En, &mount);
    let mut facts = samples::own();
    facts.pins.clear();
    if let Some(profile) = &mut facts.person.profile {
        profile.awards.clear();
    }
    facts.person.awards = None;
    let shown = super::medals::ranks(&facts, &pen).count();
    assert!(shown > 0);
    assert_eq!(shown, super::medals::count(&facts));
}

/// Every stop a page draws has a name of its own in the order.
#[test]
fn no_page_has_more_stops_than_names() {
    use crate::shellkit::focus::Stop;
    for facts in all() {
        for (mount, folded) in [
            (spread(1920.0, 1080.0), false),
            (Mount::page((390.0, 844.0), Vec2::ZERO, 2.0), true),
            (Mount::page((844.0, 390.0), Vec2::ZERO, 2.0), true),
            (Mount::page((844.0, 390.0), Vec2::ZERO, 2.0), false),
        ] {
            let mut open = reading(facts.clone());
            open.places = opened(&facts, &mount, Lang::De, folded);
            for place in 0..open.places.len() {
                let mut world = World::new();
                let root = world.spawn_empty().id();
                let fonts = UiFonts::default();
                let mut pen = super::pen::Pen::on(&fonts, Lang::De, &mount);
                pen.folded = folded;
                let key = super::Page {
                    order: super::ORDER.name,
                    place,
                    version: 0,
                    on: open.places[place].on,
                };
                super::write::ink(&mut world.commands(), &pen, root, (&open, &mount), (key, 1));
                world.flush();
                let mut ids: Vec<&str> = world
                    .query::<&Stop>()
                    .iter(&world)
                    .map(|stop| stop.id)
                    .collect();
                ids.sort_unstable();
                let count = ids.len();
                ids.dedup();
                assert_eq!(ids.len(), count, "{:?}", open.places[place].chapter);
                assert!(ids.iter().all(|id| keys::STOPS.contains(id)));
            }
        }
    }
}

#[test]
fn without_an_answer_no_chapter_says_there_was_no_game() {
    let fonts = UiFonts::default();
    let mount = spread(1920.0, 1080.0);
    let pen = super::pen::Pen::on(&fonts, Lang::En, &mount);
    let mut facts = samples::newcomer();
    let chapters = [Chapter::Overview, Chapter::Ranked, Chapter::Awards];
    let says = |facts: &Facts, words: Phrase| {
        chapters.map(|at| {
            super::chapter(at, facts, None, &pen)
                .0
                .iter()
                .any(|group| group.says == Some(words))
        })
    };
    assert_eq!(
        says(&facts, Phrase::BookNoRanked),
        [true; 3],
        "a known fact"
    );
    facts.person.profile = None;
    facts.season = None;
    for (reading, failed) in [(true, false), (false, true)] {
        (facts.person.reading, facts.person.failed) = (reading, failed);
        assert_eq!(says(&facts, Phrase::BookNoRanked), [false; 3], "{failed}");
    }
}

/// Air is shared out between a column's groups and takes nothing off the
/// page: every line keeps its leaf, column, order and height, no group is
/// moved by more than its share, and the last row still ends on the page.
#[test]
fn groups_breathe_over_a_page_without_leaving_it() {
    use super::core::{Block, Flow, Side, flow};
    let block = |side, rows: &[f32]| Block {
        side,
        head: 36.0,
        rows: rows.to_vec(),
        gap: 14.0,
    };
    let blocks = [
        block(Side::Left, &[120.0]),
        block(Side::Left, &[60.0, 60.0]),
        block(Side::Left, &[80.0]),
        block(Side::Right, &[700.0]),
        block(Side::Right, &[40.0]),
    ];
    for high in [820.0_f32, 600.0, 2000.0] {
        let tight = flow(&blocks, Flow::Spread(high));
        let mut aired = tight.clone();
        super::leaves::breathe(&mut aired, Flow::Spread(high));
        for (before, after) in tight.iter().flatten().zip(aired.iter().flatten()) {
            assert_eq!(
                (before.block, before.row, before.column),
                (after.block, after.row, after.column)
            );
            assert!((before.h - after.h).abs() < f32::EPSILON);
            let down = after.y - before.y;
            #[allow(clippy::cast_precision_loss)] // five groups
            let most = super::leaves::AIR * blocks.len() as f32;
            assert!((0.0..=most).contains(&down), "{high}: moved by {down}");
            let foot = high.max(before.y + before.h);
            assert!(after.y + after.h <= foot + 0.01, "{high}: off the page");
        }
        // The first group of a column stays where it was written.
        for leaf in &aired {
            for column in 0..2 {
                let first = leaf.iter().find(|line| line.column == column);
                assert!(first.is_none_or(|line| line.y.abs() < 0.01), "{high}");
            }
        }
    }
    // A roomy page does get air: the second group stands lower than before.
    let tight = flow(&blocks, Flow::Spread(2000.0));
    let mut aired = tight.clone();
    super::leaves::breathe(&mut aired, Flow::Spread(2000.0));
    let second = |leaves: &[super::core::Leaf]| {
        leaves[0]
            .iter()
            .find(|line| line.block == 1)
            .map(|line| line.y)
    };
    assert!(second(&aired) > second(&tight));
}

/// A name is never cut in the middle of a letter: it has its line but for
/// the short tag, is written smaller where it is long, and where even that
/// is not enough it is one text that ends in its three dots. What an
/// artificial player is stands in a line of its own.
#[test]
fn a_long_name_is_fitted_or_ends_in_its_dots() {
    use super::overview;
    use bevy::ecs::world::CommandQueue;
    let fonts = UiFonts::default();
    let mounts = [
        spread(1920.0, 1080.0),
        spread(1366.0, 768.0),
        Mount::page((844.0, 390.0), Vec2::ZERO, 2.0),
    ];
    let names = [
        "Mistral-01",
        "Drachenmeister",
        "MoonlitWizard",
        "TheGreatWanderer",
        "Drachenmeister#0042",
        "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    ];
    for mount in &mounts {
        for name in names {
            let facts = super::samples::artificial(name);
            let pen = super::pen::Pen::on(&fonts, Lang::De, mount);
            let wide = mount.columns[0].width();
            let mut world = World::new();
            let row = world.spawn_empty().id();
            let mut queue = CommandQueue::default();
            let mut c = Commands::new(&mut queue, &world);
            for group in overview::groups(&facts, &pen).into_iter().take(1) {
                for line in group.rows {
                    (line.draw)(&mut c, &pen, row, wide);
                }
            }
            queue.apply(&mut world);
            let mut texts =
                world.query::<(&Text, &TextFont, Has<baylee_client_kit::elide::ElideText>)>();
            let said: Vec<(String, f32, bool)> = texts
                .iter(&world)
                .map(|(text, font, cut)| {
                    let size = match font.font_size {
                        bevy::text::FontSize::Px(size) => size,
                        _ => 0.0,
                    };
                    (text.0.clone(), size, cut)
                })
                .collect();
            let at = format!("{} wide, {name}", mount.window.0);
            // The label has its own line and shares none with the tag.
            assert!(
                said.iter()
                    .any(|(text, ..)| text == "Haus-KI \u{b7} Expert"),
                "{at}"
            );
            assert!(said.iter().any(|(text, ..)| text == "#0001"), "{at}");
            // Beside the portrait and before the tag.
            let free = wide - pen.px(176.0 + 18.0) - pen.breadth_of("#0001", 15.0) - pen.px(12.0);
            // The name is written as its first letter and the rest: whole,
            // or with its dots after as many letters as have room.
            let first: String = name.chars().take(1).collect();
            let (rest, size, _) = said
                .iter()
                .find(|(text, ..)| {
                    let begun = name.chars().skip(1).collect::<String>();
                    *text == begun
                        || text
                            .strip_suffix('\u{2026}')
                            .is_some_and(|kept| begun.starts_with(kept))
                })
                .unwrap_or_else(|| panic!("{at}: the name is not written: {said:?}"));
            assert!(said.iter().any(|(text, ..)| *text == first), "{at}");
            assert!(*size >= pen.size(24.0) - 0.01, "{at}: {size}");
            let shown = format!("{first}{rest}");
            assert!(
                shown == name || shown.ends_with('\u{2026}'),
                "{at}: {shown}"
            );
            let breadth = super::pen::breadth(&shown) * size;
            assert!(
                breadth <= 0.9 * free + 0.5,
                "{at}: {shown} is {breadth} in {free}"
            );
            // Cut only where it must be, and then nearly to the room's end.
            if shown != name {
                assert!(breadth >= 0.6 * free, "{at}: {shown} wastes its room");
            }
        }
    }
}
