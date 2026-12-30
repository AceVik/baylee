//! A read-only footer on the hand preview. Rows take space from the picture
//! before placement, exactly like the effect slip and the face-turn hint.
use crate::{
    face::Widths,
    hud::{UiFonts, palette, tf, tf_bold},
};
use baylee_client_core::manapip::Pip;
use bevy::prelude::*;

mod read;
#[cfg(test)]
mod tests;

const LINE: f32 = 19.0;
const FRAME: f32 = 10.0;

#[derive(Default)]
pub(super) struct Guidance {
    rows: Vec<Row>,
}

struct Row {
    text: String,
    color: Color,
    lines: u8,
    before: Vec<Pip>,
    after: Vec<Pip>,
}

impl Row {
    fn new(text: impl Into<String>, color: Color, lines: u8) -> Self {
        Self {
            text: text.into(),
            color,
            lines,
            before: Vec::new(),
            after: Vec::new(),
        }
    }

    fn height(&self) -> f32 {
        f32::from(self.lines) * LINE
    }

    /// The size of its type: as large as its lines hold the words broken where
    /// they are broken, and never too small to read.
    fn size(&self, space: f32, widths: &Widths<'_>) -> f32 {
        const SMALLEST: f32 = 9.0;
        let em = widths.marked(&self.text).max(1.0);
        let mut size = (0.89 * f32::from(self.lines) * space / em).clamp(11.0, 14.0);
        while size > SMALLEST && !self.holds(size, space, widths) {
            size = (size - 0.5).max(SMALLEST);
        }
        size
    }

    /// Whether its lines hold the words at `size`. One line is cut where it
    /// ends, and never broken.
    fn holds(&self, size: f32, space: f32, widths: &Widths<'_>) -> bool {
        let em = size * crate::hud::UI_SCALE;
        self.lines == 1 || broken(&self.text, space / em, widths) <= usize::from(self.lines)
    }

    fn spawn(
        self,
        commands: &mut Commands,
        fonts: &UiFonts,
        widths: &Widths<'_>,
        width: f32,
    ) -> Entity {
        let room = (width - 12.0).max(1.0);
        let count = self.before.len() + self.after.len();
        let size = (0.50 * room / count.max(1) as f32 - 2.0).clamp(7.0, 15.0);
        let space = (room - count as f32 * (size + 2.0)).max(1.0);
        let row = commands
            .spawn((
                Node {
                    width: px(room),
                    height: px(self.height()),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: px(2),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let em = widths.marked(&self.text).max(1.0);
        let scale = self.size(space, widths);
        // As wide as it is drawn, where it has to be cut to stay in its lines.
        let drawn = if self.holds(scale, space, widths) {
            em * scale
        } else {
            em * scale * crate::hud::UI_SCALE
        };
        for pip in self.before {
            let icon = crate::manaui::spawn_pip(commands, fonts, pip, size);
            commands.entity(row).add_child(icon);
        }
        let font = if self.color == palette::DOCK_INK {
            tf(fonts, scale)
        } else {
            tf_bold(fonts, scale)
        };
        let words = fit_caption(self.text, self.lines, space, drawn);
        let text = commands
            .spawn((
                Text::default(),
                font.clone(),
                TextColor(self.color),
                if self.lines == 1 {
                    TextLayout::no_wrap()
                } else {
                    TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter)
                },
                Node {
                    max_width: px(space),
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(row),
            ))
            .id();
        crate::manaui::spawn_inline_spans(commands, fonts, text, &words, &font, self.color);
        for pip in self.after {
            let icon = crate::manaui::spawn_pip(commands, fonts, pip, size);
            commands.entity(row).add_child(icon);
        }
        row
    }
}

/// How many lines `text` takes, broken between its words, where `room` ems of
/// it stand beside each other.
fn broken(text: &str, room: f32, widths: &Widths<'_>) -> usize {
    /// The bold cut is wider than the one that is measured, by a tenth and in
    /// some words more.
    const BOLD: f32 = 1.15;
    let space = widths.marked(" ") * BOLD;
    let (mut lines, mut at) = (1, 0.0);
    for word in text.split_whitespace() {
        let word = widths.marked(word) * BOLD;
        if at > 0.0 && at + space + word > room {
            (lines, at) = (lines + 1, word);
        } else {
            at += word + if at > 0.0 { space } else { 0.0 };
        }
    }
    lines
}

/// Keep the start of a long cost visible. Centering an overflowing paragraph
/// would otherwise hide both its beginning and its end on a narrow phone.
fn fit_caption(text: String, lines: u8, space: f32, advance: f32) -> String {
    let room = if lines == 1 { space } else { space * 1.8 };
    if advance <= room {
        return text;
    }
    let budget = (0.92 * room * text.chars().count() as f32 / advance) as usize;
    let mut result = crate::hud::stack::sentence::cut_words(&text, budget);
    if let Some(at) = result.rfind('{')
        && !result[at..].contains('}')
    {
        result.truncate(at);
        result.push('…');
    }
    result
}

impl Guidance {
    pub(super) fn height(&self) -> f32 {
        FRAME + self.rows.iter().map(Row::height).sum::<f32>()
    }

    pub(super) fn spawn(
        self,
        commands: &mut Commands,
        fonts: &UiFonts,
        widths: &Widths<'_>,
        width: f32,
    ) -> Entity {
        let frame = commands
            .spawn((
                Node {
                    width: px(width),
                    height: px(self.height()),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    border_radius: BorderRadius::all(px(7)),
                    border: UiRect::top(px(1)),
                    ..default()
                },
                BorderColor::all(palette::DOCK_EDGE),
                BackgroundColor(palette::DOCK_GROUND),
                Pickable::IGNORE,
            ))
            .id();
        for row in self.rows {
            let child = row.spawn(commands, fonts, widths, width);
            commands.entity(frame).add_child(child);
        }
        frame
    }
}
