//! The shared face of the player card. Its public record has a fixed
//! footprint, so a late answer cannot move the seat or the book button.
use super::{Lang, Pickable, UiFonts, palette, tf, tf_bold};
use bevy::prelude::*;

/// Width at the desktop reading scale.
pub const WIDTH: f32 = 500.;
/// A contact without a deck.
pub const NARROW: f32 = 280.;
/// Shared left and right guides of the player's column.
pub const LEFT: f32 = 20.;
/// End of the player's figures, medal count and bar.
pub const RIGHT: f32 = 234.;
/// Centre of the controls and first line of live facts.
pub const FOOT: f32 = 236.;
/// Height before the touch controls.
pub const HEIGHT: f32 = 280.;
/// Opaque backing underneath every league tint.
pub const GROUND: Color = Color::srgb(0.035, 0.058, 0.093);
/// Discriminators stay secondary to the name.
pub const TAG: Color = Color::srgb(0.63, 0.81, 0.96);
/// Secondary ink on the dark ground.
pub const MUTED: Color = Color::srgb(0.75, 0.81, 0.88);

/// A rectangle in design units.
pub fn area(x: f32, y: f32, w: f32, h: f32, scale: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x * scale),
        top: px(y * scale),
        width: px(w * scale),
        height: px(h * scale),
        align_items: AlignItems::Center,
        ..default()
    }
}

/// A pointer can cross the gap and stop on the paper or on the book.
#[derive(Component)]
#[require(bevy::picking::hover::PickingInteraction)]
pub struct Paper;

/// Opacity before the opening transition.
#[derive(Component)]
pub struct OriginalInk(Color);

/// The body rises six units. Ink and backing arrive together, without
/// altering any cached material shared with another player.
pub fn reveal(
    commands: &mut Commands,
    entity: Entity,
    progress: f32,
    children: &Query<&Children>,
    inks: &mut Query<(&mut TextColor, Option<&OriginalInk>)>,
) {
    commands
        .entity(entity)
        .insert(BackgroundColor(GROUND.with_alpha(progress)));
    fade_ink(commands, entity, progress, children, inks);
}

/// A handover fades words without changing the persistent frame.
pub fn fade_ink(
    commands: &mut Commands,
    entity: Entity,
    progress: f32,
    children: &Query<&Children>,
    inks: &mut Query<(&mut TextColor, Option<&OriginalInk>)>,
) {
    for child in children.iter_descendants(entity) {
        if let Ok((mut ink, original)) = inks.get_mut(child) {
            let full = original.map_or(ink.0, |i| i.0);
            if original.is_none() {
                commands.entity(child).insert(OriginalInk(full));
            }
            ink.0 = full.with_alpha(full.alpha() * progress);
        }
    }
}

/// The same address as the source, never a guessed name or a seat number.
#[derive(Component, Clone, PartialEq, Eq)]
#[require(bevy::picking::hover::PickingInteraction)]
pub struct BookLink(pub String);

/// The active keyboard or controller binding.
#[derive(Component)]
pub struct Shortcut;

/// The root surface, with room for an optional touch strip.
pub fn paper(scale: f32, pinned: bool) -> impl Bundle {
    (
        Paper,
        Node {
            position_type: PositionType::Absolute,
            width: px(WIDTH * scale),
            min_height: px((if pinned { 346. } else { HEIGHT }) * scale),
            border_radius: BorderRadius::all(px(crate::shellkit::tokens::RADIUS_PANEL * scale)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::new(
                px(LEFT * scale),
                px(LEFT * scale),
                px(214. * scale),
                px(10. * scale),
            ),
            ..default()
        },
        Pickable::default(),
        BackgroundColor(GROUND),
        crate::shellkit::surfaces::elevation_popover(),
    )
}

/// The mount where a public record can arrive later.
pub fn layer(commands: &mut Commands, parent: Entity, scale: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                ..area(0., 0., WIDTH, HEIGHT, scale)
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}

/// Kept beside the record so the portrait can move when the first reply arrives.
#[derive(Component, Clone, Copy)]
pub struct NameRow(pub Entity, Entity, Option<Entity>);

impl NameRow {
    /// Remember the button so an unknown deck leaves no empty setting.
    pub(super) fn with_button(mut self, button: Entity) -> Self {
        self.2 = Some(button);
        self
    }

    /// The table measures the outer node after public facts are attached.
    pub fn table_width(self, commands: &mut Commands, scale: f32, wide: bool) {
        commands
            .entity(self.1)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.width = px((if wide { WIDTH } else { NARROW }) * scale);
            });
        if let Some(book) = self.2 {
            commands
                .entity(book)
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.left = px((if wide { 384. } else { 164. }) * scale);
                    n.top = px(((if wide { FOOT } else { 194. })
                        - if scale > 1. { 20. } else { 15. })
                        * scale);
                });
        }
    }
}

impl NameRow {
    /// Keep a full line for the tag. A sparse contact has only the portrait and foot.
    pub fn arrange(self, commands: &mut Commands, scale: f32, has_deck: bool, has_record: bool) {
        commands
            .entity(self.0)
            .entry::<Node>()
            .and_modify(move |mut row| {
                row.top = px(if !has_record && has_deck { 65. } else { 18. } * scale);
            });
    }
}

/// Measure the full name first. Only the smallest type can acquire an ellipsis.
#[derive(Component)]
pub struct FullName {
    size: f32,
    full: String,
}

