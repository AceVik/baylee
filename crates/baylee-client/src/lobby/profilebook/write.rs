//! What of the book stands in the window: its leaves laid out, its root, its
//! furniture and the ink of the open pages.

#[allow(clippy::wildcard_imports)] // the book's own vocabulary
use super::*;

type Standing<'w, 's, T> = Query<'w, 's, (Entity, &'static T)>;

/// What the leaves were last laid out from: the facts' version, what is
/// pointed at, where the book lies and its language.
type Written = (u64, Pointed, Mount, Lang);

/// Lays the leaves out anew where the book changed; the same leaf stays open.
fn lay_out(
    reading: &mut ResMut<Reading>,
    hand: &Pen,
    mount: &Mount,
    written: &mut Option<Written>,
) {
    let as_it_is = |reading: &Reading| {
        let pointed = reading.pointed.clone();
        (reading.version, pointed, mount.clone(), reading.lang)
    };
    // Twice where the open leaf points at something else than before: the
    // leaves behind the list tell of what is pointed at.
    for _ in 0..2 {
        if written.as_ref() != Some(&as_it_is(reading)) {
            let reading = reading.bypass_change_detection();
            let facts = &reading.facts;
            let pointed = |chapter| reading.pointed.find(facts, chapter);
            let all = places(facts, &pointed, hand, mount);
            let here = match reading.place() {
                // What it told of is no longer there.
                Some(was) if was.about && pointed(was.chapter).is_none() => {
                    leaves::nearest(&all, (was.chapter, 0))
                }
                Some(was) => leaves::same(&all, was),
                None => leaves::nearest(&all, reading.start),
            };
            if reading.places != all {
                // The same leaf lies open, wherever it stands in the book now.
                if here != reading.turner.goal() || reading.places.is_empty() {
                    reading.turner.lay(here);
                }
                reading.places = all;
            }
            *written = Some(as_it_is(reading));
        }
        let on = reading.place().filter(|_| reading.on_a_list());
        let on = on.and_then(|place| Some((place.chapter, place.on?)));
        let Some((chapter, at)) = on else { break };
        if reading.pointed.find(&reading.facts, chapter) == Some(at) {
            break;
        }
        reading.bypass_change_detection().point_at(at);
    }
}

/// Builds what is missing and takes away what no longer stands.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn write(
    mut commands: Commands,
    mut reading: ResMut<Reading>,
    fonts: Res<UiFonts>,
    roots: Standing<Root>,
    furniture: Standing<Furniture>,
    pages: Standing<Page>,
    (staged, mut state): (Res<StagedFacts>, Option<ResMut<LobbyState>>),
    mut written: Local<Option<Written>>,
) {
    let c = &mut commands;
    let mut mean = |meant| {
        if let Some(state) = &mut state {
            // No reason to draw the lobby anew: it is read when something is
            // pressed.
            state.bypass_change_detection().meant = meant;
        }
    };
    let Some(mount) = reading.mount.clone() else {
        for (root, _) in &roots {
            c.entity(root).try_despawn();
        }
        *written = None;
        mean(None);
        return;
    };
    let league = pen::metal_of(&reading.facts);
    let metal = league.unwrap_or(pen::BRASS);
    let order = reading.order();
    let lang = reading.lang;
    let folded = mount.kind == Kind::Page && !reading.unfolded;
    let pen = || Pen {
        folded,
        ink: pen::league_ink(metal),
        bright: pen::league_ink_large(metal),
        metal,
        order,
        page: Cell::new(Side::Left),
        stops: [const { Cell::new(0) }; 3],
        ..Pen::on(&fonts, lang, &mount)
    };
    let hand = pen();
    let was = written.as_ref().map(|(version, ..)| *version);
    lay_out(&mut reading, &hand, &mount, &mut written);
    if was != Some(reading.version) {
        // Facts laid out by hand stand for nothing in the library.
        mean(staged.0.is_none().then(|| Meant::of(&reading.facts)));
    }
    turn_to_the_entry(&mut reading);
    let key = Root {
        mount: mount.clone(),
        lang: reading.lang,
        over: reading.over,
    };
    let root = roots.iter().find(|(_, old)| **old == key).map(|(at, _)| at);
    for (old, _) in roots.iter().filter(|(at, _)| Some(*at) != root) {
        c.entity(old).try_despawn();
    }
    let fresh = root.is_none();
    let root = root.unwrap_or_else(|| stand_up(c, key));
    let place = reading.place();
    let next = reading
        .places
        .get(reading.turner.goal() + 1)
        .filter(|_| mount.kind == Kind::Page)
        .map(|next| ahead(&reading.facts, place, next, lang));
    let want = Furniture {
        order,
        at_table: reading.over && state.as_ref().is_some_and(|s| s.connected),
        marks: reading.tabs(),
        chapter: reading.chapter(),
        foot: place.map_or((0, 1, None), |p| (p.leaf, p.leaves, next)),
        back: reading.facts.back.clone(),
        metal: league,
    };
    let same = furniture.iter().any(|(_, old)| *old == want);
    if fresh || !same {
        for (old, _) in furniture.iter().filter(|_| !fresh) {
            c.entity(old).try_despawn();
        }
        furnish(c, &hand, root, &mount, (want, reading.strip));
    }
    let wanted = open_pages(&reading, order);
    for (old, page) in pages.iter().filter(|_| !fresh) {
        if !wanted.contains(page) {
            c.entity(old).try_despawn();
        }
    }
    for (z, want) in (Z_PAGE..).zip(wanted) {
        if fresh || pages.iter().all(|(_, old)| *old != want) {
            ink(c, &pen(), root, (&reading, &mount), (want, z));
        }
    }
}

