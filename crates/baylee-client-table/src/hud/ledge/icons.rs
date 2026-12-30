//! The shelf's icon buttons: the hand's sort tools at its left end, the two
//! standing orders, the doors and the burger at its right.
//!
//! One square, one ground, one mark and no word (owner, 26.12.2026). What the
//! word said is in the tooltip ([`tip`]), and the same words name the button
//! to a screen reader, so an icon never stands without a name.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use crate::ui_button::UiButton;
use baylee_client_core::prefs::Action;
use bevy::a11y::AccessibilityNode;

/// A button's side: an answer's height, so everything pressed on the shelf
/// stands on one line.
pub(super) const ICON: f32 = BUTTON_H;

/// Between two of them.
pub(super) const ICON_GAP: f32 = 6.0;

/// The mark's size: half its button. At 12 the digits and letters of the two
/// sort orders ran together on a screen of one pixel to the point.
const ICON_PT: f32 = 14.0;

/// How a button stands there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// A door that is shut, an order or a standing order that is not the one.
    Quiet,
    /// A door whose panel is up.
    Open,
    /// A standing order that is on, and the order the hand stands in: lit
    /// ground, a ring twice the hairline, and the mark at full strength. The
    /// ring and the strength say it without the colour.
    On,
    /// A door a question holds: there, and not now.
    Held,
}

impl Look {
    /// On for a standing order that is.
    pub(super) const fn lit(on: bool) -> Self {
        if on { Self::On } else { Self::Quiet }
    }

    /// The ground of a door, by whether its panel is up.
    pub(super) const fn door(open: bool) -> Self {
        if open { Self::Open } else { Self::Quiet }
    }

    pub(super) const fn ground(self) -> Color {
        match self {
            Self::Quiet | Self::Held => palette::DIALOG,
            Self::Open | Self::On => palette::DIALOG_LIT,
        }
    }

    pub(super) const fn edge(self) -> Color {
        match self {
            Self::On => palette::CANDLE,
            _ => palette::DIALOG_LINE,
        }
    }

    pub(super) const fn rim(self) -> f32 {
        match self {
            Self::On => 2.0,
            _ => 1.0,
        }
    }

    /// The mark's ink. A held one is [`palette::LEDGE_DEAD`], held to 3 : 1:
    /// present, and nothing to attend to. It was the ledge's own soft ink for
    /// one build, which is brighter than a free button's.
    pub(super) const fn ink(self) -> Color {
        match self {
            Self::Quiet | Self::Open => palette::DIALOG_SOFT,
            Self::On => palette::CANDLE,
            Self::Held => palette::LEDGE_DEAD,
        }
    }
}

/// The key that does what the button does, as the player bound it. A finger
/// has no keys, so it is told of none.
pub(super) fn key(
    prefs: Option<&crate::prefs::Prefs>,
    controls: Controls,
    action: Action,
) -> Option<String> {
    let chord = prefs?.keymap().chords(action).first();
    chord
        .filter(|_| !controls.gestures)
        .map(baylee_client_core::prefs::Chord::display)
}

/// A button's tooltip and its accessible name, from the same words: the name
/// with its key on the first line, and what it says about itself under it.
pub(super) fn tip(
    lang: Lang,
    name: &str,
    key: Option<&str>,
    says: &str,
) -> (crate::hud::Hint, AccessibilityNode) {
    let first = key.map_or_else(
        || name.to_owned(),
        |key| Phrase::ShelfTipKeyed.fill(lang, &[name, key]),
    );
    let mut spoken = accesskit::Node::new(accesskit::Role::Button);
    spoken.set_label(name);
    spoken.set_description(says.replace('\n', " "));
    if let Some(key) = key {
        spoken.set_keyboard_shortcut(key);
    }
    (
        crate::hud::Hint(format!("{first}\n{says}")),
        AccessibilityNode(spoken),
    )
}

/// One button. The caller adds what it does and what it is called ([`tip`]).
pub(super) fn icon_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    controls: Controls,
    mark: char,
    look: Look,
) -> Entity {
    let ink = icon_ink(commands, fonts, mark, controls.mark(ICON_PT), look);
    let button = commands
        .spawn((
            Node {
                width: px(controls.icon()),
                height: px(controls.icon_tall()),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(look.rim())),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(look.ground()),
            BorderColor::all(look.edge()),
            Pickable::default(),
        ))
        .id();
    commands.entity(button).add_child(ink);
    if look == Look::Open {
        commands.entity(button).insert(crate::hud::hint::MenuOpen);
    }
    if look == Look::Held {
        commands
            .entity(button)
            .insert(crate::shellkit::surfaces::elevation_control_disabled());
    } else {
        commands.entity(button).insert((
            crate::shellkit::surfaces::elevation_control(),
            UiButton,
            Feel::new(look.ground()),
            crate::ambience::FeelShadow,
        ));
        if controls.gestures && !controls.phone {
            let reach = reach(commands, controls);
            commands.entity(button).add_children(&reach);
        }
    }
    button
}

/// One glyph in a button's ink.
pub(super) fn icon_ink(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    pt: f32,
    look: Look,
) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            table_icon_tf(fonts, mark, pt),
            TextColor(look.ink()),
            Pickable::IGNORE,
        ))
        .id()
}

/// What a finger reaches a button by beside its face, down to a finger's
/// height: the shelf's band over and under it, and the hand's margin below
/// the shelf. That second part stands under everything else on the screen,
/// the seats' bars (`-1`) too, so a card of a hand that runs this far is
/// still the card.
fn reach(commands: &mut Commands, controls: Controls) -> [Entity; 2] {
    let part = |top: f32, height: f32| {
        (
            Reach,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(top),
                height: px(height),
                ..default()
            },
        )
    };
    let shelf = hand::LEDGE_H;
    let below = (controls.hit - shelf).max(0.0);
    [
        commands.spawn(part(-LEDGE_PAD_Y, shelf)).id(),
        commands
            .spawn((part(shelf - LEDGE_PAD_Y, below), GlobalZIndex(-2)))
            .id(),
    ]
}

/// A button's [`reach`].
#[derive(Component)]
pub(in crate::hud) struct Reach;
