//! Clicks on menus, sheets and the browser, and presses outside them.

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;
use crate::hud::tray::stand;
use baylee_client_core::browser::spot::Spot;

fn sort_hand(duel: &mut Duel, order: crate::hand_order::HandOrder) {
    duel.hand_order = order;
    duel.hand_scroll = 0.0;
    duel.hovered = None;
    duel.hovered_at = None;
    if let (Some(board), Some(view)) = (&mut duel.board, &duel.view) {
        duel.hand_groups = order.apply(&mut board.hand, crate::shown_hand(view, duel.perspective));
    }
}

/// *Leave the table* in the game menu (report 33): the first press arms it,
/// the second gets up. `was_leaving` is whether it stood armed before this
/// click, taken as [`menu_click`]'s `was_armed` is.
///
/// Getting up is the spectator's way out with one thing more: the lobby
/// tells the gateway this player left on purpose ([`Duel::departing`]), so
/// the house takes the chair now and not when the reconnect window runs
/// out. Nothing is conceded: the seat plays on.
pub fn leave_click(duel: &mut Duel, was_leaving: bool) {
    if was_leaving || duel.my_seat_eliminated() {
        // An eliminated seat has no chair to hand over. In particular do
        // not issue an account-level departure for a different live game.
        duel.departing = !duel.my_seat_eliminated();
        duel.leave_asked = true;
        duel.game_menu = false;
    } else {
        duel.leave_armed = true;
    }
}

/// Opens or shuts the game menu, on its own page or on the list of what is
/// remembered; the log makes room for it.
fn show_game_menu(duel: &mut Duel, open: bool, list: Option<crate::recall::ListAt>) {
    duel.game_menu = open;
    duel.recall.list = list;
    if open {
        duel.log_open = false;
        // The menu has the height over a phone's bar, and the hand goes down
        // for it unless a question holds it open.
        duel.hand_drawer.swipe(false);
    }
}

