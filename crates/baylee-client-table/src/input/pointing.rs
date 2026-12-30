//! The pointer: presses, hover, navigating the camera.

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;

mod choice_touch;
use bevy::picking::pointer::{PointerButton, PointerId};
use choice_touch::{ChoicePresses, ChoiceTouch, choice_spot};

/// A deliberate request opens a pile. Hovering alone must never reflow the
/// lane while a player is aiming a spell or tapping for mana.
/// Whether a button gives an answer, so that a press on it has to be meant
/// for the question that stands ([`Duel::own_press`]).
const fn answers(action: PromptAction) -> bool {
    matches!(
        action,
        PromptAction::Yes
            | PromptAction::No
            | PromptAction::YesBatch
            | PromptAction::NoBatch
            | PromptAction::Confirm
            | PromptAction::TargetBatch
    )
}

fn inspect_pile(duel: &mut Duel, object: ObjectId) {
    use baylee_client_core::board::PermanentFan;
    let fan = match duel.permanent_fan.as_ref() {
        Some(open) if open.anchor() == object => open.next_page(),
        Some(open) if open.pulled(object) => None,
        _ if duel
            .board
            .as_ref()
            .and_then(|b| b.group(object))
            .is_some_and(baylee_client_core::CardGroup::is_stack) =>
        {
            Some(PermanentFan::first(object))
        }
        _ => None,
    };
    if fan.is_some() || duel.permanent_fan.is_some() {
        duel.hovered = None;
        duel.hovered_at = None;
        duel.permanent_fan = fan;
        crate::rebuild_board(duel);
        // A pile on the last visible cell must also reveal the cards it
        // just opened, even when its row is already scrolling.
        if let (Some(board), Some(layout), Some(fan)) =
            (&duel.board, &duel.layout, &duel.permanent_fan)
            && let Some(last) = fan.last()
        {
            duel.rows.follow(board, layout, Some(last));
        }
    }
}

/// What a press on a seat can land on: a chip in the players' strip (or a
/// peek), which may move the camera, and a seat's plate on the table, which
/// never does.
#[derive(bevy::ecs::system::SystemParam)]
pub struct SeatPresses<'w, 's> {
    tabs: Query<'w, 's, &'static PlayerTab>,
    plates: Query<'w, 's, &'static crate::hud::PlateTab>,
    steps: Query<'w, 's, &'static crate::hud::SeatStep>,
    all_steps: Query<'w, 's, &'static crate::hud::StepSheet>,
    touch: crate::hud::hint::seat::TouchInput<'w, 's>,
}

