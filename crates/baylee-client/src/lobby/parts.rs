//! Pieces the Play, Decks and room screens share (WP2, WP3), built on the
//! shell kit: an icon button, the deck tile with its art band and credit,
//! a badge, a section label, the footer's key hint, and the clock.

use crate::hud::{icon_tf, tf, tf_bold};
use crate::shellkit::controls::{self, Kit};
use crate::shellkit::{Role, px_fixed, tokens};
use baylee_client_core::i18n::Lang;
use baylee_client_core::lobby::shelf::DeckArt;
use bevy::prelude::*;

/// Font Awesome's `⋯`.
pub(super) const ELLIPSIS: char = '\u{f141}';
/// Font Awesome's star: a favourite.
pub(super) const STAR: char = '\u{f005}';
/// Font Awesome's lock: a password on a table.
pub(super) const LOCK: char = '\u{f023}';
/// Font Awesome's warning triangle: the format warning (S-4).
pub(super) const WARNING: char = '\u{f071}';

/// A glyph button in a 44-px hit area (under a pointer, the control's
/// height).
pub(super) fn icon_button(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    action: impl Bundle,
) -> Entity {
    let mark = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let face = commands
        .spawn((
            Role::Button,
            Node {
                min_width: px_fixed(kit.m.control),
                min_height: px_fixed(kit.m.control),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            BorderColor::all(tokens::BORDER),
        ))
        .id();
    controls::attach_live_feel(
        commands,
        kit.look(),
        face,
        tokens::CONTROL,
        controls::Weight::Secondary,
    );
    commands.entity(face).add_child(mark);
    controls::hit(commands, kit, face, action)
}

/// A menu button: the kit's button with a caret after its words, in the
/// icon face (the interface's faces have no `▾`). The caret stands in the
/// button's face, not in its label, so the label keeps its budget.
pub(super) fn menu_button(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    weight: controls::Weight,
    action: impl Bundle,
) -> Entity {
    menu_button_open(commands, kit, text, weight, false, action)
}

/// Like [`menu_button`], flipping the chevron up while the disclosure or menu
/// it controls is `open`.
pub(super) fn menu_button_open(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    weight: controls::Weight,
    open: bool,
    action: impl Bundle,
) -> Entity {
    let wrapper = controls::button(
        commands,
        kit,
        text,
        weight,
        controls::Live::Yes,
        None,
        action,
    );
    let glyph = if open {
        crate::hud::glyph::CHEVRON_UP
    } else {
        crate::hud::glyph::CHEVRON_DOWN
    };
    let caret = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.85),
            TextColor(tokens::MUTED),
            Node {
                margin: UiRect::left(kit.m.px(6.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.queue(move |world: &mut World| {
        let face = world
            .get::<Children>(wrapper)
            .and_then(|children| children.first().copied());
        if let Some(face) = face
            && let Ok(mut face) = world.get_entity_mut(face)
        {
            face.add_child(caret);
        }
    });
    wrapper
}

/// A small pill of text: a badge on a tile or a row ("next game", "2/4
/// seats").
pub(super) fn badge(commands: &mut Commands, kit: Kit, text: &str, ink: Color) -> Entity {
    let pill = commands
        .spawn((
            Role::Tag,
            Node {
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(2.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(ink.with_alpha(0.55)),
            BackgroundColor(ink.with_alpha(0.10)),
            Pickable::IGNORE,
        ))
        .id();
    let words = controls::label(commands, kit, text, kit.m.small, ink);
    commands.entity(pill).add_child(words);
    pill
}

/// A badge led by a glyph in the icon face (a lock, a warning).
pub(super) fn badge_with(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    text: &str,
    ink: Color,
) -> Entity {
    let pill = badge(commands, kit, text, ink);
    let mark = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.85),
            TextColor(ink),
            Node {
                margin: UiRect::right(kit.m.px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(pill).insert_children(0, &[mark]);
    commands
        .entity(pill)
        .entry::<Node>()
        .and_modify(|mut n| n.align_items = AlignItems::Center);
    pill
}

/// A line led by a glyph in the icon face: the format warning before a
/// Join (S-4), in gold.
pub(super) fn glyph_line(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    text: &str,
    ink: Color,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.85),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let words = line(commands, kit, text, kit.m.small, ink);
    commands.entity(row).add_children(&[mark, words]);
    row
}

/// A line of `size` led by a glyph in the icon face: a deck's commanders
/// behind their crown, its record behind the cup. The interface's face has
/// no such glyphs, so one written into the words is drawn as a gap (the
/// tiles' subtitles stood indented by it, owner 19.11.2026).
pub(super) fn marked_line(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    text: &str,
    size: f32,
    ink: Color,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                column_gap: kit.m.px(5.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, size * 0.8),
            TextColor(ink),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // The words as `line` draws them, with a text node's own least width: a
    // least width of nothing broke "General Tazri" after every word.
    let words = line(commands, kit, text, size, ink);
    commands.entity(row).add_children(&[mark, words]);
    row
}

/// A thin bar `share` (0..=1) full, `width` wide: a badge's way to its next
/// tier, a newcomer's placement games. Drawn once; it never animates its
/// width, so nothing beside it moves.
pub(super) fn meter(
    commands: &mut Commands,
    kit: Kit,
    share: f32,
    width: Val,
    ink: Color,
) -> Entity {
    let track = commands
        .spawn((
            Node {
                width,
                height: kit.m.px(4.0),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(kit.m.px(2.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            Pickable::IGNORE,
        ))
        .id();
    let fill = commands
        .spawn((
            Node {
                width: Val::Percent(100.0 * share.clamp(0.0, 1.0)),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(kit.m.px(2.0)),
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(fill);
    track
}

/// The medal of a ranking's first three places: gold, silver, bronze.
pub(super) fn medal(place: usize) -> Option<Color> {
    match place {
        1 => Some(tokens::GOLD),
        2 => Some(tokens::SILVER),
        3 => Some(tokens::BRONZE),
        _ => None,
    }
}

/// A place in a ranking, `width` wide: its number, with the medal before it
/// on the first three. Every ranking draws its places with it, so a leader
/// reads the same on a task's board and on the ranked ladder.
pub(super) fn place_cell(
    commands: &mut Commands,
    kit: Kit,
    place: usize,
    width: Val,
    size: f32,
    ink: Color,
) -> Entity {
    let cell = commands
        .spawn((
            Node {
                width,
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let metal = medal(place);
    let mark = commands
        .spawn((
            Text::new(metal.map_or_else(String::new, |_| crate::hud::glyph::MEDAL.to_string())),
            icon_tf(kit.fonts, size * 0.9),
            TextColor(metal.unwrap_or(Color::NONE)),
            Node {
                width: px(size),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cell).add_child(mark);
    let number = commands
        .spawn((
            Text::new(place.to_string()),
            if metal.is_some() {
                tf_bold(kit.fonts, size)
            } else {
                tf(kit.fonts, size)
            },
            TextColor(metal.unwrap_or(ink)),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cell).add_child(number);
    cell
}

/// A number behind its glyph with its name under it, one of a row of equal
/// cells: the statistics of a task, of a ranked standing.
pub(super) fn stat(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    icon: char,
    value: &str,
    name: &str,
) {
    let cell = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: kit.m.px(2.0),
                padding: UiRect::axes(kit.m.space(1), kit.m.space(1)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.45)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    let number = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((
                Text::new(icon.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.text * 0.9),
                TextColor(tokens::ACCENT),
                Pickable::IGNORE,
            ));
            line.spawn((
                Text::new(value),
                tf_bold(kit.fonts, kit.m.head),
                TextColor(tokens::INK),
                Pickable::IGNORE,
            ));
        })
        .id();
    let name = commands
        .spawn((
            Text::new(name),
            tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            TextLayout::default().with_justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cell).add_children(&[number, name]);
    commands.entity(root).add_child(cell);
}

/// A container's title, as the sign-in card wears it: the glyph on a
/// glowing emblem, the title bold beside it, and a short accent bar under
/// the title. The sign-in and gateway cards and the lobby's main panels
/// (tables, replays, ranked) share it, so a container's head reads one way
/// everywhere. Returns the lockup and the title's own text, for a head that
/// rewrites its words in place.
pub(super) fn title_lockup(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    title: &str,
) -> (Entity, Entity) {
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let badge_bg = kit.look().plate.on.with_alpha(0.92);
    let badge_rim = tokens::ACCENT.with_alpha(0.50);
    let badge = commands
        .spawn((
            Node {
                width: px_fixed(30.0),
                height: px_fixed(30.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(badge_bg),
            BorderColor::all(badge_rim),
            BoxShadow(vec![ShadowStyle {
                color: tokens::ACCENT.with_alpha(0.24),
                x_offset: px_fixed(0.0),
                y_offset: px_fixed(0.0),
                spread_radius: px_fixed(0.5),
                blur_radius: px_fixed(10.0),
            }]),
            crate::shellkit::sheen::Sheen,
            Pickable::IGNORE,
        ))
        .id();
    let badge_icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.96),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(badge).add_child(badge_icon);

    let title_col = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px_fixed(3.0),
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(title),
            crate::hud::tf_bold(kit.fonts, kit.m.head),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let accent_bar = commands
        .spawn((
            Node {
                width: px_fixed(32.0),
                height: px_fixed(2.0),
                border_radius: BorderRadius::all(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(tokens::ACCENT.with_alpha(0.72)),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(title_col)
        .add_children(&[words, accent_bar]);
    commands.entity(row).add_children(&[badge, title_col]);
    (row, words)
}

/// A section's caption: small capitals in muted ink ("YOUR NEXT GAME").
pub(super) fn caption(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    commands
        .spawn((
            Text::new(text.to_uppercase()),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id()
}

/// A line of text that wraps.
pub(super) fn line(commands: &mut Commands, kit: Kit, text: &str, size: f32, ink: Color) -> Entity {
    crate::shellkit::text::wrapping(commands, kit, text, size, ink)
}

/// The plate that marks a deck with something against it, wherever a deck
/// stands: gold, with the warning triangle dark on it.
pub(super) fn warning_plate(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Node {
                width: kit.m.px(30.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::left(kit.m.px(10.)),
                ..default()
            },
            BackgroundColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(WARNING.to_string()),
            icon_tf(kit.fonts, kit.m.scaled(20.)),
            TextColor(tokens::OPAQUE),
            Pickable::IGNORE,
        ))
        .id()
}

/// A row of nodes with a gap, wrapping where it must.
pub(super) fn row(commands: &mut Commands, kit: Kit, wrap: bool) -> Entity {
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px_fixed(kit.m.gap),
                row_gap: px_fixed(kit.m.gap * 0.5),
                flex_wrap: if wrap {
                    FlexWrap::Wrap
                } else {
                    FlexWrap::NoWrap
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A node that takes the room left in a row.
pub(super) fn grow(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

use crate::shellkit::surfaces::identity_colours as identity_colour;

/// One mana key for the library and embedded pickers. Keep the hit box
/// stable across selection. The tick remains legible without colour.
pub(super) fn mana_toggle(
    commands: &mut Commands,
    kit: Kit,
    (letter, label): (char, baylee_client_core::i18n::Phrase),
    on: bool,
    press: super::Press,
) -> Entity {
    use crate::ambience::{Feel, FeelBorder};
    let (fill, ink) = identity_colour(letter);
    let side = kit.m.scaled(28.).max(24.);
    let rim = if on {
        tokens::ACCENT
    } else {
        fill.with_alpha(0.52)
    };
    let ground = if on { fill } else { tinted(fill, 0.79) };
    let face = commands
        .spawn((
            Role::Toggle,
            Node {
                width: px_fixed(side),
                height: px_fixed(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(if on { 2. } else { 1. })),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
            Feel::tinting_to(ground, fill),
            FeelBorder {
                rest: rim,
                hot: tokens::INK,
                press: tokens::ACCENT,
            },
            crate::shellkit::surfaces::elevation_control(),
        ))
        .id();
    let symbol = crate::manaui::spawn_mark_on(commands, kit.fonts, letter, side - 5., ink);
    commands.entity(face).add_child(symbol);
    if on {
        commands.entity(face).with_child((
            Node {
                position_type: PositionType::Absolute,
                bottom: px_fixed(-4.),
                right: px_fixed(-4.),
                width: px_fixed(13.),
                height: px_fixed(13.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::ACCENT),
            Pickable::IGNORE,
            children![(
                Text::new(crate::hud::glyph::CHECK.to_string()),
                icon_tf(kit.fonts, 9.),
                TextColor(tokens::INK_ON_LIGHT),
                Pickable::IGNORE,
            )],
        ));
    }
    let hit = controls::hit(
        commands,
        kit,
        face,
        (
            press,
            super::hint::HoverHint(label.text(kit.lang()).to_owned()),
            crate::shellkit::focus::Current(on),
        ),
    );
    if !kit.m.touch() {
        commands
            .entity(hit)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.min_width = px_fixed(side + 6.);
                n.min_height = px_fixed(side + 6.);
            });
    }
    hit
}

/// The colour identity as its Mana-font symbols (`manaui::spawn_identity`).
pub(super) fn identity_discs(commands: &mut Commands, kit: Kit, identity: &str) -> Entity {
    let side = 16.0_f32.max(kit.m.scaled(16.0));
    crate::manaui::spawn_identity(commands, kit.fonts, identity, side, kit.m.px(3.0))
}

/// The identity gradient behind a band: its first colour fading to its
/// last, faint enough that ink on it keeps its contrast.
pub(super) fn identity_gradient(identity: &str) -> BackgroundGradient {
    let first = identity.chars().next().unwrap_or('C');
    let last = identity.chars().last().unwrap_or('C');
    BackgroundGradient::from(LinearGradient::to_right(vec![
        tinted(identity_colour(first).0, 0.18).into(),
        tinted(identity_colour(last).0, 0.08).into(),
    ]))
}

/// The opaque ground a band is drawn in: `share` of the colour over the
/// tile's own dark, mixed here rather than blended, so the name and the
/// credit on it keep their contrast (ink 7 : 1, muted 4.5 : 1) under a white
/// identity too.
pub(super) fn tinted(colour: Color, share: f32) -> Color {
    let ground = tokens::OPAQUE.to_srgba();
    let colour = colour.to_srgba();
    let mix = |a: f32, b: f32| a + (b - a) * share;
    Color::srgb(
        mix(ground.red, colour.red),
        mix(ground.green, colour.green),
        mix(ground.blue, colour.blue),
    )
}

/// The art band's picture and its credit under it: Scryfall's `art_crop`,
/// whole (`width` × `height` keep its 626 × 457 aspect), and a brush and artist
/// in small muted ink. Nothing is drawn on the picture (#274).
pub(super) fn art_with_credit(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    art: &DeckArt,
    width: f32,
) -> Entity {
    // At least the picture's width, and wider under a longer name: pinned to
    // the picture (10.11.2026) the credit broke into three lines under a
    // 74-px thumbnail and ran out of its ground under a 58-px one.
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(3.0),
                min_width: kit.m.px(width),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let picture = art_picture(commands, kit, art, width);
    let ground = art_credit(commands, kit, lang, art);
    commands.entity(column).add_children(&[picture, ground]);
    column
}

/// The picture alone: Scryfall's `art_crop`, whole, `width` wide. Whoever
/// draws it draws [`art_credit`] with it (a deck tile, whose credit is a
/// line of the tile and not of the picture's column).
pub(super) fn art_picture(commands: &mut Commands, kit: Kit, art: &DeckArt, width: f32) -> Entity {
    // 626 × 457: the crop's own aspect, so nothing is cut or stretched.
    let height = width * 457.0 / 626.0;
    super::thumbnails::art_band(commands, &art.url, kit.m.px(width), kit.m.px(height))
}

/// One full line, with a pixel of padding above and below. An integral
/// height also keeps adjacent grid rows aligned before the credit arrives.
pub(super) fn credit_height(kit: Kit) -> Val {
    px_fixed((kit.m.small * 1.5).ceil() + 2.0)
}

/// The picture's credit: one line on its own dark ground,
/// as wide as its words and never wider than what holds it (a name longer
/// than that is cut at the ground's edge, not broken into lines).
pub(super) fn art_credit(commands: &mut Commands, kit: Kit, _lang: Lang, art: &DeckArt) -> Entity {
    let brush = commands
        .spawn((
            Text::new(crate::hud::glyph::ARTIST.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.78),
            TextColor(tokens::GOLD),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let credit = commands
        .spawn((
            Role::Credit,
            Text::new(art.artist.trim()),
            crate::buildui::ElideText::new(art.artist.trim()),
            crate::hud::tf_italic(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let clip = commands
        .spawn((
            Node {
                min_width: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(clip).add_child(credit);
    // The credit stands on its own dark ground: a docked panel's leather and
    // a light identity band are both too bright for muted ink (4.5 : 1,
    // measured by `baylee-tools shell screens`).
    let ground = commands
        .spawn((
            Node {
                align_self: AlignSelf::FlexStart,
                align_items: AlignItems::Center,
                height: credit_height(kit),
                column_gap: kit.m.px(5.0),
                padding: UiRect::axes(px_fixed(5.0), px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(4.0)),
                max_width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 1.0,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::OPAQUE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(ground).add_children(&[brush, clip]);
    ground
}

/// Now, in unix seconds (`web_time`: the browser's clock on wasm).
pub(super) fn now_secs() -> u64 {
    u64::try_from(crate::wallclock::unix()).unwrap_or(0)
}

/// The device's offset east of UTC now, in seconds; 0 where the platform
/// will not say it.
pub(super) fn local_offset() -> i32 {
    crate::wallclock::offset()
}

/// Now on the device's own clock, "14:05", the way the game log says a
/// line's time (#300); UTC where the platform will not say its offset.
pub(super) fn local_hh_mm() -> String {
    let unix = i64::try_from(now_secs()).unwrap_or(0);
    let Ok(utc) = time::OffsetDateTime::from_unix_timestamp(unix) else {
        return String::new();
    };
    let at = time::UtcOffset::local_offset_at(utc).map_or(utc, |offset| utc.to_offset(offset));
    format!("{:02}:{:02}", at.hour(), at.minute())
}

/// One line even when a long title or signature arrives from Central later.
/// The clipping cell takes the room its row leaves, and the ellipsis is
/// measured against that cell.
pub(in crate::lobby) fn clipped_line(
    commands: &mut Commands,
    text: &str,
    font: TextFont,
    ink: Color,
) -> Entity {
    let clip = commands
        .spawn((
            Node {
                min_width: px_fixed(0.0),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(text),
            crate::buildui::ElideText::new(text),
            TextLayout::no_wrap(),
            font,
            TextColor(ink),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(clip).add_child(label);
    clip
}
