//! The atlas and travelling chart use the same symbols. The legend repeats
//! the active objective mark, including a gate when the next step is abroad.

use baylee_client_core::Phrase;
use baylee_client_kit::{controls, fonts::tf_bold, glyph, px_fixed, tokens};
use baylee_world_protocol::{Disposition, Npc, NpcRole, Snapshot, Zone};
use bevy::prelude::*;

use super::track::{Chart, Subject};
use crate::{
    projection::{Goal, district, words},
    shell::Canvas,
};

const GOLD: Color = Color::srgb(1., 0.8, 0.33);
const JADE: Color = Color::srgb(0.53, 0.9, 0.77);
const IVORY: Color = Color::srgb(0.91, 0.87, 0.75);
const SKY: Color = Color::srgb(0.54, 0.78, 1.);
const SEA: Color = Color::srgb(0.09, 0.73, 0.85);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Symbol {
    Hero,
    Player,
    Party,
    Local,
    Merchant,
    Enemy,
    Aggressive,
    Gate,
    Waypoint,
    Portal,
    Objective(Goal, Disposition),
}

impl Symbol {
    fn inhabitant(npc: &Npc) -> Self {
        match npc.role {
            NpcRole::Enemy if npc.disposition == Disposition::Aggressive => Self::Aggressive,
            NpcRole::Enemy => Self::Enemy,
            NpcRole::Merchant => Self::Merchant,
            NpcRole::Guide | NpcRole::Warden | NpcRole::Villager => Self::Local,
        }
    }

    fn key(self) -> Phrase {
        match self {
            Self::Hero => Phrase::WorldMapSelf,
            Self::Player => Phrase::WorldMapPlayer,
            Self::Party => Phrase::WorldParty,
            Self::Local => Phrase::WorldMapLocal,
            Self::Merchant => Phrase::WorldMapMerchant,
            Self::Enemy => Phrase::WorldNeutralEnemy,
            Self::Aggressive => Phrase::WorldAggressiveEnemy,
            Self::Gate => Phrase::WorldWaypointWalk,
            Self::Waypoint => Phrase::WorldWaypoint,
            Self::Portal => Phrase::WorldReturnPortal,
            Self::Objective(..) => Phrase::WorldMapTarget,
        }
    }

    fn mark(self) -> (char, Color) {
        match self {
            Self::Hero => (glyph::BULLSEYE, SEA),
            Self::Player => (glyph::PERSON, SKY),
            Self::Party => (glyph::FRIENDS, JADE),
            Self::Local => (glyph::PERSON, IVORY),
            Self::Merchant => (glyph::COINS, JADE),
            Self::Enemy | Self::Objective(Goal::Win(_), Disposition::Neutral) => {
                (glyph::SKULL, GOLD)
            }
            Self::Aggressive | Self::Objective(Goal::Win(_), Disposition::Aggressive) => {
                (glyph::SKULL, Color::srgb_u8(255, 99, 86))
            }
            Self::Gate => (glyph::AWAY, Color::srgb(0.82, 0.79, 0.69)),
            Self::Waypoint => (glyph::ENERGY, super::PATINA),
            Self::Portal => (glyph::COMPASS, Color::srgb(1., 0.58, 0.22)),
            Self::Objective(Goal::Travel(_), _) => (glyph::AWAY, GOLD),
            Self::Objective(Goal::Accept(_), _) => ('!', GOLD),
            Self::Objective(Goal::Complete(_), _) => (glyph::CHECK, GOLD),
        }
    }

    fn objective(self) -> bool {
        matches!(self, Self::Objective(..))
    }