/// Pointer handling: clicking a card, a player tab, or a rail button.
///
/// A click means "this object", and what that does depends entirely on the
/// pending choice: it selects a target, declares an attacker, or plays a card.
/// Resolving that here rather than in the renderer keeps one place where a
/// click becomes an action.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)] // one branch per clickable widget kind; the readers grouped to fit bevy's count
pub fn pointer(
    mut clicks: MessageReader<PointerClick>,
    cards: Query<&CardVisual>,
    hand_cards: Query<&HandCardVisual>,
    mut seats: SeatPresses,
    (piles, peek_chips, scrollbars, group_toggles): (
        Query<&crate::table::PileVisual>,
        Query<&crate::hud::peeks::PeekChip>,
        Query<&bevy::ui_widgets::Scrollbar>,
        Query<&crate::hud::stack::StackGroupToggle>,
    ),
    menu_buttons: Query<&MenuButton>,
    prompt_buttons: Query<&PromptButton>,
    sheet: SheetWidgets,
    choices: ChoicePresses,
    mut tray: TrayWidgets,
    parents: Query<&ChildOf>,
    mut duel: ResMut<Duel>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut touched: ResMut<crate::touch::Touched>,
    (keys, outer, arranging, covering, guard): (
        Option<Res<ButtonInput<KeyCode>>>,
        Option<Res<crate::outside::OuterKeys>>,
        crate::free::OverTheHud,
        crate::free::Covering,
        Option<Res<super::answer_guard::AnswerGuard>>,
    ),
) {
    let whole = shift_held(keys.as_deref());
    for click in clicks.read() {
        if duel.inspection.consumed(click.pointer.id) || touched.reading.blocked(click.pointer.id) {
            continue;
        }
        // The click that ends a carry or a scroll is no press on what it
        // ended over, in the dialog or at the table behind it.
        if tray
            .card_drag
            .as_ref()
            .is_some_and(|drag| drag.takes_the_click())
        {
            continue;
        }
        // While the free table's boards are being arranged, the table's own
        // presses — a card, a pile, the felt, a seat's plate or step — move
        // boards (`free::hold_the_boards`) and answer nothing here; the HUD
        // around the table plays on.
        if duel.free.arranging && arranging.on_the_table(click.entity) {
            continue;
        }
        let e = click.entity;
        // A card a board drawn over its own covers where it was pressed is
        // not the press's: the press is on the board on top (`free::covered`).
        if find_in_lineage(e, &cards, &parents)
            .is_some_and(|card| covering.covered(&duel, click.pointer.position, card.object))
        {
            continue;
        }
        if let Some(card) = find_in_lineage(e, &cards, &parents) {
            if duel.tear.is_some() || duel.regroup.is_some() || choices.dragged(click) {
                continue;
            }
            if click.button == PointerButton::Secondary
                || touched.reading.inspect_pile(click.pointer.id, card.object)
                || choices.held(click)
            {
                // Right-clicking a card with the chat composer focused
                // inserts a link. Leave the layout under that click alone.
                if !outer
                    .as_ref()
                    .is_some_and(|o| o.hold_the_table() || o.account)
                {
                    inspect_pile(&mut duel, card.object);
                }
                continue;
            }
        }
        if click.button != PointerButton::Primary {
            continue;
        }
        // Every click disarms the concession, and the concede branch below
        // reads what it *was*. Taken here rather than in that branch so the
        // rule is one line and cannot be forgotten by a widget added later:
        // a half-pressed concession survives exactly nothing.
        let was_armed = std::mem::take(&mut duel.concede_armed);
        let was_leaving = std::mem::take(&mut duel.leave_armed);
        // A scrollbar or a group-fold button is pressed to scroll or fold,
        // never to choose: both lie inside a stack row, and the row stands
        // for its spell, so a press there would otherwise target the spell
        // or mark a stop on it.
        if find_in_lineage(e, &scrollbars, &parents).is_some()
            || find_in_lineage(e, &group_toggles, &parents).is_some()
        {
            continue;
        }
        if matches!(click.pointer.id, PointerId::Touch(_))
            && (choices.dragged(click) || choices.held(click))
            && find_in_lineage(e, &hand_cards, &parents).is_some()
        {
            touched.cancel_press(click.pointer.id);
            continue;
        }
        if let Some(object) = find_in_lineage(e, &cards, &parents)
            .map(|v| v.object)
            .or_else(|| find_in_lineage(e, &hand_cards, &parents).map(|h| h.object))
        {
            // The card under the finger is answered here and nowhere else:
            // this is the branch that knows both which card was tapped and
            // what the tap did, and a hand card that gave way under the press
            // has to be told which way to come back. A card on the *table*
            // wears no touch, and the call is harmless there because the
            // release has already taken the finger off nothing.
            if open_the_hand(&mut duel, object) {
                touched.cancel_press(click.pointer.id);
                continue;
            }
            let answer = activate(&mut duel, object, whole);
            crate::touch::answer_click(&mut touched, click.pointer.id, click.button, answer);
            continue;
        }
        // A library on the table opens for the one who may read it.
        if let Some(pile) = find_in_lineage(e, &piles, &parents)
            && pile.kind == baylee_client_core::PileKind::Library
            && duel
                .browser
                .open_hidden(baylee_client_core::BrowseZone::Library(pile.player))
        {
            continue;
        }
        // A chip on a Focus ring peek stands for a permanent the table does
        // not draw (WA9): pressed, it answers as that card would.
        if let Some(chip) = find_in_lineage(e, &peek_chips, &parents) {
            let answer = activate(&mut duel, chip.object, whole);
            crate::touch::answer_click(&mut touched, click.pointer.id, click.button, answer);
            continue;
        }
        // A stationary hold requests the same player card as a desktop
        // hover. Only a short tap may aim at a player or move the camera.
        if seats.touch.control(click, choices.dragged(click), &duel) {
            continue;
        }
        if let Some(plate) = find_in_lineage(e, &seats.plates, &parents) {
            if seats
                .touch
                .consumes(click, choices.dragged(click), plate.player, true, &duel)
            {
                continue;
            }
            if let Some(i) = duel.building() {
                i.toggle_player(plate.player);
            }
            continue;
        }
        if let Some(tab) = find_in_lineage(e, &seats.tabs, &parents) {
            if seats
                .touch
                .consumes(click, choices.dragged(click), tab.player, false, &duel)
            {
                continue;
            }
            // A seat is a legal target of what is being cast ("any target",
            // CR 115.4), or a defender this seat's attack may be sent at, so
            // the tab is how a player points at a face. It only
            // stops being a camera control while that is true — and a click
            // past `max` is swallowed rather than moving the camera, because
            // the player was aiming at a face and missing by one is not a
            // request to look somewhere else. What it still lacks is the line
            // saying so; that arrives with the slip.
            //
            // Where one board is shown at a time a question may mean that
            // player and the cards on their board: the first tap shows it.
            if crate::boards::shows_first(&duel, tab.player) {
                navigate_to_player(&mut duel, tab.player);
                continue;
            }
            if let Some(i) = duel.building()
                && (i.toggle_player(tab.player) != SelectionOutcome::Rejected
                    || matches!(
                        i.pending(),
                        baylee_engine::choice::Pending::ChooseTargets { .. }
                    ))
            {
                continue;
            }
            // A chair this seat may play from (its own, or a player it
            // controls, CR 724.5) becomes the one the table is shown from:
            // its hand, its mana, its questions. Every other seat's tab is
            // only the camera's.
            duel.show_from(tab.player);
            // Your own tab, or the one being visited, brings the camera
            // home; any other seat's tab visits it.
            let visited = duel.visiting.filter(|_| !duel.inspection.overview(&duel));
            match baylee_client_core::tableview::press(duel.seat(), visited, tab.player) {
                Some(seat) => navigate_to_player(&mut duel, seat),
                None => navigate_home(&mut duel),
            }
            continue;
        }
        // A step tile on a seat bar toggles a standing order. `PhaseOrders`
        // is keyed by `RailSide` and not by seat, so an order about
        // opponents' turns is one order however many opponents are sitting at
        // the table — which is why one tile on one seat's bar can set an
        // order every other seat's bar then draws.
        if let Some(tile) = find_in_lineage(e, &seats.steps, &parents) {
            // The letters on a mat are far under a finger's size: a tap on
            // them opens the sheet that has every step to be hit.
            if click.pointer.id.is_touch()
                && find_in_lineage(e, &seats.all_steps, &parents).is_none()
            {
                duel.steps_open = true;
            } else {
                prefs.edit().orders.toggle(tile.side, tile.row);
            }
            continue;
        }
        if let Some(button) = find_in_lineage(e, &menu_buttons, &parents) {
            if button.action == MenuAction::SendArmed
                && !guard
                    .as_deref()
                    .is_none_or(|guard| guard.hears(click.pointer.id))
            {
                continue;
            }
            if button.action == MenuAction::LeaveGame {
                leave_click(&mut duel, was_leaving);
            } else {
                menu_click(&mut duel, button.action, was_armed);
            }
            continue;
        }
        if sheet_click(&mut duel, e, &sheet, &parents) {
            continue;
        }
        if let Some(button) = find_in_lineage(e, &choices.buttons, &parents) {
            if choices.accepts(&duel, click, button, &parents) {
                pick_choice(&mut duel, button.index);
            }
            continue;
        }
        if browser_click(&mut duel, e, &mut tray, &parents) {
            continue;
        }
        if let Some(button) = find_in_lineage(e, &prompt_buttons, &parents) {
            if !guard
                .as_deref()
                .is_none_or(|guard| guard.hears(click.pointer.id))
            {
                continue;
            }
            if !button
                .matches_decision_id(duel.interaction.as_ref().and_then(Interaction::decision_id))
                || answers(button.action) && !duel.own_press()
            {
                continue;
            }
            let action = match button.action {
                PromptAction::Yes => duel
                    .interaction
                    .as_ref()
                    .and_then(|i| i.answer_yes_no(true)),
                PromptAction::YesBatch | PromptAction::NoBatch => {
                    duel.answer_all_mays(button.action == PromptAction::YesBatch);
                    None
                }
                PromptAction::Remember => {
                    duel.press_remember(&prefs.all().recall);
                    None
                }
                PromptAction::StopRemembered => {
                    let stop = !duel.remembered_is_stopped();
                    duel.stop_remembered(stop);
                    None
                }
                PromptAction::No if duel.decline_target() || take_none(&mut duel) => None,
                PromptAction::No => {
                    duel.recall.mays = baylee_client_core::recall::mays::MayRun::default();
                    duel.interaction
                        .as_ref()
                        .and_then(|i| i.answer_yes_no(false))
                }
                PromptAction::Keep => duel
                    .interaction
                    .as_ref()
                    .and_then(|i| i.answer_mulligan(true)),
                PromptAction::Mulligan => duel
                    .interaction
                    .as_ref()
                    .and_then(|i| i.answer_mulligan(false)),
                // In a payment window confirm pays: the lands still owed
                // are tapped and the window settled after the last tap.
                PromptAction::Confirm if duel.paying() => {
                    duel.confirm_payment();
                    None
                }
                PromptAction::Confirm if duel.send_all_at_one() => None,
                PromptAction::Confirm => {
                    let answer = committed_answer(&duel);
                    if answer.is_none() {
                        say_why_held_back(&mut duel);
                    }
                    answer
                }
                PromptAction::TargetBatch => {
                    duel.send_the_run();
                    None
                }
                PromptAction::AutoDamage => {
                    duel.combat_auto =
                        duel.view
                            .as_ref()
                            .zip(duel.interaction.as_ref())
                            .and_then(|(v, i)| {
                                baylee_client_core::combat_auto::CombatAuto::begin(v, i.pending())
                            });
                    if duel.combat_auto.is_some() {
                        duel.stack_stop_requested = false;
                    }
                    None
                }
                // A standing instruction for the rest of a copy's new-target
                // questions; the driver answers this one first (report 10).
                PromptAction::KeepTargets => {
                    duel.keep_targets =
                        duel.view
                            .as_ref()
                            .zip(duel.interaction.as_ref())
                            .and_then(|(v, i)| {
                                baylee_client_core::keep_targets::KeepTargets::begin(v, i.pending())
                            });
                    if duel.keep_targets.is_some() {
                        duel.stack_stop_requested = false;
                    }
                    None
                }
                // The same for every copy of the batch (#25): the driver
                // answers this copy's question first, then each next copy's.
                PromptAction::KeepCopies => {
                    duel.keep_targets =
                        duel.view
                            .as_ref()
                            .zip(duel.interaction.as_ref())
                            .and_then(|(v, i)| {
                                baylee_client_core::keep_targets::KeepTargets::begin_copies(
                                    v,
                                    i.pending(),
                                )
                            });
                    if duel.keep_targets.is_some() {
                        duel.stack_stop_requested = false;
                    }
                    None
                }
                // Aiming changes nothing the engine can hear; it moves the
                // focus the next declaration will use.
                PromptAction::AimNext => {
                    cycle_combat_focus(&mut duel, 1);
                    None
                }
                PromptAction::DeclareNothing => {
                    declare_nothing(&mut duel);
                    None
                }
                // Engaging the autopilot is not an answer either: it is a
                // standing instruction, and the pass it makes goes through
                // the same re-check against the current `LegalActions` that
                // the key does.
                PromptAction::SkipTurn => {
                    duel.skip_turn();
                    None
                }
                // Stepping changes nothing the engine can hear either: the
                // number is not an answer until Confirm sends it.
                PromptAction::Step(delta) => {
                    step_number(&mut duel, delta);
                    None
                }
                PromptAction::DamageAmount(value) => {
                    if let Some(interaction) = duel.building()
                        && matches!(
                            interaction.pending(),
                            baylee_engine::choice::Pending::ChooseNumber {
                                reason: baylee_engine::choice::NumberPrompt::CombatDamage { .. },
                                ..
                            }
                        )
                    {
                        interaction.set_number(value);
                    }
                    None
                }
            };
            if let Some(action) = action {
                duel.submit(action);
            }
            continue;
        }
        // Bevy still sends the click of a control that was drawn anew since it
        // was pressed, on what is gone. That is no click beside it.
        if !tray.nodes.contains(e) {
            continue;
        }
        // A click on nothing interactive closes the card preview, and beside
        // a question's dialog it puts the dialog aside.
        duel.hovered = None;
        duel.hovered_at = None;
        if duel.browser.is_open()
            && duel.browser.answering()
            && !choices.dragged(click)
            && find_in_lineage(e, &tray.panel, &parents).is_none()
        {
            duel.put_the_sheet_down();
        }
    }

    // The tap nobody heard, sent here — `docs/observed-faults.md` 35.
    //
    // Bevy raises a `PointerClick` only when the press and the release land
    // on the same **entity**, and this hand row is rebuilt on every hover
    // change and on every view that arrives. A finger that is down while any
    // of that happens comes up on a node born after the press, no click is
    // raised, and the tap the player made simply did not happen: the card
    // gave way under the finger, came back, and played nothing. A view
    // arrives on every engine message, so this is not exotic — and the same
    // shape covers a press that drifts from a card's art onto its text, which
    // is two entities on one card and no rebuild at all.
    //
    // After the loop and not before it, which is the whole of the ordering:
    // an ordinary tap raises its click on the same frame as the release, and
    // that click clears the flag as it answers. Reading first would send
    // every tap twice — a land played and played again, a deed armed and then
    // fired.
    if let Some(object) = touched.swallowed_tap() {
        // What the loop takes from every click, taken once here for the same
        // reason: a half-pressed concession survives no tap either.
        duel.concede_armed = false;
        duel.leave_armed = false;
        let answer = if open_the_hand(&mut duel, object) {
            Answer::Refused
        } else {
            activate_card(&mut duel, object)
        };
        crate::touch::answer(&mut touched, answer);
    }
}

