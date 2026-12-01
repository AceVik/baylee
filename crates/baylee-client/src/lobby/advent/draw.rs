#[cfg(test)]
mod tests;

use super::{Action, Book, Screen, api, collection, seasonal};
use crate::{
    hud::UiFonts,
    shellkit::{
        Frame, InputClass, ShellMetrics,
        controls::{self, Kit, Live, Weight},
        focus::{Activated, Stop, TabOrder},
        px_fixed,
        surfaces::{self, SheetHeader, SheetWidth},
        tokens,
    },
    ui_button::Clicks,
};
use baylee_client_core::{Lang, Phrase};
use bevy::prelude::*;

pub(crate) const ORDER: TabOrder = TabOrder {
    name: "advent",
    stops: &[
        "close", "calendar", "gallery", "door", "play", "move", "hint", "reset", "submit", "claim",
        "item", "deck", "prev", "next", "retry",
    ],
    modal: true,
};
const MODAL_KEY: u64 = 0xAD7E_1224;

#[derive(Component)]
pub(super) struct Root;
#[derive(Component)]
pub(super) struct Body;
#[derive(Component)]
pub(super) struct Scroller;
#[derive(Component)]
pub(super) struct SheetSurface;
#[derive(Component)]
pub(super) struct NavStrip;
#[derive(Component)]
pub(super) struct Entry {
    parent: Entity,
    gallery: bool,
}
#[derive(Component)]
pub(super) struct EntryMark;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct LayoutBox {
    pub(super) sheet_width: Option<f32>,
    pub(super) mosaic_width: f32,
    pub(super) key: (u16, u16),
}

/// Computes responsive sheet & 3:2 calendar mosaic dimensions from actual viewport
/// and shell metrics so the calendar fits without vertical overflow/clipping or
/// wasted dead margins across 1280×720, 1440×900, 1920×1080 and scaled text sizes,
/// while puzzle, gallery, and item screens stay at a balanced reading width.
pub(super) fn layout_box(
    w: f32,
    h: f32,
    m: ShellMetrics,
    show_nav: bool,
    screen: Screen,
) -> LayoutBox {
    let phone = m.frame == Frame::Phone;
    let (insets_h, insets_v) = if phone {
        (0.0, 0.0)
    } else {
        (m.body * 2.0, m.header + m.gap + m.body)
    };
    let head_h = m.scaled(14.0) * 2.0 + m.scaled(34.0).max(m.head * 1.25) + 1.0;
    let nav_h = if show_nav { m.control + 1.0 } else { 0.0 };
    let content_pad = m.pad * 2.0;
    let border = 2.0;
    let safety = 10.0;
    let avail_h =
        (h - insets_v - head_h - nav_h - content_pad - border - safety).max(m.scaled(190.0));
    let max_sheet_w = (w - insets_h).max(m.scaled(300.0));
    let cap_w = match screen {
        Screen::Calendar => m.scaled(1120.0),
        Screen::Gallery => m.scaled(860.0),
        Screen::Door(_) | Screen::Item(_) | Screen::Closed => m.scaled(780.0),
    }
    .min(max_sheet_w);
    let avail_inner_w = (cap_w - content_pad - border).max(m.scaled(240.0));
    let mosaic_width = (avail_h * 1.5).min(avail_inner_w);
    let sheet_width = if phone {
        None
    } else if screen == Screen::Calendar {
        Some(
            (mosaic_width + content_pad + border)
                .max(m.scaled(680.0))
                .min(cap_w),
        )
    } else {
        Some(cap_w)
    };
    let quant = |v: f32| ((v / 4.0).round().max(0.0) as u16).saturating_mul(4);
    LayoutBox {
        sheet_width,
        mosaic_width,
        key: (sheet_width.map_or(0, quant), quant(mosaic_width)),
    }
}

