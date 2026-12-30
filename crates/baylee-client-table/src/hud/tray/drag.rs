//! Cards carried across the dialog: to another place in an order or to its
//! other pile, into the tray of what is chosen and out of it again; and the
//! list a finger scrolls.
//!
//! One more way beside pressing a card and then its place, and beside the
//! keys, and never the only one. Nothing here answers a question: letting go
//! changes the draft and no more, and what is let go of beside the dialog
//! lies again where it lay.
//!
//! **An order goes along with its card.** Its draft follows the pointer
//! ([`baylee_client_core::Interaction::carry_to`]) and the dialog is drawn
//! from it, so the others make room, the numbers change and the gap stands
//! where the card will lie, all by the one layout there is. The card itself
//! is drawn under the pointer after the layout has set it into its gap
//! ([`draw_the_carried`]), so that no redraw is seen.
//!
//! **A choice changes only when it is let go of.** Its picture alone is
//! carried, and the tray of the chosen lights up under it.

use super::grasp::{self, GLIDE, Pointers, Press, Turn};
use super::settle::{CardSpots, Settling, Spot};
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::hud::{ArrangeTray, Scrolls, TrayPanel, scrolled};
use crate::input::Takes;
use baylee_client_core::arrange::{Arrangement, Row};
use bevy::picking::events::PointerPress;
use bevy::picking::pointer::PointerButton;
use bevy::ui::{GlobalZIndex, OverrideClip, UiGlobalTransform};
use bevy::window::WindowFocused;
use std::time::Duration;

/// How long a finger rests on a card before it takes it along. Shorter than
/// the hold that reads something: this one shows at once what it does.
const HOLD: Duration = Duration::from_millis(180);
/// What is held stands this much larger, by no less and no more than so many
/// pixels: a row's picture would not be seen to, and a row is as wide as its
/// list.
const LIFTED: f32 = 1.05;
const LIFTED_BY: (f32, f32) = (5.0, 12.0);
/// The least and the most a carried picture is wide, with a pointer and on a
/// phone.
const PICTURE: (f32, f32) = (84.0, 132.0);
const PICTURE_ON_A_PHONE: (f32, f32) = (
    crate::shellkit::phone::units(52.0),
    crate::shellkit::phone::units(76.0),
);
/// How many frames a card let go of waits for the order to be laid out.
const LATE: u8 = 8;
/// Over everything of the dialog's while it is carried.
pub(super) const OVER_ALL: GlobalZIndex = GlobalZIndex(40);

/// The picture of a card on a row or a tile: what a choice carries.
#[derive(Component)]
pub struct TrayPicture;

/// A row's grip: a finger on it carries the row at once.
#[derive(Component)]
pub struct CardGrip;

/// The heading of a pile that has no tray of its own.
#[derive(Component)]
pub struct PileHead(pub Row);

/// Where the chosen cards lie, and how it looks while nothing is carried.
#[derive(Component, Clone, Copy)]
pub struct TakenTray {
    /// Its ground.
    pub ground: Color,
    /// Its rim.
    pub rim: Color,
}

/// The place at its end that a card carried over it would take.
#[derive(Component)]
pub struct TakenGap;

/// What stands where a carried card lies.
#[derive(Component)]
pub struct DropGap;

/// The node that is drawn under the pointer, and the gap it leaves.
#[derive(Component)]
pub struct Lifted {
    gap: Entity,
}

/// What a press took hold of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum What {
    /// A card of an order.
    Ordered,
    /// A card of the list, which may be chosen.
    Listed,
    /// One of the chosen.
    Taken,
}

/// A pointer that went down in the dialog.
#[derive(Clone, Copy, Debug)]
struct Pressed {
    press: Press,
    /// The card under it.
    card: Option<(What, ObjectId)>,
    /// Where on it, from its middle, in the window's own pixels.
    grab: Vec2,
    /// The list a finger scrolls there.
    list: Option<Entity>,
    /// The question it was pressed in.
    question: u32,
    /// Nothing more comes of it. It is waited for until it is up.
    done: bool,
    /// A finger has rested on the card: from here on it comes along, and it
    /// is seen to.
    lifts: bool,
}

/// The card on its way.
#[derive(Clone, Copy, Debug)]
struct Carried {
    what: What,
    object: ObjectId,
    /// Where the pointer is from the middle of the card, in the window's own
    /// pixels.
    grab: Vec2,
    /// How far it has come from its place to the pointer, up to one.
    out: f32,
    /// It is over the tray of what is chosen.
    over: bool,
}

/// Where the cards of an order lie, as the layout left them.
#[derive(Default, Debug)]
struct Laid {
    cards: Places<ObjectId>,
    piles: Places<Row>,
    /// How many layouts pass before they show the order as it is now.
    waits: u8,
}