/// A press on a card of a hand that only peeks opens the hand, and plays
/// nothing: whether this press was that. The hand sinks as a card is chosen,
/// and the second tap on the chosen one plays it all the same.
fn open_the_hand(duel: &mut Duel, object: ObjectId) -> bool {
    let chosen = duel.armed.as_ref().is_some_and(|a| a.object == object);
    let theirs = !chosen
        && crate::hud::hand_drawer::peeks(duel)
        && duel
            .board
            .as_ref()
            .is_some_and(|board| board.hand.iter().any(|card| card.id == object));
    if theirs {
        duel.hand_drawer.swipe(true);
    }
    theirs
}

/// Whether the pointer is still over something that stands for `hovered`.
///
/// Leaving a node for one inside it that stands for the same card is not
/// leaving the card: a stack row's scrollbar is in the row (the owner,
/// 08.10.2026), and [`pointer_hover`] reads the overs before the outs, so
/// the row's `Out` would otherwise clear the hover its own bar's `Over` had
/// just written — and the rebuild that follows a hover change would pull the
/// bar from under a drag.
fn find_hand_in_lineage<'a>(
    entity: Entity,
    query: &'a Query<(&HandCardVisual, Has<crate::hud::StackRowCard>)>,
    parents: &Query<&ChildOf>,
) -> Option<(&'a HandCardVisual, bool)> {
    let mut current = Some(entity);
    for _ in 0..6 {
        let e = current?;
        if let Ok(found) = query.get(e) {
            return Some(found);
        }
        current = parents.get(e).ok().map(ChildOf::parent);
    }
    None
}

