//! The switch beside a question's answers that remembers what is answered
//! there (`crate::recall`): a mark, its words with the key, and its state.
//! It belongs to the question, so it stands in the answers' row and comes and
//! goes with it.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;

/// Font Awesome Free's `toggle-on` and `toggle-off`: the state, as a switch
/// draws it.
const TOGGLE_ON: char = '\u{f205}';
const TOGGLE_OFF: char = '\u{f204}';
/// The marks' size, and the room each takes in the measured width.
const MARK_PT: f32 = 13.0;
const MARK_W: f32 = 16.0;
const STATE_W: f32 = 18.0;

/// How much wider the switch is than its label: its mark, its state and the
/// gaps between the three.
pub(super) const fn extra_width() -> f32 {
    MARK_W + CAP_GAP + STATE_W + CAP_GAP
}

/// The switch. The press is an answer button's, because it stands in a
/// question of this seat's own.
pub(super) fn remember(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
    (label, cap): (&str, Option<&str>),
    on: bool,
) -> Entity {
    let icon = cell(commands, MARK_W);
    let mark = icon_glyph(commands, fonts, glyph::BOOKMARK, MARK_PT, lit(on));
    commands.entity(icon).add_child(mark);
    let button = frame(commands, fonts, controls, icon, (label, cap), on);
    commands.entity(button).insert((
        PromptButton {
            action: PromptAction::Remember,
            decision_id: None,
        },
        crate::ui_button::UiButton,
        crate::hud::Hint(Phrase::RecallChipHint.text(lang).to_string()),
    ));
    button
}

/// The ink of the marks.
const fn lit(on: bool) -> Color {
    if on {
        palette::CANDLE
    } else {
        palette::LEDGE_SOFT
    }
}

/// Its body: its mark, its label with the key it answers to, and its state.
fn frame(
    commands: &mut Commands,
    fonts: &UiFonts,
    controls: Controls,
    icon: Entity,
    (label, cap): (&str, Option<&str>),
    on: bool,
) -> Entity {
    // On: the shelf's dark key with a candle edge and candle marks, "this
    // is live". Off: a ghost, a hairline and the quiet ink of the row.
    let (fill, edge, ink) = if on {
        (palette::DOCK_GROUND, palette::CANDLE, palette::DOCK_INK)
    } else {
        (Color::NONE, palette::DIALOG_LINE, palette::LEDGE_SOFT)
    };
    let height = if controls.gestures {
        controls.hit
    } else {
        BUTTON_H
    };
    let size = controls.size(LABEL_PT);
    let button = commands
        .spawn((
            Node {
                height: px(height),
                flex_shrink: 1.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(CAP_GAP),
                padding: UiRect::axes(px(BUTTON_PAD_X), px(BUTTON_PAD_Y)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(if controls.gestures { 7 } else { 4 })),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(edge),
            if on {
                Feel::new(palette::DOCK_GROUND)
            } else {
                Feel::rising_to(Color::NONE, palette::DIALOG_LIT)
            },
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(label),
            tf_bold(fonts, size),
            TextLayout::no_wrap(),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let state = cell(commands, STATE_W);
    let toggle = icon_glyph(
        commands,
        fonts,
        if on { TOGGLE_ON } else { TOGGLE_OFF },
        MARK_PT + 2.0,
        lit(on),
    );
    commands.entity(state).add_child(toggle);
    if let Some(legend) = cap {
        let (fill, edge, ink) = Weight::Secondary.cap_colours();
        let key = keycap(commands, fonts, legend, fill, ink, edge, CAP_PT);
        commands.entity(button).add_child(key);
    }
    commands.entity(button).add_children(&[icon, words, state]);
    button
}

/// A fixed-width box a mark stands centred in, so a lit and an unlit
/// switch are the same width.
fn cell(commands: &mut Commands, width: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: px(width),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// One glyph of the icon face.
fn icon_glyph(commands: &mut Commands, fonts: &UiFonts, mark: char, pt: f32, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            table_icon_tf(fonts, mark, pt),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}
