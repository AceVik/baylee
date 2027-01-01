//! The pointer: a click on a lobby control turned into an intent.

use super::press::{Cx, in_lineage_entity, subject::Subject};
use super::systems::forget_the_guest;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

/// Signs out of everything: the session here ([`end_the_session`]), and
/// Baylee Central's behind it.
pub(super) fn sign_out(
    state: &mut LobbyState,
    prefs: &mut crate::prefs::Prefs,
    scrolled: &mut Scrolled,
    mailbox: &Mailbox,
    settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
) {
    state.settings = SettingsPane::Closed;
    end_the_session(state, prefs, scrolled, mailbox, settings);
    // A link that waits was opened by who leaves, not by who comes next.
    state.link_waits.dropped = true;
    if state.central_ready() {
        super::central::logout(state, prefs);
        super::central::enable(state);
    }
}

/// Switch gateway, the header's and Settings': a guest is asked first,
/// because leaving is its end as signing out is (#269), and everyone else
/// goes at once ([`to_the_gateways`]). `to` is the gateway chosen already, by
/// address: past the list and into it, for a guest after a yes.
pub(super) fn switch_gateway(
    state: &mut LobbyState,
    prefs: &mut ResMut<crate::prefs::Prefs>,
    scrolled: &mut Scrolled,
    mailbox: &Mailbox,
    settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
    to: Option<String>,
) {
    if state.lobby.guest() {
        state.confirmation = Some(confirm::Destructive::SignOutGuest {
            to_gateways: true,
            then: to,
        });
    } else {
        to_the_gateways(state, prefs, scrolled, mailbox, settings);
        on_to(state, prefs, mailbox, to);
    }
}

/// From the list into the gateway at this address, where the list has it: it
/// may have moved, or be gone, since the player chose it.
pub(super) fn on_to(
    state: &mut LobbyState,
    prefs: &mut ResMut<crate::prefs::Prefs>,
    mailbox: &Mailbox,
    to: Option<String>,
) {
    let at = to.and_then(|to| state.displayed_gateways().iter().position(|url| *url == to));
    if let Some(at) = at {
        super::keyboard::choose_gateway(state, prefs, mailbox, at);
    }
}

/// Leaves the session held here for the list of gateways. Signed in at
/// Baylee Central that is the account's list, and Central stays signed in.
pub(super) fn to_the_gateways(
    state: &mut LobbyState,
    prefs: &mut crate::prefs::Prefs,
    scrolled: &mut Scrolled,
    mailbox: &Mailbox,
    settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
) {
    if state.lobby.token().is_some() || state.lobby.offline() {
        end_the_session(state, prefs, scrolled, mailbox, settings);
    }
    if state.central_ready() {
        super::central::back_from_a_session(state);
        return;
    }
    if state.lobby.gateway_chosen() {
        state.leave_gateway();
    }
}

/// Ends the session held here: it ends on the gateway as well, a guest's with
/// the guest, which this device then keeps no longer (#269), and nothing it
/// bought stays for whoever comes next. The one way out of a session, for
/// signing out and for switching gateway alike.
///
/// Offline has no account to forget, so the same button is what leaves
/// offline play — and the performer has to go with it, or the sign-in form's
/// own requests would still be answered out of the local deck file.
fn end_the_session(
    state: &mut LobbyState,
    prefs: &mut crate::prefs::Prefs,
    scrolled: &mut Scrolled,
    mailbox: &Mailbox,
    settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
) {
    let guest = state.lobby.guest();
    // A deletion still waiting for its Undo goes out while the session is
    // still the account's (S-10).
    let waiting = state.lobby.flush_delete();
    dispatch(state, mailbox, waiting);
    state.undo = None;
    state.gateway_epoch = state.gateway_epoch.wrapping_add(1);
    state.friend_ticket = None;
    state.friend_visit = None;
    // The online replays were this account's, and so were the tapes kept.
    state.replays.library.forget_online();
    state.replays.forget_visit();
    crate::replay::host::forget_tapes();
    prefs.detach();
    state.decks.filing = decks::organizer::Filing::default();
    scrolled.set(List::Table, 0.0);
    state.offline = None;
    #[cfg(target_arch = "wasm32")]
    let from_the_website = state.lobby.token().is_some() && state.lobby.central_bound();
    let ending = state.lobby.sign_out();
    #[cfg(target_arch = "wasm32")]
    if from_the_website {
        super::websign::sign_out(state, mailbox);
    }
    if guest {
        forget_the_guest(state, settings);
    }
    dispatch(state, mailbox, ending);
}

