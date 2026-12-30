//! The dialog's tree, built: the head over the rail of piles, the row of
//! controls, the list, what is chosen and the answers.

use super::chips::{self, spawn_chips};
use super::chosen::{spawn_chosen, spawn_inline};
use super::controls::{spawn_builder, spawn_controls, spawn_syntax_help};
use super::few::{Few, LIST_AIR, frame_of, measure_of};
use super::footer::spawn_footer;
use super::groups::spawn_groups;
use super::head::{Asked, spawn_head};
use super::rail::spawn_rail;
#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;
use baylee_client_core::Interaction;
use baylee_client_core::browser::frame::{Beside, Dock, Frame};
use baylee_client_core::browser::{Group, Heading, Line};
use baylee_client_core::cardquery::{ListShelf, PoolFacts};

/// How the dialog stands, and what is open in it.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub place: Placement,
    /// The edge of the band it stands against.
    pub dock: Option<Dock>,
    pub maximised: bool,
    pub mode: ViewMode,
    /// How a few cards are laid out.
    pub few: Option<Few>,
    pub syntax_open: bool,
    /// The band's own top and bottom.
    pub edges: (f32, f32),
    /// How far the list and the rail are scrolled.
    pub scroll: ([f32; 2], f32),
    /// The seconds left to answer in.
    pub clock: Option<u32>,
}

/// Everything the dialog is drawn from.
#[derive(Clone, Copy)]
pub(super) struct Drawing<'a> {
    pub lang: Lang,
    pub browser: &'a Browser,
    pub view: &'a PlayerView,
    pub interaction: Option<&'a Interaction>,
    pub asked: &'a Asked,
    pub statics: &'a GameStatic,
    pub assets: &'a AssetServer,
    pub fonts: &'a UiFonts,
    pub faces: &'a FaceCtx<'a>,
    /// The picture of the pile that is shown, and where to look in it.
    pub picture: Option<&'a (Handle<Image>, f32)>,
    /// Which rows' cards this seat is offered, and by whom.
    pub lit: &'a [(ObjectId, crate::Reach)],
    /// What the player saw of the piles when they last looked.
    pub seen: Option<&'a PilesSeen>,
    /// What happened in the game.
    pub log: &'a baylee_client_core::gamelog::LogBook,
    pub facts: Option<&'a PoolFacts>,
    pub lists: Option<&'a ListShelf>,
    pub keys: &'a SaidKeys,
    /// What the account offers of the assistant.
    pub help: &'a crate::zonehelp::Offered,
    /// Why it cannot be asked just now.
    pub help_held: Option<Phrase>,
    /// Whether advice may be given at this table.
    pub advice: bool,
    /// The seat's own list, where the client knows it.
    pub deck: &'a [baylee_core::ids::CardIndex],
    pub look: Look,
}

impl<'a> Drawing<'a> {
    /// The question this dialog answers, which is not every question there
    /// might be: a graveyard opened by hand while the engine asks about the
    /// battlefield holds none of the answer (`Browser::answers_here`).
    pub fn answering(&self) -> Option<&'a Interaction> {
        self.interaction
            .filter(|_| self.browser.answers_here(self.interaction))
    }

    /// A short offer: the head, its few rows and the answers.
    pub fn compact(&self) -> bool {
        self.browser.compact_targets(self.view, self.interaction)
    }

    /// The bands it is cut into.
    pub fn frame(&self) -> Frame {
        frame_of(
            self.look.place.width,
            self.look.dock,
            self.compact(),
            (self.answering().is_some(), self.browser.has_aside()),
        )
    }

    /// The width a row or the tiles of the list share.
    fn measure(&self) -> f32 {
        measure_of(self.frame())
    }
}

