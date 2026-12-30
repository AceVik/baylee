//! The dialog's tree, built: the head over the rail of piles, the row of
//! controls, the list, what is chosen and the answers.

use super::chosen::{Stores, spawn_chosen, spawn_inline};
use super::controls::{spawn_builder, spawn_controls, spawn_syntax_help};
use super::footer::spawn_footer;
use super::head::{Asked, spawn_head};
use super::rail::spawn_rail;
use super::rows::spawn_rows;
#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;
use baylee_client_core::Interaction;
use baylee_client_core::browser::frame::{Dock, Frame, Rail};
use baylee_client_core::cardquery::{ListShelf, PoolFacts};

/// How the dialog stands, and what is open in it.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub place: Placement,
    /// The edge of the band it stands against.
    pub dock: Option<Dock>,
    pub maximised: bool,
    pub mode: ViewMode,
    pub syntax_open: bool,
    /// The band's own top and bottom.
    pub edges: (f32, f32),
    /// How far the list and the rail are scrolled.
    pub scroll: (f32, f32),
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
    /// Which rows' cards this seat is offered, and by whom.
    pub lit: &'a [(ObjectId, crate::Reach)],
    pub facts: Option<&'a PoolFacts>,
    pub lists: Option<&'a ListShelf>,
    pub keys: &'a SaidKeys,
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
        let mut frame = Frame::of(self.look.place.width, self.look.dock);
        if self.compact() {
            frame.list += frame.rail.width();
        } else if FINGER.get().phone {
            frame.list = self.look.place.width
                - Rail::Marks.width()
                - self.answering().map_or(0.0, |_| super::thumb::THUMB);
            frame.rail = Rail::Marks;
        }
        frame
    }

    /// The width a row or the tiles of the list share.
    fn measure(&self) -> f32 {
        self.frame().list - 2.0 * air(TRAY_SIDE) - BAR
    }
}