/// A button on the shelf, or a row in the game menu it opens.
///
/// `pub` so that a test outside this module can answer the way a click
/// answers rather than by writing the flag a click would have written — the
/// same rule as a test that builds its own `PlayerAction`, one level down.
///
/// `was_armed` is the concession's state *before* this click, taken once at
/// the top of the loop: every click disarms, so the second press only counts
/// when nothing happened in between.
pub fn menu_click(duel: &mut Duel, action: MenuAction, was_armed: bool) {
    match action {
        MenuAction::ToggleTowerItems | MenuAction::UseTowerItem(_) => {
            crate::hud::tower::click(duel, action);
        }
        MenuAction::TogglePlane => duel.planes.open = !duel.planes.open,
        MenuAction::RollPlanarDie(source, cost) => crate::planeworld::roll(duel, source, cost),
        MenuAction::ToggleGrantedActions
        | MenuAction::PickGranted(_)
        | MenuAction::ConfirmGranted => crate::hud::granted_click(duel, action),
        MenuAction::SortHand(order) => sort_hand(duel, order),
        MenuAction::ScrollHand(direction) => {
            duel.hand_scroll = (duel.hand_scroll + f32::from(direction) * 480.0).max(0.0);
            duel.hovered = None;
            duel.hovered_at = None;
        }
        // The one gesture here that is about the interface rather than the
        // game. The panel it opens keeps its own state in `Duel` for the
        // reason `ability_menu` does: what is open is the client's business,
        // and the renderer reads it rather than owning it.
        MenuAction::ShareHand(setting) => duel.share_from_menu(setting),
        MenuAction::ToggleGameMenu => show_game_menu(duel, !duel.game_menu, None),
        MenuAction::ToggleLog => {
            duel.log_open = !duel.log_open;
            if duel.log_open {
                duel.game_menu = false;
            }
            duel.chat_door = Some(crate::ChatDoor::Log);
        }
        // The chat decides (`social::window::doors`): it knows the tabs.
        MenuAction::ToggleChat => duel.chat_door = Some(crate::ChatDoor::Chat),
        MenuAction::DismissReveal => {
            duel.reveals.dismiss();
        }
        MenuAction::Reveal(action) => crate::hud::revealed::act(duel, action),
        MenuAction::AsASpectator | MenuAction::OpenHidden(_) => duel.administrators_click(action),
        MenuAction::FoldReveal => {
            let number = duel.reveals.current().map(|r| r.number);
            duel.reveal_fold.toggle(number);
        }
        MenuAction::ShowDungeon(player) => super::dungeon::show(duel, Some(player)),
        MenuAction::CloseDungeon => super::dungeon::show(duel, None),
        MenuAction::ReadRoom(room) => duel.dungeons.read = Some(room),
        MenuAction::ToggleAiLog => duel.ai_log_open = !duel.ai_log_open,
        MenuAction::Remembered => {
            show_game_menu(duel, true, Some(crate::recall::ListAt::default()));
        }
        MenuAction::Report => duel.report_asked = true,
        // The lobby hears it and shuts the menu (`table_settings::open_asked`).
        MenuAction::Settings => duel.settings_asked = true,
        // The game menu shuts and the arrangement menu opens in its place;
        // `arrangement::choose` opens it, because it holds the settings.
        MenuAction::ArrangementMenu => {
            duel.game_menu = false;
            duel.arrangement_menu_asked = true;
        }
        // Two presses, because there is no undo behind this one. The panel
        // stays open between them — nothing here closes it — which is the
        // whole reason it is not a child of the shelf: the arming press
        // rebuilds the shelf's columns.
        // A spectator concedes nothing: it leaves
        // (`docs/protocol/watching.md` §"Spectators (protocol 26)"), in
        // one press, since nothing is lost by it. Answered by
        // `leave_click`, which reads its own arming; a click routed here
        // (a test, a later door) arms it.
        MenuAction::LeaveGame => leave_click(duel, false),
        MenuAction::KeepWatching => {
            if duel.offer_to_watch() {
                duel.stayed_after_loss = true;
                duel.game_menu = false;
            }
        }
        MenuAction::Concede if duel.watching => {
            duel.leave_asked = true;
            duel.game_menu = false;
        }
        MenuAction::Concede => {
            if was_armed {
                duel.submit(PlayerAction::Concede);
                // And shuts on the way out. The game is over, so there is
                // nothing left in the panel to press; `sync_menu` reads the
                // ending and would close it a frame later anyway, and saying
                // it here is what keeps the two from disagreeing about the
                // frame in between.
                duel.game_menu = false;
            } else {
                duel.concede_armed = true;
            }
        }
        // Re-checked and not merely drawn greyed: a button drawn a frame ago
        // must not send what the engine has since withdrawn, which is the same
        // rule the ability chooser follows. Draw offers still need mutual
        // agreement — a protocol item.
        MenuAction::OfferDraw => {
            if duel.can_offer_draw() {
                duel.submit(PlayerAction::OfferDraw);
                // An offer is made once and answered elsewhere, so the panel
                // has nothing left to say. The refusal above is deliberately
                // *not* a close: a press the engine turned down leaves the
                // player where they were.
                duel.game_menu = false;
            }
        }
        // Through the same door as the keys, and re-checked for the same
        // reason: the button is only drawn while a hold is running, and
        // `hold_action` reads the *current* view rather than the one that was
        // drawn — so a hold the engine has already expired cannot be
        // "cancelled" into a new one by a stale button.
        //
        // It takes the **autopilot** with it, which the pills in the corner
        // never did: AX §4.4 draws one picture for both, so one button has to
        // answer for both or the sentence would stay on the shelf with the
        // press having done nothing visible. The autopilot is entirely the
        // client's and reaches no wire, so it is simply dropped; nothing else
        // ends it but its own arrival at the next turn.
        MenuAction::FoldDecision => duel.fold_decision(),
        MenuAction::TypeGroup(group) => {
            duel.subtype_group = usize::from(group);
            duel.subtype_filter.clear();
        }
        MenuAction::NameFilters => duel.naming.search.toggle_panel(),
        MenuAction::ReleaseHold => {
            duel.autopilot = None;
            if duel.priority_held()
                && let Some(action) = duel.hold_action(false)
            {
                duel.submit(action);
            }
        }
        // The mirror of the line above, down to the road it takes:
        // `hold_action(false)` is what F6 sends, and which of the two things
        // it sends is decided by the *current* view. So the button's own
        // condition is re-read here — a stack that emptied, or a hold that
        // started, since the shelf was drawn turns this press into a promise
        // to do nothing or into a cancellation, and neither is what the cap
        // says.
        MenuAction::CancelCast => duel.cancel_cast(),
        MenuAction::DeclinePayment => decline_payment(duel),
        MenuAction::UnstagePayment | MenuAction::PayLife(_) => correct_the_draft(duel, action),
        MenuAction::HoldForStack => {
            if duel.can_hold_for_stack()
                && let Some(action) = duel.hold_action(false)
            {
                duel.submit(action);
            }
        }
        // The same door the keys use, so the two ways of confirming cannot
        // drift; `fire_armed` re-resolves against the current `LegalActions`.
        MenuAction::SendArmed => fire_armed(duel),
        MenuAction::CancelArmed => disarm(duel),
    }
}

