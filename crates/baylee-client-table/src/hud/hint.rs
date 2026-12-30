//! A control's name, in words, under a pointer that rests on it.
//!
//! The players' chips and the seats' plates say what they say in icons and
//! numbers (the owner, 08.10.2026: *"compact icons + numbers, tooltips /
//! accessible names"*). [`Hint`] is the sentence behind them — the seat's
//! name, life, every count and the floating mana in words
//! (`client_core::seatplate::SeatPlate::describe`) — and is what the pointer
//! is told when it rests on the control, what `/state` reports as the
//! control's name, and what a screen reader would be handed.
//!
//! A seat's hint ([`HintSeat`]) also says the two states its top-edge lines
//! show — its turn, the table waiting on it — while they hold, read when the
//! bubble opens, so the lines' meaning is never colour alone.
//!
//! A seat routes to one detailed card, including the account when available.
//! Other hints share a bubble. It comes after a short rest, stands beside the
//! control and not on it (over it, where there is room) and is then left
//! alone: a tooltip that chased the pointer would relayout the interface on
//! every frame the pointer moved. The focus a key moved is shown the same
//! way. For fingers, the shell presents a larger shared help panel on hold.
//! Seat cards have their own touch controls.

#[allow(clippy::wildcard_imports)] // the HUD's own vocabulary
use super::*;
pub mod seat;

/// The words of a control: its name, and under it what it says about itself.
/// A hint of one line is one sentence, as it always was; one of several has
/// its first line set apart.
#[derive(Component, Clone, PartialEq, Eq, Debug)]
#[require(bevy::picking::hover::PickingInteraction)]
pub struct Hint(pub String);

impl Hint {
    /// Its first line, which is who it is. A control drawn anew, or saying
    /// something else since it was pressed, is still the one it was.
    fn name(&self) -> &str {
        self.0.lines().next().unwrap_or_default()
    }
}

/// The one bubble that says the hovered control's [`Hint`].
#[derive(Component, Default)]
pub struct HintBubble {
    /// The control it is saying, so a pointer resting on it costs nothing.
    shown: Option<Entity>,
    /// Where the pointer came onto it: a wide control's bubble stands there.
    entered: Option<Vec2>,
}

/// The bubble's text size, and its first line's where there is a second.
const HINT_PT: f32 = 11.0;
const HINT_NAME_PT: f32 = 12.0;

/// How long the pointer rests on a control before the bubble is up, seconds.
/// Shorter reads as something the pointer does in passing.
const HINT_PAUSE: f32 = 0.4;

/// How long after one bubble the next needs no pause: a pointer going along a
/// row of icons is reading it.
const HINT_WARM: f32 = 0.3;

/// Between the bubble and the control it names.
const HINT_GAP: f32 = 8.0;

/// The widest the bubble grows before it wraps.
const HINT_MAX_W: f32 = 340.0;

/// The air left and right of its words.
const HINT_PAD_X: f32 = 9.0;

/// A control wider than this has its bubble where the pointer came onto it
/// rather than over its middle.
const HINT_WIDE: f32 = 96.0;

/// How many frames a control may be missing before its bubble goes: the shelf
/// is drawn anew on every view, and picking finds the new button a frame later.
const HINT_REDRAWN: u8 = 2;

/// Its center and axis-aligned extent in logical window coordinates. A
/// rotated or scaled control has more than its untransformed size on screen.
fn hint_bounds(owner: &ComputedNode, position: &UiGlobalTransform) -> Rect {
    let axes = position.matrix2;
    let extent = axes.x_axis.abs() * owner.size().x + axes.y_axis.abs() * owner.size().y;
    let factor = owner.inverse_scale_factor();
    Rect::from_center_size(position.translation * factor, extent * factor)
}

/// What the pointer or the focus rests on, and since when. A system's own
/// memory and no component: it counts frames, and counting marks nothing as
/// changed on a table at rest.
#[derive(Default)]
pub struct Rest {
    /// The [`Hint::name`] rested on; empty for none.
    name: String,
    /// When it was come onto.
    since: f32,
    /// Until when another control's bubble needs no pause.
    warm: f32,
    /// Frames the shown control has been gone for.
    missing: u8,
    /// What it said when it was last seen and not held down.
    said: String,
    /// Whether it is a button that is held down.
    held: bool,
    /// It said the same still when it was let go: the press was the answer,
    /// and the bubble stays away until the pointer has left or the words have
    /// changed.
    answered: bool,
}