/// Turns to the leaf of the entry that was pressed.
fn turn_to_the_entry(reading: &mut Reading) {
    if !std::mem::take(&mut reading.about) {
        return;
    }
    let chapter = reading.chapter();
    let about = |p: &&Place| p.chapter == chapter && p.about;
    if let Some(leaf) = reading.places.iter().find(about).map(|p| p.leaf) {
        // Without motion only where nothing moves at all: `act` knew.
        let still = reading.still;
        reading.turn_to(chapter, leaf, still);
    }
}

/// The pages that are seen: the open one, or the one that moves over the one
/// that lies.
fn open_pages(reading: &Reading, order: &'static str) -> Vec<Page> {
    let look = reading.turner.look();
    let shown = match look.slide {
        Some((moves, lies, _)) => vec![lies, moves],
        None => vec![look.shows],
    };
    let page = |place: usize| Page {
        order,
        place,
        version: reading.version,
        on: reading.places.get(place).and_then(|place| place.on),
    };
    shown.into_iter().map(page).collect()
}

/// What the next leaf is, for the way there.
fn ahead(facts: &Facts, here: Option<&Place>, next: &Place, lang: Lang) -> Vec<String> {
    let said = |text: &str| vec![text.to_owned()];
    if here.is_none_or(|here| here.chapter != next.chapter) {
        return said(next.chapter.name().text(lang));
    }
    let deck = || facts.shelf.decks.get(next.on?);
    if next.about {
        if let Some(deck) = deck().filter(|_| next.heads.is_empty()) {
            return said(&deck.deck.name);
        }
    } else if listed(next.chapter, facts.whose) {
        return said(Phrase::RankedNextPage.text(lang));
    }
    if next.heads.is_empty() {
        return said(next.chapter.name().text(lang));
    }
    next.heads.clone()
}

/// The book's own tree, over the painting or over the page.
fn stand_up(c: &mut Commands, key: Root) -> Entity {
    let mount = key.mount.clone();
    let key_layer = if key.over { OVER_ALL } else { A_PAGE };
    let root = c.spawn((LobbyScreen, super::super::home::full(), key)).id();
    if mount.kind == Kind::Home {
        c.entity(root)
            .insert((super::super::home::OVER_THE_PAINTING, Pickable::IGNORE));
    } else {
        c.entity(root).insert((
            GlobalZIndex(key_layer),
            BackgroundColor(Color::srgb(0.051, 0.035, 0.027)),
            bevy::ui::FocusPolicy::Block,
        ));
    }
    paper::plate(c, root, &mount, mount.pixels());
    root
}

/// The bookmarks, the ribbon, the way out and a small page's foot.
fn furnish(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    mount: &Mount,
    (what, strip): (Furniture, f32),
) {
    // A layer counts among its siblings only, and the pages are the root's
    // children: so each of these is one as well.
    let mut layer = |z: i32| {
        c.spawn((
            ChildOf(root),
            super::super::home::full(),
            what.clone(),
            ZIndex(z),
            Pickable::IGNORE,
        ))
        .id()
    };
    let small = mount.kind == Kind::Page;
    let marks = layer(if small { Z_TOP } else { Z_TABS });
    let edge = layer(Z_EDGE);
    let ribbon = layer(Z_RIBBON);
    let top = layer(Z_TOP);
    paper::tabs(c, pen, marks, mount, (&what.marks, what.chapter), strip);
    paper::edge(c, edge, mount);
    paper::ribbon(c, ribbon, mount, what.metal, 0);
    if !what.at_table {
        paper::close(c, pen, top, mount, 0);
    }
    if small {
        paper::bar(c, pen, top, mount, (what.foot, what.back), 0);
    }
}