/// Declining a payment: the window's own pass, sent without a tap. The pay
/// row's button and the "no" key share it.
pub(super) fn decline_payment(duel: &mut Duel) {
    if duel.paying() && duel.mana_run.is_none() {
        duel.submit(PlayerAction::PassPriority);
    }
}

/// The pay row's own corrections of the draft: the reset, and a Phyrexian
/// symbol's switch. Neither sends anything.
fn correct_the_draft(duel: &mut Duel, action: MenuAction) {
    if let MenuAction::PayLife(symbol) = action {
        duel.switch_life(u32::from(symbol));
    } else {
        duel.unstage_all();
    }
}

/// A press anywhere that is neither the sheet nor its card closes the sheet.
///
/// The one gesture on this surface that is about *nothing*: every branch of
/// [`pointer`] answers a thing that was clicked, and this answers a click that
/// found nothing to answer it. So it cannot be a branch there —
/// `PointerClick` is only ever raised on an entity that was hit, and the
/// felt is `Pickable::IGNORE`, so a click on bare cloth raises no message at
/// all. What it reads instead is the press and [`HoverMap`], which is the one
/// place that knows the pointer is over **nothing**.
///
/// The press and not the click, because the two land on different frames and
/// the release is what `pointer` reads: closing on the press and letting the
/// release fall through is what makes a click on *another* card close this
/// sheet and open that one, rather than doing both to the same card.
///
/// Two exemptions, which are the owner's own words for it — the dialog and
/// the card — and the shelf's two switches since 26.12.2026, which are turned
/// with a sheet open as well as without. None of them is *answering*
/// anything: the card is where the sheet came from and a second tap on it is
/// a no-op ([`activate_card`] makes sure of that), so a player rummaging
/// around the permanent they are reading about cannot lose their place.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub fn close_the_sheet_on_a_press_outside_it(
    presses: Pressing,
    sheet: Query<&crate::hud::AbilitySheetRoot>,
    switches: Query<&crate::hud::ShelfSwitch>,
    cards: Query<&CardVisual>,
    hand_cards: Query<&HandCardVisual>,
    mut duel: ResMut<Duel>,
) {
    // Whichever model has the paper. The card exemption has to follow it: a
    // cast chooser stands beside a card in the **hand**, and a rule that
    // looked only at the table's cards would close it the moment the player
    // reached back to the card it is about.
    let object = duel
        .cast_menu
        .as_ref()
        .map(|menu| menu.card)
        .or(duel.ability_menu);
    let Some(object) = object else {
        return;
    };
    let spared = |entity| {
        sheet.contains(entity)
            || switches.contains(entity)
            || cards.get(entity).is_ok_and(|v| v.object == object)
            || hand_cards.get(entity).is_ok_and(|h| h.object == object)
    };
    if !presses.outside(spared) {
        return;
    }
    duel.ability_menu = None;
    duel.cast_menu = None;
}

