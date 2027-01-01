//! Retain the measured rows across input and resizes. Mount no more than
//! twelve new pictures per frame, even when a whole deck arrives at once.
use super::{BuildField, Kit, LobbyState, Strip, Surface, Tray, Zone, cards, px_fixed, tokens};
use crate::buildui::{BuildMenu, UiFonts, focus::MenuOpener};
use baylee_client_core::deckbuilder::board::{Area, Bounds, Card, Column, Heading, Layout};
use baylee_core::deckrow::PrintChoice;
use bevy::{picking::hover::PickingInteraction, prelude::*};

#[allow(clippy::struct_excessive_bools)] // what the tile wears already
struct Mounted {
    tile: cards::Tile,
    card: Card,
    print: PrintChoice,
    count: u16,
    dim: bool,
    selected: bool,
    hover: bool,
    raised: bool,
    layer: i32,
}

#[derive(Default)]
pub(crate) struct Canvas {
    parent: Option<Entity>,
    area: Option<Area>,
    revision: u64,
    columns: Vec<Column>,
    tiles: Vec<Mounted>,
    headings: Vec<Entity>,
    tools: Option<cards::Controls>,
    tool_area: Option<ToolArea>,
    hits: Option<Vec<Card>>,
    text: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct ToolArea {
    pub width: f32,
    pub hit: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Canvas {
    fn update_heads(&mut self, commands: &mut Commands, kit: Kit, layout: &Layout, changed: bool) {
        let total = self.columns.iter().map(|col| col.count).sum();
        if changed || self.headings.len() != layout.heads.len() {
            for id in self.headings.drain(..) {
                commands.entity(id).try_despawn();
            }
        }
        let Some(parent) = self.parent else {
            return;
        };
        for (i, &(column, r)) in layout.heads.iter().enumerate() {
            let col = &self.columns[column];
            if let Some(&id) = self.headings.get(i) {
                commands
                    .entity(id)
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.top = px_fixed(r.y);
                        n.left = px_fixed(r.x);
                        n.width = px_fixed(r.width);
                    });
            } else {
                let id = cards::head(commands, kit, col, total, r);
                if col.heading == Heading::Leaders && col.cards.is_empty() {
                    let add = crate::buildui::glyph(
                        commands,
                        kit,
                        crate::hud::glyph::CROWN,
                        kit.m.head,
                        tokens::GOLD,
                    );
                    let slot = commands
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                top: px_fixed(r.height),
                                width: Val::Percent(100.),
                                aspect_ratio: Some(5. / 7.),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border_radius: BorderRadius::all(px_fixed(8.)),
                                ..default()
                            },
                            BackgroundColor(tokens::CONTROL),
                            super::Target::Leader,
                            super::Press::Build(super::BuildPress::ChooseCommander(false)),
                        ))
                        .add_child(add)
                        .id();
                    commands.entity(id).add_child(slot);
                }
                commands.entity(parent).add_child(id);
                self.headings.push(id);
            }
        }
    }

    fn reconcile(&mut self, commands: &mut Commands, state: &LobbyState) {
        let deck = state.lobby.builder();
        let refresh = self.revision != deck.pool_revision() || self.text != state.build.reads_text;
        self.revision = deck.pool_revision();
        self.text = state.build.reads_text;
        let mut rows = std::collections::BTreeMap::<_, Vec<_>>::new();
        for c in self.columns.iter().flat_map(|col| &col.cards) {
            rows.entry((c.slot, c.leader)).or_default().push(*c);
        }
        self.tiles.retain_mut(|m| {
            let next = rows.get(&(m.card.slot, m.card.leader)).and_then(|cs| {
                cs.iter()
                    .find(|c| c.entry(deck).is_some_and(|e| e.print == m.print))
            });
            if !refresh && let Some(&c) = next {
                if c != m.card {
                    commands.entity(m.tile.id).insert((
                        super::Action::Select(c).press(),
                        cards::Picture(c),
                        MenuOpener(BuildMenu::Deck(c.row)),
                    ));
                    m.card = c;
                }
                return true;
            }
            commands.entity(m.tile.id).try_despawn();
            false
        });
    }

    fn mount(
        &mut self,
        commands: &mut Commands,
        state: &LobbyState,
        kit: Kit,
        layout: &Layout,
        moved: bool,
    ) {
        let Some(parent) = self.parent else {
            return;
        };
        let deck = state.lobby.builder();
        let mut budget = 12;
        let mounted: std::collections::BTreeMap<_, _> = self
            .tiles
            .iter()
            .enumerate()
            .map(|(i, m)| ((m.card.row, m.card.leader), i))
            .collect();
        for (i, &place) in layout.places.iter().enumerate() {
            let c = place.card;
            let existing = mounted.get(&(c.row, c.leader)).copied();
            let fresh = existing.is_none();
            let m = if let Some(at) = existing {
                &mut self.tiles[at]
            } else {
                if budget == 0 {
                    continue;
                }
                budget -= 1;
                let tile = cards::spawn(commands, kit, state, place);
                commands.entity(parent).add_child(tile.id);
                self.tiles.push(Mounted {
                    tile,
                    card: c,
                    print: deck.entries(c.zone)[c.row].print.clone(),
                    count: 0,
                    dim: false,
                    selected: false,
                    hover: false,
                    raised: false,
                    layer: 0,
                });
                self.tiles.last_mut().expect("just mounted")
            };
            if fresh || moved {
                cards::position(commands, &m.tile, place);
                m.layer = i32::try_from(i).unwrap_or_default();
                m.raised = false;
                commands.entity(m.tile.id).insert(ZIndex(m.layer));
            }
            let count = c.copies(deck);
            if count != m.count {
                m.count = count;
                commands
                    .entity(m.tile.count)
                    .insert(Text::new(format!("×{count}")))
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.display = if count > 1 {
                            Display::Flex
                        } else {
                            Display::None
                        };
                    });
            }
            let dim = self.hits.as_ref().is_some_and(|hits| !hits.contains(&c));
            if m.dim != dim {
                m.dim = dim;
                commands
                    .entity(m.tile.shade)
                    .insert(BackgroundColor(if dim {
                        Color::BLACK.with_alpha(0.65)
                    } else {
                        Color::NONE
                    }));
            }
        }
    }

    /// Rings the chosen cards and takes the one being worked on out of its
    /// stack, so the whole of it shows where it lies. Returns that card.
    fn highlight(
        &mut self,
        commands: &mut Commands,
        kit: Kit,
        state: &LobbyState,
        picking: &Query<&PickingInteraction>,
        still: bool,
        ring: Option<Card>,
    ) -> Option<Card> {
        let touched = |e: Entity| picking.get(e).is_ok_and(|p| *p != PickingInteraction::None);
        let selection = &state.build.board.selection;
        let cursor = selection.cursor.or(ring);
        // The buttons lie over the card: on them, it is still the one meant.
        let hot = self
            .tools
            .as_ref()
            .filter(|t| t.buttons.iter().any(|e| touched(*e)))
            .and_then(|t| t.card)
            .or_else(|| {
                self.tiles
                    .iter()
                    .find(|m| touched(m.tile.id))
                    .map(|m| m.card)
            });
        let covered = state.build.covered() || state.lobby.builder().picker().is_some();
        let tool = hot
            .or_else(|| cursor.filter(|c| self.tiles.iter().any(|m| m.card == *c)))
            .filter(|_| !covered);
        for m in &mut self.tiles {
            let hover = hot == Some(m.card);
            let selected = selection.cards.contains(&m.card) || cursor == Some(m.card);
            if m.hover != hover || m.selected != selected {
                m.hover = hover;
                m.selected = selected;
                let lift = if hover && !still { -4. } else { 0. };
                commands.entity(m.tile.picture).insert((
                    Outline::new(
                        px_fixed(2.),
                        px_fixed(0.),
                        if selected {
                            tokens::ACCENT
                        } else if hover {
                            tokens::GOLD
                        } else {
                            Color::NONE
                        },
                    ),
                    UiTransform::from_translation(Val2::px(0., lift)),
                ));
            }
            let raised = tool == Some(m.card);
            if m.raised != raised {
                m.raised = raised;
                commands.entity(m.tile.id).insert(ZIndex(if raised {
                    cards::RAISED
                } else {
                    m.layer
                }));
            }
        }
        if self.tools.is_none()
            && let Some(c) = tool
            && let Some(parent) = self.parent
        {
            let controls = cards::Controls::spawn(commands, kit, c);
            commands.entity(parent).add_child(controls.id);
            self.tools = Some(controls);
        }
        tool
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn draw(
    mut commands: Commands,
    mut state: ResMut<LobbyState>,
    fonts: Option<Res<UiFonts>>,
    prefs: Res<crate::prefs::Prefs>,
    mut surfaces: Query<(
        Entity,
        &Surface,
        &ComputedNode,
        &mut ScrollPosition,
        Option<&Outline>,
    )>,
    mut panels: Query<(&mut Node, Has<Tray>), Or<(With<Tray>, With<Strip>)>>,
    picking: Query<&PickingInteraction>,
    mut memory: Local<[Canvas; 2]>,
) {
    if surfaces.is_empty() {
        if memory[0].parent.is_some() {
            *memory = default();
        }
        return;
    }
    let Some(fonts) = fonts else {
        return;
    };
    let dirty = state.is_changed();
    let state = state.bypass_change_detection();
    let board = &state.build.board;
    for (mut node, tray) in &mut panels {
        let show = if tray { board.tray } else { board.side };
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    for (parent, surface, computed, mut scroll, focus) in &mut surfaces {
        let zone = surface.0;
        let side = zone == Zone::Side;
        if side && !state.build.board.side {
            continue;
        }
        let m = surface.1;
        state.build.board.tray_columns = super::tray::geometry(m).1;
        let kit = Kit {
            m,
            fonts: &fonts,
            language: state.lobby.lang(),
        };
        let size = computed.size() * computed.inverse_scale_factor();
        if size.min_element() < 1. {
            continue;
        }
        let cache = &mut memory[usize::from(side)];
        let new = cache.parent != Some(parent);
        if new {
            *cache = Canvas {
                parent: Some(parent),
                ..default()
            };
        }
        let board = &state.build.board;
        let area = Area {
            width: size.x,
            height: size.y,
            bar: if m.touch() {
                44_f32.max(m.hit)
            } else {
                (m.small * 1.6).max(22.)
            },
            size: if side {
                Some((size.y / 1.4).clamp(80., 128.))
            } else {
                board.size
            },
        };
        let moved = cache.layout(&mut commands, state, kit, area, side, dirty || new);
        let board = &state.build.board;
        let layout = if side {
            &board.side_layout
        } else {
            &board.main_layout
        };
        if moved || dirty || cache.tiles.len() < layout.places.len() {
            cache.mount(&mut commands, state, kit, layout, moved);
        }
        let tool = cache.highlight(
            &mut commands,
            kit,
            state,
            &picking,
            prefs.all().reduce_motion,
            // The keys are here and have chosen nothing yet.
            focus
                .filter(|o| o.color != Color::NONE)
                .and_then(|_| layout.places.first())
                .map(|p| p.card),
        );
        cache.position_tools(
            &mut commands,
            layout,
            tool,
            ToolArea {
                width: size.x,
                hit: m.hit.max(36.),
                top: scroll.0.y,
                bottom: scroll.0.y + size.y,
            },
            moved,
        );
        reveal(&mut state.build.board, zone, &mut scroll, size.y);
    }
}

fn reveal(board: &mut super::State, zone: Zone, scroll: &mut ScrollPosition, height: f32) {
    let layout = if zone == Zone::Main {
        &board.main_layout
    } else {
        &board.side_layout
    };
    let mut y = scroll.0.y;
    let arriving = board
        .arriving
        .filter(|(_, z)| *z == zone)
        .and_then(|(slot, _)| {
            layout
                .places
                .iter()
                .find(|p| p.card.slot == slot)
                .map(|p| p.card)
        });
    if let Some(c) = arriving.or(board.reveal.filter(|c| c.zone == zone))
        && let Some(p) = layout.places.iter().find(|p| p.card == c)
    {
        let Bounds { y: top, .. } = p.rect;
        y = y.max(top + p.exposed.min(height) - height).min(top);
        board.reveal = None;
    }
    y = y.clamp(0., (layout.height - height).max(0.));
    if (scroll.0.y - y).abs() > 0.01 {
        scroll.0.y = y;
    }
}

impl Canvas {
    fn layout(
        &mut self,
        commands: &mut Commands,
        state: &mut LobbyState,
        kit: Kit,
        area: Area,
        side: bool,
        dirty: bool,
    ) -> bool {
        let deck = state.lobby.builder();
        let board = &state.build.board;
        let mut changed = false;
        if dirty {
            let mut columns = deck.board_columns(board.order);
            columns.retain(|c| (c.heading == Heading::Side) == side);
            self.hits = (!deck.buffer(BuildField::DeckSearch).text().is_empty())
                .then(|| deck.board_hits(&columns));
            changed = columns != self.columns;
            if changed {
                self.columns = columns;
            }
            if changed
                || self.revision != deck.pool_revision()
                || self.text != state.build.reads_text
                || self
                    .tiles
                    .iter()
                    .any(|m| m.card.entry(deck).is_none_or(|e| e.print != m.print))
            {
                self.reconcile(commands, state);
            }
        }
        let moved = changed || self.area != Some(area);
        if moved {
            let layout = area.layout(&self.columns);
            self.update_heads(commands, kit, &layout, changed);
            self.area = Some(area);
            if side {
                state.build.board.side_layout = layout;
            } else {
                state.build.board.main_layout = layout;
            }
        }

        moved
    }
    fn position_tools(
        &mut self,
        commands: &mut Commands,
        layout: &Layout,
        tool: Option<Card>,
        bounds: ToolArea,
        moved: bool,
    ) {
        if let Some(controls) = self.tools.as_mut()
            && (moved || controls.card != tool || self.tool_area != Some(bounds))
        {
            let p = tool
                .and_then(|c| layout.places.iter().find(|p| p.card == c))
                .copied()
                .filter(|p| p.rect.y + p.exposed > bounds.top && p.rect.y < bounds.bottom);
            controls.place(commands, p, bounds);
            self.tool_area = Some(bounds);
        }
    }
}