/// The card that is carried, and what of the press is still to be told.
#[derive(Resource, Default)]
pub struct CardDrag {
    pressed: Option<Pressed>,
    carried: Option<Carried>,
    laid: Laid,
    /// Frames in which a click is the end of a carry.
    spent: u8,
    /// The player wants it back where it was.
    gives_up: bool,
    /// Frames since it was let go of before the order was laid out.
    late: u8,
}

impl CardDrag {
    /// Whether the click arriving now ends a carry or a scroll, or comes of a
    /// press that was given up, and so is no click.
    #[must_use]
    pub fn takes_the_click(&self) -> bool {
        self.carried.is_some()
            || self.spent > 0
            || self
                .pressed
                .is_some_and(|pressed| pressed.done || pressed.press.scrolls)
    }

    /// Whether a card is on its way.
    #[must_use]
    pub const fn carries(&self) -> bool {
        self.carried.is_some()
    }

    /// Whether it is this one.
    pub(super) fn carries_card(&self, card: ObjectId) -> bool {
        self.carried.is_some_and(|carried| carried.object == card)
    }

    /// The carried card goes back where it was.
    pub const fn give_up(&mut self) {
        self.gives_up = true;
    }

    /// How the tray of what is chosen stands to it: `None` while nothing is
    /// carried that could go there, and else whether it is over it.
    fn offers(&self) -> Option<bool> {
        self.carried
            .filter(|carried| carried.what == What::Listed)
            .map(|carried| carried.over)
    }
}

/// Where each of them lies.
type Places<T> = Vec<(T, Rect)>;