/// A press anywhere that is neither the game menu nor its own button shuts it.
///
/// [`close_the_sheet_on_a_press_outside_it`]'s sibling, on the same two
/// mechanics and for the same reason: `PointerClick` is only ever raised on
/// an entity that was hit, so a press on bare felt raises nothing at all, and
/// [`HoverMap`] is the one place that knows the pointer is over **nothing**.
/// It is the press and not the click, for that function's reason as well — a
/// press that opens something else has to find this one already shut.
///
/// Two exemptions. The panel itself, obviously — a press on a row is answered
/// by [`menu_click`], and a press on its padding is answered by nobody, which
/// is exactly what a panel's padding is for. And the **burger**: the press
/// and the click it becomes land on different frames, so closing on the press
/// would hand the click a shut menu to re-open, and the button would stop
/// closing what it opened.
///
/// A press outside also disarms a half-pressed concession, because every
/// press does. That is not this function's doing and is worth not undoing: a
/// player who has gone somewhere else has left the decision, and the panel
/// coming back up at "Aufgeben" rather than at "Aufgeben? Nochmal drücken" is
/// the safe way round.
///
/// [`HoverMap`]: bevy::picking::hover::HoverMap
pub fn close_the_menu_on_a_press_outside_it(
    presses: Pressing,
    panel: Query<&crate::hud::MenuPanel>,
    buttons_on_screen: Query<&crate::hud::MenuButton>,
    mut duel: ResMut<Duel>,
) {
    let spared = |entity| {
        panel.contains(entity)
            || buttons_on_screen
                .get(entity)
                .is_ok_and(|b| b.action == MenuAction::ToggleGameMenu)
    };
    if duel.game_menu && presses.outside(spared) {
        duel.game_menu = false;
    }
}

/// The press of this frame, a mouse's or a finger's, and what lies under it.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Pressing<'w, 's> {
    outer: Option<Res<'w, crate::outside::OuterKeys>>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    touches: Option<Res<'w, Touches>>,
    hovers: Res<'w, bevy::picking::hover::HoverMap>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl Pressing<'_, '_> {
    /// Whether a press came down this frame on nothing that `spared` names,
    /// neither the thing hit nor what it stands in.
    #[must_use]
    pub fn outside(&self, spared: impl Fn(Entity) -> bool) -> bool {
        if self.outer.as_ref().is_some_and(|o| o.profile) {
            return false;
        }
        let pressed = self.buttons.just_pressed(MouseButton::Left)
            || self
                .touches
                .as_ref()
                .is_some_and(|touches| touches.any_just_pressed());
        pressed
            && !self
                .hovers
                .values()
                .flat_map(|over| over.keys().copied())
                .any(|hit| spared(hit) || self.parents.iter_ancestors(hit).any(&spared))
    }
}

/// A click on the ability sheet.
///
/// Its own function for the reason [`browser_click`] is: they are one widget,
/// and [`pointer`] is a routing table rather than a place where behaviour
/// lives.
///
/// Returns whether the click belonged to the sheet.
pub(super) fn sheet_click(
    duel: &mut Duel,
    entity: Entity,
    sheet: &SheetWidgets,
    parents: &Query<&ChildOf>,
) -> bool {
    // The cross comes first. It sits inside the sheet's head, so a branch
    // that matched a row before it would still be right — but it is the one
    // thing here that is not about an ability, and reading it first says so.
    if find_in_lineage(entity, &sheet.close, parents).is_some() {
        // Exactly what `Action::Cancel` does in [`ability_menu_keys`], and no
        // more: an armed deed survives the sheet closing, there as here,
        // because the card itself still carries it and taking it back is
        // `Esc` on the *table*.
        //
        // Both models, because this sheet draws both since the cast chooser
        // moved onto it: the cross is one control on one piece of paper, and
        // a cross that only closed one of them would be a dead button on the
        // other. `cast_menu_keys` answers `Action::Cancel` the same way.
        duel.ability_menu = None;
        duel.cast_menu = None;
        return true;
    }
    if let Some(button) = find_in_lineage(entity, &sheet.rows, parents) {
        pick_ability(duel, button.index);
        return true;
    }
    if find_in_lineage(entity, &sheet.pager, parents).is_some() {
        turn_the_page(duel);
        return true;
    }
    false
}

