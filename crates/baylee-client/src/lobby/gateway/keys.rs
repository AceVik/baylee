//! The keyboard and the right hand's other button on the cards.
//!
//! The kit's walker takes Tab, and Left and Right along the cards; a
//! controller goes by where they stand. What is here is the grid's: Up and
//! Down go a row, the dots that Tab goes to are those of the card it comes
//! from, the card the ring is on is scrolled into sight, and a card's menu
//! opens by the keys and presses that open a menu elsewhere.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use crate::lobby::front::keys::{GATEWAY, MovedByTheLobby};
use crate::shellkit::focus::{Current, Remembered, Stop};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};

const CARD: &str = "card";
const DOTS: &str = "card-more";

/// The card at a place of the list.
pub(super) const fn card_stop(nth: u16) -> Stop {
    Stop::nth(GATEWAY.name, CARD, nth)
}

/// Its three dots.
pub(super) const fn dots_stop(nth: u16) -> Stop {
    Stop::nth(GATEWAY.name, DOTS, nth)
}

const ADD: Stop = Stop::new(GATEWAY.name, "add-gateway");

fn on_a_card(stop: &Stop) -> bool {
    stop.table == GATEWAY.name && (stop.id == CARD || stop.id == DOTS)
}

/// The place a row further up or down than `nth`, or `None` where the list
/// ends that way. After the `count` cards comes the way to another gateway,
/// beside the last card or under the last row: from there Up is a row, too.
fn a_row(nth: usize, count: usize, columns: usize, down: bool) -> Option<usize> {
    if down {
        (nth < count).then(|| (nth + columns).min(count))
    } else {
        nth.checked_sub(columns)
    }
}

/// Up and Down go a row. The walker, which knows a line of cards and no
/// grid, has just taken them for a step along it.
pub(super) fn rows(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    grids: Query<&motion::Grid>,
    stops: Query<(Entity, &Stop)>,
    mut focus: ResMut<InputFocus>,
    mut remembered: ResMut<Remembered>,
    mut was: Local<Option<Stop>>,
) {
    let now = focus
        .get()
        .and_then(|at| stops.get(at).ok())
        .map(|(_, stop)| *stop);
    let before = std::mem::replace(&mut *was, now);
    let (Some(keys), Some(grid), Some(before)) = (keys, grids.iter().next(), before) else {
        return;
    };
    let down = keys.just_pressed(KeyCode::ArrowDown);
    let adds = before == ADD;
    if !(adds || on_a_card(&before)) || !(down || keys.just_pressed(KeyCode::ArrowUp)) {
        return;
    }
    let row = if adds { CARD } else { before.id };
    let count = stops
        .iter()
        .filter(|(_, stop)| on_a_card(stop) && stop.id == row)
        .count();
    let nth = if adds {
        count
    } else {
        usize::from(before.item)
    };
    let to = match a_row(nth, count, grid.columns, down) {
        Some(nth) if nth < count => {
            Stop::nth(GATEWAY.name, row, u16::try_from(nth).unwrap_or(u16::MAX))
        }
        Some(_) => ADD,
        None => before,
    };
    let Some((entity, _)) = stops
        .iter()
        .find(|(_, stop)| **stop == to)
        .or_else(|| stops.iter().find(|(_, stop)| **stop == before))
    else {
        return;
    };
    focus.set(entity, FocusCause::Navigated);
    remembered.0 = stops.get(entity).ok().map(|(_, stop)| *stop);
    *was = remembered.0;
}

