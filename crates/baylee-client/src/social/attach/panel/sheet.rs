//! Pictures side by side, and the rows and buttons of a deck or a replay.
//! The highlight moves over what stands there. A redraw would take every
//! picture down and bring it back a frame later.
use super::super::{Action, Look, Pick};
use super::{
    ChatPress, Kind, P, Paint, Parts, Selected, UiButton, fpx, glyph, result, tf, tf_bold, window,
    z, zpx,
};
use baylee_client_core::social::SuggestItem;
use bevy::prelude::*;

impl Paint<'_> {
    pub(super) fn sheeted(&self) -> bool {
        self.s.columns() > 1 || matches!(self.s.kind, Kind::Deck | Kind::Replay)
    }

    fn choice(&self, i: usize) -> Option<usize> {
        match self.s.items.get(i)? {
            SuggestItem::Choice(index) => Some(*index),
            _ => None,
        }
    }

    fn look(&self, i: usize) -> Look {
        let Some(index) = self.choice(i) else {
            return Look::Row;
        };
        if let Some(book) = self.decks {
            book.look(index)
        } else if let Some(game) = self.replays {
            game.look(index)
        } else {
            Look::Row
        }
    }

    fn favourite(&self, i: usize) -> Option<(u32, bool)> {
        self.stickers?.sticker(self.choice(i)?)
    }

    pub(super) fn sheet(&self, c: &mut Commands, parts: &mut Parts) {
        let picks: Vec<Pick> = (0..self.s.items.len())
            .map_while(|i| result(self.m, i))
            .collect();
        let head = self
            .replays
            .and_then(super::super::replays::Selection::head);
        let marked: Vec<_> = (0..picks.len()).map(|i| self.favourite(i)).collect();
        let key = window::key_of(&(&picks, &self.s.sections, &head, marked));
        if parts.rows.first().is_none_or(|r| r.0 != key) || parts.tiles.len() != picks.len() {
            for (_, e) in parts.rows.drain(..) {
                c.entity(e).try_despawn();
            }
            parts.tiles.clear();
            parts.lit = None;
            let mut blocks = Vec::new();
            if let Some((cover, title, how)) = head {
                blocks.push(self.head(c, cover, &title, how));
            }
            if self.s.columns() > 1 {
                self.tiles(c, &picks, parts, &mut blocks);
            } else {
                self.list(c, &picks, parts, &mut blocks);
            }
            c.entity(parts.results).add_children(&blocks);
            parts.rows.extend(blocks.into_iter().map(|e| (key, e)));
        }
        self.light(c, parts, &picks);
    }

    fn light(&self, c: &mut Commands, parts: &mut Parts, picks: &[Pick]) {
        let now = self.s.highlight;
        if parts.lit == Some(now) {
            return;
        }
        if let Some((id, rest)) = parts.lit.and_then(|i| parts.tiles.get(i)) {
            c.entity(*id).remove::<Selected>().insert((
                BackgroundColor(*rest),
                crate::ambience::Feel::tinting_to(*rest, self.inks.accent.with_alpha(0.2)),
            ));
        }
        parts.lit = Some(now);
        let look = self.look(now);
        if let Some((id, _)) = parts.tiles.get(now) {
            let bg = if look == Look::Main {
                self.inks.accent.with_alpha(0.42)
            } else if self.s.columns() > 1 {
                self.inks.accent.with_alpha(0.18)
            } else {
                self.inks.lit
            };
            c.entity(*id).insert((
                Selected,
                BackgroundColor(bg),
                crate::ambience::Feel::tinting_to(bg, bg),
            ));
        }
        // The foot says what Enter does here, and names a sign without words.
        let enter = self.enter().text(self.lang);
        let words = match picks.get(now) {
            Some(pick) if self.s.columns() > 1 => format!("{} · {enter}", name(&pick.label).1),
            Some(pick) if look == Look::Chip => pick.label.clone(),
            _ => enter.to_owned(),
        };
        c.entity(parts.foot).insert(Text::new(words));
    }

    fn tile(&self, c: &mut Commands, pick: &Pick, bg: Color, node: Node) -> Entity {
        c.spawn((
            UiButton,
            ChatPress::Suggestion(pick.clone()),
            node,
            BackgroundColor(bg),
            crate::ambience::Feel::tinting_to(bg, self.inks.accent.with_alpha(0.2)),
        ))
        .id()
    }

    fn line(c: &mut Commands) -> Entity {
        c.spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
    }

    fn tiles(&self, c: &mut Commands, picks: &[Pick], parts: &mut Parts, blocks: &mut Vec<Entity>) {
        let cols = self.s.columns();
        let face = self.s.kind == Kind::Face;
        let width = Val::Percent(100. / f32::from(u8::try_from(cols).unwrap_or(1)));
        let mut picks = picks.iter().enumerate();
        for (title, len) in &self.s.sections {
            if !title.is_empty() {
                let head = Self::line(c);
                let words = self.label(c, head, title, self.inks.soft, 11.);
                c.entity(words)
                    .entry::<Node>()
                    .and_modify(|mut n| n.margin = UiRect::new(zpx(6.), px(0), zpx(6.), zpx(2.)));
                blocks.push(head);
            }
            let line = Self::line(c);
            blocks.push(line);
            for (i, pick) in picks.by_ref().take(*len) {
                let tile = self.tile(
                    c,
                    pick,
                    Color::NONE,
                    Node {
                        width,
                        height: if face { fpx(44.) } else { zpx(96.) },
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(zpx(8.)),
                        ..default()
                    },
                );
                c.entity(line).add_child(tile);
                let (sign, words) = name(&pick.label);
                c.entity(tile).insert(crate::social::hint_bundle(words));
                if face {
                    self.label(c, tile, sign, self.inks.ink, 24.);
                } else if let Some((id, fav)) = self.favourite(i) {
                    super::super::stickers::picture(c, tile, id, 88.);
                    self.heart(c, tile, pick, fav);
                }
                parts.tiles.push((tile, Color::NONE));
            }
        }
    }

    fn heart(&self, c: &mut Commands, tile: Entity, pick: &Pick, fav: bool) {
        let ink = if fav {
            self.inks.accent
        } else {
            self.inks.soft.with_alpha(0.55)
        };
        let press = ChatPress::Suggestion(Pick {
            action: Action::Favorite,
            ..pick.clone()
        });
        let heart = self.button(c, tile, press, glyph::HEART, ink, Color::NONE);
        c.entity(heart)
            .insert(crate::social::hint_bundle(P::LinkFavorite.text(self.lang)))
            .entry::<Node>()
            .and_modify(|mut n| {
                n.position_type = PositionType::Absolute;
                n.top = px(0);
                n.right = px(0);
                n.min_width = zpx(28.);
                n.height = zpx(28.);
            });
    }

    fn list(&self, c: &mut Commands, picks: &[Pick], parts: &mut Parts, blocks: &mut Vec<Entity>) {
        let mut buttons = None;
        for (i, pick) in picks.iter().enumerate() {
            let look = self.look(i);
            if look == Look::Row {
                buttons = None;
                let tall = pick.label.contains(" · ");
                let row = self.tile(
                    c,
                    pick,
                    Color::NONE,
                    Node {
                        height: fpx(if tall { 56. } else { 44. }),
                        flex_shrink: 0.,
                        align_items: AlignItems::Center,
                        column_gap: zpx(8.),
                        padding: UiRect::horizontal(zpx(8.)),
                        overflow: Overflow::clip(),
                        border_radius: BorderRadius::all(zpx(8.)),
                        ..default()
                    },
                );
                self.portrait(c, row, i);
                self.words(c, row, &pick.label);
                parts.tiles.push((row, Color::NONE));
                blocks.push(row);
                continue;
            }
            let bar = *buttons.get_or_insert_with(|| {
                let bar = Self::line(c);
                c.entity(bar).entry::<Node>().and_modify(|mut n| {
                    n.column_gap = zpx(6.);
                    n.row_gap = zpx(6.);
                    n.padding = UiRect::axes(zpx(4.), zpx(6.));
                });
                blocks.push(bar);
                bar
            });
            let bg = if look == Look::Main {
                self.inks.accent.with_alpha(0.24)
            } else {
                self.inks.field
            };
            let chip = self.tile(
                c,
                pick,
                bg,
                Node {
                    min_width: fpx(44.),
                    height: fpx(40.),
                    max_width: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::horizontal(zpx(12.)),
                    border_radius: BorderRadius::all(zpx(10.)),
                    ..default()
                },
            );
            c.entity(bar).add_child(chip);
            let words = self.label(c, chip, &pick.label, self.inks.ink, 12.);
            if look == Look::Main {
                c.entity(words).insert(tf_bold(self.fonts, z(12.)));
            }
            parts.tiles.push((chip, bg));
        }
    }

    /// The first part is the name, the rest stands smaller under it.
    fn words(&self, c: &mut Commands, row: Entity, label: &str) -> Entity {
        let column = c
            .spawn((
                Node {
                    flex_grow: 1.,
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.entity(row).add_child(column);
        let (title, rest) = label.split_once(" · ").unwrap_or((label, ""));
        let title = self.label(c, column, title, self.inks.ink, 13.);
        if !rest.is_empty() {
            c.entity(title).insert(tf_bold(self.fonts, z(13.)));
            self.label(c, column, rest, self.inks.soft, 11.);
        }
        column
    }

    fn head(&self, c: &mut Commands, cover: Option<u32>, title: &str, how: &str) -> Entity {
        let head = c
            .spawn((
                Node {
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    column_gap: zpx(10.),
                    padding: UiRect::axes(zpx(8.), zpx(6.)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        if let Some(card) = cover {
            let art = crate::lobby::hover_of_index(card);
            let img = crate::lobby::thumbnails::spawn_sized(c, &art, zpx(37.), zpx(52.), zpx(3.));
            c.entity(head).add_child(img);
        }
        let words = self.words(c, head, title);
        let how = c
            .spawn((
                Text::new(how),
                tf(self.fonts, z(11.)),
                TextColor(self.inks.soft),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(words).add_child(how);
        head
    }
}

/// A face's label is its sign and its name. A sticker has only a name.
fn name(label: &str) -> (&str, &str) {
    label.split_once("  ").unwrap_or(("", label))
}