/// A click inside the zone browser.
///
/// Its own function rather than five more arms in [`pointer`]: they are one
/// widget, and the browser is meant to be a second *place* to click a card,
/// not a second way to answer a choice — which is why a tray card goes
/// through the same [`activate_card`] a card on the table does. *Opening* it
/// is not in here at all: that is a tap on the table, which reaches
/// [`open_pile`] through the ordinary card path.
///
/// Returns whether the click belonged to the browser.
/// A press in the filter builder standing on screen: the name chooser's while
/// a name is asked, the zone dialog's otherwise. *Done* is both: the act gives
/// the row's caret back, and the marker beside it shuts the panel. Read after
/// the act rather than instead of it, so a row still holding the caret does
/// not keep it in a builder nobody can see.
fn filter_press(duel: &mut Duel, act: baylee_client_core::filterdialog::Act, done: bool) {
    if duel.naming_a_card() {
        duel.naming.search.act(act);
        if done {
            duel.naming.search.close_panel();
        }
    } else {
        duel.browser.filter_act(act);
        if done {
            duel.browser.close_builder();
        }
    }
}

/// The trigger sheet's own controls. Before the row they stand on, or an arrow
/// would take the row up.
fn trigger_sheet_click(
    duel: &mut Duel,
    entity: Entity,
    tray: &TrayWidgets,
    parents: &Query<&ChildOf>,
) -> bool {
    if let Some(control) = find_in_lineage(entity, &tray.presses, parents) {
        crate::hud::tray::triggers::press(duel, *control);
        return true;
    }
    // The click that ends a drag is no click on the row it ended over.
    duel.trigger_sheet.is_some()
        && tray
            .trigger_drag
            .as_ref()
            .is_some_and(|drag| drag.takes_the_click())
}

/// Out to the band, or back to where it was. It is a toggle over one
/// question, `is_maximised`, rather than a remembered flag, because the
/// window can be resized under a maximised sheet and a flag would then be
/// saying something the rectangle does not.
///
/// `duel.tray_restore` is the other half and is *not* the store: what the
/// sheet goes back to is the last rectangle the player arranged, and the
/// store now holds the band. Nothing restores to a placement nobody chose,
/// which is why an empty `tray_restore` restores to centred rather than to
/// whatever `settings.zone_browser` last was.
pub(super) fn grow_or_restore(
    duel: &mut Duel,
    settings: &mut ClientSettings,
    glide: Option<&mut TrayGlide>,
    band: (f32, f32),
) {
    if !stand::is_the_players(duel) {
        return;
    }
    let now = match (duel.tray_stand, duel.browser.for_choice()) {
        (at, true) => at.place(band).0,
        _ => stand::looked_from(&duel.browser, settings, band, f32::INFINITY).0,
    };
    let next = if now.is_maximised(band) {
        duel.tray_restore
            .take()
            .map_or_else(|| Placement::centred(band), |p| p.fit(band))
    } else {
        duel.tray_restore = Some(now);
        Placement::maximised(band)
    };
    stand::put(duel, settings, next, None, band);
    settings.save();
    if let Some(glide) = glide {
        glide.fly(now, next);
    }
}

