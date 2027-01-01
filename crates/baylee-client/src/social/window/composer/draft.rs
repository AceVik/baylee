//! The composer's editable spans, links and selection.

#[allow(clippy::wildcard_imports)]
use super::*;

#[derive(Clone, PartialEq, Eq)]
enum Kind {
    Normal,
    Placeholder,
    Caret,
    Selected,
}

#[derive(Clone, PartialEq, Eq)]
struct Run {
    text: String,
    kind: Kind,
    link: Option<(usize, rows::ChatCardLink)>,
}

impl Run {
    fn paint(&self, c: &mut Commands, id: Entity, fonts: &UiFonts, inks: Inks) {
        let normal = tf(fonts, z(inks.pt));
        let (font, ink) = match self.kind {
            Kind::Placeholder => (tf(fonts, z(inks.pt)), inks.soft),
            Kind::Caret => (normal, inks.accent),
            Kind::Selected => (normal, Color::WHITE),
            Kind::Normal if self.link.is_some() => (
                TextFont {
                    font: bevy::text::FontSource::Handle(fonts.medium.clone()),
                    ..normal
                },
                inks.link,
            ),
            Kind::Normal => (normal, inks.ink),
        };
        let mut span = c.entity(id);
        span.insert((TextSpan::new(&self.text), font, TextColor(ink)));
        if self.kind == Kind::Selected {
            span.insert(BackgroundColor(inks.accent.with_alpha(0.32)));
        } else {
            span.remove::<BackgroundColor>();
        }
        if let Some((at, link)) = &self.link {
            span.insert((Pickable::default(), link.clone(), ChatPress::Exchange(*at)));
        } else {
            span.remove::<(
                rows::ChatCardLink,
                Pickable,
                crate::lobby::HoverCard,
                ChatPress,
            )>();
        }
    }
}

#[derive(Default)]
pub(super) struct Spans {
    key: Option<u64>,
    runs: keyed::List<usize, Run>,
}

impl Spans {
    pub(super) fn invalidate(&mut self) {
        self.key = None;
    }
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_lines)] // Compare and patch the editor in one pass.
    pub(super) fn sync(
        &mut self,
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
        let cursor = c.buffer().cursor();
        let selection = c.buffer().selection();
        let key = key_of(&(text, cursor, &selection, focused));
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        let mut runs = Vec::new();
        let caret_run = || Run {
            text: "|".to_owned(),
            kind: Kind::Caret,
            link: None,
        };
        if text.is_empty() {
            if focused {
                runs.push(caret_run());
            }
            runs.push(Run {
                text: placeholder(machine, c.target(), lang),
                kind: Kind::Placeholder,
                link: None,
            });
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
            for pair in cuts.windows(2) {
                let (from, to) = (pair[0], pair[1]);
                if focused && selection.is_none() && from == caret {
                    runs.push(caret_run());
                }
                if from >= to {
                    continue;
                }
                let link = links.iter().find(|(r, ..)| r.start <= from && to <= r.end);
                let chosen = selection
                    .as_ref()
                    .is_some_and(|r| r.start <= from && to <= r.end);
                runs.push(Run {
                    text: text[from..to].to_owned(),
                    kind: if chosen { Kind::Selected } else { Kind::Normal },
                    link: link.map(|(range, l)| (range.start, l.clone())),
                });
            }
            if focused && selection.is_none() && caret == text.len() {
                runs.push(caret_run());
            }
        }
        let caret = runs
            .iter()
            .position(|run| run.kind == Kind::Caret)
            .and_then(|i| u32::try_from(i + 1).ok());
        // What an empty box says is one line, however narrow the window.
        let breaks = if text.is_empty() {
            TextLayout::no_wrap()
        } else {
            TextLayout::default()
        };
        commands.entity(field).insert((CaretSection(caret), breaks));
        keyed::sync(
            commands,
            field,
            &mut self.runs,
            runs.into_iter().enumerate(),
            |c, r| {
                let id = c.spawn_empty().id();
                r.paint(c, id, fonts, inks);
                (id, r.clone())
            },
            |c, id, old, r| {
                if old.kind != r.kind || old.link != r.link {
                    r.paint(c, id, fonts, inks);
                } else if old.text != r.text {
                    c.entity(id).insert(TextSpan::new(&r.text));
                }
                old.clone_from(r);
            },
            |c, id, _| {
                c.entity(id).try_despawn();
            },
        );
    }
}
