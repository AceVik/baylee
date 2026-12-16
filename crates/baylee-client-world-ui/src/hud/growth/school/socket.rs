//! Each socket previews the effects of its school. A rune can move to
//! another school only after being removed from this deck's old socket.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, feel::Feel, glyph, tokens};
use baylee_world_protocol::{
    Character,
    rpg::{Progress, Rune, TalentEdit, Tree, rune_capacity},
};
use bevy::prelude::*;

use super::{eligible, labels, progress};
use crate::{
    input::{button, choice},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn rune_picker(&mut self, pane: Entity, me: &Character, tree: Tree) {
        let talents = &me.rpg.talents;
        let capacity = rune_capacity(me.level());
        let count = talents.rune_count(me.starter);
        let current = talents.rune(tree, me.starter);
        let deck = format!("{} {}", self.tr(Phrase::ChairDeck), me.starter + 1);
        self.section(
            pane,
            self.tr(Phrase::GrowthRunes),
            &format!("{deck}  ·  {count} / {capacity}"),
        );
        let full = current.is_none() && count >= capacity;
        if capacity == 0 {
            self.note(pane, self.tr(Phrase::GrowthRunesUnlock), tokens::GOLD);
        } else if full {
            self.note(pane, self.tr(Phrase::GrowthRuneLimit), tokens::GOLD);
        } else {
            self.note(pane, self.tr(Phrase::GrowthRuneHelp), tokens::SILVER);
        }
        // Keep the installed rune and its removal action in reach even
        // when this panel scrolls. A replacement is a single realm edit.
        if let Some(rune) = current {
            self.rune_row(pane, me, tree, rune);
            let change = Progress::Talent(TalentEdit::Socket(tree, None));
            self.compact(
                pane,
                glyph::MINUS,
                self.tr(Phrase::GrowthUnequipRune),
                button("growth-rune-out", progress(self.plan, me, change)),
            );
        }
        let mut choices = Rune::ALL;
        choices.sort_by_key(|rune| rune.affinity() != Some(tree));
        for rune in choices {
            if Some(rune) != current {
                self.rune_row(pane, me, tree, rune);
            }
        }
    }

    fn rune_row(&mut self, pane: Entity, me: &Character, tree: Tree, rune: Rune) {
        let talents = &me.rpg.talents;
        let equipped = Tree::ALL
            .into_iter()
            .find(|&school| talents.rune(school, me.starter) == Some(rune));
        let active = equipped == Some(tree);
        let resonant = rune.affinity() == Some(tree);
        let change = Progress::Talent(TalentEdit::Socket(tree, Some(rune)));
        let enabled = equipped.is_none() && eligible(me, change);
        let m = self.kit.m;
        let row = self.node(
            pane,
            Node {
                min_height: Val::Px(m.hit),
                flex_shrink: 0.,
                padding: UiRect::axes(m.px(8.), m.px(6.)),
                column_gap: m.px(9.),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(m.px(12.)),
                ..default()
            },
        );
        let name = self.tr(labels::rune(rune));
        let benefit = labels::effects(rune.effects(tree), self.lang());
        let accent = if active {
            tokens::GAIN
        } else if resonant {
            tokens::GOLD
        } else {
            tokens::INK
        };
        let fill = accent.with_alpha(if active || resonant { 0.10 } else { 0.045 });
        self.cmd.entity(row).insert(BackgroundColor(fill));
        if enabled {
            let action = self.tr(Phrase::GrowthActivate);
            self.cmd.entity(row).insert((
                choice(
                    "growth-rune",
                    rune as u8,
                    false,
                    progress(self.plan, me, change),
                ),
                Role::Button,
                Pickable::default(),
                AccessibleLabel::new(format!("{action} · {name} · {benefit}")),
                Feel::tinting_to(fill, tokens::GOLD.with_alpha(0.18)),
            ));
        }
        self.rune_image(row, rune, 34.);
        let text = self.column(row, 1.);
        let title = if resonant {
            format!("{name}  ·  {}", self.tr(Phrase::GrowthResonance))
        } else {
            name.to_owned()
        };
        self.bold(text, &title, accent);
        self.note(text, &benefit, tokens::SILVER);
        if let Some(owner) = equipped.filter(|&owner| owner != tree) {
            let at = self.tr(labels::school(owner).0);
            let used = format!("{} · {at}", self.tr(Phrase::GrowthRuneUsed));
            self.note(text, &used, tokens::BRONZE);
        }
        let icon = if active {
            glyph::CHECK
        } else if enabled {
            glyph::PLUS
        } else {
            glyph::LOCK
        };
        self.icon(
            row,
            icon,
            m.small,
            if enabled || active {
                accent
            } else {
                tokens::MUTED
            },
        );
    }
}