/// Where the ring stands on a card: Tab goes from it to its own dots and
/// back, and it is scrolled into sight, on a phone with the whole page. So is
/// what adds a gateway, which stands under the last card there, and what a
/// card's menu offers where the window is too low for all of it.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn follow(
    mut commands: Commands,
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    stops: Query<(Entity, &Stop, Has<Current>)>,
    boxes: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform)>,
    parents: Query<&ChildOf>,
    mut lists: Query<(&Scrollable, &Node, &mut ScrollPosition)>,
    mut scrolled: ResMut<Scrolled>,
    state: Res<LobbyState>,
    mut last: Local<Option<Stop>>,
) {
    let menu = matches!(state.menu, Some(menus::ShellMenu::Gateway(_)));
    let in_menu = |stop: &Stop| menu && stop.table == super::super::orders::MENU.name;
    let here = focus
        .get()
        .and_then(|at| stops.get(at).ok())
        .map(|(at, stop, _)| (at, *stop))
        .filter(|(_, stop)| on_a_card(stop) || *stop == ADD || in_menu(stop));
    let item = here
        .filter(|(_, stop)| on_a_card(stop))
        .map(|(_, stop)| stop.item);
    for (entity, stop, marked) in &stops {
        let wants = on_a_card(stop) && item == Some(stop.item);
        if wants && !marked {
            commands.entity(entity).try_insert(Current(true));
        } else if !wants && marked && on_a_card(stop) {
            commands.entity(entity).try_remove::<Current>();
        }
    }
    let stop = here.map(|(_, stop)| stop);
    let moved = std::mem::replace(&mut *last, stop) != stop;
    let (Some((at, _)), true, true) = (here, moved, visible.0) else {
        return;
    };
    let rect = |at: Entity| {
        let (node, place) = boxes.get(at).ok()?;
        Some((
            Rect::from_center_size(place.translation, node.size()),
            node.inverse_scale_factor(),
        ))
    };
    let Some((mut card, logical)) = rect(at) else {
        return;
    };
    // Its tab and its ring stand out a little.
    card = card.inflate(ROUND / logical.max(f32::EPSILON));
    for above in parents.iter_ancestors(at) {
        let (Ok((list, node, mut to)), Some((seen, _))) = (lists.get_mut(above), rect(above))
        else {
            continue;
        };
        if node.overflow.y != OverflowAxis::Scroll {
            continue;
        }
        let by = (seen.min.y - card.min.y).max(0.0) + (seen.max.y - card.max.y).min(0.0);
        if by.abs() > 0.5 {
            let y = to.y - by * logical;
            // At the first row the list stands at its beginning.
            to.y = if y < ROUND { 0.0 } else { y };
            scrolled.set(list.0, to.y);
            card.min.y += by;
            card.max.y += by;
        }
    }
}

/// The room a card keeps to the edge of what it is scrolled into.
const ROUND: f32 = 12.0;

/// Which card a press that means "the menu" was made on: the right button,
/// or a finger that rested on it. The finger's is no press on the card then
/// ([`Rested`]).
fn meant(click: &PointerClick) -> bool {
    click.button == PointerButton::Secondary || rested(click)
}

/// A finger that rested as long as a hint takes to come.
fn rested(click: &PointerClick) -> bool {
    click.pointer.id.is_touch()
        && click.button == PointerButton::Primary
        && click.duration >= crate::ui_button::TOUCH_HOLD
}

/// The presses on a card that open its menu and do not go in.
#[derive(bevy::ecs::system::SystemParam)]
pub(in crate::lobby) struct Rested<'w, 's> {
    cards: Query<'w, 's, (), With<motion::OfGateway>>,
}

impl Rested<'_, '_> {
    pub(in crate::lobby) fn took(&self, click: &PointerClick, parents: &Query<&ChildOf>) -> bool {
        rested(click)
            && std::iter::once(click.entity)
                .chain(parents.iter_ancestors(click.entity))
                .any(|at| self.cards.contains(at))
    }
}

