//! The composer's editable spans, links and selection.

#[allow(clippy::wildcard_imports)]
use super::*;

#[derive(Debug, Default)]
pub(super) struct Spans {
    key: Option<u64>,
    plain: Option<(Entity, Entity)>,
}

impl Spans {
    /// Plain input keeps its two spans and the caret between them. The caret
    /// is a UTF-8 byte boundary maintained by the core's text buffer. Rich
    /// links and selections need variable runs but only replace text children.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sync(
        &mut self,
        commands: &mut Commands,
        field: Entity,
        fonts: &UiFonts,
        machine: &Social,
        lang: Lang,
        focused: bool,
        inks: Inks,
        small: bool,
    ) {
        let c = machine.composer();
        let text = c.text();
        let cursor = c.buffer().cursor();
        let selection = c.buffer().selection();
        let key = key_of(&(text, cursor, &selection, focused));
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        if focused && selection.is_none() && !text.contains('[') {
            let (before, after) = text.split_at(cursor);
            if let Some((left, right)) = self.plain {
                commands.entity(left).insert(TextSpan::new(before));
                commands.entity(right).insert(TextSpan::new(after));
                return;
            }
            let span = |content: &str, color| {
                (
                    TextSpan::new(content),
                    tf(fonts, z(inks.pt)),
                    TextColor(color),
                )
            };
            let left = commands.spawn(span(before, inks.ink)).id();
            let bar = commands.spawn(span("|", inks.accent)).id();
            let right = commands.spawn(span(after, inks.ink)).id();
            commands
                .entity(field)
                .despawn_children()
                .add_children(&[left, bar, right]);
            self.plain = Some((left, right));
            return;
        }
        self.plain = None;
        commands.entity(field).despawn_children();
        draw(commands, field, fonts, machine, lang, focused, inks, small);
    }
}

#[allow(clippy::too_many_arguments)] // the field and what it shows
fn draw(
    commands: &mut Commands,
    field: Entity,
    fonts: &UiFonts,
    machine: &Social,
    lang: Lang,
    focused: bool,
    inks: Inks,
    small: bool,
) {
    let c = machine.composer();
    let text = c.text();
    if text.is_empty() && !focused {
        let placeholder = placeholder(machine, c.target(), lang, small);
        let span = commands
            .spawn((
                TextSpan::new(placeholder),
                tf_italic(fonts, z(inks.pt)),
                TextColor(inks.soft),
            ))
            .id();
        commands.entity(field).add_child(span);
    } else {
        let buffer = c.buffer();
        let caret = buffer.cursor().min(text.len());
        let selection = buffer
            .selection()
            .filter(|r| focused && r.start < r.end && r.end <= text.len());
        // The `[Name]` links the line would carry, in bytes: drawn as links
        // and previewed as the history's are (§12.3).
        let byte = |chars: usize| {
            text.char_indices()
                .nth(chars)
                .map_or(text.len(), |(b, _)| b)
        };
        let links: Vec<(std::ops::Range<usize>, rows::ChatCardLink)> = c
            .body_of(text, false)
            .links
            .iter()
            .map(|l| {
                (
                    byte(l.at[0])..byte(l.at[1]),
                    rows::ChatCardLink {
                        card: l.card,
                        face: l.face,
                        print: l.print.clone(),
                    },
                )
            })
            .collect();
        let mut cuts: Vec<usize> = vec![0, text.len()];
        if focused && selection.is_none() {
            cuts.push(caret);
        }
        if let Some(range) = &selection {
            cuts.extend([range.start, range.end]);
        }
        for (range, ..) in &links {
            cuts.extend([range.start, range.end]);
        }
        cuts.sort_unstable();
        cuts.dedup();
        let link_font = TextFont {
            font: bevy::text::FontSource::Handle(fonts.medium.clone()),
            ..tf(fonts, z(inks.pt))
        };
        for pair in cuts.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            if focused && selection.is_none() && from == caret {
                let bar = commands
                    .spawn((
                        TextSpan::new("|"),
                        tf(fonts, z(inks.pt)),
                        TextColor(inks.accent),
                    ))
                    .id();
                commands.entity(field).add_child(bar);
            }
            if from >= to {
                continue;
            }
            let link = links.iter().find(|(r, ..)| r.start <= from && to <= r.end);
            let chosen = selection
                .as_ref()
                .is_some_and(|r| r.start <= from && to <= r.end);
            let (font, colour) = match (chosen, link) {
                (true, _) => (tf(fonts, z(inks.pt)), Color::WHITE),
                (false, Some(_)) => (link_font.clone(), inks.link),
                (false, None) => (tf(fonts, z(inks.pt)), inks.ink),
            };
            let mut span_cmd =
                commands.spawn((TextSpan::new(&text[from..to]), font, TextColor(colour)));
            if chosen {
                span_cmd.insert(BackgroundColor(inks.accent.with_alpha(0.32)));
            }
            if let Some((_, link)) = link {
                span_cmd.insert((Pickable::default(), link.clone()));
            }
            let span = span_cmd.id();
            commands.entity(field).add_child(span);
        }
        if focused && selection.is_none() && caret == text.len() {
            let bar = commands
                .spawn((
                    TextSpan::new("|"),
                    tf(fonts, z(inks.pt)),
                    TextColor(inks.accent),
                ))
                .id();
            commands.entity(field).add_child(bar);
        }
    }
}
