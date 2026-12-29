//! A controller at the table's own controls: the answers on the shelf, the
//! rows of a sheet, the menus, the stack and the seats.
//!
//! The table has no order of stops. What it draws for a mouse is a control
//! here, found again on every press: whatever is drawn, takes a click and is
//! not covered. So a control that somebody adds is reached without being named
//! in a list, and a question that can be clicked can be answered.
//!
//! The upper buttons behind go round the parts of the table ([`Zone`]). In the
//! first of them the card cursor walks, as it does for the keyboard. In every
//! other one a ring stands on a control, a direction goes to the one that lies
//! there, and Accept presses it: with the click a mouse would make, so that
//! what guards an answer from a click guards it from a button.

use baylee_client_core::padmap::asks::{Begins, begins};
use baylee_client_core::padmap::{Door, Way};
use baylee_core::ids::ObjectId;
use bevy::camera::NormalizedRenderTarget;
use bevy::ecs::system::SystemParam;
use bevy::picking::backend::HitData;
use bevy::picking::events::{Pointer, PointerClick, PointerPress};
use bevy::picking::pointer::{Location, PointerButton, PointerId};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, ComputedStackIndex, InteractionDisabled, UiGlobalTransform};
use bevy::window::{PrimaryWindow, WindowRef};

use crate::Duel;
use crate::ambience::Feel;
use crate::hud;
use crate::shellkit::focus::spatial::Room;
use crate::shellkit::hands::Hands;
use crate::ui_button::UiButton;
use baylee_client_kit::scroll::ListScrolled;

/// The parts of the table, in the order the buttons behind go round.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Zone {
    /// The cards in hand and on the table, where the card cursor walks.
    #[default]
    Cards,
    /// The shelf with the question and its answers.
    Answers,
    /// The dialog of the zones.
    Tray,
    /// A sheet, a menu or a list that lies over the table, and the buttons in
    /// its corners.
    Over,
    /// The stack.
    Stack,
    /// The players.
    Seats,
}

/// What a controller asks for among the controls.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reach {
    /// The next part of the table, or the one before.
    Zone {
        /// Onwards.
        forward: bool,
    },
    /// The control on that side.
    Step(Way),
    /// Press the one the ring stands on.
    Press,
    /// Back to the cards.
    Leave,
    /// The game menu, open or shut.
    Menu,
}

/// What a door is for among the controls; `None` where it is the table's.
pub(super) fn at_control(
    door: Door,
    shifted: bool,
    reached: Option<At>,
    duel: &Duel,
) -> Option<Reach> {
    Some(match door {
        Door::Previous => Reach::Zone { forward: false },
        Door::Next => Reach::Zone { forward: true },
        Door::Menu => Reach::Menu,
        Door::Accept if reached.is_some() && !shifted => Reach::Press,
        // What stands open is closed first, as it is by `Esc`; then the ring
        // goes back to the cards.
        Door::Back if reached.is_some_and(|at| !closes(at.zone, duel)) => Reach::Leave,
        _ => return None,
    })
}

/// The card that is taken up while an order is being made: the directions move
/// it, as the cursor's keys do.
pub(super) fn holds(duel: &Duel) -> Option<ObjectId> {
    let question = duel.interaction.as_ref().filter(|i| i.is_mine())?;
    question.arrangement()?.held()
}

/// Whether *cancel* closes what the ring stands in.
fn closes(zone: Zone, duel: &Duel) -> bool {
    match zone {
        Zone::Tray => duel.browser.may_be_put_away(),
        Zone::Over => {
            duel.game_menu
                || duel.log_open
                || duel.armed.is_some()
                || duel.ability_menu.is_some()
                || duel.cast_menu.is_some()
                || duel.arrangement_menu.is_some()
                || duel.dungeons.open.is_some()
                || duel.reveals.current().is_some()
        }
        Zone::Cards | Zone::Stack | Zone::Answers | Zone::Seats => false,
    }
}

