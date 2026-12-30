//! The lines of the sheet: its prose, its labels, the search box.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;

/// A line of a dialog's prose.
///
/// The same bracket rule the parchment sheets use — `prose::bracketed` greys
/// what a sentence says in brackets — in the dialog's own two inks. It was
/// not `overlay::slip_text`, which carried a warm shadow to lift ink off
/// parchment and greyed its asides in [`palette::SLIP_ASIDE`]: both belonged
/// to the sheet rather than to this panel, and ink on a dark ground needs no
/// shadow to be a stroke. That function went with the prompt slip in §10.2
/// step 6; `ledge::sentence` is the dialog register's version of the same
/// idea, and this one stays separate from it because a graveyard is *listed*
/// on a panel where a question is *asked* on one.
pub(super) fn dialog_text(
    commands: &mut Commands,
    fonts: &UiFonts,
    text: &str,
    size: f32,
    ink: Color,
) -> Entity {
    dialog_line(commands, fonts, text, size, ink, tf)
}

/// Question prose wraps inside the sheet and uses the shared Mana-font spans.
pub(super) fn target_context_line(commands: &mut Commands, fonts: &UiFonts, text: &str) -> Entity {
    let line = crate::manaui::spawn_rich(commands, fonts, text, 11.0, palette::DIALOG_INK);
    commands
        .entity(line)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.width = percent(100);
            node.min_width = px(0);
            node.max_width = percent(100);
            node.flex_shrink = 0.0;
        });
    line
}

/// The size the filter box's own text is set at, in one place because the
/// caret's height is derived from it.
pub(super) const FILTER_TEXT: f32 = 11.5;