pub(in crate::lobby) fn entry(commands: &mut Commands, parent: Entity, kit: Kit) {
    let e = seasonal::plaque(commands, kit);
    let holder = commands
        .spawn((
            Entry {
                parent: e,
                gallery: false,
            },
            Visibility::Hidden,
            Node {
                display: Display::None,
                width: percent(100),
                ..default()
            },
        ))
        .id();
    commands.entity(holder).add_child(e);
    commands.entity(parent).add_child(holder);
    let e = button(
        commands,
        kit,
        Phrase::AdventGallery.text(kit.lang()),
        Action::Gallery,
        "gallery",
        0,
    );
    commands
        .entity(e)
        .insert(Stop::new(super::super::orders::PLAY.name, "advent"));
    let holder = commands
        .spawn((
            Entry {
                parent: e,
                gallery: true,
            },
            Visibility::Hidden,
            Node {
                display: Display::None,
                width: percent(100),
                ..default()
            },
        ))
        .id();
    commands.entity(holder).add_child(e);
    commands.entity(parent).add_child(holder);
}
pub(super) fn entries(
    mut commands: Commands,
    book: Res<Book>,
    mut entry: Query<(
        Entity,
        &Entry,
        &mut Node,
        &mut Visibility,
        Option<&EntryMark>,
    )>,
) {
    for (holder, e, mut node, mut visibility, mark) in &mut entry {
        let show = book.owner.is_some()
            && if e.gallery {
                !book.released() && !book.inventory.is_empty()
            } else {
                book.released()
            };
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let visible = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != visible {
            *visibility = visible;
        }
        if show && !e.gallery && mark.is_none() {
            commands.entity(e.parent).insert(seasonal::ButtonGlow);
            commands.entity(holder).insert(EntryMark);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn actions(
    mut book: ResMut<Book>,
    mut clicks: Clicks<Action>,
    mut activated: MessageReader<Activated>,
    controls: Query<&Action>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    appearance: Option<Res<crate::lobby::deck_appearance::Page>>,
    mut equip: MessageWriter<crate::lobby::deck_appearance::EquipReward>,
    mut advent_cmds: MessageWriter<crate::advent_duel::AdventCommand>,
) {
    let b = book.bypass_change_detection();
    if appearance.is_some_and(|p| p.holds_keys()) {
        return;
    }
    if keys.as_ref().is_none_or(|k| !k.pressed(KeyCode::Escape)) {
        b.just_closed = false;
    }
    let starting = b.revision;
    let actions = clicks.read().into_iter().chain(
        activated
            .read()
            .filter(|press| press.by_key)
            .filter_map(|k| controls.get(k.entity).ok().copied()),
    );
    for action in actions {
        b.error = None;
        match action {
            Action::Open | Action::Calendar if b.released() => {
                b.screen = Screen::Calendar;
                b.load_hero();
            }
            Action::Open | Action::Calendar => continue,
            Action::Close => b.screen = Screen::Closed,
            Action::Gallery => {
                b.screen = Screen::Gallery;
                b.inventory_page = 0;
                b.request_inventory();
            }
            Action::Item(id) => {
                b.screen = Screen::Item(id);
                b.load_owned(id);
            }
            Action::Door(n) => b.open_door(n),
            Action::PlayDoor { door, .. } => {
                let already_claimed = b
                    .door(door)
                    .is_some_and(|d| d.state == api::DoorState::Claimed);
                let year = if b.year() > 0 { b.year() } else { 2026 };
                advent_cmds.write(crate::advent_duel::AdventCommand::Launch {
                    year,
                    door,
                    already_claimed,
                });
            }
            Action::Deck => {
                if let Screen::Item(item) = b.screen
                    && b.inventory.iter().any(|r| r.id == item)
                {
                    equip.write(crate::lobby::deck_appearance::EquipReward { item });
                }
            }
            Action::Prev => {
                let next = b.inventory_page.saturating_sub(1);
                if next == b.inventory_page {
                    continue;
                }
                b.inventory_page = next;
            }
            Action::Next => {
                let next = b.inventory_page.saturating_add(1).min(b.max_page());
                if next == b.inventory_page {
                    continue;
                }
                b.inventory_page = next;
            }
            Action::Retry => b.retry(),
            Action::Claim => super::puzzle::act(b, action),
        }
        b.touch();
    }
    if b.visible() && keys.is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        b.screen = Screen::Closed;
        b.just_closed = true;
        b.touch();
    }
    if b.revision != starting {
        book.set_changed();
    }
}

#[derive(Clone, Copy, PartialEq)]
struct ShellKey {
    lang: Lang,
    metrics: ShellMetrics,
    calendar: bool,
    seasonal_title: bool,
    show_nav: bool,
    layout: (u16, u16),
}

#[derive(Default)]
pub(super) struct Paint {
    shell: Option<ShellKey>,
    body: Option<(Screen, u64)>,
    screen: Option<Screen>,
    navigation: Option<(Entity, Option<bool>)>,
}
#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    mut commands: Commands,
    book: Res<Book>,
    lobby: Res<super::LobbyState>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    windows: Query<&Window>,
    input: Option<Res<InputClass>>,
    mut paint: Local<Paint>,
    roots: Query<Entity, With<Root>>,
    bodies: Query<Entity, With<Body>>,
    mut scrollers: Query<&mut ScrollPosition, With<Scroller>>,
) {
    let lang = lobby.lobby.lang();
    if !book.visible() {
        if paint.shell.take().is_some() {
            for root in &roots {
                commands.entity(root).try_despawn();
            }
            paint.body = None;
            paint.screen = None;
            paint.navigation = None;
        }
        return;
    }
    let (w, h) = windows
        .iter()
        .next()
        .map_or((1024., 720.), |w| (w.width(), w.height()));
    let metrics = super::super::header::kit_metrics(
        w,
        h,
        settings.as_deref().map_or_default(|s| s.text_size),
        input.as_deref().copied().unwrap_or_default(),
    );
    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        german: lang == Lang::De,
    };
    let cd = (book.screen, book.revision);
    let calendar = book.released();
    let seasonal_title = calendar
        && match book.screen {
            Screen::Item(id) => book.inventory.iter().any(|item| {
                item.id == id && matches!(item.source, api::collection::Source::Advent { .. })
            }),
            _ => true,
        };
    let show_nav = calendar || matches!(book.screen, Screen::Item(_));
    let layout = layout_box(w, h, metrics, show_nav, book.screen);
    let shell = ShellKey {
        lang,
        metrics,
        calendar,
        seasonal_title,
        show_nav,
        layout: layout.key,
    };
    if paint.shell == Some(shell) && paint.body == Some(cd) {
        return;
    }
    let body = if paint.shell == Some(shell)
        && let Some(e) = bodies.iter().next()
    {
        commands.entity(e).despawn_children();
        if paint.screen != Some(book.screen) {
            for mut scroll in &mut scrollers {
                scroll.x = 0.0;
                scroll.y = 0.0;
            }
        }
        e
    } else {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        let (body, navigation) = sheet(&mut commands, kit, seasonal_title, show_nav, layout);
        paint.navigation = Some((navigation, None));
        paint.shell = Some(shell);
        body
    };
    let in_gallery = matches!(book.screen, Screen::Item(_) | Screen::Gallery);
    if show_nav
        && let Some((navigation, selected)) = paint.navigation.as_mut()
        && *selected != Some(in_gallery)
    {
        commands.entity(*navigation).despawn_children();
        let tabs = section_tabs(&mut commands, kit, book.released(), in_gallery);
        commands.entity(*navigation).add_child(tabs);
        *selected = Some(in_gallery);
    }
    render_screen(&mut commands, body, kit, &book, layout.mosaic_width);
    paint.body = Some(cd);
    paint.screen = Some(book.screen);
}