fn still_over(
    hovers: Option<&bevy::picking::hover::HoverMap>,
    cards: &Query<&CardVisual>,
    hand_cards: &Query<(&HandCardVisual, Has<crate::hud::StackRowCard>)>,
    tray_cards: &Query<&TrayCard>,
    choice_previews: &Query<&crate::hud::ChoicePreview>,
    parents: &Query<&ChildOf>,
    hovered: Option<ObjectId>,
) -> bool {
    hovers.is_some_and(|hovers| {
        hovers
            .values()
            .flat_map(|over| over.keys().copied())
            .any(|entity| {
                find_in_lineage(entity, cards, parents).is_some_and(|v| hovered == Some(v.object))
                    || find_hand_in_lineage(entity, hand_cards, parents)
                        .is_some_and(|(h, _)| hovered == Some(h.object))
                    || find_in_lineage(entity, tray_cards, parents)
                        .is_some_and(|t| hovered == Some(t.object))
                    || find_in_lineage(entity, choice_previews, parents)
                        .is_some_and(|t| hovered == Some(t.object))
            })
    })
}

/// The table's camera and where it is, for a card's place on the screen.
type TableCamera<'w, 's> =
    Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<crate::table::TableCamera>>;

/// Tracks the card under the pointer — the same cursor the WASD keys
/// move, so mouse and keyboard never fight over two highlights.
/// Like clicks, hover resolves through the entity's ancestors: the
/// card's image covers the whole card, and the event lands on it first.
///
/// # Why a still pointer says nothing
///
/// `PointerOver` fires when the *card* moves under the pointer just as
/// readily as when the pointer moves over the card, and on this table the
/// cards are always moving: a repacked lane, a tap, a hover lift, a permanent
/// arriving. A pointer resting anywhere near the board therefore re-pinned
/// `hovered` every few frames and the keyboard cursor could not walk at all —
/// twelve presses moved it once, measured at a live table, which broke the
/// keymap's promise that every choice is answerable without a pointer. So the
/// pointer only speaks when it has actually moved. The grace of a few frames
/// covers the gap between a `CursorMoved` and the picking pass that follows
/// it, so a genuine mouse move is never swallowed.
#[allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::too_many_lines
)] // three picking queries plus the two event streams
pub fn pointer_hover(
    mut overs: MessageReader<PointerOver>,
    mut outs: MessageReader<PointerOut>,
    mut moves: MessageReader<bevy::window::CursorMoved>,
    (mut grace, mut choice_touch, carried, on_the_way, windows, pointers): (
        Local<u8>,
        ChoiceTouch,
        Option<Res<crate::hud::tray::drag::CardDrag>>,
        Query<(), With<crate::hud::tray::settle::Settling>>,
        Query<&Window, Changed<Window>>,
        Query<(
            &bevy::picking::pointer::PointerId,
            &bevy::picking::pointer::PointerLocation,
        )>,
    ),
    mut source: Local<HoverSource>,
    mut zone: Local<Option<HoverZone>>,
    mut last: Local<Option<ObjectId>>,
    cards: Query<&CardVisual>,
    hand_cards: Query<(&HandCardVisual, Has<crate::hud::StackRowCard>)>,
    tray_cards: Query<&TrayCard>,
    choice_previews: Query<&crate::hud::ChoicePreview>,
    piles: Query<&crate::table::PileVisual>,
    parents: Query<&ChildOf>,
    places: Query<&GlobalTransform>,
    (table_camera, hovers, ui_nodes, ui, group_toggles, covering): (
        TableCamera,
        Option<Res<bevy::picking::hover::HoverMap>>,
        Query<(&ComputedNode, &UiGlobalTransform)>,
        Option<Res<UiScale>>,
        Query<&crate::hud::stack::StackGroupToggle>,
        crate::free::Covering,
    ),
    mut duel: ResMut<Duel>,
) {
    // Nothing is read under a card that is on its way.
    if carried.is_some_and(|drag| drag.carries()) {
        overs.clear();
        outs.clear();
        moves.clear();
        if duel.hovered.is_some() {
            duel.hovered = None;
            duel.hovered_at = None;
        }
        *last = None;
        return;
    }
    // `hovered` has four writers and only one of them is this system. A hover
    // this system did not write knows nothing about where it came from, so it
    // is `Elsewhere` — which is the permissive answer, and has to be: the
    // keyboard cursor walking off a permanent and onto a hand card would
    // otherwise meet a stale `Table` source and be cleared on the next frame.
    // That is the stall of "The pointer only speaks when it moves" all over
    // again, through a different door.
    if duel.hovered != *last {
        *source = HoverSource::Elsewhere;
        *zone = None;
    }
    // A window that shrinks under a resting mouse leaves it outside, and what
    // it was over is told nothing.
    let left_out = windows.iter().any(|window| {
        pointers.iter().any(|(id, at)| {
            id.is_mouse()
                && at.location().is_some_and(|at| {
                    at.position.x >= window.width() || at.position.y >= window.height()
                })
        })
    });
    if left_out && duel.hovered.is_some() && *source != HoverSource::Elsewhere {
        duel.hovered = None;
        duel.hovered_at = None;
        *source = HoverSource::Elsewhere;
        *zone = None;
    }
    // While the free table's boards are being arranged the pointer moves
    // boards: no card on the table opens its preview, no pile its fan.
    let arranging = duel.free.arranging;
    if arranging {
        if duel.hovered.is_some() && matches!(*source, HoverSource::Table | HoverSource::HeldTable)
        {
            duel.hovered = None;
            duel.hovered_at = None;
            *source = HoverSource::Elsewhere;
            *zone = None;
        }
        if duel.hovered_pile.is_some() {
            duel.hovered_pile = None;
        }
    }

    // A hovered card can leave without ever firing an `Out`, and playing the
    // card under the pointer is the ordinary way into that: the hand zone is
    // rebuilt, the node the pointer was over is despawned, and a despawned
    // entity reports nothing. So the hover is also held against the kind of
    // entity that reported it. A land played from the hand is no longer *a
    // hand card* whatever the battlefield now draws under the same id, and a
    // spell cast from the hand is no longer a hand card even though its new
    // row in the stack panel also carries `HandCardVisual`, which is why the
    // source matters and a bare "does this object still exist" would not have
    // cleared it.
    //
    // Checked before the grace window, because the pointer has not moved —
    // that is the whole point.
    if let Some(object) = duel.hovered {
        let alive = match *source {
            HoverSource::Hand | HoverSource::HeldHand => {
                hand_cards.iter().any(|(h, s)| !s && h.object == object)
            }
            HoverSource::Stack | HoverSource::HeldStack => {
                hand_cards.iter().any(|(h, s)| s && h.object == object)
            }
            // Drawn *and* still lying where the pointer found it. The second
            // half is [`HoverZone`]'s whole reason for existing: a permanent
            // that becomes the top of a graveyard keeps this very entity and
            // stays a `CardVisual`, so "is it drawn" answers yes about a card
            // that has crossed the table.
            HoverSource::Table | HoverSource::HeldTable => {
                cards.iter().any(|v| v.object == object)
                    && duel.view.as_ref().is_none_or(|view| {
                        zone.is_none_or(|was| hover_zone(view, object) == Some(was))
                    })
            }
            // A tray row lives and dies with the panel: closing the browser,
            // switching its tab or typing into its filter rebuilds the whole
            // grid, and the row the pointer was over is gone without ever
            // firing an `Out`. Held against the tray's own rows for exactly
            // the reason the two above are held against theirs.
            HoverSource::Tray => tray_cards.iter().any(|t| t.object == object),
            HoverSource::Choice | HoverSource::HeldChoice => {
                choice_previews.iter().any(|t| t.object == object)
            }
            // Somebody else's write — the keyboard cursor, most often, and
            // the union is that cursor's own invariant rather than a
            // weakening of the two above. The two kinds of hover are valid
            // for different reasons: a *pointer* hover holds while the
            // pointer is over the entity that reported it, and a *keyboard*
            // cursor holds while its object is anywhere in `cursor_grid`,
            // which spans the hand and every pod's lanes. An `ObjectId`
            // survives a zone change — nothing bumps a generation and
            // nothing frees an arena slot — so a card played off the cursor
            // is still in the grid, one row down, and `move_cursor` keeps
            // navigating from it. Clearing it there would not fix a ghost;
            // it would drop the player's cursor and send the next arrow key
            // back to the first card in hand.
            // `move_cursor` heals a stale one on its own, so only a card that
            // has left both places is cleared. A card under the top of a pile
            // is drawn only once the hover opens the pile's fan, and one the
            // open browser lists is not drawn on the table at all.
            HoverSource::Elsewhere => {
                hand_cards.iter().any(|(h, _)| h.object == object)
                    || cards.iter().any(|v| v.object == object)
                    || seen_in_a_pile(&duel, object)
                    || duel.hidden_card(object).is_some()
                    // A row shown large by its key, of a library being
                    // searched: that card lies nowhere else.
                    || tray_cards.iter().any(|t| t.object == object)
            }
        };
        if !alive {
            duel.hovered = None;
            duel.hovered_at = None;
            *source = HoverSource::Elsewhere;
            *zone = None;
        }
    }

    let moved_to = moves.read().last().map(|m| m.position);
    if moved_to.is_some() {
        *grace = 3;
    }
    // A table card hovered where it lies bare, the pointer then carried
    // onto the part a board drawn over it covers: the pointer is on that
    // board now, and the card lets go (`free::covered`).
    if let (Some(at), Some(object)) = (moved_to, duel.hovered)
        && *source == HoverSource::Table
        && covering.covered(&duel, at, object)
    {
        duel.hovered = None;
        duel.hovered_at = None;
        *source = HoverSource::Elsewhere;
        *zone = None;
    }
    // Not an early return, because the last line has to run on every path:
    // a `*last` left behind would make this system read its own write as
    // somebody else's on the very next frame.
    if *grace == 0 {
        // Drain, so a later real move does not act on a backlog of events
        // the cards generated by sliding around.
        overs.clear();
        outs.clear();
    } else {
        *grace -= 1;
        for over in overs.read() {
            // Where the pointer was when it found the card, so the preview
            // can stand beside it. The event carries it; asking the window
            // for the cursor instead would answer with wherever the pointer
            // has since travelled, which on a fast sweep is a card or two
            // further along.
            let at = over.pointer.position;
            // The pointer is on one thing, so entering anything at all ends
            // whatever place it was on. Cleared here and written back a few
            // lines down when the thing entered is itself a place: without
            // it, walking off a library and onto a graveyard card would hold
            // both fans open, because a place reports its own `Out` a frame
            // later than the card reports its `Over`.
            duel.hovered_pile = None;
            if let Some((card, v)) = lineage_bearer(over.entity, &cards, &parents) {
                if arranging
                    || matches!(over.pointer.id, PointerId::Touch(_))
                    || covering.covered(&duel, at, v.object)
                {
                    continue;
                }
                duel.hovered = Some(v.object);
                // The card itself, when it can be projected: a permanent on
                // the felt is a quad with a place in the world, so the
                // preview can stand at its *edge* rather than at the rim the
                // pointer crossed to get there — which is inside the card.
                duel.hovered_at = Some(
                    card_on_screen(card, &places, &table_camera)
                        .map_or(HoverSpot::Point(at), HoverSpot::Card),
                );
                *source = HoverSource::Table;
                // The place the claim is about, taken with the claim. A view
                // that has not arrived yet leaves it `None`, which holds the
                // hover rather than clearing it — the first view to name the
                // card fixes the zone on the next frame.
                *zone = duel
                    .view
                    .as_ref()
                    .and_then(|view| hover_zone(view, v.object));
            } else if find_in_lineage(over.entity, &group_toggles, &parents).is_some() {
                if *source == HoverSource::Stack {
                    duel.hovered = None;
                    duel.hovered_at = None;
                    *source = HoverSource::Elsewhere;
                }
            } else if let Some((h, stack)) =
                find_hand_in_lineage(over.entity, &hand_cards, &parents)
            {
                if over.pointer.id.is_touch() {
                    continue;
                }
                duel.hovered = Some(h.object);
                duel.hovered_at = Some(HoverSpot::Point(at));
                *source = if stack {
                    HoverSource::Stack
                } else {
                    HoverSource::Hand
                };
            } else if let Some((row, t)) = lineage_bearer(over.entity, &tray_cards, &parents) {
                // A card gliding home from under the pointer is not one the
                // pointer went to.
                if on_the_way.contains(row) {
                    continue;
                }
                // A row or tile in the zone browser: placed beside the row's
                // or tile's box in logical window pixels (`PreviewAt::in_ui`
                // divides the UI scale back out), preferring the right window
                // edge across the left two-thirds of a wide row so the card
                // names and zone tabs on the left stay uncovered.
                duel.hovered = Some(t.object);
                let ui_scale = ui.as_deref().map_or(1.0, |ui| ui.0);
                let spot = ui_nodes
                    .get(row)
                    .ok()
                    .map(|(node, place)| {
                        let scale = node.inverse_scale_factor * ui_scale;
                        let size = node.size() * scale;
                        let centre = place.translation * scale;
                        (size, centre)
                    })
                    .filter(|(size, _)| size.x > 0.0 && size.y > 0.0)
                    .map_or(HoverSpot::Point(at), |(size, centre)| {
                        let mut rect = Rect::from_center_size(centre, size);
                        if size.x > 200.0 {
                            if at.x > rect.min.x + size.x * 0.65 {
                                rect.max.x += 1.0;
                            } else {
                                rect.min.x -= 1.0;
                            }
                        }
                        HoverSpot::Card(rect)
                    });
                duel.hovered_at = Some(spot);
                *source = HoverSource::Tray;
            } else if let Some((row, t)) = lineage_bearer(over.entity, &choice_previews, &parents) {
                if matches!(over.pointer.id, bevy::picking::pointer::PointerId::Touch(_)) {
                    continue;
                }
                duel.hovered = Some(t.object);
                duel.hovered_at = Some(choice_spot(row, at, &ui_nodes, ui.as_deref()));
                *source = HoverSource::Choice;
            } else if !arranging && let Some(pile) = find_in_lineage(over.entity, &piles, &parents)
            {
                // A *place* rather than a card, which in practice means a
                // library. It writes neither `hovered` nor `hovered_at`:
                // there is no card here to look at, and a pile that opened
                // the preview panel would be claiming there is.
                duel.hovered_pile = Some((pile.player, pile.kind));
            }
        }
        for out in outs.read() {
            let is_card = find_in_lineage(out.entity, &cards, &parents).is_some()
                || find_hand_in_lineage(out.entity, &hand_cards, &parents).is_some()
                || find_in_lineage(out.entity, &tray_cards, &parents).is_some()
                || find_in_lineage(out.entity, &choice_previews, &parents).is_some();
            let is_current = find_in_lineage(out.entity, &cards, &parents)
                .is_some_and(|v| duel.hovered == Some(v.object))
                || find_hand_in_lineage(out.entity, &hand_cards, &parents)
                    .is_some_and(|(h, _)| duel.hovered == Some(h.object))
                || find_in_lineage(out.entity, &tray_cards, &parents)
                    .is_some_and(|t| duel.hovered == Some(t.object))
                || find_in_lineage(out.entity, &choice_previews, &parents)
                    .is_some_and(|t| duel.hovered == Some(t.object))
                || (is_card && hovers.is_some() && *source != HoverSource::Elsewhere);
            if is_current
                && !still_over(
                    hovers.as_deref(),
                    &cards,
                    &hand_cards,
                    &tray_cards,
                    &choice_previews,
                    &parents,
                    duel.hovered,
                )
            {
                duel.hovered = None;
                duel.hovered_at = None;
                *source = HoverSource::Elsewhere;
            }
            if find_in_lineage(out.entity, &piles, &parents)
                .is_some_and(|pile| duel.hovered_pile == Some((pile.player, pile.kind)))
            {
                duel.hovered_pile = None;
            }
        }
    }

    // The same staleness a hovered card is held against, for a place. A
    // library's slabs are despawned and rebuilt whenever its seat is — the
    // last card of a deck leaving is exactly that — and a despawned entity
    // fires no `Out`, so a fan left standing over a library that no longer
    // exists would never come down.
    if let Some((player, kind)) = duel.hovered_pile
        && !piles.iter().any(|p| p.player == player && p.kind == kind)
    {
        duel.hovered_pile = None;
    }

    if let Some((row, object, at, held)) = choice_touch.held(
        hovers.as_deref(),
        &choice_previews,
        &cards,
        &parents,
        &mut duel,
        ui.as_deref(),
    ) {
        if duel.hovered != Some(object) || *source != held {
            let spot = if held == HoverSource::HeldTable {
                *zone = duel.view.as_ref().and_then(|view| hover_zone(view, object));
                card_on_screen(row, &places, &table_camera)
                    .map_or(HoverSpot::Point(at), HoverSpot::Card)
            } else {
                choice_spot(row, at, &ui_nodes, ui.as_deref())
            };
            duel.hovered = Some(object);
            duel.hovered_at = Some(spot);
            *source = held;
        }
    } else if matches!(
        *source,
        HoverSource::HeldTable
            | HoverSource::HeldHand
            | HoverSource::HeldStack
            | HoverSource::HeldChoice
    ) || (*source == HoverSource::Choice
        && hovers.is_some()
        && !still_over(
            hovers.as_deref(),
            &cards,
            &hand_cards,
            &tray_cards,
            &choice_previews,
            &parents,
            duel.hovered,
        ))
    {
        // A release, or a card scrolled out from under a stationary mouse.
        duel.hovered = None;
        duel.hovered_at = None;
        *source = HoverSource::Elsewhere;
    }
    *last = duel.hovered;
}