/// Triggers a rebuild-safe [`crate::ambience::ClickPulseMemory`] flare for
/// `entity` when it carries a [`crate::ambience::PulseKey`] or
/// [`crate::shellkit::focus::Stop`].
fn remember_click_pulse(
    entity: Entity,
    pulse_targets: &Query<(
        Option<&crate::ambience::PulseKey>,
        Option<&crate::shellkit::focus::Stop>,
    )>,
    pulse_memory: &mut Option<ResMut<crate::ambience::ClickPulseMemory>>,
) {
    let Some(mem) = pulse_memory.as_deref_mut() else {
        return;
    };
    if let Ok((key, stop)) = pulse_targets.get(entity)
        && let Some(id) = key
            .map(|k| k.0)
            .or_else(|| stop.map(crate::ambience::stop_pulse_key))
    {
        mem.trigger(id);
    }
}

fn outside_menus(state: &mut ResMut<LobbyState>) {
    if state.front_menu {
        state.front_menu = false;
    }
    if state.header_menu.is_some() {
        state.header_menu = None;
    }
    if state.menu.is_some() {
        state.menu = None;
    }
    if state.build.menu.is_some() {
        state.build.menu = None;
    }
}

fn shifted(press: Press, codes: Option<&ButtonInput<KeyCode>>) -> Press {
    if let Press::Build(BuildPress::AddFromPool(slot, false)) = press
        && codes.is_some_and(|c| c.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]))
    {
        return Press::Build(BuildPress::AddFromPool(slot, true));
    }
    press
}

fn board_click(
    click: &PointerClick,
    c: baylee_client_core::deckbuilder::board::Card,
    codes: Option<&ButtonInput<KeyCode>>,
) -> Option<Press> {
    use crate::buildui::board::Action;
    let pressed = |keys| codes.is_some_and(|k| k.any_pressed(keys));
    let action =
        if click.button == PointerButton::Secondary || crate::ui_button::held_long(click, None) {
            Action::Menu(c)
        } else if click.button != PointerButton::Primary {
            return None;
        } else if pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
            Action::Range(c)
        } else if pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
            || pressed([KeyCode::SuperLeft, KeyCode::SuperRight])
        {
            Action::Toggle(c)
        } else if click.count >= 2 {
            Action::Open(c)
        } else {
            Action::Select(c)
        };
    Some(action.press())
}