/// The control the ring stands on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct At {
    /// The control.
    pub control: Entity,
    /// The part of the table it belongs to.
    pub zone: Zone,
    /// Where it was drawn when it was last seen, in the display's own pixels.
    pub place: Rect,
    /// The question it was reached on.
    question: u64,
}

/// Where a controller is among the controls; `None` while the card cursor has
/// the directions.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub struct Reached(pub Option<At>);

impl Reached {
    /// Whether the ring is on the shelf with the answers. The card under the
    /// cursor is not what the player looks at then, and on a telephone its
    /// preview lies over them.
    #[must_use]
    pub fn at_the_answers(self) -> bool {
        self.0.is_some_and(|at| at.zone == Zone::Answers)
    }

    /// The ring on a control that is made up.
    #[cfg(test)]
    pub(crate) const fn on(control: Entity, zone: Zone) -> Self {
        Self(Some(At {
            control,
            zone,
            place: Rect::EMPTY,
            question: 0,
        }))
    }
}

impl Zone {
    /// Its name for the harness.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cards => "cards",
            Self::Answers => "answers",
            Self::Tray => "tray",
            Self::Over => "over",
            Self::Stack => "stack",
            Self::Seats => "seats",
        }
    }
}

/// The controls, and what may lie over them.
type Control = Or<(
    With<UiButton>,
    With<Feel>,
    With<hud::PromptButton>,
    With<hud::MenuButton>,
    With<hud::ChoiceButton>,
    With<hud::AbilityButton>,
    With<hud::TrayCard>,
    With<hud::SeatStep>,
    With<hud::PlayerTab>,
    With<hud::PlateTab>,
)>;

type Drawn = (
    Entity,
    &'static ComputedNode,
    &'static ComputedStackIndex,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
    Option<&'static Pickable>,
);

/// Which part of the table a node is the root of, in [`Table::zone`]'s order.
type Roots = (
    Has<hud::TrayPanel>,
    Has<hud::StackPanel>,
    Has<hud::LedgeShelf>,
    Has<hud::SeatBarRoot>,
    Has<hud::MenuPanel>,
);

/// A row of a question or a card of a zone.
type Row = Or<(With<hud::ChoiceButton>, With<hud::TrayCard>)>;

#[derive(SystemParam)]
struct Table<'w, 's> {
    nodes: Query<'w, 's, Drawn>,
    controls: Query<'w, 's, (), (Control, Without<InteractionDisabled>)>,
    parents: Query<'w, 's, &'static ChildOf>,
    clips: Query<'w, 's, &'static Node>,
    zones: Query<'w, 's, Roots>,
    answers: Query<'w, 's, &'static hud::PromptButton>,
    menus: Query<'w, 's, &'static hud::MenuButton>,
    rows: Query<'w, 's, (), Row>,
    cards: Query<'w, 's, &'static hud::TrayCard>,
}

/// A control as it is drawn now.
#[derive(Clone, Copy, Debug)]
struct Seen {
    control: Entity,
    zone: Zone,
    place: Rect,
}

impl Table<'_, '_> {
    fn lineage(&self, of: Entity) -> impl Iterator<Item = Entity> {
        std::iter::once(of).chain(self.parents.iter_ancestors(of))
    }

    fn zone(&self, of: Entity) -> Zone {
        self.lineage(of)
            .find_map(|at| match self.zones.get(at).ok()? {
                (.., true) => Some(Zone::Over),
                (true, ..) => Some(Zone::Tray),
                (_, true, ..) => Some(Zone::Stack),
                (_, _, true, ..) => Some(Zone::Answers),
                (_, _, _, true, _) => Some(Zone::Seats),
                _ => None,
            })
            .unwrap_or(Zone::Over)
    }

