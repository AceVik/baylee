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

use std::hash::{Hash, Hasher};

use baylee_client_core::interaction::{AttackOption, BlockRow, Interaction, Prompt};
use baylee_client_core::padmap::asks::{Begins, begins};
use baylee_client_core::padmap::{Door, Way};
use baylee_client_core::targeting::{self, Target};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::Pending;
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

/// How long the ring waits for the sheet of a question to be drawn, in seconds.
const COMES: f64 = 0.4;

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
    if duel.question_is_aside() {
        return None;
    }
    question.arrangement()?.held()
}

/// Whether *cancel* closes what the ring stands in, or brings back the
/// question that waits.
fn closes(zone: Zone, duel: &Duel) -> bool {
    if duel.question_is_aside() {
        return true;
    }
    match zone {
        Zone::Tray => duel.browser.is_open(),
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

/// How the ring came to stand on what it stands on. A press that was on its
/// way before the player could see where the ring is does nothing.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Came {
    /// The player went there, or has pressed it before.
    Gone,
    /// At this time the ring was put there and nobody asked for it, or what the
    /// control says changed under it.
    Put(f64),
}

impl At {
    /// Whether Accept is heard at `now`, if what comes up has to stand for
    /// `guard` first.
    pub(super) fn hears(&self, guard: f64, now: f64) -> bool {
        match self.came {
            Came::Gone => true,
            Came::Put(since) => now - since >= guard,
        }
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
    /// The words on it, as a number that tells them from others.
    says: u64,
    came: Came,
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
            says: 0,
            came: Came::Gone,
        }))
    }
}

/// How the ring went without the player having sent it away. The next Accept
/// was meant for the control it stood on and not for the card under the cursor.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub(super) struct Went {
    /// Where it stood as something else was taken in hand, which a mouse that
    /// is only bumped does too. It comes back with the controller.
    pub(super) rests: Option<At>,
    /// When the control went, or its question did.
    pub(super) lost: Option<f64>,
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
    Has<hud::WaitingBar>,
);

/// A row of a question or a card of a zone.
type Row = Or<(With<hud::ChoiceButton>, With<hud::TrayCard>)>;

#[derive(SystemParam)]
pub(super) struct Table<'w, 's> {
    nodes: Query<'w, 's, Drawn>,
    controls: Query<'w, 's, (), (Control, Without<InteractionDisabled>)>,
    parents: Query<'w, 's, &'static ChildOf>,
    clips: Query<'w, 's, &'static Node>,
    zones: Query<'w, 's, Roots>,
    answers: Query<'w, 's, &'static hud::PromptButton>,
    menus: Query<'w, 's, &'static hud::MenuButton>,
    rows: Query<'w, 's, (), Row>,
    choices: Query<'w, 's, &'static hud::ChoiceButton>,
    cards: Query<'w, 's, &'static hud::TrayCard>,
    within: Query<'w, 's, &'static Children>,
    words: Query<'w, 's, &'static Text>,
    lists: Query<'w, 's, (), Lists>,
}