fn clicked_controls(
    pointer: &mut MessageReader<PointerClick>,
    presses: &Query<&Press>,
    parents: &Query<&ChildOf>,
    board: bool,
    codes: Option<&ButtonInput<KeyCode>>,
    rested: &super::gateway::Rested,
) -> (Vec<Entity>, Vec<(Entity, Press)>) {
    let mut board_clicks = Vec::new();
    let raw_clicked: Vec<Entity> = pointer
        .read()
        .filter(|click| {
            use crate::buildui::board::Action;
            if board
                && let Some(control) = in_lineage_entity(click.entity, presses, parents)
                && let Ok(Press::Build(BuildPress::Board(Action::Select(c)))) = presses.get(control)
            {
                let Some(action) = board_click(click, *c, codes) else {
                    return false;
                };
                board_clicks.push((click.entity, action));
                return true;
            }
            click.button == PointerButton::Primary && !rested.took(click, parents)
        })
        .map(|click| click.entity)
        .collect();

    (raw_clicked, board_clicks)
}
/// Turns a click on a lobby control into an intent.
///
/// What every press passes through is here; what one press does is in its
/// screen's handler (`FrontPress::handle`, `HubPress::handle`, …).
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // two pointer streams, then the usual
pub(super) fn clicks(
    (mut pointer, mut downs, clicked, rested, subjects, mut hand): (
        MessageReader<PointerClick>,
        MessageReader<bevy::picking::events::PointerPress>,
        crate::ui_button::Clicked,
        super::gateway::Rested,
        Query<&Subject>,
        Option<ResMut<super::carry::Hand>>,
    ),
    mut ends: MessageReader<PointerDragEnd>,
    mut scrolled: ResMut<Scrolled>,
    presses: Query<&Press>,
    disabled: Query<(), With<crate::shellkit::controls::Disabled>>,
    // The filter builder's own buttons carry the model's vocabulary rather
    // than a `Press`, and one query reads all of them — the same one the zone
    // browser reads. `crate::filterui` puts a `FilterAct` on every button it
    // draws, so a control added to the builder is wired by being drawn; the
    // alternative was a `Press` variant per button, in two places, kept in
    // step by hand.
    acts: Query<&crate::filterui::FilterAct>,
    dones: Query<&crate::filterui::FilterDone>,
    parents: Query<&ChildOf>,
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mailbox: Res<Mailbox>,
    // Absent in a headless test, which has no settings file to write to.
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
    motion: Res<super::front::FrontMotion>,
    entrance: Res<super::entrance::Entrance>,
    journey: Option<Res<crate::arrival::Journey>>,
    // Shift on a pool row's `+` sends the card to the other list (§7), paired
    // with rebuild-safe click-pulse tracking to stay within Bevy's system-param tuple cap.
    (codes, pulse_targets, mut pulse_memory): (
        Option<Res<ButtonInput<KeyCode>>>,
        Query<(
            Option<&crate::ambience::PulseKey>,
            Option<&crate::shellkit::focus::Stop>,
        )>,
        Option<ResMut<crate::ambience::ClickPulseMemory>>,
    ),
) {
    // A panel on its way out or in answers nothing: what is under the
    // pointer is half of a form that is going, or not yet there.
    if journey.as_ref().is_some_and(|j| j.active()) || motion.moving() || entrance.active() {
        pointer.clear();
        ends.clear();
        downs.clear();
        return;
    }
    // A press lights its control up at once, and the flare outlives the
    // redraw the press may cause ([`crate::ambience::ClickPulseMemory`]).
    let pressed: Vec<Entity> = downs
        .read()
        .filter(|down| down.button == PointerButton::Primary)
        .map(|down| down.entity)
        .collect();
    for hit in deepest_entities(&pressed, &parents) {
        if let Some(control) = in_lineage_entity(hit, &presses, &parents)
            && !disabled.contains(control)
        {
            remember_click_pulse(control, &pulse_targets, &mut pulse_memory);
        }
    }
    // A release always fires a click, drag or no drag, so a swipe down the
    // card list would add whichever card it started on. The scroll it already
    // performed is what the gesture meant.
    let swiped = ends.read().any(|end| end.distance.length() > DRAG_SLOP);
    if let Some(hand) = hand.as_mut()
        && hand.spent
    {
        pointer.clear();
        for action in hand.take(&state, &prefs) {
            run(
                action,
                Cx {
                    state: &mut state,
                    prefs: &mut prefs,
                    scrolled: &mut scrolled,
                    mailbox: &mailbox,
                    settings: &mut settings,
                },
            );
        }
        return;
    }
    if swiped {
        pointer.clear();
        return;
    }
    let (raw_clicked, board_clicks) = clicked_controls(
        &mut pointer,
        &presses,
        &parents,
        state.build.board.active,
        codes.as_deref(),
        &rested,
    );
    for target in deepest_entities(&raw_clicked, &parents) {
        // Drawn anew since it was clicked: what it did is remembered, and a
        // node that did nothing is not a click beside the control.
        let (gone_act, gone_press) = (clicked.gone(target), clicked.gone(target));
        if gone_act.is_none() && clicked.stale::<Press>(target) {
            continue;
        }
        // The builder's buttons first: its rows sit inside the deck builder's
        // own panel, so a `Press` above them would otherwise swallow a click
        // meant for a row.
        let act = crate::input::find_in_lineage(target, &acts, &parents).copied();
        if let Some(crate::filterui::FilterAct(act)) = act.or(gone_act) {
            state.lobby.builder_mut().filter_act(act);
            // *Done* is both: the act hands the row's caret back and the
            // marker beside it shuts the panel.
            if crate::input::find_in_lineage(target, &dones, &parents).is_some()
                || clicked
                    .gone::<crate::filterui::FilterDone>(target)
                    .is_some()
            {
                state.lobby.builder_mut().close_panel();
            }
            continue;
        }
        let press_entity = in_lineage_entity(target, &presses, &parents);
        let standing = press_entity.and_then(|control| presses.get(control).ok().copied());
        let Some(press) = standing.or(gone_press) else {
            outside_menus(&mut state);
            continue;
        };
        let gone = clicked.gone::<Subject>(target);
        let written = press_entity
            .and_then(|entity| subjects.get(entity).ok())
            .or(gone.as_ref());
        // The open book sends a press on to where its deck or game stands now.
        let now = || Subject::of(&state, &prefs, state.as_meant(press)?);
        if written.is_some_and(|written| now().as_ref() != Some(written)) {
            continue;
        }
        if let Some(control) = press_entity {
            if disabled.contains(control) {
                continue;
            }
            remember_click_pulse(control, &pulse_targets, &mut pulse_memory);
        }
        let press = board_clicks
            .iter()
            .find(|(e, _)| *e == target)
            .map_or_else(|| shifted(press, codes.as_deref()), |(_, p)| *p);
        let cx = Cx {
            state: &mut state,
            prefs: &mut prefs,
            scrolled: &mut scrolled,
            mailbox: &mailbox,
            settings: &mut settings,
        };
        run(press, cx);
    }
}