/// The dialog's presses that change the answer without a row: a chosen card
/// put back, every card taken, the last change undone.
fn change_the_answer(
    duel: &mut Duel,
    entity: Entity,
    tray: &mut TrayWidgets,
    parents: &Query<&ChildOf>,
) -> bool {
    if let Some(card) = find_in_lineage(entity, &tray.taken, parents) {
        // That very card, whatever shares its line in the list.
        if !super::zone_keys::gather(duel, card.object)
            && let Some(it) = duel.building()
        {
            it.toggle(card.object);
        }
    } else if find_in_lineage(entity, &tray.folds, parents).is_some() {
        duel.browser.show_others();
    } else if let Some(act) = find_in_lineage(entity, &tray.acts_of_it, parents) {
        act.on(&mut duel.browser);
    } else if let Some(act) = find_in_lineage(entity, &tray.helps, parents) {
        let words = find_in_lineage(entity, &tray.ready, parents);
        act.on(&mut duel.browser, words, tray.help.as_deref_mut());
    } else if find_in_lineage(entity, &tray.all, parents).is_some() {
        if let Some(it) = duel.building() {
            it.take_everything();
        }
    } else if find_in_lineage(entity, &tray.undo, parents).is_some() {
        if let Some(it) = duel.building() {
            it.undo_last_edit();
        }
    } else if find_in_lineage(entity, &tray.none_back, parents).is_some() {
        duel.takes_none_back();
    } else {
        return false;
    }
    true
}

/// A press on a card of the list. The second of two in a row sends it, where
/// one card is the whole answer.
fn press_card(duel: &mut Duel, card: ObjectId, twice: bool) {
    let whole = twice && one_card_answers(duel);
    let picked = |duel: &Duel| super::activation::line_is_taken(duel, card);
    if !(whole && picked(duel)) {
        super::activation::activate_row(duel, card);
    }
    if whole
        && picked(duel)
        && let Some(action) = committed_answer(duel)
    {
        duel.submit(action);
    }
}

pub(super) fn browser_click(
    duel: &mut Duel,
    entity: Entity,
    tray: &mut TrayWidgets,
    parents: &Query<&ChildOf>,
) -> bool {
    if trigger_sheet_click(duel, entity, tray, parents) {
        return true;
    }
    // The buttons on a line stand inside it and are asked first.
    if let Some(step) = find_in_lineage(entity, &tray.steps, parents) {
        if !super::zone_keys::gather(duel, step.object) {
            super::activation::step_the_line(duel, step.object, step.more);
        }
        return true;
    }
    if let Some(card) = find_in_lineage(entity, &tray.cards, parents) {
        duel.browser.stop_typing();
        duel.browser.point_out(card.object);
        if super::zone_keys::gather(duel, card.object) {
            return true;
        }
        // A hidden card is read and never played: whoever is shown it holds
        // no seat.
        if duel.hidden_card(card.object).is_none() {
            // The keys go on from the card that was pressed. A look round the
            // piles leaves them to the table.
            if duel.browser.answers_here(duel.interaction.as_ref())
                || duel.browser.compares()
                || duel.browser.sides().is_some()
            {
                duel.browser.stand_on(Spot::Row(card.object));
            }
            press_card(duel, card.object, tray.again(Pressed::Card(card.object)));
        }
        return true;
    }
    // The end of a pile: the held card goes last in it. Drawn only while
    // that would work, so a refusal here is a sheet one frame behind the
    // model, and the next frame draws it right.
    if let Some(slot) = find_in_lineage(entity, &tray.slots, parents) {
        if let Some(it) = duel.building() {
            it.place_held(slot.0);
        }
        return true;
    }
    // The box at the end of a pile's row stands inside that row and is asked
    // first: it adds the pile to what is listed, where the row shows it alone.
    if let Some(tab) = find_in_lineage(entity, &tray.tabs, parents) {
        match tab.zone {
            Some(zone) => duel.browser.tick(zone),
            None => duel.browser.show(None),
        }
        return true;
    }
    if let Some(pile) = find_in_lineage(entity, &tray.piles, parents) {
        duel.browser.show(pile.zone);
        return true;
    }
    if change_the_answer(duel, entity, tray, parents) {
        return true;
    }
    if find_in_lineage(entity, &tray.close, parents).is_some() {
        duel.put_the_sheet_down();
        return true;
    }
    if find_in_lineage(entity, &tray.bar, parents).is_some() {
        duel.bring_the_question_back();
        return true;
    }
    // The same call from the other end. The button on the ledge is the only
    // one of the two that is drawn while the sheet is *down*, which is what
    // makes "minimised" a true word for the state `close` writes.
    if find_in_lineage(entity, &tray.zones, parents).is_some() {
        duel.toggle_the_sheet();
        return true;
    }
    if find_in_lineage(entity, &tray.grow, parents).is_some() {
        let band = crate::hud::band_of(&tray.windows, tray.ui.as_deref());
        grow_or_restore(duel, &mut tray.settings, Some(&mut tray.glide), band);
        return true;
    }
    // The dialog's way out, which exists only when the question's minimum is
    // zero. It sends the **empty** answer and not the assembled one: a player
    // who ticked a card and then changed their mind must not have that card
    // sent under the word "Cancel", so the answer is cleared first and
    // confirmed after. There is no cancel on the wire; the two together are
    // the closest thing to one there is.
    if find_in_lineage(entity, &tray.cancel, parents).is_some() {
        if !duel.means_none() {
            return true;
        }
        if let Some(it) = duel.building() {
            it.cancel();
        }
        if let Some(action) = duel.interaction.as_ref().and_then(Interaction::confirm) {
            duel.submit(action);
        }
        return true;
    }
    controls_of_the_list(duel, entity, tray, parents)
}