/// What lies over the table and has no part in its question: the menus and
/// the lists that are read.
type Lists = Or<(
    With<hud::MenuPanel>,
    With<hud::LogPanel>,
    With<hud::replay_bar::ReplayBar>,
    With<hud::replay_bar::ReplaySheet>,
)>;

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
                (.., true) => Some(Zone::Answers),
                (.., true, _) => Some(Zone::Over),
                (true, ..) => Some(Zone::Tray),
                (_, true, ..) => Some(Zone::Stack),
                (_, _, true, ..) => Some(Zone::Answers),
                (_, _, _, true, ..) => Some(Zone::Seats),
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

    /// The words on a control, as a number that tells them from others. What
    /// counts or ticks on it is no other word, nor is a mark before it.
    fn says(&self, control: Entity) -> u64 {
        let mut words = std::hash::DefaultHasher::new();
        let all = std::iter::once(control).chain(self.within.iter_descendants(control));
        for sign in all
            .filter_map(|at| self.words.get(at).ok())
            .flat_map(|text| text.0.chars())
            .filter(|sign| sign.is_alphabetic())
        {
            sign.hash(&mut words);
        }
        words.finish()
    }

    /// Whether the ring stays where it is when another question comes. The
    /// answers and the rows of the last one answer nothing of this one, and a
    /// sheet is entered anew, at the row that one press too many may choose.
    fn outlives(&self, was: At) -> bool {
        match was.zone {
            Zone::Cards | Zone::Stack | Zone::Seats => true,
            Zone::Answers | Zone::Tray => false,
            Zone::Over => {
                use hud::MenuAction as M;
                let menu = self.menus.get(was.control);
                menu.is_ok_and(|menu| matches!(menu.action, M::ToggleGameMenu | M::ToggleLog))
                    || self.lineage(was.control).any(|at| self.lists.contains(at))
            }
        }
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

    /// Where the ring stands on a question that has rows or answers: on what
    /// says yes, else on the first row that can be chosen. Never on a refusal,
    /// which one press too many would give.
    fn first(&self, seen: &[Seen], duel: &Duel) -> Option<Seen> {
        use hud::PromptAction as P;
        if Self::points(duel) {
            return self.first_target(seen, duel);
        }
        if !Self::by_buttons(duel) {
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

    /// Whether the question is answered by what is drawn for it, and not by the
    /// cards on the table.
    fn by_buttons(duel: &Duel) -> bool {
        asks(duel) == Some(Begins::Controls)
            || duel.browser.answers_here(duel.interaction.as_ref())
                && duel.interaction.as_ref().is_some_and(Interaction::is_mine)
    }

    /// Whether the question is about cards or players whose sheet names each of
    /// them. The sheet lies over the table, so its rows are what is looked at.
    fn points(duel: &Duel) -> bool {
        asks(duel) == Some(Begins::Cards)
            && !duel.browser.answers_here(duel.interaction.as_ref())
            && duel.interaction.as_ref().is_some_and(|i| {
                i.is_combat() || matches!(i.pending(), Pending::ChooseTargets { .. })
            })
    }

    /// The first row of such a sheet that takes something: a creature to attack
    /// or to block with, a target that is not the player's own before one that
    /// is.
    fn first_target(&self, seen: &[Seen], duel: &Duel) -> Option<Seen> {
        let question = duel.interaction.as_ref()?;
        let rank = |seen: &Seen| -> Option<u8> {
            let at = self.choices.get(seen.control).ok()?.index;
            if question.is_combat() {
                let attacks = matches!(
                    question.attack_options().get(at),
                    Some(AttackOption::Toggle(_))
                );
                let blocks = matches!(question.block_rows().get(at), Some(BlockRow::Toggle(_)));
                return (attacks || blocks).then_some(0);
            }
            let view = duel.view.as_ref()?;
            let own = match *targeting::options(question.pending()).get(at)? {
                Target::Player(player) => player == view.seat,
                Target::Object(object) => view
                    .object(object)
                    .is_some_and(|object| object.controller == view.seat),
            };
            Some(u8::from(own))
        };
        seen.iter()
            .filter_map(|seen| Some((rank(seen)?, seen)))
            .min_by(|(a, one), (b, other)| a.cmp(b).then_with(|| reading(one, other)))
            .map(|(_, seen)| *seen)
    }

    /// Where the ring stands on a question that has just come, and whether that
    /// is settled: what it is put on is drawn a frame or two after it. A sheet
    /// that is folded away never is, so nothing is waited for `long`. A question
    /// put aside leaves the directions to the cards.
    fn begins_on(&self, seen: &[Seen], duel: &Duel, long: bool) -> (Option<Seen>, bool) {
        if duel.question_is_aside() {
            return (None, true);
        }
        let first = self.first(seen, duel);
        let comes = Self::by_buttons(duel) || Self::points(duel) && !long;
        (first, first.is_some() || !comes)
    }

    /// The ring as it is in this frame, on the control it stood on or the one
    /// that is drawn in its place.
    fn follows(&self, was: At, seen: &[Seen], question: u64, now: f64) -> Option<At> {
        if was.question != question && !self.outlives(was) {
            return None;
        }
        let at = self.at(again(was, seen)?, question, was.came);
        let changed = at.says != was.says;
        Some(At {
            came: if changed { Came::Put(now) } else { was.came },
            ..at
        })
    }

    fn at(&self, seen: Seen, question: u64, came: Came) -> At {
        At {
            control: seen.control,
            zone: seen.zone,
            place: seen.place,
            question,
            says: self.says(seen.control),
            came,
        }
    }

    /// The row of the card that is taken up while an order is made.
    fn taken_up(&self, seen: &[Seen], duel: &Duel) -> Option<Seen> {
        let card = holds(duel)?;
        let is_it = |seen: &&Seen| {
            let drawn = self.cards.get(seen.control);
            drawn.is_ok_and(|drawn| drawn.object == card)
        };
        seen.iter().find(is_it).copied()
    }

    /// The button that opens the game menu.
    fn opens_the_menu(&self, seen: &[Seen]) -> Option<Seen> {
        let opens = |seen: &&Seen| {
            let menu = self.menus.get(seen.control);
            menu.is_ok_and(|menu| menu.action == hud::MenuAction::ToggleGameMenu)
        };
        seen.iter().find(opens).copied()
    }

    /// The first row of the game menu, once it is drawn, that one press too
    /// many may choose: none that ends the game or offers to.
    fn menus_first(&self, seen: &[Seen]) -> Option<Seen> {
        use hud::MenuAction as M;
        let inside = |seen: &&Seen| self.in_the_menu(seen.control);
        let ends = |seen: &Seen| {
            let row = self.menus.get(seen.control);
            row.is_ok_and(|row| matches!(row.action, M::OfferDraw | M::Concede | M::LeaveGame))
        };
        seen.iter()
            .filter(inside)
            .min_by(|a, b| ends(a).cmp(&ends(b)).then_with(|| reading(a, b)))
            .copied()
    }

    fn in_the_menu(&self, control: Entity) -> bool {
        self.lineage(control)
            .any(|at| self.zones.get(at).is_ok_and(|(.., menu, _)| menu))
    }

    /// Where the ring stands in a part of the table that was gone to: on what
    /// sends, wherever it is drawn, on the other answers before the tools beside
    /// them, and on no refusal.
    fn entry(&self, here: &[Seen], duel: &Duel) -> Option<Seen> {
        use hud::PromptAction as P;
        let rank = |seen: &Seen| match self.answers.get(seen.control).map(|a| a.action) {
            Ok(P::Confirm | P::TargetBatch | P::YesBatch) => 0,
            Ok(P::DeclareNothing | P::StopRemembered | P::SkipTurn) => 2,
            Ok(P::No | P::NoBatch | P::Mulligan) => 4,
            Ok(_) => 1,
            Err(_) => 3,
        };
        self.first(here, duel).or_else(|| {
            here.iter()
                .min_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| reading(a, b)))
                .copied()
        })
    }
}