/// Opens a card's menu: the right button or a resting finger on it, or, with
/// the ring on it, the menu key, `Shift F10` or `Shift Enter`, which is a
/// controller's other answer to a row.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn menus_open(
    mut clicks: MessageReader<PointerClick>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    focus: Res<InputFocus>,
    cards: Query<&motion::OfGateway>,
    parents: Query<&ChildOf>,
    door: Res<crate::lobby::front::FrontMotion>,
    mut scrolled: ResMut<Scrolled>,
    mut state: ResMut<LobbyState>,
) {
    let mut on: Option<Entity> =
        clicks
            .read()
            .filter(|click| meant(click))
            .last()
            .and_then(|click| {
                std::iter::once(click.entity)
                    .chain(parents.iter_ancestors(click.entity))
                    .find(|at| cards.contains(*at))
            });
    if let Some(keys) = keys {
        let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let asked = keys.just_pressed(KeyCode::ContextMenu)
            || shift && keys.any_just_pressed([KeyCode::F10, KeyCode::Enter, KeyCode::NumpadEnter]);
        if asked && on.is_none() {
            on = focus.get().filter(|at| cards.contains(*at));
        }
    }
    let Some(card) = on.and_then(|at| cards.get(at).ok()) else {
        return;
    };
    if door.moving() || !picker_ready(&state) {
        return;
    }
    let at = state
        .displayed_gateways()
        .iter()
        .position(|url| *url == card.0);
    if let Some(at) = at {
        // Read from its top, as every menu that is opened (`SharedPress`).
        scrolled.set(List::Menu, 0.0);
        state.menu = Some(menus::ShellMenu::Gateway(at));
    }
}

/// Whose card the ring goes back to when the menu shuts, or whose dots: by
/// address, for what the menu does may give the card another place.
pub(in crate::lobby) struct GoesBack {
    url: String,
    dots: bool,
}

/// The place a gateway's card has in the list on show.
fn place_of(state: &LobbyState, url: &str) -> Option<u16> {
    let gateways = state.displayed_gateways();
    state
        .gateway_cards()
        .iter()
        .position(|at| gateways.get(*at).is_some_and(|card| card == url))
        .and_then(|nth| u16::try_from(nth).ok())
}

/// The menu takes the keyboard when it opens and gives it back to the card
/// it was opened on. It is hidden until it has its place, and the walker takes
/// the ring off what nobody can see, so it has the keys once it is shown.
pub(in crate::lobby) fn menu_has_the_keys(
    state: Res<LobbyState>,
    stops: Query<(Entity, &Stop)>,
    seen: Query<&InheritedVisibility>,
    mut focus: ResMut<InputFocus>,
    mut remembered: ResMut<Remembered>,
    mut from: Local<Option<GoesBack>>,
) {
    let of = match state.menu {
        Some(menus::ShellMenu::Gateway(at)) => Some(at),
        _ => None,
    };
    let table = super::super::orders::MENU.name;
    if let Some(url) = of.and_then(|at| state.displayed_gateways().get(at))
        && from.is_none()
    {
        let first = stops
            .iter()
            .filter(|(at, stop)| stop.table == table && seen.get(*at).is_ok_and(|seen| seen.get()))
            .min_by_key(|(_, stop)| stop.item);
        if let Some((entity, stop)) = first {
            // The card or its dots, whichever had the ring; the card where
            // the press came from a pointer.
            let dots = place_of(&state, url).map(dots_stop);
            *from = Some(GoesBack {
                url: url.clone(),
                dots: dots.is_some() && remembered.0 == dots,
            });
            focus.set(entity, FocusCause::Navigated);
            remembered.0 = Some(*stop);
        }
    } else if of.is_none()
        && let Some(GoesBack { url, dots }) = from.take()
    {
        let back = place_of(&state, &url).map(if dots { dots_stop } else { card_stop });
        let to = back.and_then(|back| stops.iter().find(|(_, stop)| **stop == back));
        if let Some((entity, stop)) = to {
            focus.set(entity, FocusCause::Navigated);
            remembered.0 = Some(*stop);
        }
    }
}

