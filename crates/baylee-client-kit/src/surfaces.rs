//! The shell's surfaces (the shell design, §2.4): panels, mist plates,
//! sheets, popovers, menus, drawers, toasts, rows and tiles.
//!
//! All of them are one glass (`glass`, owner 26.11.2026): panels, sheets and
//! dialogs in its reading density, menus and popovers all but opaque, so no
//! line shows through another (§2.2).

use super::controls::{Kit, label};
use super::glass::{self, Density};
use super::metrics::px_fixed;
use super::role::Role;
use super::tokens::{self, RADIUS_CONTROL, RADIUS_PANEL, RADIUS_PILL};
pub use crate::elevation::elevation_control_at;
use crate::fonts::{icon_tf, tf, tf_bold};
use bevy::prelude::*;
use bevy::ui::{UiTransform, Val2};

/// A panel on the painting, in the client's glass.
pub fn panel(commands: &mut Commands, kit: Kit, width: Val) -> Entity {
    commands
        .spawn((
            Role::Panel,
            Node {
                width,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(kit.m.pad)),
                row_gap: px_fixed(kit.m.gap),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PANEL)),
                ..default()
            },
            glass::pane_of(kit.look(), Density::Reading),
        ))
        .id()
}

/// A mist plate under a line that would otherwise stand on the painting;
/// the line on it is `INK`, never muted (§2.2).
pub fn mist(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    let plate = commands
        .spawn((
            Role::Mist,
            Node {
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(4.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().mist),
            elevation_control(),
        ))
        .id();
    let words = label(commands, kit, text, kit.m.small, kit.look().ink);
    commands.entity(plate).add_child(words);
    plate
}

/// A heading inside a panel.
pub fn heading(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf(kit.fonts, kit.m.head),
            TextColor(kit.look().ink),
            Pickable::IGNORE,
        ))
        .id()
}

/// A paragraph: wraps, muted or not.
pub fn prose(commands: &mut Commands, kit: Kit, text: &str, muted: bool) -> Entity {
    let size = if muted { kit.m.small } else { kit.m.text };
    commands
        .spawn((
            Text::new(text),
            tf(kit.fonts, whole_pixels(size)),
            TextColor(if muted {
                kit.look().muted
            } else {
                kit.look().ink
            }),
            // Laid out in the box it was measured for: rounded to whole
            // pixels, a box measured to hold a line exactly lost a fraction
            // of a pixel and the line broke into two, over the next row.
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A nominal size whose drawn size (`× UI_SCALE`) is a whole pixel.
///
/// Bevy measures a text for layout at the size it is given and draws it at
/// that size rounded to a whole pixel: at a text step's fractional sizes a
/// paragraph measured into four lines was drawn into five, and its last line
/// lay over the next row (German Privacy at XL, the `fit` check, 09.10.2026).
/// Rounded here, the two agree.
#[must_use]
pub fn whole_pixels(size: f32) -> f32 {
    (size * crate::fonts::UI_SCALE).round() / crate::fonts::UI_SCALE
}

/// How wide a sheet is (§2.4): 560, 720 or 960 × factor; a phone's is the
/// whole screen between the side insets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SheetWidth {
    /// 560: a form of a few fields.
    Small,
    /// 720: the terms, a longer form.
    Medium,
    /// 960: history, a list with a detail beside it.
    Large,
}

/// Header specification for a modal sheet or dialog: title (`tf_bold`),
/// optional leading Font Awesome badge or custom entity, optional subtitle
/// and metadata line, and optional top-right close `×` button.
pub struct SheetHeader<'a, C = ()> {
    title: &'a str,
    lead: Option<Entity>,
    icon: Option<(char, Option<Color>)>,
    subtitle: Option<(&'a str, Option<Color>)>,
    meta: Option<&'a str>,
    beside: Option<Entity>,
    trailing: Option<Entity>,
    close: Option<C>,
}

impl<'a> SheetHeader<'a, ()> {
    /// Creates a plain header with `title`.
    #[must_use]
    pub const fn new(title: &'a str) -> Self {
        Self {
            title,
            lead: None,
            icon: None,
            subtitle: None,
            meta: None,
            beside: None,
            trailing: None,
            close: None,
        }
    }
}

impl<'a, C> SheetHeader<'a, C> {
    /// Prepends a caller-built leading entity (such as a portrait vignette).
    #[must_use]
    pub const fn lead(mut self, entity: Entity) -> Self {
        self.lead = Some(entity);
        self
    }

    /// Prepends a Font Awesome icon badge tinted with the kit's accent.
    #[must_use]
    pub const fn icon(mut self, glyph: char) -> Self {
        self.icon = Some((glyph, None));
        self
    }

    /// Prepends a Font Awesome icon badge with a custom accent `color`.
    #[must_use]
    pub const fn icon_colored(mut self, glyph: char, color: Color) -> Self {
        self.icon = Some((glyph, Some(color)));
        self
    }

    /// Adds a muted subtitle line beneath the title.
    #[must_use]
    pub const fn subtitle(mut self, text: &'a str) -> Self {
        self.subtitle = Some((text, None));
        self
    }

    /// Adds a subtitle line beneath the title with custom `color`.
    #[must_use]
    pub const fn subtitle_colored(mut self, text: &'a str, color: Color) -> Self {
        self.subtitle = Some((text, Some(color)));
        self
    }

    /// Adds a secondary muted metadata line beneath the subtitle.
    #[must_use]
    pub const fn meta(mut self, text: &'a str) -> Self {
        self.meta = Some(text);
        self
    }

    /// Stands a caller-built entity beside the title on its line (a
    /// badge beside a name); the title keeps its room and it gives way.
    #[must_use]
    pub const fn beside(mut self, entity: Entity) -> Self {
        self.beside = Some(entity);
        self
    }

    /// Stands `node`, already spawned, at the head's right end, before the
    /// close `×`: a quiet action on the whole sheet.
    #[must_use]
    pub const fn trailing(mut self, node: Entity) -> Self {
        self.trailing = Some(node);
        self
    }

    /// Attaches a top-right close `×` button carrying `action`.
    #[must_use]
    pub fn close<N: Bundle>(self, action: N) -> SheetHeader<'a, N> {
        SheetHeader {
            title: self.title,
            lead: self.lead,
            icon: self.icon,
            subtitle: self.subtitle,
            meta: self.meta,
            beside: self.beside,
            trailing: self.trailing,
            close: Some(action),
        }
    }
}

/// A compact `×` close button for sheet and dialog headers, wrapped in
/// [`super::controls::hit`]. A touch layout with larger targets also gets
/// a larger visible close button without moving its neighbours.
///
/// Uses a stationary optical [`crate::feel::ClickPulse`] (`lift: 0.0`, no
/// scale or position shift on hover or click).
pub fn sheet_close_button(commands: &mut Commands, kit: Kit, action: impl Bundle) -> Entity {
    let (side, glyph_size) = if kit.m.touch() {
        (px_fixed(kit.m.hit - 8.), kit.m.text.max(kit.m.hit * 0.32))
    } else {
        (kit.m.px(30.), kit.m.small)
    };
    let rest_bg = Color::srgba(1.0, 1.0, 1.0, 0.04);
    let hot_bg = kit.look().close_hot;
    let pulse = kit.look().pulse[3];
    let rest_rim = kit.look().border.with_alpha(0.65);
    let face = commands
        .spawn((
            Role::Button,
            Node {
                width: side,
                height: side,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(rest_bg),
            BorderColor::all(rest_rim),
            BoxShadow::default(),
            UiTransform::default(),
            crate::feel::Feel::tinting_to(rest_bg, hot_bg),
            crate::feel::FeelBorder {
                rest: rest_rim,
                hot: kit.look().accent.with_alpha(0.72),
                press: kit.look().accent,
            },
            crate::feel::ClickPulse::subtle(pulse[0], pulse[1], pulse[2]),
            Pickable::IGNORE,
        ))
        .id();
    let glyph = commands
        .spawn((
            Text::new("\u{f00d}"),
            icon_tf(kit.fonts, glyph_size),
            TextColor(kit.look().ink.with_alpha(0.86)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(glyph);
    let wrapper = super::controls::hit(commands, kit, face, action);
    commands
        .entity(wrapper)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.margin = UiRect::vertical(px_fixed(-3.0));
        });
    wrapper
}

/// The footer of a sheet drawn by [`sheet_box_with_footer`].
pub struct SheetFooter<'a> {
    entities: &'a [Entity],
    retained: bool,
    compact: bool,
}

impl<'a> SheetFooter<'a> {
    /// The usual padded footer, built from `entities`.
    #[must_use]
    pub fn regular(entities: &'a [Entity]) -> Self {
        Self {
            entities,
            retained: false,
            compact: false,
        }
    }

    /// A footer with compact padding and gaps for compact controls.
    #[must_use]
    pub fn compact(entities: &'a [Entity]) -> Self {
        Self {
            compact: true,
            ..Self::regular(entities)
        }
    }

    /// No footer: the caller keeps the one it had and attaches it with
    /// [`super::retain::Kept::attach`] once the box stands under its scrim.
    /// Attached here, before the box has its parent, the footer went
    /// undrawn on every rebuild's frame (`Kept::attach` says why).
    #[must_use]
    pub fn retained(mut self) -> Self {
        self.retained = true;
        self
    }
}

/// A sheet's box: a head, a body that scrolls, and a footer that stays —
/// sticky above the gesture and keyboard insets on a phone, so the primary
/// is visible without scrolling (C3-9). Opaque. [`sheet`] stands it over a
/// scrim; the gallery shows the box alone.
pub fn sheet_box(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    title: &str,
    body: &[Entity],
    footer: &[Entity],
) -> Entity {
    sheet_box_with(commands, kit, width, title, body, footer, ())
}

/// A [`sheet_box`] whose scrolling body also carries `marker`: a screen
/// that keeps the body's scroll across its rebuilds marks it, and sets its
/// `ScrollPosition`, here (the report sheet).
pub fn sheet_box_with(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    title: &str,
    body: &[Entity],
    footer: &[Entity],
    marker: impl Bundle,
) -> Entity {
    sheet_box_with_footer(
        commands,
        kit,
        width,
        SheetHeader::new(title),
        body,
        SheetFooter::regular(footer),
        marker,
        (),
    )
}

/// A [`sheet_box_with`] whose body, a list that may run past the sheet,
/// has a scrollbar beside it, shown while it does: where the client's other
/// bars stand. `marker` should make the body a lobby `Scrollable`, or the
/// wheel moves nothing (Play's deck picker had neither, report 30.10.2026).
pub fn sheet_box_listed(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    title: &str,
    body: &[Entity],
    footer: &[Entity],
    marker: impl Bundle,
) -> Entity {
    sheet_box_parts(
        commands,
        kit,
        width,
        SheetHeader::new(title),
        body,
        SheetFooter::regular(footer),
        (marker, ()),
        Stand::Fitted,
    )
}

/// A [`sheet_box_with`] with a compact and optionally retained footer.
#[allow(clippy::too_many_arguments)] // the sheet's three bands and their markers
pub fn sheet_box_with_footer(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    header: SheetHeader<'_>,
    body: &[Entity],
    footer: SheetFooter,
    marker: impl Bundle,
    footer_marker: impl Bundle,
) -> Entity {
    sheet_box_parts(
        commands,
        kit,
        width,
        header,
        body,
        footer,
        (marker, footer_marker),
        Stand::Fitted,
    )
}

/// A modal sheet box with a rich [`SheetHeader`] (icon badge, subtitle, or
/// top-right close `×` button) and optional body marker.
pub fn sheet_box_headed<C: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    header: SheetHeader<'_, C>,
    body: &[Entity],
    footer: &[Entity],
    marker: impl Bundle,
) -> Entity {
    sheet_box_parts(
        commands,
        kit,
        width,
        header,
        body,
        SheetFooter::regular(footer),
        (marker, ()),
        Stand::Fitted,
    )
}

/// A [`sheet_box_headed`] whose scrolling body stands beside an on-demand
/// scrollbar.
pub fn sheet_box_headed_listed<C: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    header: SheetHeader<'_, C>,
    body: &[Entity],
    footer: &[Entity],
    marker: impl Bundle,
) -> Entity {
    sheet_box_parts(
        commands,
        kit,
        width,
        header,
        body,
        SheetFooter::regular(footer),
        (marker, ()),
        Stand::Fitted,
    )
}