/// A question the ring was led to, and whether it was put aside then.
type Entered = (u64, bool);

/// What the walk remembers from frame to frame.
#[derive(Default)]
struct Walks {
    /// The question the ring has begun on.
    began: Option<Entered>,
    /// The question that stands, and since when.
    came: Option<(u64, f64)>,
    /// The game menu was opened by its button and is not drawn yet.
    enters: bool,
    /// A row of it asks back.
    armed: bool,
}

impl Walks {
    /// How long the question of this number has stood.
    fn stands(&mut self, question: u64, time: f64) -> f64 {
        let since = match self.came {
            Some((asked, at)) if asked == question => at,
            _ => self.came.insert((question, time)).1,
        };
        time - since
    }

    /// Begins on the question that stands: the ring where it belongs, or the
    /// card cursor on the first card it takes. `long` says that nothing more
    /// is waited for.
    fn begin(
        &mut self,
        table: &Table,
        seen: &[Seen],
        (duel, went): (&mut ResMut<Duel>, &mut Went),
        long: bool,
        time: f64,
    ) -> Option<At> {
        let question = duel.question_number;
        let entered = (question, duel.question_is_aside());
        let fresh = self.began != Some(entered);
        let (first, settled) = table.begins_on(seen, duel, long);
        self.began = settled.then_some(entered);
        if first.is_none()
            && fresh
            && settled
            && !entered.1
            && let Some(card) = first_card(duel)
        {
            // Nobody has seen the cursor there yet.
            (duel.hovered, duel.hovered_at) = (Some(card), None);
            went.lost = Some(time);
        }
        first.map(|seen| table.at(seen, question, Came::Put(time)))
    }
}

