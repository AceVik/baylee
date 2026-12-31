//! The shared face of the player card. Its public record has a fixed
//! footprint, so a late answer cannot move the seat or the book button.
use super::{Lang, Pickable, UiFonts, palette, tf, tf_bold};
use bevy::prelude::*;

/// Width at the desktop reading scale.
pub const WIDTH: f32 = 460.;
/// Height before the touch controls.
pub const HEIGHT: f32 = 264.;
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
            min_height: px((if pinned { 326. } else { HEIGHT }) * scale),
            border_radius: BorderRadius::all(px(crate::shellkit::tokens::RADIUS_PANEL * scale)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::new(
                px(15. * scale),
                px(15. * scale),
                px(186. * scale),
                px(9. * scale),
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
pub struct NameRow(pub Entity);

impl NameRow {
    /// Centre the name when there is no record beneath it or deck beside it.
    pub fn arrange(self, commands: &mut Commands, scale: f32, has_deck: bool, has_record: bool) {
        commands
            .entity(self.0)
            .entry::<Node>()
            .and_modify(move |mut row| {
                row.left = px(if has_deck || has_record { 16. } else { 125. } * scale);
                row.top = px(if has_record { 13. } else { 62. } * scale);
            });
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
                ..area(16., 13., 213., 68., scale)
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
                width: px(140. * scale),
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
    let wide = name
        .chars()
        .any(|c| matches!(u32::from(c),0x3000..=0x9fff|0xac00..=0xd7af));
    let size = match name.chars().count() {
        0..=7 if wide => 14.,
        _ if wide => 10.5,
        0..=10 => 18.,
        11..=18 => 14.,
        _ => 11.,
    };
    let text = commands
        .spawn((
            Text::new(name),
            tf_bold(fonts, size * scale),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            TextColor(palette::DIALOG_INK),
            Pickable::IGNORE,
            ChildOf(title),
        ))
        .id();
    if let Some(tag) = tag {
        commands.spawn((
            TextSpan::new(format!("\n{tag}")),
            tf(fonts, 10.5 * scale),
            TextColor(TAG),
            Pickable::IGNORE,
            ChildOf(text),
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
    NameRow(line)
}

/// A link to the same player in the visitor’s book.
pub fn book(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    handle: String,
    lang: Lang,
    scale: f32,
) {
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
                ..area(378., 214., 66., 35., scale)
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
    commands.spawn((
        Shortcut,
        Text::default(),
        tf_bold(fonts, 11. * scale),
        TextColor(palette::DIALOG_INK),
        Pickable::IGNORE,
        ChildOf(button),
    ));
}