/// A sheet that stands as tall as its window lets it, up to `most` (in the
/// kit's units), and whose body is at least as tall as its viewport: a child
/// of the body that grows takes what the others leave, so one list inside it
/// has all the room there is and the body itself scrolls only where even the
/// least of everything does not fit. The sheet keeps that height whatever
/// its body holds, so nothing in it moves when a row comes or goes.
#[allow(clippy::too_many_arguments)] // a sheet's three bands, its marker and its height
pub fn sheet_box_filled<C: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    header: SheetHeader<'_, C>,
    body: &[Entity],
    footer: &[Entity],
    marker: impl Bundle,
    most: f32,
) -> Entity {
    sheet_box_parts(
        commands,
        kit,
        width,
        header,
        body,
        SheetFooter::regular(footer),
        (marker, ()),
        Stand::Filled(most),
    )
}

/// A retained list whose header and footer keep their position as asynchronous
/// rows arrive. The scrolling band keeps its gutter even when the rows fit.
pub fn sheet_box_fixed<C: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    header: SheetHeader<'_, C>,
    body: &[Entity],
    footer: &[Entity],
) -> Entity {
    sheet_box_parts(
        commands,
        kit,
        width,
        header,
        body,
        SheetFooter::regular(footer),
        ((), ()),
        Stand::Fixed,
    )
}