/// Which kind of entity reported the hover the client is currently drawing.
///
/// The pointer is the authority on *what* is hovered and the events are the
/// authority on when it stops — except that a card can be despawned out from
/// under a still pointer, which fires no event at all. This is what makes
/// that case answerable: the hover survives only while something of the same
/// kind still draws the object.
///
/// That is the whole answer for every kind but [`HoverSource::Table`], and
/// half of it there: a card on the table keeps its entity when it changes
/// zone, so the kind still answers yes about a permanent that is now the top
/// of a graveyard. [`HoverZone`] is the other half, and holds a table hover
/// against the *place* the pointer found the card in.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum HoverSource {
    /// A hand card, or a card in the command zone.
    Hand,
    /// A row in the stack panel.
    Stack,
    /// A permanent on the table.
    Table,
    /// One stationary touch on a permanent, until the finger is lifted.
    HeldTable,
    /// A hand or command card held to read, including during a sideways drag.
    HeldHand,
    /// A stack row held to read without selecting it.
    HeldStack,
    /// A choice tile held to read without answering the pending question.
    HeldChoice,
    /// A row in the zone browser.
    Tray,
    /// A card named by a target or attacker choice row.
    Choice,
    /// The keyboard cursor, or nothing at all.
    #[default]
    Elsewhere,
}