/// A dialog over the table: a dark panel and not parchment, for the reason
/// the module's own documentation gives.
pub(super) fn spawn_tray(
    commands: &mut Commands,
    d: &Drawing<'_>,
    textures: &mut CardTextures,
    mut cards: Option<&mut UiCards<'_>>,
    trigger_sheet: Option<(
        &baylee_client_core::triggerorder::sheet::Sheet,
        triggers::Stand,
    )>,
) -> Entity {
    // The catalog reaching the panel's own decisions, which is the half
    // `Browser` cannot do for itself: it links neither the card registry nor
    // the gateway's text.
    let shown = |object: &baylee_view::PublicObject| {
        Some(crate::face::name_in(object, d.view, d.faces.texts, d.lang))
    };
    let hand_name = |card: &baylee_view::HandObject| {
        let text = d.faces.texts.face(card.card.index, card.card.face);
        Some(baylee_client_core::card_face::shown_name(&card.name, text.as_ref()).to_string())
    };
    let hidden_name = |card: &baylee_view::HiddenCard| {
        let text = d.faces.texts.face(card.card?.index, card.card?.face);
        Some(baylee_client_core::card_face::shown_name(&card.name, text.as_ref()).to_string())
    };
    let castable = |card: ObjectId| d.lit.iter().any(|(it, _)| *it == card);
    let fresh =
        |zone: BrowseZone, card: ObjectId| d.seen.is_some_and(|seen| seen.0.is_new(zone, card));
    let names = Names {
        shown: &shown,
        hand: &hand_name,
        hidden: &hidden_name,
        facts: d.facts,
        lists: d.lists,
        registry: Some(crate::cardart::registry()),
        castable: &castable,
        fresh: &fresh,
    };
    let mut rows = d.browser.rows(d.view, d.interaction, names);
    name_the_hand(&mut rows, d, &hand_name);
    let answering = d.answering();
    // The order of triggers is a surface of its own.
    if let Some((sheet, stand)) = trigger_sheet
        && let Some(arrangement) = answering.and_then(Interaction::arrangement)
    {
        touch(textures, &rows, false);
        return triggers::spawn_sheet(
            commands,
            triggers::Drawn {
                lang: d.lang,
                sheet,
                arrangement,
                rows: &rows,
                grid: GridCtx {
                    measure: d.look.place.width,
                    ..d.grid(None, &marks::NO_ARRIVALS)
                },
                faces: d.faces,
                decision: answering.and_then(Interaction::decision_id),
            },
            stand,
            textures,
            d.assets,
            &mut cards,
        );
    }
    let taken = answering
        .filter(|it| !it.is_ordering())
        .map_or_default(|it| d.browser.taken(d.view, it, names));
    let compared = d.browser.compared_rows(d.view, d.interaction, names);
    let large = d.browser.compares() || d.look.few.is_some_and(|few| few.large.is_some());
    touch(textures, rows.iter().chain(&taken).chain(&compared), large);

    let (frame, panel) = spawn_panel(commands, d);
    if let Some(picture) = d.picture {
        let high = super::few::head_of_it() + super::few::controls_of_it();
        let picture =
            looks::spawn_backdrop(commands, picture.clone(), d.look.place.width - 2.0, high);
        commands.entity(panel).add_child(picture);
    }
    let head = spawn_head(commands, d);
    let mut stores = Stores {
        textures,
        cards: &mut cards,
    };
    let column = spawn_column(commands, d, rows, compared, names, &mut stores);
    let body = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if !d.compact() {
        let rail = spawn_rail(commands, d, d.frame().rail);
        commands.entity(body).add_child(rail);
    }
    commands.entity(body).add_child(column);
    if let Some(aside) = spawn_aside(commands, d, names) {
        // Beside the list, or over it.
        let over = d.frame().beside == Beside::Over;
        commands
            .entity(if over { column } else { body })
            .add_child(aside);
    }
    commands.entity(panel).add_children(&[head, body]);
    spawn_answers(commands, d, &taken, (panel, body, column), &mut stores);
    if let Some(over) = spawn_builder(commands, d, names.surface()) {
        commands.entity(frame).add_children(&over);
    }
    frame
}

/// The statistics or the assistant, whichever is open.
fn spawn_aside(commands: &mut Commands, d: &Drawing<'_>, names: Names<'_>) -> Option<Entity> {
    if d.compact() {
        return None;
    }
    if d.browser.figures().is_some() {
        return Some(super::figures::spawn_figures(commands, d, names));
    }
    let door = d.browser.helper()?;
    Some(super::helper::spawn_helper(commands, d, door))
}