fn spawn_sheet_badge(commands: &mut Commands, kit: Kit, glyph: char, accent: Color) -> Entity {
    use bevy::ui::{ColorStop, InterpolationColorSpace, LinearGradient};
    let top_lit = crate::feel::blend(kit.look().badge[0], accent, 0.28);
    let mid_core = crate::feel::blend(kit.look().badge[1], accent, 0.16);
    let deep_base = crate::feel::blend(kit.look().badge[2], accent, 0.10);
    let badge = commands
        .spawn((
            Node {
                width: kit.m.px(34.0),
                height: kit.m.px(34.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BackgroundGradient::from(
                LinearGradient::to_bottom(vec![
                    ColorStop::percent(top_lit, 0.0),
                    ColorStop::percent(mid_core, 52.0),
                    ColorStop::percent(deep_base, 100.0),
                ])
                .in_color_space(InterpolationColorSpace::Srgba),
            ),
            BorderColor {
                top: crate::feel::lighter(accent, 0.25).with_alpha(0.68),
                right: accent.with_alpha(0.46),
                bottom: accent.with_alpha(0.36),
                left: accent.with_alpha(0.46),
            },
            BoxShadow(vec![ShadowStyle {
                color: accent.with_alpha(0.28),
                x_offset: px_fixed(0.0),
                y_offset: px_fixed(0.0),
                spread_radius: px_fixed(0.5),
                blur_radius: px_fixed(12.0),
            }]),
            Pickable::IGNORE,
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.small * 1.06),
            TextColor(crate::feel::lighter(accent, 0.14)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(badge).add_child(mark);
    badge
}

/// Standardized modal dialog header band: optional leading portrait or icon
/// badge, bold title with optional subtitle/meta lines, bottom rule, and
/// top-right `×` close button.
pub fn dialog_header<C: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    header: SheetHeader<'_, C>,
) -> Entity {
    spawn_sheet_head(commands, kit, header)
}

fn spawn_sheet_head<C: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    header: SheetHeader<'_, C>,
) -> Entity {
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(px_fixed(kit.m.pad), kit.m.px(14.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px_fixed(kit.m.gap),
                flex_shrink: 0.0,
                border: UiRect::bottom(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(kit.look().border),
            Pickable::IGNORE,
        ))
        .id();
    let lead = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.0),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(custom_lead) = header.lead {
        commands.entity(lead).add_child(custom_lead);
    } else if let Some((glyph, accent)) = header.icon {
        let badge = spawn_sheet_badge(commands, kit, glyph, accent.unwrap_or(kit.look().accent));
        commands.entity(lead).add_child(badge);
    }
    let titles = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(2.0),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = commands
        .spawn((
            Text::new(header.title),
            tf_bold(kit.fonts, kit.m.head),
            TextColor(kit.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    let title = header
        .beside
        .map_or(title, |beside| title_beside(commands, kit, title, beside));
    commands.entity(titles).add_child(title);
    for (sub, ink) in header
        .subtitle
        .map(|(text, ink)| (text, ink.unwrap_or(kit.look().muted)))
        .into_iter()
        .chain(header.meta.map(|m| (m, kit.look().muted)))
    {
        let sub_node = commands
            .spawn((
                Text::new(sub),
                tf(kit.fonts, whole_pixels(kit.m.small)),
                TextColor(ink),
                bevy::ui::LayoutConfig {
                    use_rounding: false,
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(titles).add_child(sub_node);
    }
    commands.entity(lead).add_child(titles);
    commands.entity(head).add_child(lead);
    if let Some(node) = header.trailing {
        commands.entity(head).add_child(node);
    }
    if let Some(close_action) = header.close {
        let close = sheet_close_button(commands, kit, close_action);
        commands.entity(head).add_child(close);
    }
    head
}

/// A header's title with `beside` on its line ([`SheetHeader::beside`]):
/// the title keeps its room and what stands beside it gives way.
fn title_beside(commands: &mut Commands, kit: Kit, title: Entity, beside: Entity) -> Entity {
    commands.entity(title).insert((
        TextLayout::no_wrap(),
        Node {
            flex_shrink: 0.0,
            ..default()
        },
    ));
    let line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(line).add_children(&[title, beside]);
    line
}

/// Marker placed on the scrolling body of every [`sheet_box`] surface so mouse
/// wheel and pointer drag scroll the dialog body automatically.
#[derive(Component, Clone, Copy, Default, PartialEq, Eq, Debug)]
#[require(crate::scroll::WheelScrolls)]
pub struct SheetScroller;

/// A lobby page's column: the whole width up to `max_width`, centred under
/// the header whatever its parent's direction (by `align_self` in a column,
/// by its margins in a row such as a scroll band's), and growing into the
/// height it is given. Callers add their padding, gaps and overflow with
/// `..page_column(max)`. The friends list takes its room from such a column
/// and gives it back, margins included (`social::drawer::Squeezed`).
#[must_use]
pub fn page_column(max_width: Val) -> Node {
    Node {
        width: Val::Percent(100.0),
        max_width,
        align_self: AlignSelf::Center,
        margin: UiRect::horizontal(Val::Auto),
        flex_grow: 1.0,
        min_height: px_fixed(0.0),
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

/// Outer padding carried from a [`sheet_box`] or [`dialog`] surface to
/// [`sheet`] so every modal shares one viewport inset without requiring every
/// `surfaces::sheet` caller to pass `kit` a second time.
#[derive(Component, Clone, Copy, Debug)]
struct SheetInsets(UiRect);

/// Shared outer margin for desktop modal scrims ([`sheet`] and [`scrim`]):
/// clears the top header bar (`kit.m.header`) with breathing room above and
/// keeps a matching margin on the sides and bottom. Phones fill the viewport.
#[must_use]
pub fn modal_insets(kit: Kit) -> UiRect {
    if kit.m.frame == super::Frame::Phone {
        UiRect::ZERO
    } else {
        UiRect {
            left: px_fixed(kit.m.body),
            right: px_fixed(kit.m.body),
            top: px_fixed(kit.m.header + kit.m.gap),
            bottom: px_fixed(kit.m.body),
        }
    }
}

/// Default desktop modal insets used immediately by [`sheet`] before a
/// surface's own [`SheetInsets`] (if any) overrides them.
const DEFAULT_MODAL_INSETS: UiRect = UiRect {
    left: px_fixed(20.0),
    right: px_fixed(20.0),
    top: px_fixed(68.0),
    bottom: px_fixed(20.0),
};

/// Spawns a full-width dialog action row that distributes its buttons
/// symmetrically across the available width, wrapping cleanly on narrow frames.
pub fn dialog_button_row(commands: &mut Commands, kit: Kit, entities: &[Entity]) -> Entity {
    let row = commands
        .spawn((
            ModalFoot,
            Node {
                width: Val::Percent(100.0),
                column_gap: px_fixed(kit.m.gap),
                row_gap: px_fixed(kit.m.gap),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Stretch,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(entities);
    stretch_footer_items(commands, kit, entities);
    row
}

/// Lets a sheet footer's buttons share its width.
pub fn stretch_footer_items(commands: &mut Commands, kit: Kit, entities: &[Entity]) {
    if entities.is_empty() {
        return;
    }
    let items = entities.to_vec();
    commands.queue(move |world: &mut World| {
        let button_count = items
            .iter()
            .filter(|&&e| {
                world.get::<Text>(e).is_none()
                    && (matches!(world.get::<Role>(e), Some(Role::Hit | Role::Button))
                        || world.get::<bevy::ui_widgets::Button>(e).is_some())
            })
            .count();
        let floor = kit.m.px(if button_count >= 4 { 88.0 } else { 104.0 });
        for entity in items {
            if world.get_entity(entity).is_err() {
                continue;
            }
            if world.get::<Text>(entity).is_some() {
                if let Some(mut node) = world.get_mut::<Node>(entity) {
                    node.width = Val::Percent(100.0);
                    node.flex_shrink = 0.0;
                }
                continue;
            }
            let role = world.get::<Role>(entity).copied();
            let is_button = matches!(role, Some(Role::Hit | Role::Button))
                || world.get::<bevy::ui_widgets::Button>(entity).is_some();
            if is_button {
                if let Some(mut node) = world.get_mut::<Node>(entity) {
                    node.flex_grow = 1.0;
                    node.flex_shrink = 1.0;
                    node.flex_basis = px_fixed(0.0);
                    node.justify_content = JustifyContent::Center;
                    if node.min_width == Val::Auto
                        || matches!(node.min_width, Val::Px(w) if w < 60.0)
                    {
                        node.min_width = floor;
                    }
                }
                if role == Some(Role::Hit) {
                    let faces: Vec<Entity> = world.get::<Children>(entity).map_or_default(|c| {
                        c.iter()
                            .filter(|&child| world.get::<Role>(child) == Some(&Role::Button))
                            .collect()
                    });
                    for face in faces {
                        if let Some(mut face_node) = world.get_mut::<Node>(face) {
                            face_node.flex_grow = 1.0;
                            face_node.width = Val::Percent(100.0);
                            face_node.justify_content = JustifyContent::Center;
                        }
                    }
                }
            } else if let Some(mut node) = world.get_mut::<Node>(entity) {
                node.width = Val::Percent(100.0);
                node.flex_grow = 1.0;
            }
        }
    });
}

/// How tall a sheet stands.
#[derive(Clone, Copy, PartialEq)]
enum Stand {
    /// As tall as what it holds, up to the room its window leaves.
    Fitted,
    /// As tall as the room its window leaves, whatever it holds, its
    /// scrollbar's gutter kept.
    Fixed,
    /// As tall as that room up to this many of the kit's units, the body's
    /// content at least as tall as its viewport ([`sheet_box_filled`]).
    Filled(f32),
}

/// How dense the glass of a sheet or a dialog is. In a window narrower than a
/// desktop's the lobby is a page of panels, and its words lie dimmed under
/// whatever is opened over it: they shone through the reading glass.
const fn over_a_page(kit: Kit) -> Density {
    use super::Frame;
    match kit.m.frame {
        Frame::Wide | Frame::Vast => Density::Reading,
        Frame::Phone | Frame::Compact | Frame::Narrow => Density::Solid,
    }
}

/// The sheet's three bands: head, body (with its on-demand scrollbar) and foot.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
// the three sheet bands and both footer paths
fn sheet_box_parts<C: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    width: SheetWidth,
    header: SheetHeader<'_, C>,
    body: &[Entity],
    footer: SheetFooter,
    (marker, footer_marker): (impl Bundle, impl Bundle),
    stand: Stand,
) -> Entity {
    let phone = kit.m.frame == super::Frame::Phone;
    let wide = match width {
        SheetWidth::Small => 560.0,
        SheetWidth::Medium => 720.0,
        SheetWidth::Large => 960.0,
    };
    let surface = commands
        .spawn((
            Role::Opaque,
            Pickable::default(),
            SheetInsets(modal_insets(kit)),
            Node {
                width: if phone {
                    Val::Percent(100.0)
                } else {
                    kit.m.px(wide)
                },
                max_width: Val::Percent(100.0),
                height: if stand == Stand::Fitted {
                    Val::Auto
                } else {
                    percent(100)
                },
                max_height: match stand {
                    // The room is the scrim's, and a height of all of it
                    // is never more than it: the most only stops a large
                    // window's sheet from growing with the window.
                    Stand::Filled(most) if !phone => kit.m.px(most),
                    _ => Val::Percent(100.0),
                },
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(if phone { 0.0 } else { RADIUS_PANEL })),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            glass::ground_of(kit.look(), over_a_page(kit)),
            glass::rim_of(kit.look()),
        ))
        .id();
    if !phone {
        commands.entity(surface).insert(sheet_shadow());
    }
    let head = spawn_sheet_head(commands, kit, header);
    let scroller = commands
        .spawn((
            SheetScroller,
            Role::Scroll,
            Pickable::default(),
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                min_height: px_fixed(0.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .insert(marker)
        .id();
    // Put padding and row-gap on an inner content column rather than directly
    // on the `Overflow::scroll_y()` node so auto-sized sheets (e.g. Tower
    // starter deck previews) measure `content_size.y == size.y` when all rows
    // fit and never show a spurious scrollbar for bottom padding.
    let content = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                // Filled: never shorter than the viewport, so what grows in
                // it reaches the footer.
                min_height: if matches!(stand, Stand::Filled(_)) {
                    Val::Percent(100.0)
                } else {
                    Val::Auto
                },
                // Filled: the body scrolls by this column's own height and
                // by nothing that reaches under it. A line that may shrink
                // (`min_width: 0`) is measured at its narrowest for the
                // overflow it reports (bevy_ui 0.20 `resolve_axis`), and
                // that never-drawn height under a last line would scroll a
                // body whose content ends exactly at its viewport.
                overflow: if matches!(stand, Stand::Filled(_)) {
                    Overflow::clip_y()
                } else {
                    Overflow::DEFAULT
                },
                padding: UiRect::all(px_fixed(kit.m.pad)),
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(content).add_children(body);
    commands.entity(scroller).add_child(content);
    let band = match stand {
        // Over the content's own right padding: the body is as wide with
        // its bar as without it, so nothing in a sheet moves sideways.
        Stand::Fitted | Stand::Filled(_) => {
            crate::scrollbars::band_overlaid(commands, scroller, phone, kit.m.pad)
        }
        Stand::Fixed => crate::scrollbars::band_stable(commands, scroller, phone),
    };
    crate::scrollbars::keep_hour(commands, band, kit.m.hour);
    if stand != Stand::Fitted {
        commands.entity(band).entry::<Node>().and_modify(|mut n| {
            n.flex_grow = 1.0;
            n.flex_basis = px_fixed(0.0);
        });
    }
    commands.entity(surface).add_children(&[head, band]);
    if footer.retained || footer.entities.is_empty() {
        return surface;
    }
    let (padding, gap) = if footer.compact {
        (UiRect::axes(kit.m.px(12.0), kit.m.px(6.0)), kit.m.px(6.0))
    } else {
        (UiRect::all(px_fixed(kit.m.pad)), px_fixed(kit.m.gap))
    };
    let foot = commands
        .spawn((
            ModalFoot,
            footer_marker,
            Node {
                width: Val::Percent(100.0),
                padding,
                column_gap: gap,
                // More actions than a narrow sheet holds in a row (the report's
                // four in German, window B) go onto a second row, never out of
                // the sheet.
                flex_wrap: FlexWrap::Wrap,
                row_gap: gap,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Stretch,
                flex_shrink: 0.0,
                border: UiRect::top(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(FOOT_WASH),
            BorderColor::all(kit.look().border),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(foot).add_children(footer.entities);
    stretch_footer_items(commands, kit, footer.entities);
    commands.entity(surface).add_child(foot);
    surface
}

/// The wash under a sheet's footer, and under any band of actions at a
/// window's foot.
pub const FOOT_WASH: Color = Color::srgba(0.0, 0.0, 0.0, 0.16);

/// Tier-3 deep multi-layer elevation shadow (contact + key + ambient halo) for
/// foreground cards, panels, and modal dialogs over the animated backdrop.
#[must_use]
pub fn elevation_card() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.48),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(4.0),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(10.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.68),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(18.0),
            spread_radius: px_fixed(-2.0),
            blur_radius: px_fixed(42.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.34),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(8.0),
            spread_radius: px_fixed(1.0),
            blur_radius: px_fixed(24.0),
        },
    ])
}

/// Tier-1/2 crisp contact + key drop shadow for buttons, interactive pills,
/// mist plates, and foreground controls at rest.
#[must_use]
pub fn elevation_control() -> BoxShadow {
    elevation_control_at(0.0)
}

/// Subdued resting drop shadow for disabled foreground controls.
#[must_use]
pub fn elevation_control_disabled() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.22),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(1.5),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(4.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.28),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(4.0),
            spread_radius: px_fixed(-1.0),
            blur_radius: px_fixed(10.0),
        },
    ])
}

/// Elevation shadow for docked navigation bars, headers, and major structural
/// sub-panels.
#[must_use]
pub fn elevation_panel() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.42),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(3.0),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(8.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.58),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(12.0),
            spread_radius: px_fixed(-1.0),
            blur_radius: px_fixed(28.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.28),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(5.0),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(16.0),
        },
    ])
}

/// Elevation shadow for floating drawers, confirmation sheets, and detached
/// utility windows.
#[must_use]
pub fn elevation_floating() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.44),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(4.0),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(10.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.66),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(16.0),
            spread_radius: px_fixed(-1.0),
            blur_radius: px_fixed(36.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.32),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(7.0),
            spread_radius: px_fixed(1.0),
            blur_radius: px_fixed(20.0),
        },
    ])
}

