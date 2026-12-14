//! Card rows stay in their starter columns while the counts change. A
//! shared card has one row, irrespective of how many starters use it.
use super::{Edit, total};
use crate::{
    creator::starter,
    input::{Action, choice},
    shell::Canvas,
};
use baylee_client_core::{Phrase, type_names};
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, manaui, px_fixed, tokens,
};
use baylee_world_protocol::{
    Character,
    decks::{self, CARDS, Counts},
};
use bevy::prelude::*;

impl Canvas<'_, '_, '_> {
    pub(super) fn collection(&mut self, body: Entity, me: &Character, counts: &Counts) {
        let owned = decks::collection(me.earned, me.victories);
        let base = decks::collection(false, 0);
        let full = total(counts) >= *decks::SIZE.end();
        let mut shown = [false; CARDS.len()];
        let row = self.row(body, 12.);
        self.cmd.entity(row).entry::<Node>().and_modify(|mut node| {
            node.align_items = AlignItems::FlexStart;
        });
        for slot in 0..3 {
            let Some(list) = decks::starter(slot, false) else {
                continue;
            };
            let column = self.column(row, 4.);
            self.cmd
                .entity(column)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.flex_basis = px_fixed(0.);
                });
            let style = starter(slot);
            self.section(column, self.tr(style.title), "");
            for (key, &copies) in (0u8..).zip(&list) {
                let i = usize::from(key);
                if copies == 0 || shown[i] {
                    continue;
                }
                shown[i] = true;
                let tile = self.card_tile(column, counts[i] != 0, style.color);
                self.card_info(tile, CARDS[i], owned[i] > base[i]);
                self.card_count(tile, key, counts[i], owned[i], full);
            }
        }
    }

    fn card_tile(&mut self, parent: Entity, used: bool, color: Color) -> Entity {
        let m = self.kit.m;
        let tile = self.node(
            parent,
            Node {
                min_height: px_fixed(m.hit),
                align_items: AlignItems::Center,
                padding: UiRect::axes(m.px(7.), m.px(3.)),
                column_gap: m.px(4.),
                border: UiRect::left(m.px(3.)),
                flex_shrink: 0.,
                ..default()
            },
        );
        self.cmd.entity(tile).insert((
            BackgroundColor(if used {
                color.with_alpha(0.10)
            } else {
                tokens::OPAQUE
            }),
            BorderColor::all(if used { color } else { tokens::BORDER }),
        ));
        tile
    }

    fn card_info(&mut self, parent: Entity, name: &str, reward: bool) {
        let text = self.column(parent, 1.);
        self.bold(text, name, if reward { tokens::GOLD } else { tokens::INK });
        let Some(card) = baylee_cards::decks::by_name(name).and_then(baylee_cards::by_index) else {
            return;
        };
        let Some(face) = card.faces.first() else {
            return;
        };
        let row = self.row(text, 6.);
        if let Some(cost) = manaui::spawn_cost_or_text(
            self.cmd,
            self.kit.fonts,
            &face.mana_cost.to_string(),
            self.kit.m.small,
        ) {
            self.cmd.entity(row).add_child(cost);
        }
        let line = baylee_cards::pool::type_line(face);
        let kind = line.split('—').next().unwrap_or(&line).trim();
        let mut label = type_names::type_line(kind, self.lang());
        if let Some(stats) = baylee_cards::pool::stats(face) {
            label = format!("{label}  {stats}");
        }
        self.note(row, &label, tokens::MUTED);

        // Text from the local registry keeps the collection usable offline.
        // The text column owns its own hover region so the +/- targets can
        // still explain why a particular edit is unavailable.
        let full = type_names::type_line(&line, self.lang());
        let rules = baylee_cards::oracle::face(card.index, 0).unwrap_or_default();
        let detail = format!("{name}\n{full}\n{rules}");
        self.cmd
            .entity(text)
            .insert((Pickable::default(), controls::FocusTooltip));
        controls::attach_tooltip(self.cmd, text, self.kit, &detail);
    }

    fn card_count(&mut self, tile: Entity, key: u8, copies: u8, owned: u8, full: bool) {
        let m = self.kit.m;
        if copies > 0 {
            self.compact(
                tile,
                glyph::MINUS,
                "",
                choice("deck-cut", key, false, Action::Deck(Edit::Cut(key))),
            );
        } else {
            self.node(
                tile,
                Node {
                    width: px_fixed(m.hit),
                    flex_shrink: 0.,
                    ..default()
                },
            );
        }
        let value = self.node(
            tile,
            Node {
                width: m.px(46.),
                flex_shrink: 0.,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.badge(
            value,
            &format!("{copies}/{owned}"),
            if copies == 0 {
                tokens::MUTED
            } else {
                tokens::INK
            },
        );
        let live = if copies == owned {
            Live::No(self.tr(Phrase::WorldDeckLimit))
        } else if full {
            Live::No(self.tr(Phrase::WorldDeckGuide))
        } else {
            Live::Yes
        };
        let add = controls::button_compact_squared(
            self.cmd,
            self.kit,
            Some(glyph::PLUS),
            "",
            Weight::Secondary,
            live,
            choice("deck-add", key, false, Action::Deck(Edit::Add(key))),
        );
        self.cmd.entity(tile).add_child(add);
    }
}