/// A click on what says how the list is shown: its order, its shape, the
/// search box with its builder, and the head it is moved by.
fn controls_of_the_list(
    duel: &mut Duel,
    entity: Entity,
    tray: &mut TrayWidgets,
    parents: &Query<&ChildOf>,
) -> bool {
    if let Some(sort) = find_in_lineage(entity, &tray.sort, parents) {
        if sort.reverse {
            duel.browser.reverse();
        } else {
            duel.browser.cycle_sort();
        }
        stand::keep_the_order(&duel.browser, &mut tray.settings);
        return true;
    }
    // The one control on this panel that writes to the settings store rather
    // than to the `Browser`: which shape the list is drawn in is not a fact
    // about the game, and a player who picked the grid once should not have
    // to pick it again next launch. Saved on the click and not on a timer —
    // it is one small file and a click is the moment the player decided.
    if let Some(view) = find_in_lineage(entity, &tray.views, parents) {
        let few = stand::is_few(duel);
        stand::show_as(&duel.browser, &mut tray.settings, view.mode, few);
        return true;
    }
    // The builder's own buttons, before the box they sit under: the panel is
    // inside the same head as the filter row, and a row's text box is a
    // `Button` of its own.
    if let Some(act) = find_in_lineage(entity, &tray.acts, parents) {
        let done = find_in_lineage(entity, &tray.done, parents).is_some();
        filter_press(duel, act.0, done);
        return true;
    }
    // The gear opens the builder on what the box holds, and shuts it again.
    if find_in_lineage(entity, &tray.gear, parents).is_some() {
        duel.browser.toggle_builder();
        return true;
    }
    // The filter box takes the keyboard on the click and gives it back on
    // the next one, so a player can leave the panel open and keep playing.
    // A click here also shuts the builder: the box and the builder are two
    // editors of one string, and only one of them may hold the caret.
    if find_in_lineage(entity, &tray.grips, parents).is_some() {
        if tray.again(Pressed::Head) && !tray.grow.is_empty() {
            let band = crate::hud::band_of(&tray.windows, tray.ui.as_deref());
            grow_or_restore(duel, &mut tray.settings, Some(&mut tray.glide), band);
        }
        return true;
    }
    if find_in_lineage(entity, &tray.filter, parents).is_some() {
        duel.browser.close_builder();
        if duel.browser.types_in_the_box() {
            duel.browser.stop_typing();
        } else {
            duel.browser.start_typing();
        }
        return true;
    }
    false
}

/// Whether a click is the pointer's `ActivateGroup`: the whole merged card.
///
/// Read raw, like the shift that turns a preview over (`flip::turn`): a
/// modifier held under a pointer gesture is no chord the keymap could bind,
/// and no text field is reading the click. An app with no keyboard — a touch
/// screen, a test harness — has no shift.
pub(super) fn shift_held(keys: Option<&ButtonInput<KeyCode>>) -> bool {
    keys.is_some_and(|keys| keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]))
}