/// Writes one place.
pub(super) fn ink(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    (reading, mount): (&Reading, &Mount),
    (key, layer): (Page, i32),
) {
    let at = key.place;
    let Some(place) = reading.places.get(at) else {
        return;
    };
    let small = mount.kind == Kind::Page;
    let page = c
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(mount.rim.x0),
                top: px(mount.rim.y0),
                width: px(mount.window.0),
                height: px(mount.window.1),
                ..default()
            },
            UiTransform::IDENTITY,
            ZIndex(layer),
            Pickable::IGNORE,
            key,
        ))
        .id();
    if small {
        c.entity(page).insert(BoxShadow::new(
            Color::srgba(0.05, 0.02, 0.0, 0.55),
            px(4),
            px(0),
            px(0),
            px(14),
        ));
        paper::page(c, page, mount, mount.pixels());
    }
    let (groups, _) = chapter(place.chapter, &reading.facts, place.on, pen);
    for line in &place.lines {
        let column = &mount.columns[line.column];
        let (top, high) = (line.y * mount.s, line.h * mount.s);
        // All of the page's width: nothing lies on the paper but writing.
        let wide = column.width();
        let side = if line.column == 0 {
            Side::Left
        } else {
            Side::Right
        };
        pen.page.set(side);
        let row = c
            .spawn((
                ChildOf(page),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(column.x0),
                    top: px(column.y0 + top),
                    width: px(wide),
                    height: px(high),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let group = &groups[line.block];
        match line.row {
            None => pen.heading(c, row, group, wide),
            Some(at) => (group.rows[at].draw)(c, pen, row, wide),
        }
    }
    let list = reading
        .places
        .iter()
        .filter(|p| p.chapter == place.chapter && !p.about)
        .count();
    if !small && list > 1 && !place.about && listed(place.chapter, reading.facts.whose) {
        how_far(c, pen, page, &mount.columns[0], (place.leaf, list));
    }
    for (n, area) in mount.feet.iter().enumerate() {
        let side = if n == 0 { Side::Left } else { Side::Right };
        paper::foot(c, page, side, area, small);
    }
}

/// How far the list has been read, under it, and the ways to its other leaves.
fn how_far(c: &mut Commands, pen: &Pen, page: Entity, column: &Area, (leaf, of): (usize, usize)) {
    let high = pen.px(leaves::TURNS);
    let row = c
        .spawn((
            ChildOf(page),
            Node {
                position_type: PositionType::Absolute,
                left: px(column.x0),
                top: px(column.y1 - high),
                width: px(column.width()),
                height: px(high),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let side = high.max(pen.least(30.0, 24.0));
    let middle = column.width() * 0.5;
    let size = pen.size(17.0);
    let says = format!("{} / {}", leaf + 1, of);
    let half = pen.breadth_of(&says, 15.0) * 0.5;
    let top = (high - size * 1.25) * 0.5 / pen.s;
    pen.word(
        c,
        row,
        (pen::Hand::Sans, 15.0, pen::FADED),
        says,
        (pen::At::Left(middle - half), top),
    );
    let ways = [
        (
            leaf > 0,
            "\u{2039}",
            -1,
            "leaf-back",
            Phrase::RankedPrevPage,
        ),
        (
            leaf + 1 < of,
            "\u{203a}",
            1,
            "leaf-next",
            Phrase::RankedNextPage,
        ),
    ];
    for (_, sign, by, stop, says) in ways.into_iter().filter(|(there, ..)| *there) {
        let x = middle + f32::from(by) * (half + pen.px(14.0) + side * 0.5) - side * 0.5;
        let at = pen::boxed(c, row, (x, 0.0, side, high));
        pen.named(c, at, stop, Lead::Leaf(by), says.text(pen.lang));
        pen.word(
            c,
            at,
            (pen::Hand::Bold, 19.0, pen.ink),
            sign,
            (
                pen::At::Left((side - pen.breadth_of(sign, 19.0)) * 0.5),
                top - 1.0,
            ),
        );
    }
}