/// What is inside the search box while it holds the keyboard: up to three
/// runs with a bar between two of them.
///
/// The same three runs `lobby::ui::field_runs` draws and through the same
/// door — [`TextBuffer::segments`] — because the owner asked for a box that
/// works like the lobby's, and two spellings of "where is the caret" would be
/// two things to keep in step. No glyph metrics anywhere: the row is already
/// measuring the letters, so a bar put into it as the next thing in the row
/// lands exactly where they end.
///
/// It used to be one string with `▏` stuck on the end of it, which is a caret
/// that can only ever be in one place — and it was, because the model behind
/// it was a `String` that characters were pushed onto.
///
/// [`TextBuffer::segments`]: baylee_client_core::textbuf::TextBuffer::segments
pub(super) fn filter_runs(
    commands: &mut Commands,
    fonts: &UiFonts,
    browser: &baylee_client_core::Browser,
    ink: Color,
) -> Vec<Entity> {
    let field = browser.filter_field();
    let seg = field.segments();
    // Head, caret, selection, tail — with the caret on the far side of the
    // selection when that is the end the player is holding.
    let caret_at = usize::from(seg.caret_after_selection) + 1;
    let runs = [(seg.head, false), (seg.selected, true), (seg.tail, false)];
    let mut out = Vec::new();
    for (i, (text, selected)) in runs.into_iter().enumerate() {
        if i == caret_at {
            out.push(
                commands
                    .spawn((
                        Node {
                            width: px(1),
                            // Bevy lays a text node out at 1.2 times the font
                            // size, so a shorter bar would stand lower than
                            // the selection beside it and read as a fault
                            // rather than as a caret.
                            height: px(FILTER_TEXT * 1.2),
                            margin: UiRect::horizontal(px(-0.5)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(palette::CANDLE),
                        Pickable::IGNORE,
                    ))
                    .id(),
            );
        }
        if text.is_empty() {
            continue;
        }
        let run = dialog_text(commands, fonts, text, FILTER_TEXT, ink);
        if selected {
            commands
                .entity(run)
                .insert(BackgroundColor(palette::SELECTION));
        }
        out.push(run);
    }
    out
}

/// The same line, set as a **control's own label**.
///
/// The tray's buttons are its tabs, its sort controls and the two words in
/// its foot, and all of them are built from this rather than from
/// `lobby::ui::button` — the browser is a panel of its own and shares none of
/// that widget. So the bold face has to be reachable from here too, and for
/// the same reason it is a second door rather than a flag: a card's name and
/// a tab's are both lines of this dialog, and only one of them can be
/// pressed.
pub(super) fn dialog_label(
    commands: &mut Commands,
    fonts: &UiFonts,
    text: &str,
    size: f32,
    ink: Color,
) -> Entity {
    dialog_line(commands, fonts, text, size, ink, tf_bold)
}

/// Both of the above, with the face they differ in passed in.
pub(super) fn dialog_line(
    commands: &mut Commands,
    fonts: &UiFonts,
    text: &str,
    size: f32,
    ink: Color,
    face: fn(&UiFonts, f32) -> TextFont,
) -> Entity {
    let line = commands
        .spawn((
            Text::default(),
            face(fonts, size),
            TextColor(ink),
            // Every line on this dialog stands in a band of a fixed height,
            // so a line that wrapped would have its second half cut off by
            // the row it is in. Too long is clipped at the end instead, which
            // at least says which card it is.
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            Pickable::IGNORE,
        ))
        .id();
    for (run, aside) in baylee_client_core::prose::bracketed(text) {
        let span = commands
            .spawn((
                TextSpan::new(run.to_string()),
                face(fonts, size),
                TextColor(if aside { palette::DIALOG_SOFT } else { ink }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(line).add_child(span);
    }
    line
}

/// A line that ends in "…" where its box is too narrow for it, in a box that
/// gives way beside what must be read.
pub(super) fn elided(commands: &mut Commands, face: TextFont, words: &str, ink: Color) -> Entity {
    let line = commands
        .spawn((
            Text::new(words.to_owned()),
            baylee_client_kit::elide::ElideText::new(words),
            face,
            TextColor(ink),
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                min_width: px(0),
                max_width: percent(100),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(line)
        .id()
}

/// Puts a line of [`dialog_text`] in a box that actually clips it.
///
/// A `Node`'s `Overflow` clips its **descendants**, not its own glyphs:
/// `CalculatedClip` is propagated down by `update_clipping_system`, so a
/// `Text` entity carrying `Overflow::clip()` clips nothing at all, having no
/// children to clip. Both columns of a row had exactly that, and both had a
/// comment saying "too long is clipped at the end instead" — which was true
/// of the intent and false of the drawing. A German type line ran straight
/// out of its measure and printed underneath the zone badge:
/// `Legendäre Kreatur — Mensch, Verbündeter` is 32% wider than the
/// `Legendary Planeswalker — Aminatou` [`TRAY_TYPE_W`] was measured from, and
/// a client is drawn in whichever language the player picked.
///
/// So the clip goes on a box and the line goes inside it. `flex_shrink: 0`
/// on the line is what makes the clip do anything: a line allowed to shrink
/// gets a narrower *box* and lays its glyphs out just the same, so the
/// overrun survives in a shorter node and the clip rect never bites.
pub(super) fn clipped(commands: &mut Commands, line: Entity, box_node: Node) -> Entity {
    commands.entity(line).insert(Node {
        flex_shrink: 0.0,
        ..default()
    });
    let clip = commands
        .spawn((
            Node {
                overflow: Overflow::clip(),
                ..box_node
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(clip).add_child(line);
    clip
}

/// One of the head's window buttons.
///
/// Both of them differ by exactly two things — the marker component that says
/// which click this is, and the mark drawn in it — so they are one function
/// rather than two literals that agree for now. The marker is inserted by the
/// caller because it is the only part a shared body cannot carry, and writing
/// the pair out twice is how a `Feel`, a radius or an ink ends up on one of
/// them and not the other.
///
/// The mark comes out of the **icon font**, not the text face: Alegreya Sans
/// carries neither a window rule nor a frame, which is why the minimise
/// button drew as a thin bar for one build when it was still a `✕`.
pub(super) fn head_button(commands: &mut Commands, fonts: &UiFonts, mark: char) -> Entity {
    round_button(commands, fonts, mark, tall(HEAD_BTN), false)
}

pub(in crate::hud) fn round_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    side: f32,
    lit: bool,
) -> Entity {
    let rim = if lit {
        palette::CANDLE
    } else {
        palette::DIALOG_LINE
    };
    let ink = if lit {
        palette::CANDLE
    } else if mark == paper::PIN {
        palette::DIALOG_INK
    } else {
        palette::DIALOG_SOFT
    };
    let size = if mark == paper::PIN { 17. } else { HEAD_BTN_PT };
    commands
        .spawn((
            UiButton,
            Node {
                width: px(side),
                height: px(side),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(rim),
            Feel::new(palette::DIALOG),
            children![(
                Text::new(mark.to_string()),
                icon_tf(fonts, size),
                TextColor(ink),
                Pickable::IGNORE,
            )],
        ))
        .id()
}