    /// Every control that a click would reach. One in a list that is scrolled
    /// away counts, because the step to it brings it in.
    fn seen(&self) -> Vec<Seen> {
        let mut over: Vec<(u32, Entity, Rect)> = Vec::new();
        let mut found: Vec<(u32, Entity, Rect)> = Vec::new();
        for (entity, node, index, at, visible, pickable) in &self.nodes {
            if !visible.get() || node.size().min_element() <= 0.0 {
                continue;
            }
            let place = drawn_at(node, at);
            if pickable.is_none_or(|p| p.should_block_lower) {
                over.push((index.0, entity, place));
            }
            if pickable.is_none_or(|p| p.is_hoverable) && self.controls.contains(entity) {
                found.push((index.0, entity, place));
            }
        }
        let mut seen: Vec<Seen> = Vec::new();
        for (_, control, place) in &found {
            let shown = self.shown(*control, *place);
            let middle = shown.unwrap_or(*place).center();
            let covered = shown.is_some()
                && over
                    .iter()
                    .filter(|(_, _, other)| other.contains(middle))
                    .filter(|(_, other, _)| self.shows_at(*other, middle))
                    .max_by_key(|(index, ..)| *index)
                    .is_some_and(|(_, top, _)| !self.lineage(*top).any(|at| at == *control));
            // A control round another of the same size is the same one.
            let doubled = found.iter().any(|(_, inner, small)| {
                inner != control
                    && place.contains(small.center())
                    && small.size().element_product() > 0.8 * place.size().element_product()
                    && self.parents.iter_ancestors(*inner).any(|at| at == *control)
            });
            if !covered && !doubled {
                seen.push(Seen {
                    control: *control,
                    zone: self.zone(*control),
                    place: *place,
                });
            }
        }
        seen
    }

    /// The part of `place` that the boxes it stands in show.
    fn shown(&self, of: Entity, place: Rect) -> Option<Rect> {
        self.parents
            .iter_ancestors(of)
            .try_fold(place, |place, above| {
                let clips = self
                    .clips
                    .get(above)
                    .is_ok_and(|node| !node.overflow.is_visible());
                if !clips {
                    return Some(place);
                }
                let (_, node, _, at, ..) = self.nodes.get(above).ok()?;
                let both = place.intersect(Rect::from_center_size(at.translation, node.size()));
                (!both.is_empty()).then_some(both)
            })
    }

    fn shows_at(&self, entity: Entity, point: Vec2) -> bool {
        let Ok((_, node, _, at, ..)) = self.nodes.get(entity) else {
            return false;
        };
        let place = Rect::from_center_size(at.translation, node.size());
        self.shown(entity, place)
            .is_some_and(|shown| shown.contains(point))
    }

    /// Where the ring stands on a question that is answered by its buttons:
    /// on what says yes, else on the first row that can be chosen. Never on a
    /// refusal, which one press too many would give.
    fn first(&self, seen: &[Seen], duel: &Duel) -> Option<Seen> {
        use hud::PromptAction as P;
        let question = duel.interaction.as_ref().filter(|i| i.is_mine())?;
        if begins(&question.prompt()) != Begins::Controls
            && !duel.browser.answers_here(Some(question))
        {
            return None;
        }
        let says_yes = |seen: &&Seen| {
            self.answers
                .get(seen.control)
                .is_ok_and(|answer| matches!(answer.action, P::Yes | P::Keep))
        };
        seen.iter()
            .find(says_yes)
            .or_else(|| {
                seen.iter()
                    .filter(|seen| self.rows.contains(seen.control))
                    .min_by(|a, b| reading(a, b))
            })
            .copied()
    }

    /// The first row of the game menu, once it is drawn.
    fn menus_first(&self, seen: &[Seen]) -> Option<Seen> {
        let inside = |seen: &&Seen| {
            let mut above = self.lineage(seen.control);
            above.any(|at| self.zones.get(at).is_ok_and(|(.., menu)| menu))
        };
        seen.iter()
            .filter(inside)
            .min_by(|a, b| reading(a, b))
            .copied()
    }