/// What a press does, whether a click or a key brought it (`Enter` on a
/// focused control, `front::keys::activate_by_key`): the guards every press
/// passes, then its screen's handler.
#[allow(clippy::too_many_lines)] // the guards every press passes, read top to bottom
pub(super) fn run(press: Press, cx: Cx<'_, '_, '_, '_, '_>) {
    let Cx {
        state,
        prefs,
        scrolled,
        mailbox,
        settings,
    } = cx;
    // Counted without marking the lobby: a press that changes nothing rebuilds
    // nothing.
    let quiet = state.bypass_change_detection();
    quiet.taken = quiet.taken.wrapping_add(1);
    {
        let press = &press;
        // The sign-in from baylee.app holds the screen above everything:
        // only its own answers.
        if state.pairing_up()
            && !matches!(
                press,
                Press::Shared(
                    SharedPress::PairCancel | SharedPress::PairSignIn | SharedPress::PickerNothing
                )
            )
        {
            return;
        }
        // A sheet over the front door or the lobby holds the screen: only
        // its own controls answer (the terms are answered before anything
        // else; About is closed or followed to the source).
        // The account deletion's confirmation stands over the terms when
        // Decline asked for it, and its shade covers everything under it:
        // its own controls answer then.
        if state.terms.up()
            && state.lobby.deleting_account().is_none()
            && !matches!(
                press,
                Press::Front(
                    FrontPress::TermsAccept
                        | FrontPress::TermsRetry
                        | FrontPress::TermsDecline
                        | FrontPress::TermsLater
                        | FrontPress::OpenImpressum
                ) | Press::Shared(SharedPress::PickerNothing)
            )
        {
            return;
        }
        // The way back to the table puts all of the following away itself. A
        // card in the lane of notices offers it above any of them.
        if super::over::leads_back(*press) {
            super::over::back(Cx {
                state,
                prefs,
                scrolled,
                mailbox,
                settings,
            });
            return;
        }
        if state.memorial.open && !matches!(press, Press::Memorial(_)) {
            return;
        }
        if state.about_open
            && !matches!(
                press,
                Press::Front(
                    FrontPress::About(_)
                        | FrontPress::OpenSource
                        | FrontPress::OpenImpressum
                        | FrontPress::OpenExternal(_)
                        | FrontPress::OpenChangelog
                        | FrontPress::OpenWebsite
                ) | Press::Shared(SharedPress::PickerNothing)
            )
        {
            return;
        }
        if state.community_dialog.is_some()
            && !matches!(
                press,
                Press::Front(
                    FrontPress::OpenCommunityDialog(_)
                        | FrontPress::CloseCommunityDialog
                        | FrontPress::OpenWhatsApp
                        | FrontPress::OpenDiscord
                        | FrontPress::OpenSource
                        | FrontPress::OpenWebsite
                ) | Press::Shared(SharedPress::PickerNothing)
            )
        {
            return;
        }
        if state.giving.open
            && !matches!(
                press,
                Press::Front(
                    FrontPress::Donate
                        | FrontPress::CloseDonate
                        | FrontPress::OpenGiving(_)
                        | FrontPress::CopyGiving(_)
                        | FrontPress::RefreshGiving
                ) | Press::Shared(SharedPress::PickerNothing)
            )
        {
            return;
        }
        if state.confirmation.is_some()
            && !matches!(
                press,
                Press::Shared(SharedPress::ConfirmDestructive | SharedPress::CancelDestructive)
            )
        {
            return;
        }
        // A release or keyboard activation can still target the previous
        // tree in the frame that opened the sheet. Higher layers keep priority.
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        if state.mcp_sheet_open()
            && state.confirmation.is_none()
            && !state.pairing_up()
            && !state.terms.up()
            && !state.settings_open()
            && !matches!(
                press,
                Press::Room(RoomPress::CloseDetail)
                    | Press::Shared(
                        SharedPress::CloseMenu
                            | SharedPress::PickerNothing
                            | SharedPress::CloseRefusal
                    )
            )
            && !matches!(
                (state.api.is_some(), press),
                (true, Press::Room(RoomPress::Api(_))) | (false, Press::Room(RoomPress::Mcp(_)))
            )
        {
            return;
        }
        // Anything pressed but the menu's own controls closes the language picker,
        // the veil around it included.
        if state.front_menu
            && !matches!(
                *press,
                Press::Front(FrontPress::FrontMenu)
                    | Press::Shared(SharedPress::PickLang(_) | SharedPress::PickerNothing)
            )
        {
            state.front_menu = false;
        }
        // A builder menu closes on any press that is not the builder's own
        // (those close it themselves, `BuildPress::handle`).
        if state.build.menu.is_some() && !matches!(press, Press::Build(_)) {
            state.build.menu = None;
        }
        // Anything but the header's own controls closes a header popover.
        if state.header_menu.is_some()
            && !matches!(
                *press,
                Press::Header(_)
                    | Press::Shared(SharedPress::PickerNothing)
                    | Press::Settings(SettingsPress::Fill(
                        super::card_fill::FillPress::Pause
                            | super::card_fill::FillPress::TryAgain
                            | super::card_fill::FillPress::Budget(_)
                    ))
            )
        {
            state.header_menu = None;
        }
        // Anything but a menu's own opener closes the menu open; an item
        // acts first and closes it the same way.
        if state.menu.is_some() && !matches!(press, Press::Shared(SharedPress::OpenMenu(_))) {
            state.menu = None;
        }
        // Any other control answers the question the back button asked.
        //
        // Every write in this preamble is guarded: taking `&mut` out of the
        // state marks it changed, and a changed state rebuilds the whole tree
        // (§10 #1 of the shell design) — so a press that changes nothing
        // must not write anything either (`a_press_that_changes_nothing_marks_nothing`).
        if *press != Press::Build(BuildPress::CloseBuilder) && state.confirm_leave {
            state.confirm_leave = false;
        }
        // A filter that changes what is in the list puts it back at the top:
        // finding yourself halfway down a fresh search is disorienting, and
        // the row you were reading is not in it any more anyway.
        if matches!(
            *press,
            Press::Build(
                BuildPress::ToggleColor(_)
                    | BuildPress::SetKind(_)
                    | BuildPress::SetCmc(_)
                    | BuildPress::TogglePlayable
                    | BuildPress::CycleSort
                    | BuildPress::ClearFilters
            )
        ) {
            scrolled.set(List::Pool, 0.0);
        }
        // Any click that is not the rebinding chip itself calls off a
        // rebinding in progress. Leaving it armed would mean the next key
        // pressed anywhere lands on whichever row was last tapped.
        if state.settings.capturing().is_some()
            && !matches!(*press, Press::Settings(SettingsPress::Rebind(_)))
        {
            state.settings = SettingsPane::Open;
        }
        // And anything but the seat panel's own controls takes the caret out
        // of its box.
        if !matches!(
            *press,
            Press::Settings(SettingsPress::Seat(_) | SettingsPress::SeatKey(_))
                | Press::Room(RoomPress::Chair(
                    _,
                    crate::tableseats::ChairPress::KeyFocus
                        | crate::tableseats::ChairPress::KeyKeep
                        | crate::tableseats::ChairPress::KeyForget
                ))
        ) && state.seat.typing()
        {
            state.seat.blur();
        }
        let cx = Cx {
            state,
            prefs,
            scrolled,
            mailbox,
            settings,
        };
        super::press::run(*press, cx);
    }
}

/// How far a pointer has to travel before the gesture is a scroll rather than
/// a tap. Below it a shaky finger would still add a card; above it, a swipe
/// down a list would.
/// Keeps only the most specific (deepest) entities from a frame's pointer batch
/// so a child button's press/click is never superseded by an ancestor surface.
fn deepest_entities(entities: &[Entity], parents: &Query<&ChildOf>) -> Vec<Entity> {
    let is_strict_ancestor = |ancestor: Entity, child: Entity| -> bool {
        let mut cur = parents.get(child).ok().map(ChildOf::parent);
        while let Some(e) = cur {
            if e == ancestor {
                return true;
            }
            cur = parents.get(e).ok().map(ChildOf::parent);
        }
        false
    };
    entities
        .iter()
        .copied()
        .filter(|&e| {
            !entities
                .iter()
                .any(|&other| other != e && is_strict_ancestor(e, other))
        })
        .collect()
}

const DRAG_SLOP: f32 = 8.0;