/// Crisp multi-layer elevation shadow for dropdown menus, syntax popovers,
/// and anchored floating overlays.
#[must_use]
pub fn elevation_popover() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.40),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(3.0),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(8.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.64),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(14.0),
            spread_radius: px_fixed(-1.0),
            blur_radius: px_fixed(32.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.30),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(6.0),
            spread_radius: px_fixed(1.0),
            blur_radius: px_fixed(18.0),
        },
    ])
}

/// Subtle two-layer elevation shadow for nested summary cards, KPI tiles,
/// footer bars, and inner framed boxes inside a parent panel.
#[must_use]
pub fn elevation_subcard() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.30),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(2.0),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(5.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.40),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(6.0),
            spread_radius: px_fixed(-1.0),
            blur_radius: px_fixed(14.0),
        },
    ])
}

/// Elevation shadow for modal sheets and dialog windows over a scrim.
#[must_use]
pub fn sheet_shadow() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.46),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(6.0),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(14.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.70),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(22.0),
            spread_radius: px_fixed(-2.0),
            blur_radius: px_fixed(48.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.34),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(10.0),
            spread_radius: px_fixed(1.0),
            blur_radius: px_fixed(26.0),
        },
    ])
}

/// A modal dialog (`Role::Opaque` over its scrim): the client's glass in its
/// reading density, framed in `border`, the dialog's own accent, with the
/// card's shadow ([`elevation_card`]).
pub fn dialog(
    commands: &mut Commands,
    kit: Kit,
    width: Val,
    border: Color,
    action: impl Bundle,
) -> Entity {
    let phone = kit.m.frame == super::Frame::Phone;
    let surface = commands
        .spawn((
            Role::Opaque,
            Pickable::default(),
            SheetInsets(modal_insets(kit)),
            Node {
                width: if phone { Val::Percent(100.0) } else { width },
                max_width: Val::Percent(100.0),
                max_height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(if phone { 0.0 } else { RADIUS_PANEL })),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            glass::ground_of(kit.look(), over_a_page(kit)),
            BorderColor::all(border),
            action,
        ))
        .id();
    if !phone {
        commands.entity(surface).insert(elevation_card());
    }
    surface
}

/// Marks a full-viewport modal scrim backdrop (`surfaces::sheet` /
/// `surfaces::scrim`) so background tooltips and focus previews below its
/// [`GlobalZIndex`] cannot bleed over an active modal dialog, and so modal
/// open animations can ease the backdrop alpha smoothly.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModalScrim;

/// Optional logical identity on a [`ModalScrim`] so swapping directly between
/// two different dialogs replays the entrance animation while rebuilding the
/// same dialog preserves its settled state.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ModalKey(pub u64);

/// Marks the dialog/sheet card animated inside a [`ModalScrim`].
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModalSurface {
    /// Full-bleed phone sheets glide upward without shrinking from screen edges.
    pub phone: bool,
}

/// Remembers each active modal stack layer's entrance progress across UI tree
/// rebuilds so scrolling, typing, or toggling state inside an open dialog never
/// replays its open animation or flickers.
#[derive(Resource, Default, Debug)]
pub struct ModalAnimMemory {
    layers: Vec<(Option<u64>, f32)>,
}

/// Starting scale for desktop modal dialog entrances (subtle glass rise).
const MODAL_ZOOM_FROM: f32 = 0.94;
/// Starting vertical offset in logical pixels for desktop modal entrances.
const MODAL_RISE_PX: f32 = 12.0;
/// Starting vertical offset in logical pixels for full-bleed phone sheets.
const MODAL_PHONE_RISE_PX: f32 = 18.0;

/// Smoothly animates newly opened modal dialogs and sheets (`ModalScrim` +
/// `ModalSurface`) along [`crate::motion::opening`], preserving settled
/// state across rebuilds, respecting `reduce_motion`, and writing zero
/// components at rest.
#[allow(clippy::type_complexity)]
pub fn animate_modals(
    time: Res<Time>,
    reduce: Option<Res<crate::motion::ReduceMotion>>,
    mut memory: ResMut<ModalAnimMemory>,
    mut scrims: Query<
        (
            Entity,
            &GlobalZIndex,
            Option<&ModalKey>,
            &mut BackgroundColor,
            &Children,
        ),
        With<ModalScrim>,
    >,
    mut surfaces: Query<(&ModalSurface, &mut UiTransform)>,
) {
    let mut active: Vec<(i32, Entity, Option<u64>)> = scrims
        .iter()
        .map(|(e, z, key, _, _)| (z.0, e, key.map(|k| k.0)))
        .collect();
    if active.is_empty() {
        if !memory.layers.is_empty() {
            memory.layers.clear();
        }
        return;
    }
    active.sort_by_key(|&(z, e, _)| (z, e));

    let still = crate::motion::ReduceMotion::on(reduce.as_deref());
    let raw_dt = time.delta_secs();
    let dt = if raw_dt.is_finite() {
        raw_dt.clamp(0.0, 0.1)
    } else {
        0.0
    };

    if memory.layers.len() > active.len() {
        memory.layers.truncate(active.len());
    }
    while memory.layers.len() < active.len() {
        let key = active[memory.layers.len()].2;
        memory.layers.push((key, if still { 1.0 } else { 0.0 }));
    }

    for (idx, &(_, scrim_entity, key)) in active.iter().enumerate() {
        let (stored_key, progress) = &mut memory.layers[idx];
        if *stored_key != key {
            *stored_key = key;
            *progress = if still { 1.0 } else { 0.0 };
        }
        let was_done = *progress >= 1.0;
        *progress = crate::motion::step(*progress, crate::motion::ZOOM_IN, dt, still);
        let t = *progress;
        let eased = if t >= 1.0 {
            1.0
        } else {
            crate::motion::opening(t)
        };

        let Ok((_, _, _, mut bg, children)) = scrims.get_mut(scrim_entity) else {
            continue;
        };
        let want_scrim = tokens::SCRIM.with_alpha(tokens::SCRIM.alpha() * eased);
        if !was_done || bg.0 != want_scrim {
            bg.set_if_neq(BackgroundColor(want_scrim));
        }

        for child in children.iter() {
            let Ok((modal, mut tf)) = surfaces.get_mut(child) else {
                continue;
            };
            let want_tf = if eased >= 1.0 {
                UiTransform::default()
            } else if modal.phone {
                UiTransform {
                    translation: Val2::new(
                        px_fixed(0.0),
                        px_fixed(MODAL_PHONE_RISE_PX * (1.0 - eased)),
                    ),
                    scale: Vec2::ONE,
                    ..default()
                }
            } else {
                let s = MODAL_ZOOM_FROM + (1.0 - MODAL_ZOOM_FROM) * eased;
                UiTransform {
                    translation: Val2::new(px_fixed(0.0), px_fixed(MODAL_RISE_PX * (1.0 - eased))),
                    scale: Vec2::splat(s),
                    ..default()
                }
            };
            if !was_done || *tf != want_tf {
                tf.set_if_neq(want_tf);
            }
        }
    }
}

/// Marks the bottom footer or action row of a modal dialog, so that the lane
/// of notices stands above the modal's buttons.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModalFoot;

/// Standardized modal scrim backdrop centering `surface` at `z_index` and
/// attaching `action` for click-outside dismissal.
pub fn scrim(
    commands: &mut Commands,
    kit: Kit,
    z_index: i32,
    action: impl Bundle,
    surface: Entity,
) -> Entity {
    let phone = kit.m.frame == super::Frame::Phone;
    let backdrop = commands
        .spawn((
            ModalScrim,
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                top: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: modal_insets(kit),
                ..default()
            },
            BackgroundColor(tokens::SCRIM),
            GlobalZIndex(z_index),
            action,
        ))
        .id();
    commands.entity(surface).insert(ModalSurface { phone });
    commands.entity(backdrop).add_child(surface);
    backdrop
}