fn render_screen(commands: &mut Commands, body: Entity, kit: Kit, book: &Book, mosaic_width: f32) {
    match book.screen {
        Screen::Calendar => super::seasonal::mosaic(commands, body, kit, book, mosaic_width),
        Screen::Door(n) => super::puzzle::draw(commands, body, kit, book, n),
        Screen::Gallery | Screen::Item(_) => gallery(commands, body, kit, book),
        Screen::Closed => {}
    }
    if book.error.is_some()
        || matches!(book.screen, Screen::Gallery) && book.inventory_error.is_some()
    {
        let lang = kit.lang();
        label(
            commands,
            body,
            kit,
            Phrase::AdventUnavailable.text(lang),
            tokens::INK,
        );
        let actions = action_row(commands, body, kit);
        tile_action(
            commands,
            actions,
            kit,
            Phrase::AdventRetry.text(lang),
            Action::Retry,
            "retry",
            0,
        );
    }
}

fn sheet(
    commands: &mut Commands,
    kit: Kit,
    released: bool,
    show_nav: bool,
    layout: LayoutBox,
) -> (Entity, Entity) {
    let lang = kit.lang();
    let body = commands
        .spawn((
            Body,
            Node {
                flex_direction: FlexDirection::Column,
                width: percent(100),
                row_gap: kit.m.px(10.),
                ..default()
            },
        ))
        .id();
    let navigation = commands
        .spawn((
            NavStrip,
            Node {
                display: if show_nav {
                    Display::Flex
                } else {
                    Display::None
                },
                width: percent(100),
                padding: UiRect::axes(px_fixed(kit.m.pad), px_fixed(0.0)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                border: UiRect::bottom(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.32)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    let sheet = surfaces::sheet_box_headed_listed(
        commands,
        kit,
        SheetWidth::Large,
        SheetHeader::new(
            if released {
                Phrase::AdventCalendar
            } else {
                Phrase::AdventGallery
            }
            .text(lang),
        )
        .icon_colored(crate::lobby::parts::STAR, tokens::GOLD)
        .close((Action::Close, Stop::new(ORDER.name, "close"))),
        &[body],
        &[],
        Scroller,
    );
    commands.entity(sheet).insert(SheetSurface);
    if let Some(width) = layout.sheet_width {
        commands
            .entity(sheet)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.width = px_fixed(width);
            });
    }
    commands.entity(sheet).insert_child(1, navigation);
    let root = surfaces::scrim(
        commands,
        kit,
        crate::social::window::G_PANEL + 86,
        (),
        sheet,
    );
    commands.entity(root).insert((
        Root,
        surfaces::ModalKey(MODAL_KEY),
        DespawnOnExit(crate::DuelPhase::Closed),
    ));
    (body, navigation)
}

fn section_tabs(commands: &mut Commands, kit: Kit, released: bool, in_gallery: bool) -> Entity {
    let lang = kit.lang();
    let tabs = [
        (Phrase::AdventDoors.text(lang), None),
        (Phrase::AdventGallery.text(lang), None),
    ];
    let start = usize::from(!released);
    let selected = usize::from(in_gallery).saturating_sub(start);
    let bar = controls::tabs(commands, kit, &tabs[start..], selected, move |index| {
        let (action, stop) = if index + start == 0 {
            (Action::Calendar, "calendar")
        } else {
            (Action::Gallery, "gallery")
        };
        (
            action,
            Stop::new(ORDER.name, stop),
            crate::shellkit::focus::Current(index == selected),
        )
    });
    // The surrounding NavStrip carries the full-width hairline divider.
    commands
        .entity(bar)
        .entry::<Node>()
        .and_modify(|mut node| node.border = UiRect::ZERO);
    bar
}

/// The glyph before an action's words: the kit's way to say at a glance
/// what a button does (a gift to open, a bulb for a hint, arrows to turn).
fn icon(action: Action) -> Option<char> {
    match action {
        Action::PlayDoor { replay: false, .. } => Some(crate::hud::glyph::PLAY),
        Action::PlayDoor { replay: true, .. } => Some('\u{f2ea}'),
        Action::Claim => Some('\u{f06b}'),
        Action::Deck => Some(crate::hud::glyph::LIBRARY),
        Action::Retry => Some(crate::hud::glyph::REFRESH),
        Action::Prev => Some(crate::hud::glyph::ARROW_LEFT),
        Action::Next => Some(crate::hud::glyph::ARROW_RIGHT),
        _ => None,
    }
}

pub(super) fn button(
    commands: &mut Commands,
    kit: Kit,
    words: &str,
    action: Action,
    stop: &'static str,
    index: u8,
) -> Entity {
    let weight = match action {
        Action::PlayDoor { replay: false, .. } | Action::Claim | Action::Deck => Weight::Gold,
        _ => Weight::Secondary,
    };
    let press = (action, Stop::item(ORDER.name, stop, index));
    match icon(action) {
        Some(glyph) => {
            controls::button_with_icon(commands, kit, glyph, words, weight, Live::Yes, None, press)
        }
        None => controls::button(commands, kit, words, weight, Live::Yes, None, press),
    }
}

/// A wrapping, content-sized row for standalone buttons so column containers
/// never stretch them to the full sheet width.
pub(super) fn action_row(commands: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let row = commands
        .spawn((
            Node {
                align_self: AlignSelf::FlexStart,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.),
                row_gap: kit.m.px(6.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(row);
    row
}

pub(super) fn label(commands: &mut Commands, parent: Entity, kit: Kit, text: &str, color: Color) {
    let e = commands
        .spawn((
            Text::new(text),
            crate::hud::tf(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            TextColor(color),
            Node {
                max_width: percent(100),
                ..default()
            },
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(e);
}

pub(super) fn tile_action(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    text: &str,
    action: Action,
    stop: &'static str,
    index: u8,
) {
    let e = button(commands, kit, text, action, stop, index);
    commands.entity(parent).add_child(e);
}

pub(super) fn gallery(commands: &mut Commands, parent: Entity, kit: Kit, book: &Book) {
    let lang = kit.lang();
    if let Screen::Item(id) = book.screen {
        item_view(commands, parent, kit, book, id);
        return;
    }
    if book.inventory.is_empty() {
        if book.inventory_loaded {
            // Nothing earned yet: the kit's empty state, under the star.
            let empty = crate::shellkit::states::empty(
                commands,
                kit,
                crate::lobby::parts::STAR,
                Phrase::AdventEmpty.text(lang),
                None,
            );
            commands.entity(parent).add_child(empty);
        } else {
            let rows = crate::shellkit::states::skeleton(commands, kit, 3);
            commands.entity(parent).add_child(rows);
        }
        return;
    }
    let page = book.inventory_page.min((book.inventory.len() - 1) / 6);
    let columns = if matches!(kit.m.frame, Frame::Phone | Frame::Compact) {
        2
    } else {
        3
    };
    // Six to a page in a true CSS-grid layout: equal columns flush edge-to-edge
    // without wrapping glitches or asymmetric right-hand slack.
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                grid_template_columns: vec![RepeatedGridTrack::flex(columns, 1.0)],
                column_gap: kit.m.px(10.),
                row_gap: kit.m.px(10.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(grid);
    for (i, item) in book.inventory.iter().skip(page * 6).take(6).enumerate() {
        let tile = item_tile(commands, kit, book, item);
        commands.entity(tile).insert((
            Action::Item(item.id),
            Stop::item(ORDER.name, "item", i as u8),
        ));
        commands.entity(grid).add_child(tile);
    }
    pages(
        commands,
        parent,
        kit,
        page,
        book.inventory.len().div_ceil(6),
    );
}

fn kind_phrase(kind: api::Kind) -> Phrase {
    match kind {
        api::Kind::Sleeve => Phrase::DeckAppearanceSleeve,
        api::Kind::Playmat => Phrase::DeckAppearanceMat,
    }
}

/// Sizes a cosmetic preview so wide playmats (2.5:1) and tall sleeves (5:7)
/// both preserve their exact aspect ratio inside a fixed frame without squishing.
fn preview_node(asset: api::AssetMeta, box_aspect: f32) -> Node {
    let ratio = f32::from(asset.width.max(1)) / f32::from(asset.height.max(1));
    if ratio > box_aspect {
        Node {
            width: percent(100),
            max_height: percent(100),
            aspect_ratio: Some(ratio),
            ..default()
        }
    } else {
        Node {
            height: percent(100),
            max_width: percent(100),
            aspect_ratio: Some(ratio),
            ..default()
        }
    }
}

fn item_title(commands: &mut Commands, parent: Entity, kit: Kit, title: &str, kind: api::Kind) {
    let header = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(10.),
                row_gap: kit.m.px(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = commands
        .spawn((
            Text::new(title),
            crate::hud::tf_bold(kit.fonts, surfaces::whole_pixels(kit.m.head)),
            TextColor(tokens::INK),
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    let tag = crate::lobby::parts::badge(
        commands,
        kit,
        kind_phrase(kind).text(kit.lang()),
        tokens::GOLD,
    );
    commands.entity(header).add_children(&[name, tag]);
    commands.entity(parent).add_child(header);
}

fn item_art_box(
    commands: &mut Commands,
    kit: Kit,
    reward: &api::collection::Item,
    image: Option<&Handle<Image>>,
    side_by_side: bool,
    ratio: f32,
) -> Entity {
    let art_box_aspect = if side_by_side {
        220.0 / 260.0
    } else if ratio >= 1.4 {
        2.5
    } else {
        1.2
    };
    let art = commands
        .spawn((
            Node {
                width: if side_by_side {
                    kit.m.px(220.)
                } else {
                    percent(100)
                },
                height: kit.m.px(if side_by_side {
                    260.
                } else if ratio >= 1.4 {
                    230.
                } else {
                    220.
                }),
                flex_shrink: 0.0,
                padding: UiRect::all(kit.m.px(12.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(image) = image {
        let e = commands
            .spawn((
                preview_node(reward.asset, art_box_aspect),
                crate::event_cosmetics::CosmeticPreview::new(
                    image.clone(),
                    reward.kind,
                    reward.asset.tier,
                ),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(art).add_child(e);
    } else {
        label(
            commands,
            art,
            kit,
            Phrase::AdventImageLoading.text(kit.lang()),
            tokens::MUTED,
        );
    }
    art
}

fn item_view(commands: &mut Commands, parent: Entity, kit: Kit, book: &Book, id: api::Id) {
    let lang = kit.lang();
    let Some(reward) = book.inventory.iter().find(|r| r.id == id) else {
        label(
            commands,
            parent,
            kit,
            Phrase::AdventLoading.text(lang),
            tokens::MUTED,
        );
        return;
    };
    let ratio = f32::from(reward.asset.width.max(1)) / f32::from(reward.asset.height.max(1));
    let side_by_side = ratio < 1.4 && kit.m.frame != Frame::Phone;
    let image = book.image(id);
    let art = item_art_box(commands, kit, reward, image, side_by_side, ratio);

    let add_details = |commands: &mut Commands, container: Entity| {
        item_title(
            commands,
            container,
            kit,
            collection::title(reward, lang),
            reward.kind,
        );
        if let Some(source) = collection::source_label(reward.source, lang) {
            label(commands, container, kit, &source, tokens::MUTED);
        }
    };
    let add_actions = |commands: &mut Commands, container: Entity| {
        let actions = action_row(commands, container, kit);
        tile_action(
            commands,
            actions,
            kit,
            Phrase::AdventApplyDeck.text(lang),
            Action::Deck,
            "deck",
            0,
        );
        if let api::collection::Source::Advent { door, .. } = reward.source
            && (1..=24).contains(&door)
        {
            tile_action(
                commands,
                actions,
                kit,
                Phrase::AdventPlayAgain.text(lang),
                Action::PlayDoor { door, replay: true },
                "play",
                door,
            );
        }
        if image.is_none() && book.image_error(id).is_some() {
            tile_action(
                commands,
                actions,
                kit,
                Phrase::AdventRetry.text(lang),
                Action::Retry,
                "retry",
                0,
            );
        }
    };

    if side_by_side {
        let split = commands
            .spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(20.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let info = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    align_items: AlignItems::FlexStart,
                    row_gap: kit.m.px(10.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        add_details(commands, info);
        add_actions(commands, info);
        commands.entity(split).add_children(&[art, info]);
        commands.entity(parent).add_child(split);
    } else {
        add_details(commands, parent);
        commands.entity(parent).add_child(art);
        add_actions(commands, parent);
    }
}

pub(super) fn pages(commands: &mut Commands, parent: Entity, kit: Kit, page: usize, count: usize) {
    if count <= 1 {
        return;
    }
    let group = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let left = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let center = commands
        .spawn((
            Node {
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let right = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if page > 0 {
        tile_action(
            commands,
            left,
            kit,
            Phrase::ChallengePrevious.text(kit.lang()),
            Action::Prev,
            "prev",
            0,
        );
    }
    let counter = commands
        .spawn((
            Text::new(format!("{} / {}", page + 1, count)),
            crate::hud::tf(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            TextColor(tokens::MUTED),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(center).add_child(counter);
    if page + 1 < count {
        tile_action(
            commands,
            right,
            kit,
            Phrase::ChallengeNext.text(kit.lang()),
            Action::Next,
            "next",
            0,
        );
    }
    commands.entity(group).add_children(&[left, center, right]);
    commands.entity(parent).add_child(group);
}

/// The glyph a kind of reward wears where its picture is not at hand: the
/// layered sleeve, the square mat.
fn kind_glyph(kind: api::Kind) -> char {
    match kind {
        api::Kind::Sleeve => crate::hud::glyph::LIBRARY,
        api::Kind::Playmat => '\u{f0c8}',
    }
}

fn tile_art(
    commands: &mut Commands,
    kit: Kit,
    book: &Book,
    item: &api::collection::Item,
) -> Entity {
    let art = commands
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(116.),
                padding: UiRect::all(kit.m.px(6.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(image) = book.image(item.id) {
        let picture = commands
            .spawn((
                preview_node(item.asset, 2.0),
                crate::event_cosmetics::CosmeticPreview::new(
                    image.clone(),
                    item.kind,
                    item.asset.tier,
                ),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(art).add_child(picture);
    } else {
        let mark = commands
            .spawn((
                Text::new(kind_glyph(item.kind).to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.h1),
                TextColor(tokens::GOLD.with_alpha(0.7)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(art).add_child(mark);
    }
    art
}

/// One owned reward as a tile of the collection: its picture (or its kind's
/// glyph on a plate of the same size, so the grid never moves when the
/// picture comes), its name, and its kind and source.
fn item_tile(
    commands: &mut Commands,
    kit: Kit,
    book: &Book,
    item: &api::collection::Item,
) -> Entity {
    let lang = kit.lang();
    let tile = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: kit.m.px(6.),
                padding: UiRect::all(kit.m.px(10.)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.45)),
            BorderColor::all(tokens::GOLD.with_alpha(0.35)),
            crate::ambience::Feel::tinting_to(tokens::CONTROL.with_alpha(0.45), tokens::HOVER),
            Pickable::default(),
        ))
        .id();
    let art = tile_art(commands, kit, book, item);
    let name = commands
        .spawn((
            Text::new(collection::title(item, lang)),
            crate::hud::tf_bold(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            TextColor(tokens::INK),
            TextLayout::justify(Justify::Center),
            Node {
                max_width: percent(100),
                ..default()
            },
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    let kind = crate::lobby::parts::badge(
        commands,
        kit,
        kind_phrase(item.kind).text(lang),
        tokens::GOLD,
    );
    commands.entity(tile).add_children(&[art, name, kind]);
    if let Some(source) = collection::source_label(item.source, lang) {
        let from = commands
            .spawn((
                Text::new(source),
                crate::hud::tf(kit.fonts, surfaces::whole_pixels(kit.m.small)),
                TextColor(tokens::MUTED),
                TextLayout::justify(Justify::Center),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                bevy::ui::LayoutConfig {
                    use_rounding: false,
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(tile).add_child(from);
    }
    tile
}