    /// Where the ring stands in a part of the table that was gone to: on the
    /// question's answers before the tools beside them, and on no refusal.
    fn entry(&self, here: &[Seen], duel: &Duel) -> Option<Seen> {
        use hud::PromptAction as P;
        let refuses = |seen: &Seen| {
            self.answers
                .get(seen.control)
                .is_ok_and(|answer| matches!(answer.action, P::No | P::NoBatch | P::Mulligan))
        };
        let tool = |seen: &Seen| !self.answers.contains(seen.control);
        self.first(here, duel).or_else(|| {
            here.iter()
                .min_by(|a, b| {
                    (refuses(a), tool(a))
                        .cmp(&(refuses(b), tool(b)))
                        .then_with(|| reading(a, b))
                })
                .copied()
        })
    }
}

/// Keeps the ring on the control it stood on, which is drawn anew under it,
/// and does what the controller asked for.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn walk(
    mut asked: MessageReader<Reach>,
    duel: Option<Res<Duel>>,
    hands: Option<Res<Hands>>,
    pads: Res<super::Pads>,
    table: Table,
    mut room: Room,
    mut reached: ResMut<Reached>,
    (mut began, mut enters): (Local<Option<u64>>, Local<bool>),
    mut moved: MessageWriter<ListScrolled>,
    mut clicks: Click,
) {
    let asks: Vec<Reach> = asked.read().copied().collect();
    let open = pads.at_table();
    let pad = hands.is_some_and(|hands| hands.pad().is_some());
    let Some(duel) = duel.filter(|_| open && pad) else {
        reached.set_if_neq(Reached(None));
        *began = None;
        return;
    };
    let question = duel.question_number;
    let fresh = *began != Some(question);
    if asks.is_empty() && reached.0.is_none() && !fresh && !*enters {
        return;
    }
    let seen = table.seen();
    let at = |seen: Seen| At {
        control: seen.control,
        zone: seen.zone,
        place: seen.place,
        question,
    };
    // The control of the last question answers nothing of this one. A place
    // that has no part in the question keeps the ring: a menu, the stack.
    let mut now = reached
        .0
        .filter(|was| was.question == question || !matches!(was.zone, Zone::Answers | Zone::Tray));
    now = now.and_then(|was| again(was, &seen)).map(at);
    // A card that is taken up has the ring wherever it is put, so that Accept
    // puts it down there.
    if let Some(card) = holds(&duel) {
        let is_it = |seen: &&Seen| {
            let drawn = table.cards.get(seen.control);
            drawn.is_ok_and(|drawn| drawn.object == card)
        };
        now = seen.iter().find(is_it).copied().map(at).or(now);
    }
    if fresh && now.is_none() {
        // The answers are drawn a frame or two after the question has come.
        if let Some(first) = table.first(&seen, &duel) {
            now = Some(at(first));
            *began = Some(question);
        } else if duel.interaction.as_ref().is_none_or(|i| {
            !i.is_mine()
                || begins(&i.prompt()) != Begins::Controls && !duel.browser.answers_here(Some(i))
        }) {
            *began = Some(question);
        }
    } else if fresh {
        *began = Some(question);
    }
    // The menu that a button opened has the ring as soon as it is drawn.
    if *enters
        && duel.game_menu
        && let Some(first) = table.menus_first(&seen)
    {
        now = Some(at(first));
        *enters = false;
    }
    for ask in asks {
        match ask {
            Reach::Leave => now = None,
            Reach::Zone { forward } => {
                now = beside(
                    now.map_or(Zone::Cards, |at| at.zone),
                    forward,
                    &seen,
                    &table,
                    &duel,
                )
                .map(at);
            }
            Reach::Step(way) => {
                let Some(from) = now else { continue };
                let around: Vec<(Entity, ())> = seen
                    .iter()
                    .filter(|other| other.zone == from.zone)
                    .map(|other| (other.control, ()))
                    .collect();
                if let Some(to) = room.step(from.control, way, &around) {
                    now = seen.iter().find(|seen| seen.control == to).copied().map(at);
                    room.reveal(to, &mut moved);
                }
            }
            Reach::Menu => {
                let opens = |seen: &&Seen| {
                    table
                        .menus
                        .get(seen.control)
                        .is_ok_and(|menu| menu.action == hud::MenuAction::ToggleGameMenu)
                };
                if let Some(menu) = seen.iter().find(opens).copied() {
                    clicks.on(menu.control, menu.place.center());
                    *enters = !duel.game_menu;
                    now = None;
                }
            }
            Reach::Press => {
                if let Some(at) = now {
                    clicks.on(at.control, at.place.center());
                }
            }
        }
    }
    reached.set_if_neq(Reached(now));
}