/// The dialog's nodes, as far as carrying goes.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Ground<'w, 's> {
    listed: Query<'w, 's, (Entity, &'static TrayCard)>,
    chosen: Query<'w, 's, (Entity, &'static TrayTaken)>,
    pictures: Query<'w, 's, (), With<TrayPicture>>,
    grips: Query<'w, 's, (), With<CardGrip>>,
    steps: Query<'w, 's, (), With<TrayStep>>,
    panels: Query<'w, 's, (), With<TrayPanel>>,
    parents: Query<'w, 's, &'static ChildOf>,
    children: Query<'w, 's, &'static Children>,
    nodes: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform)>,
    lists: Query<'w, 's, &'static mut ScrollPosition, With<Scrolls>>,
    main: Query<'w, 's, Entity, With<TrayScroll>>,
    trays: Query<'w, 's, Entity, With<TakenTray>>,
    lifted: Query<'w, 's, (Entity, &'static Lifted)>,
}

impl Ground<'_, '_> {
    fn rect(&self, entity: Entity) -> Option<Rect> {
        let (node, place) = self.nodes.get(entity).ok()?;
        Some(Rect::from_center_size(place.translation, node.size()))
    }

    /// Whether `at` is over the tray of what is chosen; `None` in the frame it
    /// was drawn anew in, before it is laid out.
    fn over_the_chosen(&self, at: Vec2) -> Option<bool> {
        let mut trays = self.trays.iter().filter_map(|tray| self.rect(tray));
        let tray = trays.find(|rect| !rect.is_empty())?;
        Some(tray.contains(at))
    }

    /// Whether a list holds more than it shows.
    fn runs_over(&self, list: Entity) -> bool {
        self.nodes
            .get(list)
            .is_ok_and(|(node, _)| node.content_size().y > node.size().y + 1.0)
    }

    /// Moves a list on by `by`, in the interface's own units.
    fn scroll(&mut self, list: Option<Entity>, by: f32) {
        let list = list
            .filter(|list| self.lists.contains(*list))
            .or_else(|| self.main.iter().next());
        let Some(list) = list else {
            return;
        };
        if let (Ok((node, _)), Ok(mut at)) = (self.nodes.get(list), self.lists.get_mut(list)) {
            let next = scrolled(
                at.y,
                by,
                node.size().y,
                node.content_size().y,
                node.inverse_scale_factor(),
            );
            if next.to_bits() != at.y.to_bits() {
                at.y = next;
            }
        }
    }

    /// Something carried near the upper or the lower end of the list moves it
    /// on.
    fn scroll_at_the_edge(&mut self, at: Vec2, delta: f32) {
        let list = self.main.iter().find(|list| {
            self.rect(*list)
                .is_some_and(|rect| rect.min.x <= at.x && at.x <= rect.max.x)
        });
        let Some((list, rect)) = list.and_then(|list| Some((list, self.rect(list)?))) else {
            return;
        };
        let scale = self
            .nodes
            .get(list)
            .map_or(1.0, |(node, _)| node.inverse_scale_factor());
        let inside = rect.min.x <= at.x && at.x <= rect.max.x;
        if inside && self.runs_over(list) {
            let pointer = (at.y - rect.min.y) * scale;
            let by = grasp::edge_scroll(pointer, rect.height() * scale, delta);
            if by != 0.0 {
                self.scroll(Some(list), by);
            }
        }
    }

    /// Where a node is drawn now, and how wide; `None` before it is laid out.
    fn spot(&self, node: Entity) -> Option<Spot> {
        let (size, place) = self.nodes.get(node).ok()?;
        (size.size().x > 0.0).then(|| Spot {
            at: place.translation,
            wide: size.size().x * place.matrix2.x_axis.length(),
        })
    }

    /// What was pressed at `entity`; `None` beside the dialog.
    fn pressed(
        &self,
        entity: Entity,
        duel: &crate::Duel,
        down: Press,
        pixels: Pixels,
    ) -> Option<Pressed> {
        let mut found = Pressed {
            press: down,
            card: None,
            grab: Vec2::ZERO,
            list: None,
            question: duel.aside.question,
            done: false,
            lifts: false,
        };
        let mut control = false;
        let mut inside = false;
        for entity in std::iter::once(entity).chain(self.parents.iter_ancestors(entity)) {
            found.press.grip |= self.grips.contains(entity);
            // A button on a row is a button.
            control |= self.steps.contains(entity);
            if found.card.is_none() {
                let listed = self.listed.get(entity);
                let taken = self.chosen.get(entity);
                found.card = listed
                    .map(|(_, card)| (What::Listed, card.object))
                    .or_else(|_| taken.map(|(_, card)| (What::Taken, card.object)))
                    .ok();
                if let Some(rect) = found.card.and_then(|_| self.rect(entity)) {
                    found.grab = down.from * pixels.window - rect.center();
                }
            }
            if found.list.is_none() && self.lists.contains(entity) {
                found.list = Some(entity);
            }
            if self.panels.contains(entity) {
                inside = true;
                break;
            }
        }
        // Where there is nothing to scroll a finger need not rest first.
        found.press.grip |= !found.list.is_some_and(|list| self.runs_over(list));
        found.card = found.card.filter(|_| !control).and_then(|card| {
            let what = self.may_go(card, duel)?;
            Some((what, card.1))
        });
        inside.then_some(found)
    }

    /// Whether anything is done with a card of the dialog by carrying it, and
    /// what.
    fn may_go(&self, (what, object): (What, ObjectId), duel: &crate::Duel) -> Option<What> {
        let asked = duel.interaction.as_ref();
        if duel.browser.gathers()
            || !duel.browser.answers_here(asked)
            || duel.hidden_card(object).is_some()
        {
            return None;
        }
        if let Some(order) = asked.and_then(|asked| asked.arrangement()) {
            return order.slot(object).map(|_| What::Ordered);
        }
        (!self.trays.is_empty()).then_some(what)
    }

    /// The node that is drawn under the pointer for a card.
    fn node_of(&self, carried: &Carried) -> Option<Entity> {
        if carried.what == What::Taken {
            let mut chosen = self.chosen.iter();
            return chosen
                .find(|(_, card)| card.object == carried.object)
                .map(|(entity, _)| entity);
        }
        let mut cards = self.listed.iter();
        let (row, _) = cards.find(|(_, card)| card.object == carried.object)?;
        if carried.what == What::Ordered {
            return Some(row);
        }
        self.children
            .iter_descendants(row)
            .find(|entity| self.pictures.contains(*entity))
    }

    /// Lifts the node that is carried out of its place, and nothing else.
    fn lift(&self, commands: &mut Commands, wanted: Option<Entity>) {
        for (entity, lifted) in self.lifted.iter().filter(|(it, _)| Some(*it) != wanted) {
            commands.entity(lifted.gap).try_despawn();
            commands
                .entity(entity)
                .try_remove::<(Lifted, OverrideClip, GlobalZIndex)>();
        }
        let Some(entity) = wanted.filter(|entity| !self.lifted.contains(*entity)) else {
            return;
        };
        let gap = commands
            .spawn((
                DropGap,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: px(0),
                    bottom: px(0),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BorderColor::all(palette::CANDLE.with_alpha(0.75)),
                BackgroundColor(palette::CANDLE_WASH),
                GlobalZIndex(OVER_ALL.0 - 2),
                Pickable::IGNORE,
            ))
            .id();
        commands
            .entity(entity)
            .try_insert((Lifted { gap }, OverrideClip, OVER_ALL));
        crate::hud::add_child_if_alive(commands, entity, gap);
    }
}

/// What a carry is timed and drawn by, and what else happened in the window.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Around<'w, 's> {
    time: Res<'w, Time>,
    prefs: Option<Res<'w, crate::prefs::Prefs>>,
    windows: Query<'w, 's, &'static Window>,
    ui: Option<Res<'w, UiScale>>,
    away: Option<MessageReader<'w, 's, WindowFocused>>,
}