/// Where the keyboard stands when nobody has moved it: on the first card,
/// without a ring, so that Enter goes in; and in no text field that is not
/// there, or a letter would go into the address behind the panel. The panel
/// that is sent away gives the ring back to the card that opened it.
pub(in crate::lobby) fn begin(
    mut state: ResMut<LobbyState>,
    stops: Query<(Entity, &Stop)>,
    mut focus: ResMut<InputFocus>,
    mut remembered: ResMut<Remembered>,
    mut moved: ResMut<MovedByTheLobby>,
    mut asked: Local<bool>,
) {
    let sent_away = std::mem::replace(&mut *asked, state.picker.adding) && !state.picker.adding;
    if !choosing(&state) {
        return;
    }
    let field = state.lobby.focus();
    let hidden = match field {
        Field::Gateway => !state.asks_for_an_address(),
        Field::GatewaySearch => !state.gateways_searched(),
        _ => true,
    };
    if hidden && !state.lobby.caret_parked() {
        state.bypass_change_detection().lobby.park_caret();
    }
    // A gateway just saved is the one the player means. One the list does not
    // show is not waited for: the ring would jump when it came to be shown.
    let fresh = state.picker.fresh.clone();
    let fresh = fresh.and_then(|url| place_of(&state, &url));
    if fresh.is_none() && state.picker.fresh.is_some() {
        state.bypass_change_detection().picker.fresh = None;
    }
    let there = |stop: Stop| stops.iter().any(|(_, other)| *other == stop);
    // The stop it stood on last is gone with what it stood in.
    let lost = focus.get().is_none_or(|at| stops.get(at).is_err())
        && remembered
            .0
            .is_none_or(|stop| stop.table != GATEWAY.name || !there(stop));
    let want = if let Some(fresh) = fresh {
        card_stop(fresh)
    } else if sent_away && there(ADD) && lost {
        ADD
    } else if lost && state.lobby.caret_parked() {
        let first = state.gateway_cards().first().copied();
        let waits = first
            .and_then(|at| state.displayed_gateways().get(at))
            .is_some_and(|url| gateway_list::may_wait(url, !cfg!(debug_assertions)));
        if !waits {
            return;
        }
        card_stop(0)
    } else {
        return;
    };
    if let Some((entity, stop)) = stops.iter().find(|(_, stop)| **stop == want) {
        focus.set(entity, FocusCause::Navigated);
        remembered.0 = Some(*stop);
        // No step of the player's: it takes no caret that a press places
        // before the two are next made one.
        moved.0 = Some(*stop);
        if fresh.is_some() {
            state.bypass_change_detection().picker.fresh = None;
        }
    }
}

/// Whether the choice of the gateway is on the screen: at the front door
/// before one is chosen, or in the lobby of an account that is in at none.
/// That no gateway is chosen is not enough: such an account reads its decks,
/// too, and offline play knows none.
pub(in crate::lobby) fn on_show(state: &LobbyState) -> bool {
    matches!(state.lobby.screen(), Screen::SignIn { .. })
        && !state.lobby.gateway_chosen()
        && !state.central_pending()
        && !state.central_ready()
        || state.showing_gateway_hub()
}

/// Whether the keyboard is on the list of gateways.
fn choosing(state: &LobbyState) -> bool {
    on_show(state)
        && crate::lobby::front::keys::table_of(state).name == GATEWAY.name
        && !state.settings.is_open()
        && state.confirmation.is_none()
        && state.menu.is_none()
        && !state.terms.up()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_and_down_go_a_row() {
        // Five cards in two columns: 0 1 / 2 3 / 4.
        assert_eq!(a_row(0, 5, 2, true), Some(2));
        assert_eq!(a_row(3, 5, 2, true), Some(5), "to what adds one, under it");
        assert_eq!(a_row(4, 5, 2, true), Some(5));
        assert_eq!(a_row(5, 5, 2, true), None);
        assert_eq!(a_row(5, 5, 2, false), Some(3));
        assert_eq!(a_row(3, 4, 2, true), Some(4), "in a row of its own");
        assert_eq!(a_row(4, 4, 2, false), Some(2));
        assert_eq!(a_row(4, 5, 2, false), Some(2));
        assert_eq!(a_row(1, 5, 2, false), None);
        assert_eq!(a_row(1, 3, 1, true), Some(2));
        assert_eq!(a_row(0, 0, 2, true), None);
    }
}