/// Where a node is drawn, in the display's own pixels. A plate at the far side
/// of the table is drawn smaller than it is laid out.
pub(super) fn drawn_at(node: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    let (scale, _, middle) = at.to_scale_angle_translation();
    Rect::from_center_size(middle, node.size() * scale.abs())
}

/// The one that is read first, from the top and from the left.
fn reading(a: &Seen, b: &Seen) -> std::cmp::Ordering {
    let (a, b) = (a.place.min, b.place.min);
    a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x))
}

/// The control the ring stood on, or the one drawn in its place.
fn again(was: At, seen: &[Seen]) -> Option<Seen> {
    /// How far a control may move while it is drawn anew.
    const NEAR: f32 = 48.0;
    let far = |seen: &&Seen| seen.place.center().distance(was.place.center());
    seen.iter()
        .find(|seen| seen.control == was.control)
        .or_else(|| {
            seen.iter()
                .filter(|seen| seen.zone == was.zone && far(seen) < NEAR)
                .min_by(|a, b| far(a).total_cmp(&far(b)))
        })
        .copied()
}

/// The first control of the next part of the table that has any; `None` for
/// the cards.
fn beside(from: Zone, forward: bool, seen: &[Seen], table: &Table, duel: &Duel) -> Option<Seen> {
    let mut zones: Vec<Zone> = seen
        .iter()
        .map(|seen| seen.zone)
        .chain([Zone::Cards])
        .collect();
    zones.sort_unstable();
    zones.dedup();
    let at = zones.iter().position(|zone| *zone == from).unwrap_or(0);
    let step = if forward { 1 } else { zones.len() - 1 };
    let zone = zones[(at + step) % zones.len()];
    let here: Vec<Seen> = seen
        .iter()
        .filter(|seen| seen.zone == zone)
        .copied()
        .collect();
    table.entry(&here, duel)
}

/// A click as a mouse makes it, on a control that a controller chose.
#[derive(SystemParam)]
struct Click<'w, 's> {
    commands: Commands<'w, 's>,
    windows: Query<'w, 's, (Entity, &'static Window), With<PrimaryWindow>>,
    clicks: MessageWriter<'w, PointerClick>,
}

impl Click<'_, '_> {
    fn on(&mut self, control: Entity, middle: Vec2) {
        let Ok((entity, window)) = self.windows.single() else {
            return;
        };
        let Some(target) = WindowRef::Primary.normalize(Some(entity)) else {
            return;
        };
        let pointer = Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::Window(target),
                position: middle / window.scale_factor(),
            },
        );
        let hit = HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        // The press for the buttons that note who holds them, and only for
        // them: its message would begin a drag. Their hold is gone again with
        // this frame, since no pointer is down.
        self.commands.trigger(PointerPress {
            entity: control,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit.clone(),
            count: 1,
        });
        let click = PointerClick {
            entity: control,
            pointer,
            button: PointerButton::Primary,
            hit,
            duration: std::time::Duration::ZERO,
            count: 1,
        };
        self.commands.trigger(click.clone());
        self.clicks.write(click);
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Reached>()
        .add_message::<Reach>()
        .add_message::<PointerClick>()
        .add_message::<ListScrolled>()
        .add_systems(
            PreUpdate,
            walk.after(super::PadSystems)
                .after(bevy::picking::PickingSystems::Last),
        );
}