#[derive(Default)]
/// The dwell over a player and the crossing to their card.
pub struct SeatRest {
    subject: Option<(Entity, PlayerId)>,
    since: f32,
    left: Option<f32>,
    opened: bool,
}

impl SeatRest {
    fn read(
        &mut self,
        over: Option<(Entity, PlayerId)>,
        on_paper: bool,
        now: f32,
        delay: f32,
    ) -> Option<(Entity, PlayerId)> {
        if let Some((entity, player)) = over {
            if self.subject.is_none_or(|(_, old)| old != player) {
                self.since = now;
                self.opened = false;
            }
            self.opened |= now - self.since >= delay;
            self.subject = Some((entity, player));
            self.left = None;
        } else if on_paper {
            self.left = None;
        } else if !self.opened || now - *self.left.get_or_insert(now) >= 0.22 {
            self.subject = None;
        }
        self.subject.filter(|_| self.opened)
    }
}

/// Shows the hovered control's hint after a short rest, and hides it when
/// nothing named is under the pointer. [`place`] stands it beside the control.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system
pub fn show_hint(
    mut commands: Commands,
    touch: Option<Res<crate::ui_button::TouchHelp>>,
    fonts: Res<UiFonts>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    hints: Query<
        (
            Entity,
            &Hint,
            &bevy::picking::hover::PickingInteraction,
            Option<&HintSeat>,
            Has<crate::ui_button::UiButton>,
        ),
        Without<MenuOpen>,
    >,
    (focus, ring, time): (
        Option<Res<bevy::input_focus::InputFocus>>,
        Option<Res<bevy::input_focus::InputFocusVisible>>,
        Option<Res<Time>>,
    ),
    mut bubble: Query<(&mut HintBubble, &mut Visibility, &Children)>,
    mut lines: Query<(&mut Text, &mut Node)>,
    mut requested: ResMut<seat::Request>,
    mut rest: Local<Rest>,
    mut dwell: Local<SeatRest>,
    paper: Query<
        &bevy::picking::hover::PickingInteraction,
        Or<(With<seat::face::Paper>, With<seat::face::BookLink>)>,
    >,
    fingers: Option<Res<Touches>>,
) {
    use bevy::picking::hover::PickingInteraction;
    let under = hints
        .iter()
        .find(|(_, _, i, ..)| **i != PickingInteraction::None);
    let from_pointer = under.is_some();
    // A press leaves a control focused as well. Only the focus a key moved,
    // which wears a ring, asks for its words.
    let active = under.or_else(|| {
        focus
            .as_ref()
            .filter(|_| ring.as_ref().is_none_or(|ring| ring.0))
            .and_then(|f| f.get())
            .and_then(|e| hints.get(e).ok())
    });
    let active = active.filter(|_| !touch.is_some_and(|input| input.active()));
    let subject = active.and_then(|(entity, _, _, seat, _)| seat.map(|s| (entity, s.0)));
    let now = time.as_ref().map_or(0., |t| t.elapsed_secs());
    let delay = if time.is_some() && from_pointer {
        HINT_PAUSE
    } else {
        0.
    };
    let over_card = paper.iter().any(|i| *i != PickingInteraction::None);
    let subject = if fingers.is_some_and(|t| t.iter().next().is_some()) {
        *dwell = SeatRest::default();
        None
    } else {
        dwell.read(subject, over_card, now, delay)
    };
    requested.set_if_neq(seat::Request(subject));
    let active = active.filter(|(_, hint, _, seat, _)| seat.is_none() && !hint.0.is_empty());
    let Ok((mut state, mut seen, children)) = bubble.single_mut() else {
        if active.is_some() {
            spawn_bubble(&mut commands, &fonts);
        }
        return;
    };
    let pause = if time.is_some() { HINT_PAUSE } else { 0.0 };
    let Some((control, hint, interaction, _, button)) = active else {
        let redrawn = state.shown.is_some_and(|shown| !hints.contains(shown));
        if redrawn && rest.missing < HINT_REDRAWN {
            rest.missing += 1;
            return;
        }
        if hide(&mut state, &mut seen) {
            rest.warm = now + HINT_WARM;
        }
        if !rest.name.is_empty() {
            *rest = Rest {
                warm: rest.warm,
                ..Rest::default()
            };
        }
        return;
    };
    rest.missing = 0;
    let entered = |windows: &Query<&Window>| {
        let window = windows.single().ok().filter(|_| from_pointer)?;
        crate::hud::scale::cursor(window, ui.as_deref())
    };
    if rest.name != hint.name() {
        let warm = state.shown.is_some() || now < rest.warm;
        *rest = Rest {
            name: hint.name().to_owned(),
            since: if warm { f32::MIN } else { now },
            ..Rest::default()
        };
    }
    if *interaction == PickingInteraction::Pressed {
        rest.held |= button;
        // What is up stays up under the press; nothing new comes.
        if state.shown.is_none() {
            return;
        }
    } else {
        let same = rest.said == hint.0;
        let let_go = std::mem::take(&mut rest.held);
        rest.answered = same && (rest.answered || let_go);
        if !same {
            hint.0.clone_into(&mut rest.said);
        }
    }
    if rest.answered || now - rest.since < pause {
        hide(&mut state, &mut seen);
        return;
    }
    say(hint, children, &mut lines);
    if state.shown != Some(control) {
        let entered = if state.shown.is_some_and(|shown| !hints.contains(shown)) {
            // The same control drawn anew: the pointer has not moved.
            state.entered
        } else {
            entered(&windows)
        };
        *state = HintBubble {
            shown: Some(control),
            entered,
        };
    }
}