/// A sheet over a scrim, in the sheet band, centred (a phone's fills the
/// screen). Focus goes into it and back to the opener (WP0b-2).
pub fn sheet(commands: &mut Commands, surface: Entity) -> Entity {
    let scrim = commands
        .spawn((
            ModalScrim,
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                top: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: DEFAULT_MODAL_INSETS,
                ..default()
            },
            BackgroundColor(tokens::SCRIM),
            GlobalZIndex(tokens::z::SHEET),
        ))
        .id();
    commands
        .entity(surface)
        .insert(ModalSurface { phone: false });
    commands.entity(scrim).add_child(surface);
    commands.queue(move |world: &mut World| {
        if let Some(insets) = world.get::<SheetInsets>(surface).copied() {
            if let Some(mut node) = world.get_mut::<Node>(scrim) {
                node.padding = insets.0;
            }
            if let Some(mut modal) = world.get_mut::<ModalSurface>(surface) {
                modal.phone = insets.0 == UiRect::ZERO;
            }
        }
    });
    scrim
}

/// Elevation shadow shared by dropdown popovers and menus.
#[must_use]
pub fn popover_shadow() -> BoxShadow {
    elevation_popover()
}

/// Which glyph a menu label takes: the first row with one of its words in the
/// label, in this order, because a label can hold words of two rows.
const MENU_GLYPHS: &[(&[&str], char)] = &[
    (&["profil", "profile"], '\u{f007}'),
    (&["tasten", "shortcut", "key"], '\u{f11c}'),
    (&["problem", "report", "fehler", "bug"], '\u{f188}'),
    (&["gateway", "wechsel"], '\u{f0ec}'),
    (&["schließen", "beenden", "quit", "close"], '\u{f011}'),
    (&["abmelden", "konto", "sign out", "switch"], '\u{f2f5}'),
    (&["dupliz", "duplicate"], '\u{f24d}'),
    (&["export", "kopier", "copy"], '\u{f56e}'),
    (&["import"], '\u{f56f}'),
    (&["umbenenn", "bearbeit", "rename", "edit"], '\u{f304}'),
    (&["leeren", "empty", "clear"], '\u{f12d}'),
    (&["commander"], '\u{f521}'),
    (&["highlander"], '\u{f3ed}'),
    // The gateway that stands first, before the format of the same name.
    (&["als standard", "mehr standard", "default"], '\u{f005}'),
    (&["standard"], '\u{f091}'),
    (&["pioneer"], '\u{f14e}'),
    (&["modern"], '\u{f0e7}'),
    (&["legacy"], '\u{f02d}'),
    (&["vintage", "selten", "rarity"], '\u{f3a5}'),
    (&["pauper"], '\u{f51e}'),
    (&["freiform", "freeform"], '\u{f534}'),
    (&["alle formate", "all formats"], '\u{f5fd}'),
    (&["druck", "print"], '\u{f03e}'),
    (&["sideboard"], '\u{f0ec}'),
    (&["hauptdeck", "main deck", "hinzuf", "add"], '\u{f067}'),
    (&["historie", "history"], '\u{f1da}'),
    (
        &["ansehen", "preview", "karte öffnen", "open card"],
        '\u{f06e}',
    ),
    (&["speicherdatum", "saved"], '\u{f017}'),
    (&["name"], '\u{f15d}'),
    (&["stärke", "power"], '\u{f6de}'),
    (&["zuklapp", "collapse"], '\u{f066}'),
    (&["aufklapp", "expand"], '\u{f065}'),
    (&["typ", "type"], '\u{f0db}'),
    (&["mana"], '\u{f51e}'),
    (&["farb", "color", "colour"], '\u{f53f}'),
    (&["format"], '\u{f091}'),
    (&["favorit", "favourite"], '\u{f005}'),
];

/// The words of a label that deletes something, read after every other row.
const DELETING_WORDS: [&str; 4] = ["lösch", "delete", "entfern", "remove"];

/// Prefix glyph for a dropdown menu item based on its label or destructive flag.
fn menu_item_glyph(text: &str, destructive: bool) -> char {
    let lower = text.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    if let Some((_, glyph)) = MENU_GLYPHS.iter().find(|(words, _)| says(words)) {
        *glyph
    } else if destructive || says(&DELETING_WORDS) {
        '\u{f1f8}'
    } else {
        '\u{f0da}'
    }
}