    fn goal(view: &Snapshot) -> Option<Self> {
        let step = Goal::for_quest(view, view.quest.as_ref()?);
        let disposition = view
            .npcs
            .iter()
            .find(|npc| step.targets(npc))
            .map_or(Disposition::Neutral, |npc| npc.disposition);
        Some(Self::Objective(step, disposition))
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn regional_marks(&mut self, row: Entity, view: &Snapshot, zone: Zone) {
        let marks = [
            (view.me.zone == zone).then_some(Symbol::Hero),
            (view.quest_zone == Some(zone))
                .then(|| Symbol::goal(view))
                .flatten(),
            view.party
                .iter()
                .any(|a| a.id != view.me.id && a.zone == zone)
                .then_some(Symbol::Party),
        ];
        let size = self.kit.m.scaled(14.);
        for mark in marks.into_iter().flatten() {
            let slot = self.node(row, centred(size));
            self.symbol(slot, mark, size);
        }
    }

    pub(super) fn key(&mut self, parent: Entity, view: &Snapshot) {
        let goal = Symbol::goal(view);
        let symbols = [
            Symbol::Hero,
            Symbol::Player,
            Symbol::Party,
            Symbol::Local,
            Symbol::Merchant,
            Symbol::Enemy,
            Symbol::Aggressive,
            Symbol::Gate,
            Symbol::Waypoint,
            Symbol::Portal,
        ];
        for symbol in goal.into_iter().chain(symbols) {
            let present = match symbol {
                Symbol::Portal => view.me.portal.is_some(),
                Symbol::Gate => view.exits.iter().any(|exit| {
                    goal != Some(Symbol::Objective(
                        Goal::Travel(exit.to),
                        Disposition::Neutral,
                    ))
                }),
                Symbol::Party => view.party.iter().any(|m| m.id != view.me.id),
                Symbol::Player => view
                    .actors
                    .iter()
                    .any(|a| a.id != view.me.id && !view.party.iter().any(|m| m.id == a.id)),
                Symbol::Enemy | Symbol::Aggressive | Symbol::Merchant | Symbol::Local => {
                    view.npcs.iter().any(|n| Symbol::inhabitant(n) == symbol)
                }
                _ => true,
            };
            if present {
                let row = self.row(parent, 12.);
                let size = self.kit.m.scaled(21.);
                let box_id = self.node(row, centred(size));
                self.symbol(box_id, symbol, size);
                let label = self.tr(symbol.key());
                if matches!(symbol, Symbol::Enemy | Symbol::Aggressive) {
                    self.body(
                        row,
                        &format!("{} · {label}", self.tr(Phrase::WorldMapEnemy)),
                    );
                } else {
                    self.body(row, label);
                }
            }
        }
    }

    pub(super) fn pins(&mut self, plot: Entity, view: &Snapshot, chart: Chart) {
        let goal = Symbol::goal(view);
        self.north(plot, chart);
        for (i, player) in view.actors.iter().enumerate() {
            if player.id != view.me.id {
                let symbol = if view.party.iter().any(|member| member.id == player.id) {
                    Symbol::Party
                } else {
                    Symbol::Player
                };
                self.pin(plot, chart, Subject::Player(i), symbol, None);
            }
        }
        for (i, npc) in view.npcs.iter().enumerate() {
            let symbol = if let Some(Symbol::Objective(step, _)) = goal
                && step.targets(npc)
            {
                Symbol::Objective(step, npc.disposition)
            } else {
                Symbol::inhabitant(npc)
            };
            let name = words(&npc.name, self.lang());
            let detailed;
            let caption = if !chart.mini
                && let Some(&(_, level, _, _)) = view.enemy_rpg.iter().find(|row| row.0 == npc.id)
            {
                let rank = Phrase::WorldRpgLevel.fill(self.lang(), &[&level.to_string()]);
                detailed = format!("{name} · {rank}");
                &detailed
            } else {
                name
            };
            let label = (
                caption,
                label_on_left(npc.at.x, view.routes.radius(view.me.zone)),
            );
            self.pin(plot, chart, Subject::Inhabitant(i), symbol, Some(label));
        }
        for (i, exit) in view.exits.iter().enumerate() {
            let route = Symbol::Objective(Goal::Travel(exit.to), Disposition::Neutral);
            let symbol = if goal == Some(route) {
                route
            } else {
                Symbol::Gate
            };
            let label = (self.tr(district(exit.to)), exit.trail_end().x > 0);
            self.pin(plot, chart, Subject::Exit(i), symbol, Some(label));
        }
        let label = (
            self.tr(Phrase::WorldWaypoint),
            label_on_left(view.waypoint().x, view.routes.radius(view.me.zone)),
        );
        self.pin(
            plot,
            chart,
            Subject::Waypoint,
            Symbol::Waypoint,
            Some(label),
        );
        if let Some(place) = view.me.portal {
            let label = (
                self.tr(Phrase::WorldReturnPortal),
                label_on_left(place.town.x, view.routes.radius(view.me.zone)),
            );
            self.pin(plot, chart, Subject::Portal, Symbol::Portal, Some(label));
        }
        self.pin(plot, chart, Subject::Me, Symbol::Hero, None);
    }

    fn pin(
        &mut self,
        parent: Entity,
        chart: Chart,
        subject: Subject,
        symbol: Symbol,
        label: Option<(&str, bool)>,
    ) {
        let m = self.kit.m;
        let diameter = match symbol {
            Symbol::Hero | Symbol::Objective(..) | Symbol::Waypoint => 22.,
            Symbol::Player => 14.,
            _ => 20.,
        };
        let size = m.scaled(diameter) * if chart.mini { 0.8 } else { 1. };
        let anchor = self.node(
            parent,
            Node {
                position_type: PositionType::Absolute,
                ..centred(size)
            },
        );
        let order = match symbol {
            Symbol::Hero => 3,
            Symbol::Objective(..) => 2,
            Symbol::Party | Symbol::Waypoint | Symbol::Portal => 1,
            _ => 0,
        };
        self.cmd
            .entity(anchor)
            .insert((chart.anchor(subject, symbol.objective()), ZIndex(order)));
        if symbol.objective() || matches!(symbol, Symbol::Hero | Symbol::Waypoint) {
            let ink = if matches!(symbol, Symbol::Hero | Symbol::Waypoint) {
                super::PATINA
            } else {
                GOLD
            };
            let halo = self.node(
                anchor,
                Node {
                    position_type: PositionType::Absolute,
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::MAX,
                    ..centred(size * 1.65)
                },
            );
            self.cmd.entity(halo).insert((
                BackgroundColor(ink.with_alpha(0.20)),
                BorderColor::all(ink.with_alpha(0.86)),
            ));
        }
        self.symbol(anchor, symbol, size);
        if !chart.mini
            && let Some((name, left)) = label
        {
            self.inscription(anchor, subject, symbol, size, name, left);
        }
    }

    fn inscription(
        &mut self,
        anchor: Entity,
        subject: Subject,
        symbol: Symbol,
        size: f32,
        name: &str,
        left: bool,
    ) {
        let m = self.kit.m;
        // A covered name still belongs to the pin. Hovering the pin
        // reveals even a very long name in the shared tooltip.
        self.cmd
            .entity(anchor)
            .insert((Pickable::default(), AccessibleLabel::new(name.to_owned())));
        controls::attach_tooltip(self.cmd, anchor, self.kit, name);
        let offset = px_fixed(size + m.scaled(if symbol.objective() { 9. } else { 4. }));
        let panel = self.node(
            anchor,
            Node {
                position_type: PositionType::Absolute,
                left: if left { Val::Auto } else { offset },
                right: if left { offset } else { Val::Auto },
                padding: UiRect::axes(m.px(7.), m.px(2.)),
                border_radius: BorderRadius::MAX,
                border: UiRect::all(px_fixed(1.)),
                ..default()
            },
        );
        let ink = if symbol.objective() {
            GOLD
        } else {
            symbol.mark().1
        };
        self.cmd.entity(panel).insert((
            super::labels::Caption {
                priority: match symbol {
                    Symbol::Objective(..) => 0,
                    Symbol::Gate | Symbol::Portal | Symbol::Waypoint => 1,
                    Symbol::Merchant => 2,
                    Symbol::Enemy | Symbol::Aggressive => 3,
                    _ => 4,
                },
                index: match subject {
                    Subject::Waypoint => 0,
                    Subject::Inhabitant(i) | Subject::Exit(i) => i + 1,
                    _ => usize::MAX,
                },
            },
            BackgroundColor(Color::srgba(0.02, 0.038, 0.052, 0.89)),
            BorderColor::all(ink.with_alpha(if symbol.objective() { 0.95 } else { 0.38 })),
        ));
        let text = controls::label(self.cmd, self.kit, name, m.scaled(15.), ink);
        self.cmd.entity(panel).add_child(text);
    }

    fn symbol(&mut self, parent: Entity, symbol: Symbol, size: f32) {
        let (glyph, ink) = symbol.mark();
        let base = self.node(
            parent,
            Node {
                position_type: PositionType::Absolute,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(if symbol.objective() {
                    2.
                } else {
                    size
                })),
                ..centred(size)
            },
        );
        let fill = match symbol {
            Symbol::Objective(..) => ink,
            _ => tokens::OPAQUE,
        };
        let edge = if fill == tokens::OPAQUE {
            ink
        } else {
            tokens::INK
        };
        self.cmd
            .entity(base)
            .insert((BackgroundColor(fill), BorderColor::all(edge)));
        if symbol.objective() {
            self.cmd
                .entity(base)
                .insert(UiTransform::from_rotation(Rot2::degrees(45.)));
        }
        let color = match symbol {
            Symbol::Objective(..) => tokens::INK_ON_LIGHT,
            _ => ink,
        };
        if symbol == Symbol::Hero {
            let core = self.node(
                parent,
                Node {
                    border_radius: BorderRadius::all(px_fixed(size)),
                    border: UiRect::all(px_fixed(1.)),
                    ..centred(size * 0.66)
                },
            );
            self.cmd
                .entity(core)
                .insert((BackgroundColor(SEA), BorderColor::all(Color::WHITE)));
        } else if glyph == '!' {
            self.cmd.spawn((
                Text::new("!"),
                tf_bold(self.kit.fonts, size * 0.93),
                TextColor(color),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
                ChildOf(parent),
            ));
        } else {
            self.icon(parent, glyph, size * 0.56, color);
        }
    }