impl Around<'_, '_> {
    /// Whether the window was left for another.
    fn looks_away(&mut self) -> bool {
        let away = self.away.as_mut();
        // All of them are read, so that none is told a frame later.
        away.is_some_and(|away| away.read().filter(|window| !window.focused).count() > 0)
    }

    /// Whether nothing glides.
    fn still(&self) -> bool {
        self.prefs
            .as_ref()
            .is_some_and(|prefs| prefs.all().reduce_motion)
    }

    /// How much of its way something that glides goes in this frame.
    fn step(&self) -> f32 {
        let prefs = self.prefs.as_ref();
        let speed = prefs.map_or(1.0, |prefs| prefs.all().motion_speed.factor());
        let time = self.time.delta_secs() * speed;
        crate::hud::motion::exp_step(GLIDE, time, self.still())
    }
}

/// What a carry changes: the draft, and what of the dialog's follows it.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Bench<'w, 's> {
    commands: Commands<'w, 's>,
    duel: ResMut<'w, crate::Duel>,
    spots: ResMut<'w, CardSpots>,
    ground: Ground<'w, 's>,
}

/// Remembers what was pressed. Before the dialog is drawn anew: where that
/// falls into the same frame (a name in the player's language has come, the
/// press itself changes something), the node under the pointer is gone.
pub fn press_the_cards(
    (windows, ui, time): (Query<&Window>, Option<Res<UiScale>>, Res<Time>),
    mut downs: MessageReader<PointerPress>,
    duel: Res<crate::Duel>,
    mut drag: ResMut<CardDrag>,
    ground: Ground,
) {
    let drag = drag.bypass_change_detection();
    let open = duel.browser.is_open() && !crate::triggersheet::stands(&duel);
    let pixels = Pixels::of(&windows, ui.as_deref());
    for down in downs.read() {
        if open && drag.pressed.is_none() && down.button == PointerButton::Primary {
            let at = down.pointer.location().position;
            let press = Press::new(down.pointer.id, at, false, time.elapsed());
            drag.pressed = ground.pressed(down.entity, &duel, press, pixels);
        }
    }
}

/// Carries a card, or scrolls for a finger. After the rebuild that follows
/// its being taken up.
pub fn carry_the_cards(
    mut around: Around,
    pointers: Pointers,
    mut drag: ResMut<CardDrag>,
    mut bench: Bench,
) {
    let drag = drag.bypass_change_detection();
    drag.spent = drag.spent.saturating_sub(1);
    let gives_up = std::mem::take(&mut drag.gives_up);
    let looks_away = around.looks_away();
    let open = bench.duel.browser.is_open() && !crate::triggersheet::stands(&bench.duel);
    let pixels = Pixels::of(&around.windows, around.ui.as_deref());
    let Some(mut pressed) = drag.pressed else {
        bench.ground.lift(&mut bench.commands, None);
        return;
    };
    let pointer = pressed.press.pointer;
    let by = pointers
        .at(pointer)
        .map_or(Vec2::ZERO, |at| pressed.press.goes(at));
    let asked_anew = bench.duel.aside.question != pressed.question;
    let ends = gives_up || looks_away || !open || asked_anew || pointers.disturbs(pointer);
    if !pressed.done && (ends || drag.carried.is_some() && !bench.answers()) {
        pressed.done = true;
        if let Some(carried) = drag.carried.take() {
            bench.put_back(carried, around.still());
        }
    }
    let held = pointers.holds(pointer);
    if pressed.done {
        bench.ground.lift(&mut bench.commands, None);
        let down = held || pointer.is_touch() && pointers.any_finger();
        drag.pressed = down.then_some(pressed);
        drag.spent = 2;
        return;
    }
    if held && drag.carried.is_none() {
        let now = around.time.elapsed();
        match pressed.press.turns(now, HOLD) {
            Turn::Carries => match take_up(&mut bench.duel, &pressed) {
                Some(carried) => {
                    drag.carried = Some(carried);
                    drag.laid.waits = 2;
                    drag.late = 0;
                }
                // It has said why, and no more comes of this press.
                None => pressed.done = pressed.card.is_some(),
            },
            Turn::Scrolls => bench.ground.scroll(pressed.list, -by.y / pixels.ui),
            Turn::Waits | Turn::Rests => pressed.lifts = pressed.press.is_down_for(HOLD, now),
        }
    }
    drag.pressed = Some(pressed);
    if let Some(mut carried) = drag.carried {
        carried.out += (1.0 - carried.out) * around.step();
        let at = pressed.press.at * pixels.window;
        let delta = around.time.delta_secs();
        bench.goes_on(&mut drag.laid, &mut carried, at, held.then_some(delta));
        drag.carried = Some(carried);
    }
    if held {
        return;
    }
    let ordered = drag.carried.is_some_and(|it| it.what == What::Ordered);
    if ordered && drag.laid.waits > 0 && drag.late < LATE {
        // Let go of so fast that the order as it is now was not laid out yet:
        // where the pointer is in it is known in a moment.
        drag.late += 1;
        return;
    }
    drag.pressed = None;
    if pressed.press.scrolls || drag.carried.is_some() {
        drag.spent = 2;
    }
    if let Some(carried) = drag.carried.take() {
        bench.ground.lift(&mut bench.commands, None);
        bench.let_go(carried, around.still());
    }
}