/// The list's scrollbar and the air round it.
const BAR: f32 = 12.0;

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
    let names = Names {
        shown: &shown,
        hand: &hand_name,
        hidden: &hidden_name,
        facts: d.facts,
        lists: d.lists,
        registry: Some(crate::cardart::registry()),
    };
    let mut rows = d.browser.rows(d.view, d.interaction, names);
    name_the_hand(&mut rows, d, &hand_name);
    let answering = d.answering();
    // The order of triggers is a surface of its own.
    if let Some((sheet, stand)) = trigger_sheet
        && let Some(arrangement) = answering.and_then(Interaction::arrangement)
    {
        touch(textures, &rows);
        return triggers::spawn_sheet(
            commands,
            triggers::Drawn {
                lang: d.lang,
                sheet,
                arrangement,
                rows: &rows,
                grid: GridCtx {
                    measure: d.look.place.width,
                    ..d.grid(None)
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
        .map(|it| d.browser.taken(d.view, it, names))
        .unwrap_or_default();
    touch(textures, rows.iter().chain(&taken));

    let (frame, panel) = spawn_panel(commands, d);
    let head = spawn_head(commands, d);
    let column = spawn_column(commands, d, &rows, names, textures, &mut cards);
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
    commands.entity(panel).add_children(&[head, body]);
    let mut stores = Stores {
        textures,
        cards: &mut cards,
    };
    if FINGER.get().phone
        && let Some(it) = answering.filter(|it| it.bounds().is_some())
    {
        let thumb = super::thumb::spawn_thumb_column(commands, d, it, &taken, &mut stores);
        commands.entity(body).add_child(thumb);
    } else {
        let counts =
            answering.filter(|it| it.bounds().is_some() && !it.is_ordering() && !d.compact());
        let shelf = d.look.dock == Some(Dock::Bottom);
        if let Some(it) = counts.filter(|_| !shelf) {
            let band = spawn_chosen(commands, d, it, &taken, &mut stores);
            commands.entity(column).add_child(band);
        }
        let middle = counts
            .filter(|_| shelf && !d.keys.none_asked)
            .map(|it| spawn_inline(commands, d, it, &taken, &mut stores));
        if let Some(foot) = spawn_footer(commands, d, answering, middle) {
            commands.entity(column).add_child(foot);
        }
        if !d.compact() && !FINGER.get().phone && d.look.dock.is_none() {
            let corner = spawn_corner(commands, d.fonts, answering.is_some());
            commands.entity(panel).add_child(corner);
        }
    }
    if let Some(over) = spawn_builder(commands, d, names.surface()) {
        commands.entity(frame).add_children(&over);
    }
    frame
}

impl<'a> Drawing<'a> {
    /// What the rows are drawn with.
    fn grid(&self, often: Option<&'a str>) -> GridCtx<'a> {
        GridCtx {
            browser: self.browser,
            interaction: self.interaction,
            view: self.view,
            statics: self.statics,
            fonts: self.fonts,
            measure: self.measure(),
            headed: false,
            often,
            lit: self.lit,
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
fn touch<'r>(textures: &mut CardTextures, rows: impl IntoIterator<Item = &'r BrowseRow>) {
    let seen: Vec<baylee_client_core::images::ImageKey> =
        rows.into_iter().filter_map(|row| row.art).collect();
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
    rows: &[BrowseRow],
    names: Names<'_>,
    textures: &mut CardTextures,
    cards: &mut Option<&mut UiCards<'_>>,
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
        let controls = spawn_controls(commands, d);
        commands.entity(column).add_child(controls);
        if d.look.syntax_open && d.browser.builder().is_none() {
            let help = spawn_syntax_help(commands, d.fonts, d.lang, names.surface());
            commands.entity(column).add_child(help);
        }
    }
    let list = spawn_list(commands, d, rows, names, textures, cards);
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
    rows: &[BrowseRow],
    names: Names<'_>,
    textures: &mut CardTextures,
    cards: &mut Option<&mut UiCards<'_>>,
) -> Entity {
    let list = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_width: px(0),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            super::super::Scrolls,
            TrayScroll,
            ScrollPosition(Vec2::new(0.0, d.look.scroll.0)),
        ))
        .id();
    if rows.is_empty() {
        let empty = spawn_empty(commands, d, names);
        commands.entity(list).add_child(empty);
    }
    commands.insert_resource(TrayOrder {
        cards: rows.iter().map(|row| row.id).collect(),
        across: if d.look.mode == ViewMode::Grid && !d.compact() {
            tiles::tiles_across(d.measure()).0
        } else {
            1
        },
    });
    let often = rows
        .iter()
        .any(|row| row.often.is_some())
        .then(|| baylee_client_core::searched::searcher(d.view, d.interaction?.pending()))
        .flatten()
        .and_then(|card| crate::searched::name(card, Some(d.faces.texts)))
        .map(|name| Phrase::OftenSearchedWith.fill(d.lang, &[&name]));
    let grid = d.grid(often.as_deref());
    let mode = if d.compact() {
        ViewMode::Detailed
    } else {
        d.look.mode
    };
    if let Some(arrangement) = d.answering().and_then(Interaction::arrangement) {
        // An arrangement is drawn pile by pile, whatever the view: the piles
        // are the answer, and a list that ran them together would number
        // every card twice.
        arrange::spawn_piles(
            commands,
            list,
            d.lang,
            arrangement,
            rows,
            mode,
            grid,
            d.faces,
            textures,
            d.assets,
            cards,
        );
    } else {
        // Headed runs only where more than one pile is shown: one alone is
        // named in the head.
        let piles: std::collections::BTreeSet<_> = rows.iter().map(|row| row.zone).collect();
        let grid = GridCtx {
            headed: piles.len() > 1,
            ..grid
        };
        spawn_rows(
            commands, list, d.lang, rows, mode, grid, d.faces, textures, d.assets, cards,
        );
    }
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
    commands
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
        .add_children(&[list, bar])
        .id()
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