/// Takes the bubble down; says whether it was up.
fn hide(state: &mut Mut<HintBubble>, seen: &mut Mut<Visibility>) -> bool {
    let up = state.shown.is_some();
    if up {
        **state = HintBubble::default();
        **seen = Visibility::Hidden;
    }
    up
}

/// An open menu takes the place of its button's tooltip.
#[derive(Component)]
pub struct MenuOpen;

/// Writes a hint into the bubble's two lines, where it says something else.
fn say(hint: &Hint, children: &Children, lines: &mut Query<(&mut Text, &mut Node)>) {
    let (name, body) = hint
        .0
        .split_once('\n')
        .map_or(("", hint.0.as_str()), |(name, body)| (name, body));
    for (line, words) in children.iter().zip([name, body]) {
        if let Ok((mut text, mut node)) = lines.get_mut(line)
            && text.0 != words
        {
            words.clone_into(&mut text.0);
            node.display = if words.is_empty() {
                Display::None
            } else {
                Display::Flex
            };
        }
    }
}

/// Where a bubble of this size stands: over its control, else under it, else
/// beside it, `at` along it. Never on it and never out of `area`.
fn beside(owner: Rect, at: Vec2, size: Vec2, area: Rect) -> Vec2 {
    let lo = area.min + Vec2::splat(EDGE);
    let hi = (area.max - Vec2::splat(EDGE) - size).max(lo);
    let along = (at - size / 2.0).clamp(lo, hi);
    let over = owner.min.y - HINT_GAP - size.y;
    let under = owner.max.y + HINT_GAP;
    let right = owner.max.x + HINT_GAP;
    let left = owner.min.x - HINT_GAP - size.x;
    if over >= lo.y {
        Vec2::new(along.x, over)
    } else if under <= hi.y {
        Vec2::new(along.x, under)
    } else if right <= hi.x {
        Vec2::new(right, along.y)
    } else if left >= lo.x {
        Vec2::new(left, along.y)
    } else {
        // A control as large as the window has no outside: clear the pointer.
        let clear = Vec2::new(at.x + HINT_GAP, at.y - HINT_GAP - size.y);
        clear.clamp(lo, hi)
    }
}