/// How many of the window's own pixels one of its units is, and one of the
/// interface's.
#[derive(Clone, Copy)]
struct Pixels {
    window: f32,
    /// The interface's unit in the window's units.
    ui: f32,
}

impl Pixels {
    fn of(windows: &Query<&Window>, ui: Option<&UiScale>) -> Self {
        Self {
            window: windows.iter().next().map_or(1.0, Window::scale_factor),
            ui: ui.map_or(1.0, |ui| ui.0.max(f32::EPSILON)),
        }
    }
}

/// Takes the pressed card along; `None`, and said why, where it stays.
fn take_up(duel: &mut crate::Duel, pressed: &Pressed) -> Option<Carried> {
    let (what, object) = pressed.card?;
    match what {
        What::Ordered => duel.building()?.carry(object).then_some(())?,
        What::Listed => {
            if let Takes::No(held) = crate::input::takes(duel, object) {
                duel.say_held(held);
                return None;
            }
        }
        What::Taken => {}
    }
    Some(Carried {
        what,
        object,
        grab: pressed.grab,
        out: 0.0,
        over: what == What::Taken,
    })
}

/// Moves the order's draft to where its card is carried.
fn goes_along(laid: &mut Laid, duel: &mut ResMut<crate::Duel>, carried: Carried, at: Vec2) {
    let asked = duel.interaction.as_ref();
    let Some(order) = asked.and_then(|asked| asked.arrangement()) else {
        return;
    };
    if laid.waits > 0 {
        return;
    }
    let own = order.slot(carried.object).map(|(row, _)| row);
    let place = laid
        .place(order, carried.object, at, at - carried.grab)
        .filter(|(row, _)| Some(*row) == own || order.has_room(*row));
    if place == order.slot(carried.object) {
        return;
    }
    let Some(asked) = duel.building() else {
        return;
    };
    // Over no pile that would take it, everything lies as it did before.
    let moved = match place {
        Some((row, before)) => asked.carry_to(row, before),
        None => asked.carry_home(),
    };
    if moved {
        laid.waits = 2;
    }
}

impl Bench<'_, '_> {
    /// Whether the dialog holds the answer to the question that stands, and
    /// is not put aside.
    fn answers(&self) -> bool {
        let asked = self.duel.interaction.as_ref();
        self.duel.browser.answers_here(asked) && !self.duel.question_is_aside()
    }

    /// The carried card is at `at` now; `scrolls` is the time that went by
    /// while it is held there.
    fn goes_on(&mut self, laid: &mut Laid, carried: &mut Carried, at: Vec2, scrolls: Option<f32>) {
        if carried.what == What::Ordered {
            if let Some(delta) = scrolls {
                self.ground.scroll_at_the_edge(at, delta);
            }
            goes_along(laid, &mut self.duel, *carried, at);
        } else {
            let over = self.ground.over_the_chosen(at);
            carried.over = over.unwrap_or(carried.over);
        }
        let node = self.ground.node_of(carried);
        self.ground.lift(&mut self.commands, node);
    }

    /// Lets go of the carried card where it is.
    fn let_go(&mut self, carried: Carried, still: bool) {
        let card = carried.object;
        let node = self.ground.node_of(&carried);
        let spot = node.and_then(|node| self.ground.spot(node));
        // The dialog is drawn anew only in the next frame: until then too it
        // is seen on its way and not at its end.
        self.go_home(carried, still);
        match carried.what {
            What::Ordered => {
                self.spots.let_go(card);
                if let Some(asked) = self.duel.building() {
                    asked.carry_ends();
                }
            }
            What::Listed if carried.over && crate::input::takes(&self.duel, card) == Takes::One => {
                if let Some(spot) = spot {
                    self.spots.let_go_at(card, spot);
                }
                crate::input::take_one(&mut self.duel, card);
            }
            What::Taken if !carried.over => {
                if let Some(asked) = self.duel.building() {
                    asked.toggle(card);
                }
            }
            What::Listed | What::Taken => {}
        }
    }