/// What the answer is given with, under the list or, on a phone, beside it:
/// what is chosen, the count and the buttons.
fn spawn_answers(
    commands: &mut Commands,
    d: &Drawing<'_>,
    taken: &[BrowseRow],
    (panel, body, column): (Entity, Entity, Entity),
    stores: &mut Stores<'_, '_, '_>,
) {
    let answering = d.answering();
    if FINGER.get().phone
        && let Some(it) = answering.filter(|it| it.bounds().is_some())
    {
        let thumb = super::thumb::spawn_thumb_column(commands, d, it, taken, stores);
        commands.entity(body).add_child(thumb);
    } else {
        let counts =
            answering.filter(|it| it.bounds().is_some() && !it.is_ordering() && !d.compact());
        let shelf = d.look.dock == Some(Dock::Bottom);
        if let Some(it) = counts.filter(|_| !shelf) {
            let band = spawn_chosen(commands, d, it, taken, stores);
            commands.entity(column).add_child(band);
        }
        let middle = counts
            .filter(|_| shelf && !d.keys.none_asked)
            .map(|it| spawn_inline(commands, d, it, taken, stores));
        if let Some(foot) = spawn_footer(commands, d, answering, middle) {
            commands.entity(column).add_child(foot);
        }
        if !d.compact() && !FINGER.get().phone && d.look.dock.is_none() {
            let corner = spawn_corner(commands, d.fonts, answering.is_some());
            commands.entity(panel).add_child(corner);
        }
    }
}

impl<'a> Drawing<'a> {
    /// What the rows are drawn with.
    fn grid(&self, often: Option<&'a str>, came: &'a marks::Arrivals) -> GridCtx<'a> {
        let asked = self.answering();
        GridCtx {
            lang: self.lang,
            browser: self.browser,
            interaction: self.interaction,
            view: self.view,
            statics: self.statics,
            fonts: self.fonts,
            assets: self.assets,
            faces: self.faces,
            measure: self.measure(),
            side: air(TRAY_SIDE),
            asked: asked.is_some(),
            several: asked
                .and_then(Interaction::bounds)
                .is_some_and(|(_, most)| most > 1),
            large: self.look.few.and_then(|few| few.large),
            often,
            lit: self.lit,
            came,
        }
    }
}

/// Cards of this seat's own hand in an arrangement are no pile, but are named
/// in the same words.
fn name_the_hand(
    rows: &mut [BrowseRow],
    d: &Drawing<'_>,
    name: &dyn Fn(&baylee_view::HandObject) -> Option<String>,
) {
    for row in rows.iter_mut().filter(|row| row.zone == BrowseZone::Hand) {
        if let Some(card) =
            baylee_client_core::decision::known_cards(d.view).find(|h| h.id == row.id)
            && let Some(name) = name(card)
        {
            row.name = name;
        }
    }
}

/// Tells the texture cache which pictures are being looked at. The dialog's
/// cards are on no table, so nobody else would, and the rows being read would
/// be the first a fetch throws away.
fn touch<'r>(
    textures: &mut CardTextures,
    rows: impl IntoIterator<Item = &'r BrowseRow>,
    large: bool,
) {
    let mut seen: Vec<ImageKey> = rows.into_iter().filter_map(|row| row.art).collect();
    if large {
        // The small picture stands under the large one until that is there.
        let normal = seen.iter().map(|key| ImageKey {
            size: ArtSize::Normal,
            ..*key
        });
        seen.extend(normal.collect::<Vec<_>>());
    }
    textures.touch_visible(crate::textures::Surface::Sheet, &seen);
}

/// The band the dialog is placed in and the dialog's own ground.
///
/// The band is the window between its top edge and the hand, painting nothing
/// and answering no click: the space a remembered place means the same in on
/// two screens. Its layer is one of `overlay::sync_overlay`'s order.
fn spawn_panel(commands: &mut Commands, d: &Drawing<'_>) -> (Entity, Entity) {
    let (top, bottom) = d.look.edges;
    let place = d.look.place;
    let panel = commands
        .spawn((
            TrayPanel,
            Node {
                position_type: PositionType::Absolute,
                left: px(place.left),
                top: px(place.top),
                width: px(place.width),
                height: px(place.height),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(1)),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(TRAY_RADIUS)),
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            palette::elevation_sheet(),
        ))
        .id();
    let frame = commands
        .spawn((
            TrayBand,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(top),
                bottom: px(bottom),
                ..default()
            },
            ZIndex(Z_SHEET),
            Pickable::IGNORE,
        ))
        .add_child(panel)
        .id();
    (frame, panel)
}

