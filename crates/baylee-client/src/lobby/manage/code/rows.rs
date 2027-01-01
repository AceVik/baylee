//! Keep the intersection on scroll. In particular a one-line movement
//! doesn't replace the neighbours, their glyphs or their press targets.

use super::super::{draw::figures, stops};
use super::{Do, Press, Viewer};
use crate::shellkit::controls::{self, Kit};
use crate::shellkit::px_fixed;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::manage::desk::code::{Row, Token};
use baylee_client_kit::feel::Feel;
use baylee_client_kit::fonts::{UI_SCALE, icon_tf, tf, tf_bold};
use bevy::prelude::*;
use bevy::text::TextBackgroundColor;

pub(super) fn advance(ch: char, size: f32) -> f32 {
    let em = match ch {
        '\t' => 2.0,
        ' ' | '.' | ',' | ':' | ';' | 'i' | 'l' | '|' => 0.32,
        'a'..='z' if !matches!(ch, 'm' | 'w') => 0.59,
        '0'..='9' => 0.58,
        'A'..='Z' if !matches!(ch, 'M' | 'W') => 0.76,
        '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\'' => 0.46,
        _ if ch.is_ascii() => 1.0,
        _ => 1.2,
    };
    em * size * UI_SCALE
}

const INKS: [Color; 8] = [
    Color::srgb_u8(241, 231, 211),
    Color::srgb_u8(148, 212, 249),
    Color::srgb_u8(219, 180, 252),
    Color::srgb_u8(159, 221, 175),
    Color::srgb_u8(255, 201, 121),
    Color::srgb_u8(191, 207, 220),
    Color::srgb_u8(157, 181, 179),
    Color::srgb_u8(255, 155, 143),
];

pub(super) const fn ink(token: Token) -> Color {
    INKS[token as usize]
}

impl Viewer {
    pub(super) fn paint(
        &mut self,
        commands: &mut Commands,
        kit: Kit,
        id: Entity,
        y: f32,
        dirty: bool,
    ) {
        let visible = self.book.visible(y, self.pitch, self.window());
        self.drawn.retain(|(n, entity)| {
            if dirty || !visible.contains(n) {
                commands.entity(*entity).try_despawn();
                false
            } else {
                true
            }
        });
        for n in visible {
            if !self.drawn.iter().any(|(i, _)| *i == n) {
                let entity = self.row(commands, kit, id, n);
                commands.entity(self.paper).add_child(entity);
                self.drawn.push((n, entity));
            }
        }
    }

    fn row(&self, commands: &mut Commands, kit: Kit, id: Entity, n: usize) -> Entity {
        let strip = self.book.row(n).expect("a visible row");
        let root = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px_fixed(n as f32 * self.pitch),
                    width: percent(100),
                    height: px_fixed(self.pitch),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::default(),
                BackgroundColor(Color::NONE),
                Feel::tinting_to(Color::NONE, kit.look().hover),
            ))
            .id();
        let (number, fold) = self.margin(commands, kit, id, strip);
        let body = self.text(commands, kit, strip);
        commands.entity(root).add_children(&[number, fold, body]);
        root
    }

    fn margin(
        &self,
        commands: &mut Commands,
        kit: Kit,
        id: Entity,
        strip: &Row,
    ) -> (Entity, Entity) {
        let line = strip.line;
        let size = self.m.small;
        let fonts = kit.fonts;
        let number = commands
            .spawn((
                Node {
                    width: px_fixed(self.gutter - self.pitch - 2.0),
                    height: px_fixed(self.pitch - 2.0),
                    margin: UiRect::right(px_fixed(2.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::FlexEnd,
                    flex_shrink: 0.0,
                    ..default()
                },
                Press(id, Do::Copy(Some(line))),
            ))
            .with_child((
                Text::new(if strip.column > 0 && self.book.wraps() {
                    "·".to_owned()
                } else {
                    (line + 1).to_string()
                }),
                figures(tf_bold(fonts, size * 0.95)),
                TextColor(kit.look().muted),
                Pickable::IGNORE,
            ))
            .id();
        controls::attach_tooltip(
            commands,
            number,
            kit,
            Phrase::ManageCodeLine.text(self.lang),
        );
        let fold = commands
            .spawn((
                Node {
                    width: px_fixed(self.pitch),
                    height: px_fixed(self.pitch - 2.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        if strip.column == 0 || !self.book.wraps() {
            commands
                .entity(number)
                .insert(stops::nth(self.names.rows, line * 2));
            if let Some(closed) = self.book.folded(line) {
                let (glyph, hint) = if closed {
                    (crate::hud::glyph::CHEVRON_RIGHT, Phrase::ManageCodeExpand)
                } else {
                    (crate::hud::glyph::CHEVRON_DOWN, Phrase::ManageCodeFold)
                };
                commands
                    .entity(fold)
                    .insert((
                        Pickable::default(),
                        Press(id, Do::Fold(line)),
                        stops::nth(self.names.rows, line * 2 + 1),
                    ))
                    .with_child((
                        Text::new(glyph.to_string()),
                        icon_tf(fonts, size * 0.75),
                        TextColor(kit.look().accent),
                        Pickable::IGNORE,
                    ));
                controls::attach_tooltip(commands, fold, kit, hint.text(self.lang));
            }
        }
        (number, fold)
    }

    fn text(&self, commands: &mut Commands, kit: Kit, strip: &Row) -> Entity {
        let line = strip.line;
        let size = self.m.small;
        let fonts = kit.fonts;
        let body = commands
            .spawn((
                Text::default(),
                figures(tf(fonts, size)),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        if strip.column > 0 && !self.book.wraps() {
            commands.entity(body).with_child((
                TextSpan::new("… "),
                tf(fonts, size),
                TextColor(kit.look().accent),
            ));
        }
        for piece in self.book.pieces(strip) {
            let text = piece.text.replace('\t', "    ");
            let mut run = commands.spawn((
                TextSpan::new(text),
                figures(tf(fonts, size)),
                TextColor(ink(piece.ink)),
            ));
            if let Some(current) = piece.hit {
                let ground = if current {
                    Color::srgb_u8(255, 203, 121)
                } else {
                    Color::srgb_u8(180, 207, 207)
                };
                run.insert((
                    TextColor(kit.look().opaque),
                    TextBackgroundColor(ground),
                    Underline,
                ));
            }
            run.insert(ChildOf(body));
        }
        if self.book.folded(line) == Some(true) || self.book.continues(strip) {
            commands.entity(body).with_child((
                TextSpan::new(" …"),
                tf_bold(fonts, size),
                TextColor(kit.look().accent),
            ));
        }
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_kit::look::{DUSK, TAVERN};

    #[test]
    fn all_eight_inks_clear_both_panels() {
        let light = |c: Color| {
            let c = c.to_linear();
            0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue + 0.05
        };
        for look in [&DUSK, &TAVERN] {
            for ink in INKS {
                assert!(light(ink) / light(look.opaque) >= 4.5);
            }
        }
    }
}
