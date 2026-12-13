//! The composer's editable spans, links and selection.

#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) fn draw(
    commands: &mut Commands,
    field: Entity,
    fonts: &UiFonts,
    machine: &Social,
    lang: Lang,
    focused: bool,
    inks: Inks,
) {
    let c = machine.composer();
    let text = c.text();
    if text.is_empty() && !focused {
        let placeholder = placeholder(machine, c.target(), lang);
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
                span_cmd.insert(link.clone());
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