/// The controls over the list, beside the rail.
fn spawn_column(
    commands: &mut Commands,
    d: &Drawing<'_>,
    rows: Vec<BrowseRow>,
    compared: Vec<BrowseRow>,
    names: Names<'_>,
    stores: &mut Stores<'_, '_, '_>,
) -> Entity {
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                min_height: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if !d.compact() {
        let chips = d.browser.chips(
            d.view,
            d.interaction,
            names,
            chips::few_at_once(d.frame().list),
        );
        let chips = (!chips.drawn.is_empty()).then(|| spawn_chips(commands, d, &chips));
        let beside = chips::stand_beside(d);
        let offered =
            d.browser
                .offers_compare(d.view, d.interaction, rows.iter().map(|row| row.id));
        let controls = spawn_controls(commands, d, chips.filter(|_| beside), offered);
        commands.entity(column).add_child(controls);
        if let Some(chips) = chips.filter(|_| !beside) {
            commands.entity(column).add_child(chips);
        }
        if d.look.syntax_open && d.browser.builder().is_none() {
            let help = spawn_syntax_help(commands, d.fonts, d.lang, names.surface());
            commands.entity(column).add_child(help);
        }
    }
    if d.browser.gathers() {
        let strip = compare::strip(commands, d, &compared);
        commands.entity(column).add_child(strip);
    }
    let mut order = TrayOrder {
        listed: rows.iter().map(|row| row.id).collect(),
        ..default()
    };
    let list = if d.browser.compares() {
        spawn_list(commands, d, compared, names, stores, None, &mut order)
    } else if let Some(piles) = few::columns(d.browser, d.view, d.frame()) {
        let (left, right) = rows.into_iter().partition(|row| row.zone == piles[0]);
        let pair = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_height: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (index, pile) in [left, right].into_iter().enumerate() {
            if index == 1 {
                order.right = Some(order.cards.len());
            }
            let list = spawn_list(
                commands,
                d,
                pile,
                names,
                stores,
                Some((index, piles[index])),
                &mut order,
            );
            commands.entity(pair).add_child(list);
        }
        pair
    } else {
        spawn_list(commands, d, rows, names, stores, None, &mut order)
    };
    commands.insert_resource(order);
    commands.entity(column).add_child(list);
    column
}

/// The list and its scrollbar.
///
/// The list scrolls and not the panel: what stands round it has to stay while
/// a hundred cards go past. `min_height` of nothing beside the growth is
/// load-bearing: an item's own least height is that of its content, and a
/// library would push the answers out of the panel.
fn spawn_list(
    commands: &mut Commands,
    d: &Drawing<'_>,
    rows: Vec<BrowseRow>,
    names: Names<'_>,
    stores: &mut Stores<'_, '_, '_>,
    side: Option<(usize, BrowseZone)>,
    walk: &mut TrayOrder,
) -> Entity {
    let index = side.map_or(0, |(index, _)| index);
    let list = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_width: px(0),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                padding: UiRect::vertical(px(if d.compact() { 0.0 } else { LIST_AIR / 2.0 })),
                ..default()
            },
            super::super::Scrolls,
            TrayScroll(index),
            ScrollPosition(Vec2::new(0.0, d.look.scroll.0[index])),
        ))
        .id();
    if rows.is_empty() {
        let empty = spawn_empty(commands, d, names);
        commands.entity(list).add_child(empty);
    }
    let often = rows
        .iter()
        .any(|row| row.often.is_some())
        .then(|| baylee_client_core::searched::searcher(d.view, d.interaction?.pending()))
        .flatten()
        .and_then(|card| crate::searched::name(card, Some(d.faces.texts)));
    let came = d.log.arrivals();
    let mut grid = d.grid(often.as_deref(), &came);
    if side.is_some() {
        grid.measure = few::half_measure(d.frame());
    }
    let mode = if d.compact() {
        ViewMode::Detailed
    } else {
        d.look.mode
    };
    let across = match grid.large {
        _ if mode != ViewMode::Grid => 1,
        Some(large) => large.across,
        None => tiles::tiles_across(grid.measure).0,
    };
    walk.across = across;
    if d.browser.compares() {
        walk.across = rows.len();
        walk.cards.extend(rows.iter().map(|row| row.id));
        compare::draw(commands, list, rows, &grid, stores);
    } else if let Some(arrangement) = d.answering().and_then(Interaction::arrangement) {
        // An arrangement is drawn pile by pile, whatever the view: the piles
        // are the answer, and a list that ran them together would number
        // every card twice.
        let lines: Vec<Line> = rows.into_iter().map(Line::of).collect();
        let tray = d.look.few.and_then(|few| few.tray);
        arrange::spawn_piles(
            commands,
            list,
            arrangement,
            &lines,
            (mode, tray),
            &grid,
            stores,
        );
        walk.cards.extend(lines.iter().map(|line| line.row.id));
    } else {
        let mut groups = d.browser.grouped(rows, d.view, d.interaction);
        if d.compact() {
            // A short offer is what can be chosen, and nothing beside it.
            groups.retain(|group| group.heading != Some(Heading::Others));
            for group in &mut groups {
                group.heading = group
                    .heading
                    .filter(|heading| matches!(heading, Heading::Pile(_)));
            }
        }
        spawn_groups(commands, list, &groups, mode, &grid, stores);
        let lines = groups.iter().flat_map(|group: &Group| &group.lines);
        walk.cards.extend(lines.map(|line| line.row.id));
    }
    pane_with_bar(commands, d, list, side, &grid)
}