/// A popover: a read-only summary in an opaque box with a subtle vertical gradient
/// and elevation shadow.
pub fn popover(commands: &mut Commands, kit: Kit, lines: &[&str]) -> Entity {
    let surface = commands
        .spawn((
            Role::Opaque,
            Pickable::default(),
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(kit.m.pad)),
                row_gap: kit.m.px(4.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            glass::ground_of(kit.look(), Density::Solid),
            glass::rim_of(kit.look()),
            popover_shadow(),
            GlobalZIndex(tokens::z::POPOVER),
        ))
        .id();
    for (i, line) in lines.iter().enumerate() {
        let words = commands
            .spawn((
                Text::new(*line),
                if i == 0 {
                    tf_bold(kit.fonts, kit.m.small)
                } else {
                    tf(kit.fonts, kit.m.small)
                },
                TextColor(if i == 0 {
                    kit.look().ink
                } else {
                    kit.look().muted
                }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(surface).add_child(words);
    }
    surface
}

/// One item of a menu.
pub struct MenuItem<'a, B: Bundle> {
    /// An action's icon, independent of the language of its label.
    pub glyph: Option<char>,
    /// What it says.
    pub text: &'a str,
    /// Its key, drawn under a pointer.
    pub keys: Option<&'a str>,
    /// Whether it destroys something: last, after a rule, in danger ink.
    pub destructive: bool,
    /// What a press does.
    pub action: B,
}

/// A menu from a `⋯` or a caret: items in order, the destructive one last
/// after a rule. Placement (measured, flipped at the window edge, N-3) is
/// the opener's.
#[allow(clippy::too_many_lines)] // one menu surface and its rows
pub fn menu<'a, B: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    items: impl IntoIterator<Item = MenuItem<'a, B>>,
) -> Entity {
    let surface = commands
        .spawn((
            Role::Opaque,
            Pickable::default(),
            Node {
                flex_direction: FlexDirection::Column,
                min_width: kit.m.px(240.0),
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(8.0)),
                row_gap: kit.m.px(3.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            glass::ground_of(kit.look(), Density::Solid),
            glass::rim_of(kit.look()),
            popover_shadow(),
            GlobalZIndex(tokens::z::POPOVER),
        ))
        .id();
    let mut rule_drawn = false;
    for item in items {
        if item.destructive && !rule_drawn {
            rule_drawn = true;
            let rule = commands
                .spawn((
                    Node {
                        height: px_fixed(1.0),
                        // Also in a menu that scrolls, where all shrinks.
                        flex_shrink: 0.0,
                        margin: UiRect::axes(kit.m.px(6.0), kit.m.px(4.0)),
                        ..default()
                    },
                    BackgroundColor(kit.look().border),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(surface).add_child(rule);
        }
        let row = commands
            .spawn((
                Role::MenuItem,
                Node {
                    min_height: px_fixed(kit.m.hit),
                    padding: UiRect::axes(kit.m.px(12.0), px_fixed(0.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: kit.m.px(24.0),
                    border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                UiTransform::default(),
                crate::feel::Feel::tinting_to(Color::NONE, kit.look().selected),
                item.action,
            ))
            .id();
        let ink = if item.destructive {
            tokens::DANGER
        } else {
            kit.look().ink
        };
        let lead = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(10.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let glyph = commands
            .spawn((
                Text::new(
                    item.glyph
                        .unwrap_or_else(|| menu_item_glyph(item.text, item.destructive))
                        .to_string(),
                ),
                icon_tf(kit.fonts, kit.m.small),
                TextColor(if item.destructive {
                    tokens::DANGER
                } else {
                    kit.look().accent
                }),
                Pickable::IGNORE,
            ))
            .id();
        let words = label(commands, kit, item.text, kit.m.text, ink);
        commands.entity(lead).add_children(&[glyph, words]);
        commands.entity(row).add_child(lead);
        if let Some(keys) = item.keys {
            if keys == "\u{2713}" || keys == "\u{f00c}" {
                let check = commands
                    .spawn((
                        Text::new("\u{f00c}"),
                        icon_tf(kit.fonts, kit.m.small),
                        TextColor(kit.look().accent),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(row).add_child(check);
            } else if let Some(cap) = super::controls::key_cap(commands, kit, keys) {
                commands.entity(row).add_child(cap);
            }
        }
        commands.entity(surface).add_child(row);
    }
    surface
}

/// A drawer: expert fields folded under a labelled line, closed by default.
pub fn drawer(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    open: bool,
    body: &[Entity],
    action: impl Bundle,
) -> Entity {
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head = commands
        .spawn((
            Role::Row,
            Node {
                min_height: px_fixed(kit.m.hit),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                ..default()
            },
            action,
        ))
        .id();
    let chevron = commands
        .spawn((
            Text::new(if open { "\u{f078}" } else { "\u{f054}" }),
            icon_tf(kit.fonts, kit.m.small * 0.8),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    let words = label(commands, kit, text, kit.m.text, kit.look().ink);
    commands.entity(head).add_children(&[chevron, words]);
    commands.entity(column).add_child(head);
    if open {
        commands.entity(column).add_children(body);
    } else {
        for entity in body {
            commands.entity(*entity).try_despawn();
        }
    }
    column
}

/// A toast: a sentence and, optionally, one action (Undo, Details).
pub fn toast(commands: &mut Commands, kit: Kit, text: &str, action: Option<Entity>) -> Entity {
    let surface = commands
        .spawn((
            Role::Toast,
            Node {
                width: kit.m.px(290.0),
                max_width: Val::Percent(100.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(10.0)),
                column_gap: px_fixed(kit.m.gap),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().opaque.with_alpha(0.90)),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                kit.look().toast.into(),
                kit.look().opaque.with_alpha(0.90).into(),
            ])),
            BorderColor::all(kit.look().border),
            popover_shadow(),
            super::sheen::Sheen,
            super::look::Kept(kit.m.hour),
            crate::feel::Feel {
                warmth: 0.35,
                ..crate::feel::Feel::new(kit.look().opaque.with_alpha(0.90))
            },
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(text),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            Node {
                flex_shrink: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(surface).add_child(words);
    if let Some(action) = action {
        commands.entity(surface).add_child(action);
    }
    surface
}

/// What a notice's card says over its body.
pub struct NoticeHead<'a> {
    /// The icon font's glyph.
    pub icon: char,
    /// The glyph's and the card's edge.
    pub accent: Color,
    /// Who or what it is about.
    pub title: &'a str,
    /// How many it stands for; one is not said.
    pub count: u32,
}

/// The card of every notice, wherever it comes up: narrow (290 px), a head
/// (glyph, title, how many, a cross), the body, and an answer's buttons.
pub fn notice_card(
    commands: &mut Commands,
    kit: Kit,
    head: &NoticeHead,
    body: Entity,
    close_action: impl Bundle,
    actions: Option<Entity>,
) -> Entity {
    let accent = head.accent;
    let base = kit.look().opaque.with_alpha(0.90);
    let surface = commands
        .spawn((
            Role::Toast,
            Node {
                width: kit.m.px(290.0),
                max_width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(10.0)),
                row_gap: kit.m.px(6.0),
                border: UiRect::new(px_fixed(3.0), px_fixed(1.0), px_fixed(1.0), px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(base),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                accent.with_alpha(0.18).into(),
                base.into(),
            ])),
            BorderColor::all(accent.with_alpha(0.55)),
            popover_shadow(),
            super::sheen::Sheen,
            super::look::Kept(kit.m.hour),
            crate::feel::Feel {
                warmth: 0.35,
                ..crate::feel::Feel::new(base)
            },
        ))
        .id();
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = notice_title(commands, kit, head);
    let cross = notice_cross(commands, kit, close_action);
    commands.entity(row).add_children(&[title, cross]);
    commands.entity(surface).add_children(&[row, body]);
    if let Some(actions) = actions {
        commands.entity(surface).add_child(actions);
    }
    surface
}

/// Its glyph, its title and how many it stands for.
fn notice_title(commands: &mut Commands, kit: Kit, head: &NoticeHead) -> Entity {
    let NoticeHead {
        icon,
        accent,
        title,
        count,
    } = *head;
    let title_group = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(icon.to_string()),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(accent),
            Pickable::IGNORE,
        ))
        .id();
    let heading = commands
        .spawn((
            Text::new(title),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(title_group).add_children(&[mark, heading]);
    if count > 1 {
        let pill = commands
            .spawn((
                Node {
                    padding: UiRect::axes(kit.m.px(6.0), px_fixed(0.0)),
                    border_radius: BorderRadius::MAX,
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(accent.with_alpha(0.22)),
                Pickable::IGNORE,
                children![(
                    Text::new(count.to_string()),
                    tf_bold(kit.fonts, kit.m.small * 0.9),
                    TextColor(kit.look().ink),
                    Pickable::IGNORE,
                )],
            ))
            .id();
        commands.entity(title_group).add_child(pill);
    }
    title_group
}

/// Its cross: a small face on a target that is larger.
fn notice_cross(commands: &mut Commands, kit: Kit, action: impl Bundle) -> Entity {
    let close_face = commands
        .spawn((
            Node {
                width: kit.m.px(22.0),
                height: kit.m.px(22.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::feel::Feel::rising_to(Color::NONE, kit.look().hover),
            Pickable::IGNORE,
        ))
        .id();
    let close_glyph = commands
        .spawn((
            Text::new("\u{f00d}"),
            icon_tf(kit.fonts, kit.m.small * 0.85),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(close_face).add_child(close_glyph);
    let close_btn = commands
        .spawn((
            Role::Hit,
            Node {
                width: kit.m.px(24.0),
                height: kit.m.px(24.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            action,
        ))
        .id();
    commands.entity(close_btn).add_child(close_face);
    close_btn
}

/// Where a setting is kept (§12): the row says so.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Storage {
    /// This device's (`ClientSettings`).
    Device,
    /// The account's, on every device (`Preferences`).
    Account,
}

/// How many characters a help text runs to before a phone's row stands it
/// over its control rather than beside it.
const LONG_HELP: usize = 120;

/// A settings row's least height: a name and a line of help with air around
/// them, so that a page of a dozen rows fits a 1080-high window.
const SETTING: f32 = 60.0;

/// A settings row: label, help under it, the control, the storage tag.
pub fn row(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    help: Option<&str>,
    control: Entity,
    tag: Option<(Storage, &str)>,
) -> Entity {
    let line = commands
        .spawn((
            Role::Row,
            Node {
                min_height: px_fixed(kit.m.scaled(SETTING).max(kit.m.hit)),
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: px_fixed(kit.m.gap),
                // A control wider than the room beside the words (five
                // 44-px segments under a finger on a phone) goes under them
                // rather than out of the row.
                flex_wrap: FlexWrap::Wrap,
                row_gap: px_fixed(kit.m.gap),
                // A row in a scrolling column keeps its height: shrunk, a
                // long help text ran into the next row (beta.6 QA, D6).
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // On a phone a long help text takes the row's whole width and its
    // control goes under it: squeezed beside a wide control (the music
    // theme's five segments) it broke into five lines and pushed the third
    // row out of the 390-px height (§12, M4-6).
    let long_help = kit.m.frame == super::size::Frame::Phone
        && help.is_some_and(|h| h.chars().count() > LONG_HELP);
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: if long_help {
                    Val::Percent(100.0)
                } else {
                    kit.m.px(160.0)
                },
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(2.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // The words as wide as their column, a definite width: measured at any
    // other, a help text was given the height of fewer lines than it broke
    // into on a narrow row and ran out of its box (the `fit` check).
    let full = Node {
        width: Val::Percent(100.0),
        ..default()
    };
    let name = prose(commands, kit, text, false);
    commands.entity(name).insert(full.clone());
    // On a phone the storage tag stands on the name's line, so the words
    // keep the row's width beside the control: in the tag's own place a
    // help text broke into five lines and the third row left the 390-px
    // height (§12, M4-6).
    let phone = kit.m.frame == super::size::Frame::Phone;
    let name = if phone && tag.is_some() {
        commands.entity(name).insert(Node {
            flex_shrink: 1.0,
            ..default()
        });
        let head = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(8.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(head).add_child(name);
        head
    } else {
        name
    };
    commands.entity(words).add_child(name);
    if let Some(help) = help {
        let help = prose(commands, kit, help, true);
        commands.entity(help).insert(full);
        commands.entity(words).add_child(help);
    }
    commands.entity(line).add_child(words);
    if let Some((storage, said)) = tag {
        let chip = commands
            .spawn((
                Role::Tag,
                Node {
                    padding: UiRect::axes(kit.m.px(8.0), kit.m.px(2.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BorderColor::all(match storage {
                    Storage::Device => kit.look().border,
                    Storage::Account => kit.look().accent,
                }),
                Pickable::IGNORE,
            ))
            .id();
        let words = label(commands, kit, said, kit.m.small, kit.look().muted);
        commands.entity(chip).add_child(words);
        if phone {
            commands.entity(name).add_child(chip);
        } else {
            commands.entity(line).add_child(chip);
        }
    }
    commands.entity(line).add_child(control);
    line
}

/// A list row: title, meta under it, trailing controls; one Tab stop.
pub fn list_row(
    commands: &mut Commands,
    kit: Kit,
    title: &str,
    meta: &str,
    trailing: &[Entity],
    action: impl Bundle,
) -> Entity {
    let line = commands
        .spawn((
            Role::Row,
            Node {
                min_height: px_fixed(kit.m.row),
                width: Val::Percent(100.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(8.0)),
                align_items: AlignItems::Center,
                column_gap: px_fixed(kit.m.gap),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            action,
        ))
        .id();
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(2.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = commands
        .spawn((
            Text::new(title),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(kit.look().ink),
            TextLayout::new(
                bevy::text::Justify::Left,
                bevy::text::LineBreak::WordBoundary,
            ),
            Pickable::IGNORE,
        ))
        .id();
    let meta = commands
        .spawn((
            Text::new(meta),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            TextLayout::new(
                bevy::text::Justify::Left,
                bevy::text::LineBreak::WordBoundary,
            ),
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(words).add_children(&[name, meta]);
    commands.entity(line).add_child(words);
    commands.entity(line).add_children(trailing);
    line
}

/// What a deck tile shows.
pub struct TileLook<'a> {
    /// The deck's name.
    pub name: &'a str,
    /// The colour identity, as letters: `"WUG"`.
    pub identity: &'a str,
    /// The meta line: cards, sideboard, when saved.
    pub meta: &'a str,
    /// The badge line (never on the meta line): format, playable share.
    pub badges: &'a str,
}

/// The ground of a colour's disc and the ink of its letter: one palette for
/// every disc the lobby and the builder draw.
pub fn identity_colours(letter: char) -> (Color, Color) {
    let dark = tokens::INK_ON_LIGHT;
    match letter {
        'W' => (Color::srgb(0.95, 0.92, 0.80), dark),
        'U' => (Color::srgb(0.45, 0.66, 0.90), dark),
        'B' => (Color::srgb(0.42, 0.38, 0.40), tokens::INK),
        'R' => (Color::srgb(0.90, 0.48, 0.38), dark),
        'G' => (Color::srgb(0.45, 0.72, 0.48), dark),
        _ => (Color::srgb(0.66, 0.64, 0.60), dark),
    }
}

/// The colour identity as its Mana-font symbols (`manaui::spawn_identity`).
fn identity_discs(commands: &mut Commands, kit: Kit, identity: &str) -> Entity {
    let side = 16.0_f32.max(kit.m.scaled(16.0));
    crate::manaui::spawn_identity(commands, kit.fonts, identity, side, kit.m.px(3.0))
}

/// A deck tile (§2.4): the art band — here only the identity gradient, since
/// art without a known artist is never shown (C3-2; the `art_crop` loader
/// and credit are WP3's) — name, identity discs with the colour's letter in
/// each (S4-14; on a phone the identity stands as text in the badge line),
/// the meta line, the badge line, and the actions, always visible under
/// Touch.
pub fn tile(commands: &mut Commands, kit: Kit, look: &TileLook, actions: &[Entity]) -> Entity {
    let phone = kit.m.frame == super::Frame::Phone;
    let card = commands
        .spawn((
            Role::Tile,
            Node {
                flex_direction: FlexDirection::Column,
                min_height: px_fixed(kit.m.tile),
                padding: UiRect::all(kit.m.px(12.0)),
                row_gap: kit.m.px(6.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PANEL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::PANEL),
            BorderColor::all(kit.look().border),
            elevation_card(),
        ))
        .id();
    let top = commands
        .spawn((
            Node {
                column_gap: kit.m.px(12.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // The art band: the identity's first colour fading to its last.
    let first = look.identity.chars().next().unwrap_or('C');
    let last = look.identity.chars().last().unwrap_or('C');
    let band = commands
        .spawn((
            Node {
                width: kit.m.px(82.0),
                height: kit.m.px(60.0),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundGradient::from(LinearGradient::to_right(vec![
                identity_colours(first).0.with_alpha(0.55).into(),
                identity_colours(last).0.with_alpha(0.25).into(),
            ])),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = commands
        .spawn((
            Text::new(look.name),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(kit.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(words).add_child(name);
    if !phone {
        let discs = identity_discs(commands, kit, look.identity);
        commands.entity(words).add_child(discs);
    }
    commands.entity(top).add_children(&[band, words]);
    let meta = prose(commands, kit, look.meta, true);
    let badges = if phone && !look.identity.is_empty() {
        format!("{} · {}", look.identity, look.badges)
    } else {
        look.badges.to_string()
    };
    let badge_line = prose(commands, kit, &badges, true);
    let row_of_actions = commands
        .spawn((
            Node {
                column_gap: kit.m.px(8.0),
                margin: UiRect::top(Val::Auto),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row_of_actions).add_children(actions);
    commands
        .entity(card)
        .add_children(&[top, meta, badge_line, row_of_actions]);
    card
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fonts::UiFonts;
    use crate::{ShellMetrics, TextSize, Viewport};

    fn test_kit(fonts: &UiFonts) -> Kit<'_> {
        Kit {
            fonts,
            m: ShellMetrics::of(Viewport::desktop(1440.0, 900.0), TextSize::default()),
            language: baylee_client_core::Lang::En,
        }
    }

    fn px_of(val: Val) -> f32 {
        match val {
            Val::Px(v) => v,
            other => panic!("expected Val::Px, got {other:?}"),
        }
    }

    /// Below 1180 wide the lobby is a page of panels, and its words shone
    /// through the sheet over them.
    #[test]
    fn nothing_shines_through_a_sheet_over_a_page_of_words() {
        for (wide, tall, density) in [
            (1000.0, 720.0, Density::Solid),
            (700.0, 720.0, Density::Solid),
            (1440.0, 900.0, Density::Reading),
        ] {
            let (mut app, fonts) = crate::testing::layout_app();
            let kit = Kit {
                m: ShellMetrics::of(Viewport::desktop(wide, tall), TextSize::default()),
                ..test_kit(&fonts)
            };
            let mut commands = app.world_mut().commands();
            let sheet = sheet_box(&mut commands, kit, SheetWidth::Large, "Players", &[], &[]);
            let asks = dialog(&mut commands, kit, px_fixed(480.0), Color::WHITE, ());
            app.world_mut().flush();
            for surface in [sheet, asks] {
                assert_eq!(
                    app.world().get::<BackgroundGradient>(surface),
                    Some(&glass::ground_of(kit.look(), density)),
                    "{wide} x {tall}"
                );
            }
        }
    }

    #[test]
    fn control_elevation_lifts_on_hover_and_settles_on_press() {
        let pressed = elevation_control_at(-1.0);
        let rest = elevation_control();
        let hovered = elevation_control_at(1.0);
        assert_eq!(rest, elevation_control_at(0.0));
        assert_eq!(rest.0.len(), 2);
        for layer in 0..2 {
            let p_y = px_of(pressed.0[layer].y_offset);
            let r_y = px_of(rest.0[layer].y_offset);
            let h_y = px_of(hovered.0[layer].y_offset);
            assert!(
                p_y < r_y && r_y < h_y,
                "layer {layer} y_offset should settle on press and lift on hover: {p_y} < {r_y} < {h_y}"
            );
            let p_a = pressed.0[layer].color.alpha();
            let r_a = rest.0[layer].color.alpha();
            let h_a = hovered.0[layer].color.alpha();
            assert!(
                p_a < r_a && r_a < h_a,
                "layer {layer} alpha should settle on press and lift on hover: {p_a} < {r_a} < {h_a}"
            );
        }
        let card = elevation_card();
        assert_eq!(card.0.len(), 3);
        assert!(px_of(card.0[1].blur_radius) > px_of(hovered.0[1].blur_radius));
    }

    #[test]
    fn touch_sheet_close_face_follows_the_larger_target() {
        let mut world = World::new();
        let fonts = UiFonts::default();
        let mut kit = test_kit(&fonts);
        kit.m.input = crate::InputClass::Touch;
        kit.m.hit = 72.;
        let hit = sheet_close_button(&mut world.commands(), kit, ());
        world.flush();
        let face = world.get::<Children>(hit).unwrap()[0];
        let mark = world.get::<Node>(face).unwrap();
        let wrapper = world.get::<Node>(hit).unwrap();
        let fit = 390. / 720.;
        assert!(px_of(wrapper.min_width).min(px_of(wrapper.min_height)) * fit >= 38.);
        assert!(px_of(mark.width).min(px_of(mark.height)) * fit >= 32.);
    }

    #[test]
    fn unified_dialog_and_header_attach_elevation_and_close_target() {
        #[derive(Component)]
        struct Dismiss;

        let mut world = World::new();
        let fonts = UiFonts::default();
        let kit = test_kit(&fonts);
        let (backdrop, surface, head) = {
            let mut commands = world.commands();
            let surface = dialog(&mut commands, kit, kit.m.px(720.0), tokens::BORDER, ());
            let head = dialog_header(
                &mut commands,
                kit,
                SheetHeader::new("Baylee")
                    .subtitle("Forever in the sunlight")
                    .meta("2025 – 2026")
                    .close(Dismiss),
            );
            commands.entity(surface).add_child(head);
            let backdrop = scrim(&mut commands, kit, tokens::z::SHEET, Dismiss, surface);
            (backdrop, surface, head)
        };
        world.flush();
        assert_eq!(world.get::<Role>(surface), Some(&Role::Opaque));
        assert_eq!(world.get::<BoxShadow>(surface), Some(&elevation_card()));
        assert!(world.get::<BackgroundGradient>(surface).is_some());
        assert!(world.get::<Children>(backdrop).unwrap().contains(&surface));
        assert_eq!(world.get::<Children>(head).unwrap().len(), 2);
    }

    #[test]
    fn domain_elevation_tiers_maintain_monotonic_depth_hierarchy() {
        let subcard = elevation_subcard();
        let panel = elevation_panel();
        let popover = elevation_popover();
        let floating = elevation_floating();
        let card = elevation_card();
        assert_eq!(subcard.0.len(), 2);
        assert_eq!(panel.0.len(), 3);
        assert_eq!(popover.0.len(), 3);
        assert_eq!(floating.0.len(), 3);
        assert_eq!(popover, popover_shadow());
        assert!(px_of(subcard.0[1].blur_radius) < px_of(panel.0[1].blur_radius));
        assert!(px_of(panel.0[1].blur_radius) < px_of(popover.0[1].blur_radius));
        assert!(px_of(popover.0[1].blur_radius) < px_of(floating.0[1].blur_radius));
        assert!(px_of(floating.0[1].blur_radius) < px_of(card.0[1].blur_radius));
    }

    #[test]
    fn deck_tile_attaches_card_elevation() {
        let mut world = World::new();
        let fonts = UiFonts::default();
        let kit = test_kit(&fonts);
        let card = {
            let mut commands = world.commands();
            tile(
                &mut commands,
                kit,
                &TileLook {
                    name: "Azorius Control",
                    identity: "WU",
                    meta: "60 cards",
                    badges: "Standard",
                },
                &[],
            )
        };
        world.flush();
        assert_eq!(world.get::<BoxShadow>(card), Some(&elevation_card()));
    }

    #[test]
    fn list_row_wraps_long_subtitle_inside_panel_without_horizontal_clipping() {
        let (mut app, fonts) = crate::testing::layout_app();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1280.0, 720.0), TextSize::M),
            language: baylee_client_core::Lang::De,
        };
        let short_meta = "Grafik \u{b7} Kurz";
        let long_meta = "Grafik \u{b7} Wie steil die Kamera auf einen Tisch mit drei oder mehr Plätzen blickt. Steil zeichnet dein eigenes Brett etwa ein Drittel größer und die fernen Plätze etwas kleiner; flach hält sie ungefähr gleich groß";
        let mut commands = app.world_mut().commands();
        let panel = commands
            .spawn(Node {
                width: px_fixed(640.0),
                height: px_fixed(400.0),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        let short_row = list_row(&mut commands, kit, "Kurz", short_meta, &[], ());
        let long_row = list_row(&mut commands, kit, "Tischwinkel", long_meta, &[], ());
        commands.entity(panel).add_children(&[short_row, long_row]);
        app.world_mut().flush();
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let panel_w = world.get::<ComputedNode>(panel).unwrap().size().x;
        let short_h = world
            .query::<(&Text, &ComputedNode)>()
            .iter(world)
            .find(|(t, _)| t.0 == short_meta)
            .map(|(_, c)| c.size().y)
            .expect("short subtitle");
        let (long_w, long_h, long_break) = world
            .query::<(&Text, &ComputedNode, &TextLayout)>()
            .iter(world)
            .find(|(t, ..)| t.0 == long_meta)
            .map(|(_, c, l)| (c.size().x, c.size().y, l.linebreak))
            .expect("long German subtitle");
        let long_row_h = world.get::<ComputedNode>(long_row).unwrap().size().y;

        assert_eq!(long_break, bevy::text::LineBreak::WordBoundary);
        assert!(
            long_w <= panel_w,
            "wrapped subtitle width {long_w} must stay inside panel width {panel_w}"
        );
        assert!(
            long_h > short_h * 1.5,
            "long German subtitle should wrap onto multiple lines ({long_h} vs {short_h})"
        );
        assert!(
            long_row_h >= long_h,
            "list row ({long_row_h}) grows to hold wrapped subtitle ({long_h})"
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn animate_modals_eases_entrance_survives_rebuild_and_respects_reduce_motion() {
        use std::time::Duration;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(16),
            ))
            .init_resource::<ModalAnimMemory>()
            .add_systems(Update, animate_modals);

        let spawn_modal = |world: &mut World, key: u64| -> (Entity, Entity) {
            let surface = world
                .spawn((
                    Node::default(),
                    UiTransform::default(),
                    ModalSurface { phone: false },
                ))
                .id();
            let scrim = world
                .spawn((
                    ModalScrim,
                    ModalKey(key),
                    GlobalZIndex(tokens::z::SHEET),
                    BackgroundColor(tokens::SCRIM),
                ))
                .add_child(surface)
                .id();
            (scrim, surface)
        };

        // Warm frame 0 so subsequent updates advance by ManualDuration(16ms).
        app.update();

        // Frame 1: modal opens with partial dt -> scrim fades in and surface scales up from MODAL_ZOOM_FROM.
        let (scrim, surface) = spawn_modal(app.world_mut(), 0x1234);
        app.update();
        let mid_alpha = app.world().get::<BackgroundColor>(scrim).unwrap().0.alpha();
        let mid_tf = *app.world().get::<UiTransform>(surface).unwrap();
        assert!(
            mid_alpha > 0.0 && mid_alpha < tokens::SCRIM.alpha(),
            "scrim should fade in mid-entrance, got {mid_alpha}"
        );
        assert!(
            mid_tf.scale.x > MODAL_ZOOM_FROM && mid_tf.scale.x < 1.0,
            "surface should ease scale toward 1.0, got {:?}",
            mid_tf.scale
        );

        // Settle completely (20 * 16ms = 320ms > ZOOM_IN 160ms).
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(
            *app.world().get::<UiTransform>(surface).unwrap(),
            UiTransform::default()
        );
        assert_eq!(
            app.world().get::<BackgroundColor>(scrim).unwrap().0,
            tokens::SCRIM
        );

        // Rebuild the SAME modal (same ModalKey): settled state is preserved (no replay).
        app.world_mut().despawn(scrim);
        let (scrim2, surface2) = spawn_modal(app.world_mut(), 0x1234);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
        assert_eq!(
            *app.world().get::<UiTransform>(surface2).unwrap(),
            UiTransform::default(),
            "rebuilding the same open modal must not replay its entrance"
        );

        // Zero ECS writes on subsequent rest frames.
        let tick = app.world().read_change_tick();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
        let now = app.world().read_change_tick();
        assert!(
            !app.world()
                .entity(surface2)
                .get_ref::<UiTransform>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now)
                && !app
                    .world()
                    .entity(scrim2)
                    .get_ref::<BackgroundColor>()
                    .unwrap()
                    .last_changed()
                    .is_newer_than(tick, now),
            "settled modal must write zero ECS components at rest"
        );

        // Under reduce_motion, a newly opened modal lands immediately at rest.
        app.world_mut().despawn(scrim2);
        app.update(); // clears ModalAnimMemory
        app.insert_resource(crate::motion::ReduceMotion(true));
        let (scrim3, surface3) = spawn_modal(app.world_mut(), 0x5678);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
        assert_eq!(
            *app.world().get::<UiTransform>(surface3).unwrap(),
            UiTransform::default()
        );
        assert_eq!(
            app.world().get::<BackgroundColor>(scrim3).unwrap().0,
            tokens::SCRIM
        );
    }

    /// A filled sheet over its scrim in a window this tall: the surface,
    /// the body's scroller, the child that grows and the line under it.
    fn filled_sheet(app: &mut App, kit: Kit, window: f32) -> [Entity; 4] {
        use crate::controls::{Live, Weight, button};
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: px_fixed(1440.0),
                height: px_fixed(window),
                ..default()
            })
            .id();
        let grows = commands
            .spawn(Node {
                width: Val::Percent(100.0),
                min_height: px_fixed(200.0),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                flex_shrink: 0.0,
                ..default()
            })
            .id();
        // A last line that may shrink, as the assistant's offer does: the
        // overflow it reports is measured one word per line.
        let said = label(
            &mut commands,
            kit,
            "A last line of several words that fits in one line of a sheet.",
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(said).insert((
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary),
        ));
        let line = commands
            .spawn(Node {
                width: Val::Percent(100.0),
                ..default()
            })
            .id();
        commands.entity(line).add_child(said);
        let close = button(
            &mut commands,
            kit,
            "Close",
            Weight::Ghost,
            Live::Yes,
            None,
            (),
        );
        let surface = sheet_box_filled(
            &mut commands,
            kit,
            SheetWidth::Large,
            SheetHeader::new("Filled"),
            &[grows, line],
            &[close],
            (),
            940.0,
        );
        let scrim = sheet(&mut commands, surface);
        commands.entity(root).add_child(scrim);
        app.world_mut().flush();
        for _ in 0..4 {
            app.update();
        }
        let world = app.world();
        let scroller = world
            .get::<Children>(surface)
            .into_iter()
            .flatten()
            .flat_map(|band| world.get::<Children>(*band).into_iter().flatten())
            .copied()
            .find(|e| world.get::<SheetScroller>(*e).is_some())
            .expect("the body's scroller");
        [surface, scroller, grows, line]
    }

    #[test]
    fn a_filled_sheet_gives_a_growing_child_the_rest_and_scrolls_by_nothing_undrawn() {
        let (mut app, fonts) = crate::testing::layout_app();
        let kit = test_kit(&fonts);
        let tall = |app: &App, e: Entity| app.world().get::<ComputedNode>(e).unwrap().size().y;
        let insets = modal_insets(kit);
        let room = 900.0 - px_of(insets.top) - px_of(insets.bottom);

        // A window with less room than the sheet's most: all of the room.
        let [surface, scroller, grows, line] = filled_sheet(&mut app, kit, 900.0);
        assert!(
            (tall(&app, surface) - room).abs() < 1.0,
            "the sheet stands {} in a room of {room}",
            tall(&app, surface)
        );
        let seen = tall(&app, scroller);
        let held = app
            .world()
            .get::<ComputedNode>(scroller)
            .unwrap()
            .content_size
            .y;
        assert!(
            held <= seen + 0.5,
            "a body of {seen} must not scroll by content of {held}"
        );
        let filled = tall(&app, grows) + tall(&app, line) + kit.m.gap + 2.0 * kit.m.pad;
        assert!(
            tall(&app, grows) > 200.0 && (filled - seen).abs() < 1.5,
            "the growing child ({}) and the line ({}) fill the body ({seen})",
            tall(&app, grows),
            tall(&app, line)
        );

        // A window with more room than that: the most, and no more.
        let [surface, scroller, ..] = filled_sheet(&mut app, kit, 1200.0);
        assert!(
            (tall(&app, surface) - px_of(kit.m.px(940.0))).abs() < 1.0,
            "the sheet stands {} in a taller window",
            tall(&app, surface)
        );
        let node = app.world().get::<ComputedNode>(scroller).unwrap();
        assert!(node.content_size.y <= node.size().y + 0.5);
    }
}