    /// Puts everything back as it was before the card was taken along.
    fn put_back(&mut self, carried: Carried, still: bool) {
        self.ground.lift(&mut self.commands, None);
        self.go_home(carried, still);
        if carried.what != What::Ordered {
            return;
        }
        self.spots.let_go(carried.object);
        // Not by the door an answer is changed through: the question may have
        // been put aside meanwhile, and its draft is as it was before. Another
        // question carries nothing, and this says nothing to it.
        if let Some(asked) = self.duel.interaction.as_mut() {
            asked.carry_home();
            asked.carry_ends();
        }
    }

    /// What was carried glides to its place from where it is seen.
    fn go_home(&mut self, carried: Carried, still: bool) {
        let node = self.ground.node_of(&carried).filter(|_| !still);
        if let Some((node, spot)) = node.and_then(|node| Some((node, self.ground.spot(node)?))) {
            self.commands
                .entity(node)
                .try_insert((Settling::from(spot), OverrideClip, OVER_ALL));
        }
    }
}

impl Laid {
    /// The pile under `at` and the place in it for `card`, whose middle is
    /// carried at `middle`.
    fn place(
        &self,
        order: &Arrangement,
        card: ObjectId,
        at: Vec2,
        middle: Vec2,
    ) -> Option<(Row, usize)> {
        let (row, _) = self.piles.iter().find(|(_, pile)| pile.contains(at))?;
        let rect = |id: ObjectId| {
            let found = self.cards.iter().find(|(it, _)| *it == id);
            found.map(|(_, rect)| *rect)
        };
        let high = rect(card).map_or(0.0, |rect| rect.height());
        let cards: Places<ObjectId> = order
            .cards(*row)
            .iter()
            .filter_map(|id| Some((*id, rect(*id)?)))
            .collect();
        Some((*row, among(&cards, card, middle, high)))
    }
}

/// How many cards of a pile stand before `card`, carried with its middle at
/// `middle` and `high` high. `cards` are the pile as it is laid out, with the
/// card in it once it has a place there.
///
/// One over the other they make room by halves, as rows do. Side by side the
/// card takes the place that is nearest: its own gap is one of them, so it
/// rests as soon as it has moved.
fn among(cards: &[(ObjectId, Rect)], card: ObjectId, middle: Vec2, high: f32) -> usize {
    let own = cards.iter().position(|(id, _)| *id == card);
    let Some((_, first)) = cards.first() else {
        return 0;
    };
    let rows = if cards.len() == 1 {
        first.width() > first.height() * 1.5
    } else {
        let across = |(_, it): &(ObjectId, Rect)| (it.center().x - first.center().x).abs();
        cards.iter().all(|it| across(it) < 2.0)
    };
    if rows {
        let Some(own) = own else {
            let above = |(_, it): &&(ObjectId, Rect)| it.center().y < middle.y;
            return cards.iter().filter(above).count();
        };
        let lines = cards.iter().map(|(_, it)| (it.min.y, it.height()));
        return grasp::place_among(lines, own, (middle.y - high / 2.0, high));
    }
    let away = |it: &Rect| it.center().distance_squared(middle);
    let nearest = cards
        .iter()
        .enumerate()
        .min_by(|(_, (_, a)), (_, (_, b))| away(a).total_cmp(&away(b)));
    let Some((at, (_, nearest))) = nearest else {
        return 0;
    };
    at + usize::from(own.is_none() && middle.x > nearest.center().x)
}