/// Keeps the ring on the control it stood on, which is drawn anew under it,
/// and does what the controller asked for.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn walk(
    mut asked: MessageReader<Reach>,
    duel: Option<ResMut<Duel>>,
    hands: Option<Res<Hands>>,
    pads: Res<super::Pads>,
    clock: Res<Time<Real>>,
    table: Table,
    mut room: Room,
    (mut reached, mut went): (ResMut<Reached>, ResMut<Went>),
    mut walks: Local<Walks>,
    mut moved: MessageWriter<ListScrolled>,
    mut clicks: Click,
) {
    let asks: Vec<Reach> = asked.read().copied().collect();
    let open = pads.at_table();
    let pad = hands.is_some_and(|hands| hands.pad().is_some());
    let time = clock.elapsed_secs_f64();
    let Some(mut duel) = duel.filter(|_| open && pad) else {
        let stood = reached.0.or(went.rests);
        went.set_if_neq(Went {
            rests: stood.filter(|_| open),
            lost: went.lost.or((stood.is_some() && !open).then_some(time)),
        });
        reached.set_if_neq(Reached(None));
        walks.began = None;
        return;
    };
    let question = duel.question_number;
    // Put aside or brought back, it is entered anew.
    let entered = (question, duel.question_is_aside());
    let fresh = walks.began != Some(entered);
    let stands = walks.stands(question, time);
    let still = reached.0.is_none() && went.rests.is_none();
    if asks.is_empty() && still && !fresh && !walks.enters {
        return;
    }
    let seen = table.seen();
    let gone = |seen: Seen| table.at(seen, question, Came::Gone);
    let put = |seen: Seen| table.at(seen, question, Came::Put(time));
    let back = went.rests.take().map(|at| At {
        came: Came::Put(time),
        ..at
    });
    let stood = reached.0.or(back);
    let mut now = stood.and_then(|was| table.follows(was, &seen, question, time));
    // A card that is taken up has the ring wherever it is put, so that Accept
    // puts it down there.
    now = table.taken_up(&seen, &duel).map(gone).or(now);
    // It also begins anew where its control went away under it: the answers of
    // the question before may still be drawn as the next one comes.
    if now.is_some() {
        walks.began = Some(entered);
    } else if fresh || stood.is_some() {
        // Or the player has gone on without waiting for it.
        let long = stands > COMES || !asks.is_empty();
        now = walks.begin(&table, &seen, (&mut duel, &mut went), long, time);
    }
    if stood.is_some() && now.is_none() {
        went.lost = Some(time);
    }
    // The menu that a button opened has the ring as soon as it is drawn.
    if walks.enters
        && duel.game_menu
        && let Some(first) = table.menus_first(&seen)
    {
        now = Some(put(first));
        walks.enters = false;
    }
    // A row that asks whether it is meant has to be gone to again: the press
    // that made it ask is no answer, and neither is the next one.
    let asks_back = duel.concede_armed || duel.leave_armed;
    if asks_back
        && !walks.armed
        && now.is_some_and(|at| table.in_the_menu(at.control))
        && let Some(first) = table.menus_first(&seen)
    {
        now = Some(put(first));
    }
    walks.armed = asks_back;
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
                .map(gone);
            }
            Reach::Step(way) => {
                let Some(from) = now else { continue };
                let around: Vec<(Entity, ())> = seen
                    .iter()
                    .filter(|other| other.zone == from.zone)
                    .map(|other| (other.control, ()))
                    .collect();
                if let Some(to) = room.step(from.control, way, &around) {
                    let there = seen.iter().find(|seen| seen.control == to);
                    now = there.copied().map(gone);
                    room.reveal(to, &mut moved);
                }
            }
            Reach::Menu => {
                if let Some(menu) = table.opens_the_menu(&seen) {
                    clicks.on(menu.control, menu.place.center());
                    walks.enters = !duel.game_menu;
                    now = None;
                }
            }
            Reach::Press => {
                if let Some(at) = now.as_mut().filter(|at| at.hears(pads.guard(), time)) {
                    clicks.on(at.control, at.place.center());
                    at.came = Came::Gone;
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
    switches: Query<'w, 's, (), With<crate::hud::ShelfSwitch>>,
    presses: MessageWriter<'w, PointerPress>,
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
        // Most controls need only the observer. Sending a press to the
        // board would begin a drag. Shelf switches read the press itself
        // before any automatic pass on this frame.
        let press = PointerPress {
            entity: control,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit.clone(),
            count: 1,
        };
        if self.switches.contains(control) {
            self.presses.write(press.clone());
        }
        self.commands.trigger(press);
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
        .init_resource::<Went>()
        .add_message::<Reach>()
        .add_message::<PointerPress>()
        .add_message::<PointerClick>()
        .add_message::<ListScrolled>()
        .add_systems(
            PreUpdate,
            walk.after(super::PadSystems)
                .after(bevy::picking::PickingSystems::Last),
        );
}

/// Where a controller begins on the question that stands.
fn asks(duel: &Duel) -> Option<Begins> {
    let question = duel.interaction.as_ref().filter(|i| i.is_mine())?;
    Some(match duel.view.as_ref() {
        Some(view) => begins(&question.prompt_in(view)),
        None => begins(&question.prompt()),
    })
}

/// The card the cursor goes to as a question about cards comes: the first that
/// it takes, unless it stands on one already.
fn first_card(duel: &Duel) -> Option<ObjectId> {
    let question = duel.interaction.as_ref()?;
    if asks(duel)? != Begins::Cards || matches!(question.prompt(), Prompt::Priority) {
        return None;
    }
    let takes = |card: &ObjectId| question.is_selectable(*card);
    if duel.hovered.as_ref().is_some_and(takes) {
        return None;
    }
    crate::input::cursor_grid(duel)
        .into_iter()
        .flatten()
        .find(takes)
}

/// What the ring can go to in this frame, for the tests.
#[cfg(test)]
pub(super) fn found(table: Table) -> Vec<(Zone, Entity)> {
    let seen = table.seen();
    seen.iter().map(|seen| (seen.zone, seen.control)).collect()
}
