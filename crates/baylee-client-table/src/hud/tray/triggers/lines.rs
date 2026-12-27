//! The two captions between which the rows run: what resolves first and what
//! resolves last. They stand still while the rows scroll.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;

/// The caption over the rows, or under them.
pub(super) fn spawn_edge(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    first: bool,
) -> Entity {
    let phrase = if first {
        Phrase::TriggerOrderResolvesFirst
    } else {
        Phrase::TriggerOrderResolvesLast
    };
    let glyph = if first { '\u{f0d8}' } else { '\u{f0d7}' };
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: look.px(GAP),
                padding: UiRect::axes(look.px(SIDE), look.px(if look.short { 1.0 } else { 4.0 })),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let rail = commands
        .spawn((
            Node {
                width: look.px(look.rail()),
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let glyph = mark(commands, drawn.pen(look), glyph, 11.0, palette::CANDLE);
    commands.entity(rail).add_child(glyph);
    let words = say(
        commands,
        drawn.pen(look),
        phrase.text(drawn.lang),
        (11.5, SOFT),
        false,
        false,
    );
    commands.entity(row).add_children(&[rail, words]);
    row
}