/// The nodes whose places are read after the layout.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Placed<'w, 's> {
    lifted: Query<'w, 's, Entity, With<Lifted>>,
    chosen: Query<'w, 's, (Entity, &'static TrayTaken)>,
    pictures: Query<'w, 's, (), With<TrayPicture>>,
    cards: Query<'w, 's, (Entity, &'static TrayCard, &'static UiTransform)>,
    trays: Query<'w, 's, (Entity, &'static ArrangeTray)>,
    heads: Query<'w, 's, (Entity, &'static PileHead)>,
    main: Query<'w, 's, Entity, With<TrayScroll>>,
    nodes: Query<'w, 's, &'static ComputedNode>,
    inside: Query<'w, 's, (Option<&'static Children>, Has<DropGap>)>,
    places: Query<'w, 's, &'static mut UiGlobalTransform>,
}

impl Placed<'_, '_> {
    fn rect(&self, entity: Entity) -> Option<Rect> {
        let place = self.places.get(entity).ok()?;
        let node = self.nodes.get(entity).ok()?;
        Some(Rect::from_center_size(place.translation, node.size()))
    }

    /// What will be carried of this card ([`Ground::node_of`]).
    fn of(&self, (what, object): (What, ObjectId)) -> Option<Entity> {
        if what == What::Taken {
            let mut chosen = self.chosen.iter();
            let (node, _) = chosen.find(|(_, card)| card.object == object)?;
            return Some(node);
        }
        let mut cards = self.cards.iter();
        let (row, ..) = cards.find(|(_, card, _)| card.object == object)?;
        if what == What::Ordered {
            return Some(row);
        }
        let mut next = vec![row];
        while let Some(node) = next.pop() {
            if self.pictures.contains(node) {
                return Some(node);
            }
            let children = self
                .inside
                .get(node)
                .ok()
                .and_then(|(children, _)| children);
            next.extend(children.into_iter().flatten());
        }
        None
    }

    /// The middle of a node.
    pub(super) fn middle(&self, entity: Entity) -> Option<Vec2> {
        self.places.get(entity).ok().map(|place| place.translation)
    }

    /// Where the cards of an order and its piles lie. A card that glides is
    /// counted where it is going to.
    fn measure(&self, order: &Arrangement) -> (Places<ObjectId>, Places<Row>) {
        let cards = self
            .cards
            .iter()
            .filter(|(_, card, _)| order.slot(card.object).is_some())
            .filter_map(|(entity, card, moved)| {
                let rect = self.rect(entity)?;
                let (Val::Px(x), Val::Px(y)) = (moved.translation.x, moved.translation.y) else {
                    return Some((card.object, rect));
                };
                let scale = self.nodes.get(entity).ok()?.inverse_scale_factor();
                let off = Vec2::new(x, y) / scale;
                Some((
                    card.object,
                    Rect::from_center_size(rect.center() - off, rect.size()),
                ))
            })
            .collect();
        let mut piles: Places<Row> = self
            .trays
            .iter()
            .filter_map(|(entity, tray)| Some((tray.0, self.rect(entity)?)))
            .collect();
        // One over the other, a pile reaches from its heading to the next.
        let list = self.main.iter().next().and_then(|list| self.rect(list));
        if let Some(list) = list.filter(|_| piles.is_empty()) {
            let mut heads: Vec<(Row, f32)> = self
                .heads
                .iter()
                .filter_map(|(entity, head)| Some((head.0, self.rect(entity)?.min.y)))
                .collect();
            heads.sort_by(|(_, a), (_, b)| a.total_cmp(b));
            for (at, (row, top)) in heads.iter().enumerate() {
                let end = heads.get(at + 1).map_or(list.max.y, |(_, next)| *next);
                let pile = Rect::new(list.min.x, *top, list.max.x, end);
                piles.push((*row, pile.intersect(list)));
            }
        }
        (cards, piles)
    }

    /// Draws a node and what it holds with its middle at `to` and `scale`
    /// times as large, for this frame. The gap it leaves stays.
    pub(super) fn draw(&mut self, node: Entity, to: Vec2, scale: f32) {
        let Ok(place) = self.places.get(node) else {
            return;
        };
        let way = bevy::math::Affine2::from_translation(to)
            * bevy::math::Affine2::from_scale(Vec2::splat(scale))
            * bevy::math::Affine2::from_translation(-place.translation);
        let mut next = vec![node];
        while let Some(entity) = next.pop() {
            let Ok((children, false)) = self.inside.get(entity) else {
                continue;
            };
            next.extend(children.into_iter().flatten());
            if let Ok(mut place) = self.places.get_mut(entity) {
                *place = (way * **place).into();
            }
        }
    }
}

/// How many times as large something `wide` stands while it is held, where
/// one of the interface's units is `unit` wide.
fn lifted(wide: f32, unit: f32) -> f32 {
    let wide = wide.max(1.0);
    let (least, most) = LIFTED_BY;
    1.0 + (wide * (LIFTED - 1.0)).clamp(least * unit, most * unit) / wide
}

/// Draws what is carried under the pointer. After the layout has set it into
/// its gap and before anything reads where it is, so it is seen nowhere else,
/// in the frame of a redraw no more than in any other.
pub fn draw_the_carried(
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    duel: Res<crate::Duel>,
    mut drag: ResMut<CardDrag>,
    mut placed: Placed,
) {
    let drag = drag.bypass_change_detection();
    let Some(pressed) = drag.pressed else {
        return;
    };
    let order = duel.interaction.as_ref().and_then(|it| it.arrangement());
    if let Some(order) = order {
        (drag.laid.cards, drag.laid.piles) = placed.measure(order);
        drag.laid.waits = drag.laid.waits.saturating_sub(1);
    }
    let pixels = Pixels::of(&windows, ui.as_deref());
    let Some(carried) = drag.carried else {
        let lifts = pressed.lifts && !pressed.done;
        if let Some(node) = pressed.card.filter(|_| lifts).and_then(|it| placed.of(it))
            && let Some(rect) = placed.rect(node)
        {
            let larger = lifted(rect.width(), pixels.window * pixels.ui);
            placed.draw(node, rect.center(), larger);
        }
        return;
    };
    let at = pressed.press.at * pixels.window;
    let Some((node, home)) = placed
        .lifted
        .iter()
        .next()
        .and_then(|node| Some((node, placed.rect(node)?)))
    else {
        return;
    };
    let unit = pixels.window * pixels.ui;
    let (to, scale) = if carried.what == What::Ordered {
        (at - carried.grab, lifted(home.width(), unit))
    } else {
        let (least, most) = if FINGER.get().phone {
            PICTURE_ON_A_PHONE
        } else {
            PICTURE
        };
        let own = home.width().max(1.0);
        let scale = own.clamp(least * unit, most * unit) / own;
        // Over a finger, which would cover it.
        let up = if pressed.press.pointer.is_touch() {
            home.height() * scale * 0.5
        } else {
            0.0
        };
        (at - Vec2::Y * up, scale)
    };
    let from = if carried.what == What::Ordered {
        to
    } else {
        home.center()
    };
    // A finger has seen it lift already.
    let first = if pressed.lifts {
        lifted(home.width(), unit)
    } else {
        1.0
    };
    placed.draw(
        node,
        from.lerp(to, carried.out),
        first + (scale - first) * carried.out,
    );
}

/// The tray of what is chosen while a card is carried that could go there:
/// lit, brighter under the card, and with the place at its end that it would
/// take.
pub fn light_the_chosen(
    drag: Res<CardDrag>,
    mut trays: Query<(&TakenTray, &mut BackgroundColor, &mut BorderColor)>,
    mut gaps: Query<&mut Node, With<TakenGap>>,
) {
    let offers = drag.offers();
    for (rest, mut ground, mut rim) in &mut trays {
        let (fill, edge) = match offers {
            None => (rest.ground, rest.rim),
            Some(false) => (palette::CANDLE_WASH.with_alpha(0.06), palette::CANDLE_EDGE),
            Some(true) => (palette::CANDLE_WASH, palette::CANDLE),
        };
        ground.set_if_neq(BackgroundColor(fill));
        rim.set_if_neq(BorderColor::all(edge));
    }
    let shown = if offers == Some(true) {
        Display::Flex
    } else {
        Display::None
    };
    for mut gap in &mut gaps {
        if gap.display != shown {
            gap.display = shown;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u32) -> ObjectId {
        ObjectId::new(n, 0)
    }

    fn at(x: f32, y: f32, size: Vec2) -> Rect {
        Rect::from_center_size(Vec2::new(x, y), size)
    }

    /// Side by side the nearest place is taken, and the card's own gap is one
    /// of them.
    #[test]
    fn a_card_takes_the_nearest_place_beside_the_others() {
        let size = Vec2::new(100.0, 140.0);
        let place = |x, y| at(x, y, size);
        let two_lines = [
            (id(1), place(50.0, 70.0)),
            (id(2), place(160.0, 70.0)),
            (id(3), place(50.0, 220.0)),
        ];
        let within = |card, x, y| among(&two_lines, id(card), Vec2::new(x, y), 140.0);
        assert_eq!(within(1, 60.0, 80.0), 0, "over its own gap");
        assert_eq!(within(1, 120.0, 80.0), 1);
        assert_eq!(within(1, 60.0, 200.0), 2);
        assert_eq!(within(3, 55.0, 90.0), 0);
        // From another pile: before or behind the nearest.
        assert_eq!(within(9, 40.0, 60.0), 0);
        assert_eq!(within(9, 70.0, 60.0), 1);
        assert_eq!(within(9, 400.0, 60.0), 2);
        assert_eq!(among(&[], id(9), Vec2::ZERO, 140.0), 0);
    }

    #[test]
    fn a_row_takes_its_place_by_height_alone() {
        let size = Vec2::new(600.0, 40.0);
        let rows = [
            (id(1), at(300.0, 20.0, size)),
            (id(2), at(300.0, 60.0, size)),
        ];
        let within = |card, y| among(&rows, id(card), Vec2::new(900.0, y), 40.0);
        assert_eq!(within(1, 39.0), 0);
        assert_eq!(within(1, 41.0), 1);
        assert_eq!(
            (within(9, 10.0), within(9, 50.0), within(9, 70.0)),
            (0, 1, 2)
        );
        let one = &rows[..1];
        assert_eq!(among(one, id(9), Vec2::new(0.0, 30.0), 40.0), 1);
    }
}