/// Which zone a card the pointer found was lying in at the time.
///
/// A pointer hover is a claim about a **place**: the player put the pointer
/// on a card lying somewhere on the table. Nothing else in this system can
/// make that claim false when the card is the thing that moves.
/// `PointerOut` does not fire, because the events are drained while the
/// pointer is still — that is "Why a still pointer says nothing", and it is
/// deliberate. [`HoverSource`]'s kind check does not fire either, because a
/// card that changes zone keeps its entity: `SceneIndex::cards` reuses it for
/// the pile top it becomes, so it is still drawn and still a `CardVisual`.
///
/// The card therefore glides out from under the pointer and takes the hover
/// with it. A fetchland sacrificed under the pointer is the everyday case,
/// and it cost a game: the hover followed Marsh Flats into the graveyard, and
/// [`the_click`] answers a hover before it answers anything else, so the
/// `Enter` that was meant to confirm the search the fetchland had just opened
/// opened the *graveyard* instead.
///
/// Only [`HoverSource::Table`] is held against this. A hand card leaving the
/// hand is already answered by its own kind check, and the keyboard cursor
/// (`Elsewhere`) is *meant* to follow a card across a zone — `move_cursor`'s
/// grid spans the hand and every lane, and clearing it there would drop the
/// player's cursor rather than fix a ghost.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HoverZone {
    /// A permanent on the battlefield.
    Battlefield,
    /// A spell or ability waiting to resolve.
    Stack,
    /// Somebody's graveyard.
    Graveyard,
    /// Exile.
    Exile,
    /// A command zone.
    Command,
    /// A card the game is showing everyone, and nowhere else.
    Shown,
}