/// Stands the bubble beside its control once its words are measured, and
/// shows it there: it is never seen anywhere else first.
#[allow(clippy::type_complexity)] // the one bubble's row
pub(crate) fn place(
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    edges: Option<Res<scale::SafeEdges>>,
    children: Query<&Children>,
    mut bubble: Query<(
        Entity,
        &HintBubble,
        &ComputedNode,
        &mut Node,
        &mut Visibility,
    )>,
    mut transforms: Query<(&ComputedNode, &mut UiGlobalTransform)>,
) {
    let Ok((entity, state, measured, mut node, mut seen)) = bubble.single_mut() else {
        return;
    };
    let Some(owner) = state
        .shown
        .and_then(|control| transforms.get(control).ok())
        .filter(|(owner, _)| owner.size().min_element() > 0.0)
        .map(|(owner, position)| hint_bounds(owner, position))
    else {
        return;
    };
    let factor = measured.inverse_scale_factor();
    let size = measured.size() * factor;
    let Some(window) = windows.single().ok().filter(|_| size.min_element() > 0.0) else {
        return;
    };
    let at = state
        .entered
        .filter(|_| owner.width() > HINT_WIDE)
        .map_or(owner.center(), |at| at.clamp(owner.min, owner.max));
    let area = seat::area(window, ui.as_deref(), edges.as_deref());
    let corner = beside(owner, at, size, area);
    if node.left != px(corner.x) || node.top != px(corner.y) {
        node.left = px(corner.x);
        node.top = px(corner.y);
        let center = (corner + size / 2.0) / factor;
        seat::move_tree(entity, center, 1.0, &children, &mut transforms);
    }
    seen.set_if_neq(Visibility::Inherited);
}

/// The bubble, hidden until a hint shows.
fn spawn_bubble(commands: &mut Commands, fonts: &UiFonts) {
    let line = |font: TextFont| {
        (
            Text::new(String::new()),
            font,
            TextColor(palette::DIALOG_INK),
            Node {
                display: Display::None,
                // On the words and not on the bubble: an absolute node's
                // height is taken before its own widest is applied, and was a
                // line short of a sentence that wrapped.
                max_width: px(HINT_MAX_W - 2.0 * (HINT_PAD_X + 1.0)),
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    commands.spawn((
        HintBubble::default(),
        crate::table::DuelStage,
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            padding: UiRect::axes(px(HINT_PAD_X), px(5)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(palette::LOG_GLASS_TOP.with_alpha(0.96)),
        BorderColor::all(palette::LOG_GLASS_EDGE),
        palette::elevation_pill(),
        GlobalZIndex(G_HINT),
        Visibility::Hidden,
        Pickable::IGNORE,
        children![line(tf_bold(fonts, HINT_NAME_PT)), line(tf(fonts, HINT_PT))],
    ));
}

/// The bubble's rung: above the table's HUD, zone sheets, game menu and
/// floating chat/vault dialogs (`900..970`), so disabled-control explanations
/// on modal sheets are never buried underneath the sheet they explain.
const G_HINT: i32 = 1200;

/// Wherever the control is, the bubble is off it and in the window: over it,
/// under it at the top edge, and beside one that is as tall as the window.
#[cfg(test)]
#[test]
fn the_bubble_is_off_its_control_and_in_the_window() {
    let area = Rect::new(0.0, 0.0, 1280.0, 720.0);
    let size = Vec2::new(300.0, 60.0);
    for (owner, side) in [
        (Rect::new(1240.0, 520.0, 1268.0, 548.0), Vec2::NEG_Y),
        (Rect::new(12.0, 520.0, 40.0, 548.0), Vec2::NEG_Y),
        (Rect::new(600.0, 4.0, 640.0, 32.0), Vec2::Y),
        (Rect::new(20.0, 10.0, 300.0, 715.0), Vec2::X),
        (Rect::new(900.0, 10.0, 1270.0, 715.0), Vec2::NEG_X),
    ] {
        let corner = beside(owner, owner.center(), size, area);
        let bubble = Rect::from_corners(corner, corner + size);
        assert!(
            bubble.intersect(owner).is_empty(),
            "{bubble:?} on {owner:?}"
        );
        assert!(area.contains(bubble.min) && area.contains(bubble.max));
        let away = (bubble.center() - owner.center()) * side;
        assert!(away.max_element() > 0.0, "{bubble:?} beside {owner:?}");
    }
    // One that fills the window: at least off the pointer.
    let at = Vec2::new(640.0, 360.0);
    let corner = beside(area, at, size, area);
    assert!(!Rect::from_corners(corner, corner + size).contains(at));
}