fn pane_with_bar(
    commands: &mut Commands,
    d: &Drawing<'_>,
    list: Entity,
    side: Option<(usize, BrowseZone)>,
    grid: &GridCtx<'_>,
) -> Entity {
    let bar = spawn_bar(commands, d, list);
    let pane = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                min_width: px(0),
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[list, bar])
        .id();
    let Some((index, zone)) = side else {
        return pane;
    };
    let heading = groups::pile_heading(commands, zone, grid);
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                min_height: px(0),
                overflow: Overflow::clip(),
                border: UiRect::left(px(if index == 1 { 1.0 } else { 0.0 })),
                ..default()
            },
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .add_children(&[heading, pane])
        .id()
}

/// The list's scrollbar, there while it has something to scroll.
fn spawn_bar(commands: &mut Commands, d: &Drawing<'_>, list: Entity) -> Entity {
    let bar = crate::hud::ledge::log::scrollbar(
        commands,
        list,
        // In no colour that means chosen.
        (
            palette::DIALOG_LINE.with_alpha(0.5),
            palette::DIALOG_SOFT.with_alpha(0.6),
        ),
        crate::hud::ledge::log::at_rest,
    );
    // Clear of the resize corner, where that lies under it.
    let foot = if d.answering().is_some() || d.compact() || FINGER.get().phone {
        4.0
    } else {
        26.0
    };
    commands
        .entity(bar)
        .insert((
            crate::hud::ledge::log::OnDemandScrollbar(list),
            Visibility::Hidden,
        ))
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.margin = UiRect::new(px(2), px(4), px(4), px(foot));
        });
    bar
}

/// Why the list is empty: the pile is, or what was typed asks for something
/// no card here can say.
fn spawn_empty(commands: &mut Commands, d: &Drawing<'_>, names: Names<'_>) -> Entity {
    let lacking = baylee_client_core::cardsearch::lacking(
        &baylee_client_core::cardquery::parse(d.browser.filter()),
        names.surface(),
    );
    let words = lacking.unwrap_or(Phrase::BrowseEmpty).text(d.lang);
    let words = dialog_text(commands, d.fonts, words, 11.5, palette::DIALOG_SOFT);
    commands
        .spawn((
            Node {
                padding: UiRect::axes(px(air(TRAY_SIDE)), px(TRAY_ROW_PAD * 2.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(words)
        .id()
}

/// The corner that stretches the dialog. It only stretches: the way out to
/// the whole table is a button in the head.
fn spawn_corner(commands: &mut Commands, fonts: &UiFonts, over_the_foot: bool) -> Entity {
    let side = if over_the_foot { 14.0 } else { 22.0 };
    commands
        .spawn((
            TrayResize,
            UiButton,
            Node {
                position_type: PositionType::Absolute,
                right: px(1),
                bottom: px(1),
                width: px(side),
                height: px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::rising_to(Color::NONE, palette::DIALOG_LIT),
            children![(
                Text::new(glyph::RESIZE.to_string()),
                icon_tf(fonts, if over_the_foot { 8.0 } else { 10.0 }),
                TextColor(palette::DIALOG_SOFT),
                Pickable::IGNORE,
            )],
        ))
        .id()
}