/// Where the view says a card is, read in the order
/// [`baylee_view::PlayerView::object`] reads it, so the two can never
/// disagree about a card that is in two places at once.
///
/// `None` for a card the view does not carry — a card in hand, or one that
/// has left the game. A hover is never cleared on `None`, because a view that
/// has not arrived yet would otherwise take the pointer's answer away.
fn hover_zone(view: &baylee_view::PlayerView, object: ObjectId) -> Option<HoverZone> {
    let is_it = |o: &baylee_view::PublicObject| o.id == object;
    if view.battlefield.iter().any(is_it) {
        return Some(HoverZone::Battlefield);
    }
    if view.stack.iter().any(is_it) {
        return Some(HoverZone::Stack);
    }
    if view.graveyards.iter().flatten().any(is_it) {
        return Some(HoverZone::Graveyard);
    }
    if view.exile.iter().flatten().any(is_it) {
        return Some(HoverZone::Exile);
    }
    if view.command.iter().flatten().any(is_it) {
        return Some(HoverZone::Command);
    }
    view.looking_at
        .iter()
        .any(is_it)
        .then_some(HoverZone::Shown)
}

/// Sends the camera to stand behind a seat (DESIGN-v7 §2.2): its board
/// upright above the hand, nothing on the felt moved.
///
/// This only names the seat; [`crate::table::frame_table`] computes the shot
/// on the next tick, from the layout and the window as they stand then, and
/// [`crate::table::apply_camera_rig`] orbits there. My own seat is home.
pub fn navigate_to_player(duel: &mut Duel, player: baylee_core::ids::PlayerId) {
    duel.inspection.reset();
    duel.follow_pending = None;
    if duel.seat() == Some(player)
        || duel
            .layout
            .as_ref()
            .is_none_or(|layout| layout.slot(player).is_none())
    {
        duel.visiting = None;
        return;
    }
    if duel.visiting != Some(player) {
        duel.visiting = Some(player);
    }
}

/// Brings the camera home: the whole ring, behind the local seat.
///
/// Return to the automatically framed shot, even after a manual close-up.
pub fn navigate_home(duel: &mut Duel) {
    duel.inspection.reset();
    duel.follow_pending = None;
    if duel.visiting.is_some() {
        duel.visiting = None;
    }
    if duel.permanent_fan.take().is_some() {
        crate::rebuild_board(duel);
    }
}

/// Stack navigation must not steal a pending target choice.
pub(super) fn select_stack_stop(duel: &mut Duel, object: ObjectId) -> bool {
    if duel
        .view
        .as_ref()
        .is_some_and(|view| view.stack.iter().any(|item| item.id == object))
        && !duel
            .interaction
            .as_ref()
            .is_some_and(|choice| choice.is_selectable(object))
    {
        duel.stack_selected = (duel.stack_selected != Some(object)).then_some(object);
        return true;
    }
    false
}