/// Shrink in one step after layout, before letting the kit measure a shorter line.
pub fn fit_names(
    mut commands: Commands,
    mut names: Query<
        (
            Entity,
            &FullName,
            &ChildOf,
            &bevy::text::TextLayoutInfo,
            &mut TextFont,
        ),
        Changed<bevy::text::TextLayoutInfo>,
    >,
    boxes: Query<&ComputedNode>,
) {
    for (entity, name, parent, layout, mut font) in &mut names {
        let Ok(bounds) = boxes.get(parent.parent()) else {
            continue;
        };
        if bounds.size().x <= 0. || layout.size.x <= 0. {
            continue;
        }
        if layout.size.x > bounds.size().x {
            let ratio = (bounds.size().x / layout.size.x).max(0.8);
            font.font_size = bevy::text::FontSize::Px(name.size * ratio);
            commands
                .entity(entity)
                .insert(baylee_client_kit::elide::ElideText::new(&name.full));
        }
        commands.entity(entity).remove::<FullName>();
    }
}

/// The portrait, name, discriminator and optional model.
pub fn identity(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    disc: Entity,
    name: &str,
    detail: Option<String>,
    scale: f32,
) -> NameRow {
    let line = commands
        .spawn((
            Node {
                column_gap: px(9. * scale),
                ..area(LEFT, 18., RIGHT - LEFT, 72., scale)
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    commands.entity(line).add_child(disc);
    let (name, tag) = crate::rank_art::table::name_parts(name);
    let title = commands
        .spawn((
            Node {
                width: px((RIGHT - LEFT - 81.) * scale),
                height: px(66. * scale),
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(line),
        ))
        .id();
    let size = 16. * scale;
    let font = tf_bold(fonts, size);
    let text = commands
        .spawn((
            FullName {
                full: name.clone(),
                size: size * baylee_client_kit::fonts::UI_SCALE,
            },
            Text::new(&name),
            font,
            TextLayout::no_wrap(),
            TextColor(palette::DIALOG_INK),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(title),
        ))
        .id();
    commands.entity(text).insert((
        baylee_client_kit::hint::HoverHint(name.clone()),
        super::super::Hint(name.clone()),
        bevy::picking::hover::PickingInteraction::default(),
        Pickable::default(),
    ));
    if let Some(tag) = tag {
        commands.spawn((
            Text::new(tag),
            tf(fonts, 11. * scale),
            TextLayout::no_wrap(),
            TextColor(TAG),
            Pickable::IGNORE,
            ChildOf(title),
        ));
    }
    if let Some(detail) = detail {
        let sub = commands
            .spawn((
                Node {
                    column_gap: px(4. * scale),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(title),
            ))
            .id();
        commands.spawn((
            Text::new(super::glyph::AI_MODEL.to_string()),
            super::table_icon_tf(fonts, super::glyph::AI_MODEL, 11. * scale),
            TextColor(palette::CANDLE),
            Pickable::IGNORE,
            ChildOf(sub),
        ));
        commands.spawn((
            Text::new(detail),
            tf(fonts, 10. * scale),
            TextColor(MUTED),
            Pickable::IGNORE,
            ChildOf(sub),
        ));
    }
    NameRow(line, parent, None)
}

/// A link to the same player in the visitor’s book.
pub fn book(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    handle: String,
    lang: Lang,
    scale: f32,
    handle_is_shortcut: bool,
) -> Entity {
    let label = super::Phrase::RankedPlayerProfile.text(lang);
    let mut spoken = accesskit::Node::new(accesskit::Role::Button);
    spoken.set_label(label.to_owned());
    let button = commands
        .spawn((
            BookLink(handle),
            crate::ui_button::UiButton,
            crate::shellkit::pointer::Clickable,
            bevy::a11y::AccessibilityNode(spoken),
            Node {
                border_radius: BorderRadius::all(px(7. * scale)),
                border: UiRect::all(px(1)),
                justify_content: JustifyContent::Center,
                column_gap: px(5. * scale),
                ..area(
                    384.,
                    FOOT - if scale > 1. { 20. } else { 15. },
                    96.,
                    if scale > 1. { 40. } else { 30. },
                    scale,
                )
            },
            BorderColor::all(palette::CANDLE.with_alpha(0.52)),
            BackgroundColor(palette::CANDLE.with_alpha(0.11)),
            ChildOf(parent),
            Pickable::default(),
        ))
        .id();
    // Two facing leaves with a narrow gutter.
    let pages = commands
        .spawn((
            Node {
                column_gap: px(scale),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(button),
        ))
        .id();
    for right in [false, true] {
        let r = px(2. * scale);
        let square = px(0);
        let radius = if right {
            BorderRadius::new(r, square, square, r)
        } else {
            BorderRadius::new(square, r, r, square)
        };
        commands.spawn((
            Node {
                width: px(7. * scale),
                height: px(12. * scale),
                border_radius: radius,
                border: UiRect::bottom(px(scale)),
                ..default()
            },
            BorderColor::all(palette::DIALOG_INK),
            BackgroundColor(palette::CANDLE),
            Pickable::IGNORE,
            ChildOf(pages),
        ));
    }
    if handle_is_shortcut {
        commands.spawn((
            Text::new(super::Phrase::PlayerCardBook.text(lang)),
            TextLayout::no_wrap(),
            tf_bold(fonts, 10. * scale),
            TextColor(palette::DIALOG_INK),
            Pickable::IGNORE,
            ChildOf(button),
        ));
        commands.spawn((
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(3. * scale)),
                padding: UiRect::horizontal(px(3. * scale)),
                ..default()
            },
            BorderColor::all(MUTED.with_alpha(0.6)),
            Shortcut,
            Text::default(),
            tf_bold(fonts, 10. * scale),
            TextColor(palette::DIALOG_INK),
            Pickable::IGNORE,
            ChildOf(button),
        ));
    }
    button
}