    fn north(&mut self, parent: Entity, chart: Chart) {
        let m = self.kit.m;
        let size = m.scaled(if chart.mini { 23. } else { 32. });
        let frame = self.node(
            parent,
            Node {
                position_type: PositionType::Absolute,
                top: m.px(if chart.mini { 5. } else { 22. }),
                left: m.px(if chart.mini { 5. } else { 22. }),
                border_radius: BorderRadius::all(px_fixed(size)),
                border: UiRect::all(px_fixed(1.)),
                ..centred(size)
            },
        );
        self.cmd.entity(frame).insert((
            BackgroundColor(tokens::OPAQUE),
            BorderColor::all(super::PATINA.with_alpha(0.7)),
        ));
        let needle = self.node(frame, centred(size));
        self.cmd
            .entity(needle)
            .insert(chart.anchor(Subject::North, false));
        self.icon(needle, glyph::CHEVRON_UP, size * 0.53, super::PATINA);
        let label = self.node(
            frame,
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(size + m.scaled(3.)),
                padding: UiRect::horizontal(m.px(3.)),
                border_radius: BorderRadius::all(m.px(6.)),
                ..default()
            },
        );
        self.cmd.entity(label).insert(BackgroundColor(tokens::MIST));
        self.badge(label, self.tr(Phrase::WorldMapNorth), IVORY);
    }
}

// Face away from the central path and the hero's arrival point, but
// turn inscriptions back into the chart in the outer chambers.
fn label_on_left(x: i16, radius: i16) -> bool {
    if x.unsigned_abs() >= radius.unsigned_abs() * 11 / 24 {
        x > 0
    } else {
        x < 0
    }
}

fn centred(size: f32) -> Node {
    Node {
        width: px_fixed(size),
        height: px_fixed(size),
        flex_shrink: 0.,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}
