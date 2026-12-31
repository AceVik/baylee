//! The keyboard system and the keys of a question: numbers, damage, types, arming.

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;
use baylee_client_core::cardsearch::Gesture;

/// What else may hold the keys besides the table: the interface around it
/// (`crate::outside`: the report form, the chat, the profile page, the
/// settings standing over the table), the arrangement menu, and the sentence
/// of the stack entry the cursor is on.
#[derive(bevy::ecs::system::SystemParam)]
pub struct KeyClaims<'w, 's> {
    outside: Option<Res<'w, crate::outside::OuterKeys>>,
    arrangements: Option<ResMut<'w, crate::arrangement::ArrangementFrame>>,
    stack_text: Option<ResMut<'w, crate::hud::StackTextScroll>>,
    focus: Option<Res<'w, crate::shellkit::focus::FocusReport>>,
    log_search: Option<ResMut<'w, crate::hud::log_search::LogSearch>>,
    log_panel: Query<'w, 's, &'static Visibility, With<crate::hud::LogPanel>>,
    pad: Option<Res<'w, crate::pad::PadAsks>>,
    zones: super::zone_keys::Around<'w, 's>,
}

impl KeyClaims<'_, '_> {
    /// The report form holds every key while it is up — on the frame it
    /// closes, the key is swallowed. The settings over the table hold them
    /// too: their search, their rebinding rows and their `Esc` are the lobby's
    /// (`lobby::table_settings`), and the `Esc` that closes them is taken
    /// off the keys before the table could hear it.
    fn held(&self) -> bool {
        self.outside
            .as_deref()
            .is_some_and(|outside| outside.hold_the_table())
    }

    /// What the keys and the controller ask of the table in this frame.
    fn fired(
        &self,
        keys: &ButtonInput<KeyCode>,
        logical: Option<&ButtonInput<Key>>,
        prefs: &crate::prefs::Prefs,
        duel: &Duel,
    ) -> Fired {
        Fired::of_layout(keys, logical, prefs.keymap())
            .with_pad(self.pad.as_deref())
            .for_table(duel)
    }

    fn reading_keys(
        &mut self,
        keys: &ButtonInput<KeyCode>,
        typed: &mut MessageReader<KeyboardInput>,
        duel: &mut ResMut<Duel>,
        fired: Fired,
    ) -> bool {
        if crate::hud::revealed::reads_column(keys, duel) {
            typed.clear();
            return true;
        }
        if let Some(action) = crate::hud::revealed::keys(keys, duel) {
            super::menu_click(duel, action, false);
            typed.clear();
            return true;
        }
        let Some(search) = self.log_search.as_mut() else {
            return false;
        };
        let shortcut = duel.log_open && crate::hud::log_search::shortcut(keys);
        if !shortcut && (!search.focused() || (fired.quiet() && typed.is_empty())) {
            return false;
        }
        let visible = self
            .log_panel
            .iter()
            .any(|visibility| *visibility != Visibility::Hidden);
        if !visible && !search.focused() {
            return false;
        }
        crate::hud::log_search::keyboard(
            search,
            duel,
            keys,
            fired,
            typed,
            visible,
            self.zones.clipboard.as_deref_mut(),
        )
    }
}

/// Whether one of the keys that press what the cursor is on went down.
fn acts_on_a_card(fired: Fired) -> bool {
    [
        Action::Confirm,
        Action::Primary,
        Action::ActivateCard,
        Action::ActivateGroup,
    ]
    .into_iter()
    .any(|key| fired.has(key))
}

/// Keys the table drops while it moves under them.
fn waits_for_the_table(duel: &Duel, fired: Fired) -> bool {
    // A table the follow switch is still moving drops the confirm key: the
    // card under the finger moved, and the press was meant for the one that
    // was there (DESIGN-v8 §1.1). Only the follow's moves — a switch or a
    // chip the player pressed is theirs and governs nothing here.
    (duel.follow_settling && fired.has(Action::Confirm))
        // And the same for a table tearing (the owner's of 07.10.2026): the
        // keys that act on a card under the cursor wait until it has docked.
        || ((duel.tear.is_some() || duel.regroup.is_some()) && acts_on_a_card(fired))
}

/// The main key on the offer to go on watching. It is safe to accept while
/// mats move.
fn accepts_to_watch(fired: Fired, duel: &mut Duel) -> bool {
    let accepted = fired.has(Action::Primary) && !duel.game_menu && duel.offer_to_watch();
    if accepted {
        menu_click(duel, MenuAction::KeepWatching, false);
    }
    accepted
}

/// Keyboard handling: every key comes from the account's keymap.
///
/// The handler asks *actions*, never keys. That is what makes rebinding work
/// at all, and it also removed the `if !shift` guards that used to be sprayed
/// through here — `W` and `⇧W` are two chords, and telling them apart is the
/// keymap's job, not this function's.
#[allow(clippy::too_many_arguments)] // the eighth is what else may claim the keys
pub fn keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    logical: Option<Res<ButtonInput<Key>>>,
    mut typed: MessageReader<KeyboardInput>,
    mut duel: ResMut<Duel>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut settings: ResMut<crate::settings::ClientSettings>,
    mut had_keyboard: Local<bool>,
    mut claims: KeyClaims,
) {
    // The report form, when it is up, has every key (#309).
    if claims.held() {
        typed.clear();
        return;
    }
    let fired = claims.fired(&keys, logical.as_deref(), &prefs, &duel);
    if claims.reading_keys(&keys, &mut typed, &mut duel, fired) {
        return;
    }
    // A frame with no key at all is a frame for none of the handlers below,
    // and they take the duel and the settings mutably: borrowed here, both
    // read as changed on every frame of a table at rest, and so did
    // everything that watches them
    // (`docs/dev/perf-baseline.md`, 08.10.2026). The one thing a quiet
    // frame still owes is the typing guard's memory.
    if fired.quiet() && typed.is_empty() {
        *had_keyboard = duel.browser.is_typing();
        return;
    }
    if tower_keys(fired, &mut typed, &mut duel, claims.focus.as_deref())
        || plane_keys(fired, &mut duel)
    {
        return;
    }
    // The arrangement menu, while it stands, has every key too (DESIGN-v8
    // §2.3): the table hears nothing until it is shut.
    if duel.arrangement_menu.is_some()
        && let Some(frame) = claims.arrangements.as_deref_mut()
    {
        arrangement_menu_keys(fired, &mut typed, &mut duel, &mut settings, frame);
        return;
    }
    keep_the_opening_key_out_of_the_box(&duel, &mut typed, &mut had_keyboard);
    // Before the quiet check, and not after it: a letter typed into the type
    // filter is usually bound to no action at all, so `Fired` is empty for
    // exactly the keys the box cares about most.
    if subtype_keys(
        &keys,
        fired,
        &mut typed,
        &mut duel,
        baylee_client_core::Lang::of(&settings.lang),
    ) {
        return;
    }
    // Same reason, and the same place in the order: a digit is bound to no
    // action, so `Fired` is empty for exactly the keys a number choice wants.
    if number_keys(&mut typed, &mut duel)
        || (duel.granted_menu.open && sheet_digits(&mut typed, &mut duel))
        || crate::hud::granted_keys(fired, &mut duel)
        || damage_keys(fired, &mut duel)
        || row_keys(fired, &mut duel)
        || super::dungeon::keys(fired, &mut duel)
        // And once more for the ability sheet, whose rows are sent by the
        // digit drawn on each of them.
        || sheet_digits(&mut typed, &mut duel)
    {
        return;
    }
    // And the open zone dialog, for as long as it asks something or its search
    // box holds the keyboard (`browser_takes_the_keyboard`): a pile that is
    // only looked at can stand open for a whole turn.
    if super::zone_keys::zone_keys(
        fired,
        claims.pad.as_deref(),
        &keys,
        &mut typed,
        &mut duel,
        &mut settings,
        &mut claims.zones,
    ) {
        // A letter that went to the box from a row has been typed already, and
        // the next one may come in the very next frame.
        *had_keyboard = duel.browser.is_typing();
        return;
    }
    // The trigger sheet's places are numbers and its quick orders letters,
    // which are bound to no action or to one the sheet has no use for.
    if super::trigger_keys::trigger_keys(fired, &keys, &mut typed, &mut duel) {
        return;
    }
    // `P` opens the arrangement menu, `Shift+P` takes the next arrangement:
    // after every text field has had its keys, so a `p` typed into the
    // browser's filter is a letter.
    if let Some(frame) = claims.arrangements.as_deref_mut()
        && crate::arrangement::keys(fired, &[], &mut duel, &mut settings, frame)
    {
        return;
    }
    if fired.quiet() || (duel.follow_settling && fired.has(Action::Confirm)) {
        return;
    }
    if accepts_to_watch(fired, &mut duel) {
        return;
    }
    if waits_for_the_table(&duel, fired) {
        return;
    }
    // The keyboard's half of the same rule as the pointer's: any bound key
    // forgets a half-pressed concession.
    duel.concede_armed = false;
    duel.leave_armed = false;
    look_around(fired, &mut duel, &mut settings, &mut prefs);
    // An armed deed owns the keyboard first, and ahead of the ability menu:
    // arming is where the chooser *ends*, so a confirm key reaching the menu
    // instead would pick a second ability rather than send the first.
    if armed_keys(fired, &mut duel)
        || ability_menu_keys(fired, &mut duel)
        || mode_sheet_keys(fired, &mut duel)
        || cast_menu_keys(fired, &mut duel)
        || arrange_keys(fired, &mut duel)
    {
        return;
    }
    // Text fields, log search, menus and the zone filter have all had the
    // chord first. Like the button this only ever edits the current draft.
    if fired.has(Action::UndoDraft) {
        pick_choice(&mut duel, baylee_client_core::interaction::UNDO);
        return;
    }
    // The triggers ahead of the primary key and of the straight answers:
    // `the_click` would otherwise spend Enter on whatever card the pointer
    // happens to be resting on behind their sheet.
    if too_soon_or_steering(fired, &mut duel)
        || trigger_answer_keys(fired, &mut duel)
        || crate::hud::stack_text_keys(fired, &duel, claims.stack_text.as_deref_mut())
        || the_click(fired, &mut duel, &mut prefs)
    {
        return;
    }
    super::zone_keys::ring_is_no_preview(claims.pad.as_deref(), &mut duel);
    if duel.interaction.is_some() {
        answer_the_question(fired, &mut duel, &mut prefs);
    } else {
        between_questions(fired, &mut duel);
    }
}

/// The open arrangement menu's keys: its own actions, and a digit for a row.
fn arrangement_menu_keys(
    fired: Fired,
    typed: &mut MessageReader<KeyboardInput>,
    duel: &mut Duel,
    settings: &mut crate::settings::ClientSettings,
    frame: &mut crate::arrangement::ArrangementFrame,
) {
    let digits: Vec<u32> = typed
        .read()
        .filter(|event| event.state.is_pressed())
        .filter_map(|event| match &event.logical_key {
            Key::Character(s) => s.chars().find_map(|c| c.to_digit(10)),
            _ => None,
        })
        .collect();
    crate::arrangement::keys(fired, &digits, duel, settings, frame);
}

/// `Esc` between two questions, innermost first: a card preview, a reveal
/// another seat made, a menu or log, a dismissible zone browser, then a visit.
fn between_questions(fired: Fired, duel: &mut Duel) {
    if !fired.has(Action::Cancel) {
        return;
    }
    if duel.dungeons.open.is_some() {
        super::dungeon::show(duel, None);
    } else if duel.hovered.is_some() && !fired.by_pad() {
        duel.hovered = None;
        duel.hovered_at = None;
    } else if crate::hud::revealed::visible(duel) {
        // A reveal stands between two questions as well, and is put away
        // first, as it is in front of one (`answer_the_question`).
        duel.reveals.dismiss();
    } else if duel.tower_inventory {
        duel.tower_inventory = false;
    } else if duel.steps_open {
        duel.steps_open = false;
    } else if duel.game_menu {
        duel.game_menu = false;
    } else if duel.log_open && !duel.chat_panel {
        duel.log_open = false;
    } else if duel.browser.is_open() {
        duel.put_the_sheet_down();
    } else if duel.permanent_fan.take().is_some() {
        crate::rebuild_board(duel);
    } else if duel.visiting.is_some() || duel.inspection.adjusted() {
        // Between two questions there is nothing to take back: `Esc` is
        // "back" to the home shot (DESIGN-v7 §2.4).
        navigate_home(duel);
    }
}

fn plane_keys(fired: Fired, duel: &mut Duel) -> bool {
    if !duel.planes.open {
        return false;
    }
    if fired.has(Action::Cancel) {
        duel.planes.open = false;
    } else if fired.has(Action::RollPlanarDie) {
        crate::planeworld::roll_key(duel);
    }
    true
}

fn tower_keys(
    fired: Fired,
    typed: &mut MessageReader<KeyboardInput>,
    duel: &mut Duel,
    focus: Option<&crate::shellkit::focus::FocusReport>,
) -> bool {
    if !duel.tower_inventory
        && focus.is_none_or(|focus| focus.table != Some(crate::hud::tower::keys::ORDER.name))
    {
        return false;
    }
    // If an ability is already armed and the HUD advertises `Enter` to activate
    // it, let Enter/Confirm close the drawer and flow through to `armed_keys`.
    if duel.armed.is_some() && (fired.has(Action::Primary) || fired.has(Action::Confirm)) {
        duel.tower_inventory = false;
        typed.clear();
        return false;
    }
    if fired.has(Action::Cancel) || fired.has(Action::ToggleTowerItems) {
        duel.tower_inventory = false;
    }
    typed.clear();
    true
}

/// A press that came too soon to be an answer, and then the keys that move
/// the cursor or aim: all of them are read before a key answers.
fn too_soon_or_steering(fired: Fired, duel: &mut Duel) -> bool {
    meant_for_the_last_question(fired, duel)
        || move_the_cursor(fired, duel)
        || aim_and_declare(fired, duel)
}

/// Whether a key that can answer was pressed on a question that has only just
/// come ([`Duel::own_press`]). Asked before anything reads one of those keys:
/// `Enter`, `Space`, `Y` and `N` each have a reader of their own.
fn meant_for_the_last_question(fired: Fired, duel: &mut Duel) -> bool {
    let answers = [
        Action::Primary,
        Action::Confirm,
        Action::ConfirmTargetBatch,
        Action::AnswerYes,
        Action::AnswerNo,
    ];
    answers.iter().any(|answer| fired.has(*answer)) && !duel.own_press()
}

/// Camera, phase rail, fast-forward and display toggles — everything that
/// changes what the player sees rather than what the game hears.
pub(super) fn look_around(
    fired: Fired,
    duel: &mut Duel,
    settings: &mut crate::settings::ClientSettings,
    prefs: &mut crate::prefs::Prefs,
) {
    if fired.has(Action::FocusNextSeat) {
        visit_next_seat(duel, true);
    }
    if fired.has(Action::FocusPrevSeat) {
        visit_next_seat(duel, false);
    }
    if fired.has(Action::FocusHome) {
        navigate_home(duel);
    }
    // The next chair this seat may play from: its own, then each player it
    // controls (CR 724.5). With nobody controlled it does nothing.
    if fired.has(Action::CyclePerspective) {
        duel.cycle_perspective(true);
    }
    // An administrator's hands are everybody's, and the same key puts them
    // away: the table as a spectator sees it.
    if fired.has(Action::HandDrawer) && !duel.see_as_a_spectator() {
        duel.toggle_hand_drawer();
    }
    // The question's sheet folds to its pill and back; only while a sheet
    // question stands, so the key never folds the next one in advance.
    if fired.has(Action::FoldDecision) && crate::hud::sheet_asked(duel) {
        duel.fold_decision();
    }
    if fired.has(Action::RollPlanarDie) {
        crate::planeworld::roll_key(duel);
    }
    // The rail: move the highlight here, toggle it with the primary key.
    if fired.has(Action::RailUp) {
        prefs.rail_cursor().move_selection(-1);
    }
    if fired.has(Action::RailDown) {
        prefs.rail_cursor().move_selection(1);
    }
    if duel.view.is_some() {
        if fired.has(Action::NextPhase) {
            crate::hud::next_phase(duel);
        }
        if fired.has(Action::NextTurn) {
            duel.skip_turn();
        }
    }
    // The shelf's switches have no key until the player binds one.
    if fired.has(Action::KeepRevealReady) {
        duel.toggle_reveal_switch();
    }
    for rule in baylee_client_core::prefs::AutoRule::ALL {
        if rule.action().is_some_and(|action| fired.has(action)) {
            rule.toggle(&mut prefs.edit().auto);
        }
    }
    if fired.has(Action::ToggleTextView) {
        // The modifier key shows the card face while held; this is the latch,
        // for players who read text rather than art. A preference, not a mode,
        // so it is remembered.
        settings.prefer_text_view = !settings.prefer_text_view;
        settings.save();
    }
    if fired.has(Action::ToggleBrowser) {
        // A latch rather than a held key, for the same reason a tap on a pile
        // opens one: reading a graveyard is not a glance, and a held key is
        // not a gesture a phone has. The tab it was last left on is kept, so
        // a player checking their own yard twice does not re-pick it.
        duel.toggle_the_sheet();
    }
    if fired.has(Action::ToggleLog) {
        // A latch for the browser's reason: a log is read, not glanced at.
        duel.log_open = !duel.log_open;
        if duel.log_open {
            duel.game_menu = false;
        }
        duel.chat_door = Some(crate::ChatDoor::Log);
    }
    if fired.has(Action::ToggleTowerItems) {
        crate::hud::tower::click(duel, crate::hud::MenuAction::ToggleTowerItems);
    }
    // Here rather than beside the other answers, because a hold is the one
    // thing a seat says while it is *not* being asked: the engine takes a
    // `SetPriorityHold` from any seated player at any time, which is what
    // makes cancelling one possible at all. Both keys cancel a running hold
    // and only set one when none is; `Duel::hold_action` owns that rule.
    if (fired.has(Action::HoldForStack) || fired.has(Action::HoldForTurn))
        && let Some(action) = duel.hold_action(fired.has(Action::HoldForTurn))
    {
        duel.submit(action);
    }
}

/// Typing a number rather than stepping to it.
///
/// Stepping from 0 to 9 is nine presses, and X is routinely somebody's whole
/// hand of lands. So a digit types: it appends to what stands, and falls back
/// to the digit alone when appending would leave the offered range — which is
/// what a player means by typing `7` when the value already reads `12` and the
/// maximum is 9. Backspace takes a digit off, and the interaction clamps
/// whatever comes out, so nothing typed here is expressible outside the range
/// the engine offered.
///
/// The doc block was above `browser_softkeys` for as long as it existed —
/// spliced onto the next item's own, so `cargo doc` printed it over the soft
/// keyboard's. Same family as the `still_gliding` splice: the anchor is the
/// closing brace before a block, never the `///` after it.
fn number_keys(typed: &mut MessageReader<KeyboardInput>, duel: &mut Duel) -> bool {
    if !duel
        .interaction
        .as_ref()
        .is_some_and(Interaction::edits_number)
    {
        return false;
    }
    let mut touched = false;
    for event in typed.read() {
        if !event.state.is_pressed() {
            continue;
        }
        let Some(i) = duel.building() else {
            continue;
        };
        match &event.logical_key {
            Key::Character(s) => {
                for digit in s.chars().filter_map(|c| c.to_digit(10)) {
                    i.append_digit(digit);
                    touched = true;
                }
            }
            Key::Backspace => {
                let shorter = i.number() / 10;
                i.set_number(shorter);
                touched = true;
            }
            _ => {}
        }
    }
    touched
}

/// Explicit resolving dialogs own cursor navigation; numeric editors own digits.
pub(super) fn damage_keys(fired: Fired, duel: &mut Duel) -> bool {
    let Some(i) = duel.building().filter(|i| {
        matches!(
            i.decision_id(),
            Some(
                baylee_client_core::interaction::DecisionId::Damage(_)
                    | baylee_client_core::interaction::DecisionId::Source(_)
                    | baylee_client_core::interaction::DecisionId::Mana(_)
                    | baylee_client_core::interaction::DecisionId::Text { .. }
            )
        )
    }) else {
        return false;
    };
    let count = match i.prompt() {
        Prompt::TextReplacement { .. } => 10,
        Prompt::ChooseManaAbility { options, .. } => options.len(),
        Prompt::ChooseDamageSource { options } => options.len(),
        Prompt::ChooseDamageEffect { options, .. } => options.len(),
        Prompt::AllocatePrevention { damage, .. } => damage.len(),
        _ => 0,
    };
    let step = i32::from(fired.has(Action::CursorDown)) - i32::from(fired.has(Action::CursorUp));
    if step == 0 || count == 0 {
        return false;
    }
    let at = i.chosen_index().unwrap_or(0);
    let next = if step > 0 {
        (at + 1) % count
    } else {
        at.checked_sub(1).unwrap_or(count - 1)
    };
    i.choose_index(next);
    duel.target_page = next / crate::choices::DAMAGE_PAGE_SIZE;
    true
}

/// A question whose answers are a row of buttons, from the keyboard: a pile
/// (Fact or Fiction's, a Raging River label), a colour, a player, a card type
/// or a kind of counter. The cursor keys and the arrows walk them, and the
/// confirm key and Enter light the first when none is lit and send the lit one
/// when one is.
///
/// Played live, neither key did anything here: the buttons answered a click
/// only, Space said why it was holding back, and Enter reached the card under
/// the pointer. Lighting before sending, rather than sending the first one,
/// because the question arrives in the middle of a run of priority passes on
/// the same key — the reason the card dialog's confirm key shows instead of
/// sends (`zone_keys`).
pub(super) fn row_keys(fired: Fired, duel: &mut Duel) -> bool {
    // A question laid aside is read again before it is answered.
    if duel.browser.is_typing() || duel.decision_fold.is_folded(duel.decision_seq()) {
        return false;
    }
    let Some(i) = duel.building().filter(|i| i.is_mine()) else {
        return false;
    };
    let count = match i.prompt() {
        Prompt::ChoosePile { piles, .. } => piles.len(),
        Prompt::ChooseColor { options } => options.len(),
        Prompt::ChoosePlayer { options } => options.len(),
        Prompt::ChooseCardType { options } => options.len(),
        Prompt::ChooseCounterKind { choices } => choices.len(),
        _ => 0,
    };
    if count == 0 {
        return false;
    }
    let forward = fired.has(Action::CursorDown)
        || fired.has(Action::CursorRight)
        || fired.has(Action::NumberUp);
    let back = fired.has(Action::CursorUp)
        || fired.has(Action::CursorLeft)
        || fired.has(Action::NumberDown);
    if forward != back {
        let next = match i.chosen_index() {
            None => 0,
            Some(at) if forward => (at + 1) % count,
            Some(at) => at.checked_sub(1).unwrap_or(count - 1),
        };
        i.choose_index(next);
        return true;
    }
    if !(fired.has(Action::Confirm) || fired.has(Action::Primary)) {
        return false;
    }
    if i.chosen_index().is_none() {
        i.choose_index(0);
        return true;
    }
    if let Some(action) = i.confirm() {
        duel.submit(action);
    }
    true
}

/// The same localized, sorted creature-type rows the renderer shows: the
/// deck's quick list first, then the full list, as the arrows walk them.
fn visible_types(duel: &Duel, lang: baylee_client_core::Lang) -> Vec<crate::choices::ChoiceOption> {
    if let Some(Prompt::ChooseSubtype { options }) =
        duel.interaction.as_ref().map(Interaction::prompt)
    {
        let deck = crate::choices::own_cards(duel);
        let (mut quick, full) = crate::choices::type_lists(
            &options,
            &duel.subtype_filter,
            duel.subtype_group,
            lang,
            &deck,
        );
        quick.extend(full);
        return quick;
    }
    duel.interaction
        .as_ref()
        .map(Interaction::prompt)
        .and_then(|p| {
            // Filtering must use the renderer's language too: a German
            // prefix must select the same rows with keyboard and pointer.
            crate::choices::options(
                &p,
                lang,
                duel.told_statics(),
                duel.chooser_search(),
                crate::choices::FaceNames::default(),
            )
        })
        .unwrap_or_default()
}

/// The keystroke that opened the panel is not a keystroke for the box.
/// `G` opens the sheet on a frame where nothing here reads the message
/// queue, so the character is still standing in it when the box takes the
/// keyboard a moment later — and `zone_keys` would type it the first
/// time it looks. Advancing this reader past whatever is pending on the
/// frame the box *gains* the keyboard is the whole guard, and it is the
/// right shape for the click path too: a key pressed before the box was
/// clicked belongs to the table it was pressed over.
///
/// A bool rather than `typing_epoch`, which counts re-seedings of the
/// platform's own field as well as focus and would drop a character every
/// time `Esc` emptied the box.
fn keep_the_opening_key_out_of_the_box(
    duel: &Duel,
    typed: &mut MessageReader<KeyboardInput>,
    had_keyboard: &mut bool,
) {
    let typing = duel.browser.is_typing();
    if typing && !*had_keyboard {
        typed.clear();
    }
    *had_keyboard = typing;
}

/// Typing into the creature-type filter, and walking what it leaves.
///
/// While the box is up the keymap is swallowed whole, because letters *are*
/// chords: `W` walks the cursor and `E` activates a card, and a player
/// spelling "Elemental" would otherwise play half their turn. Only the keys
/// that mean something to a list survive — the cursor walks the rows, Confirm
/// takes the highlighted one, Cancel empties the box.
///
/// Returns whether it consumed the frame.
fn subtype_keys(
    codes: &ButtonInput<KeyCode>,
    fired: Fired,
    typed: &mut MessageReader<KeyboardInput>,
    duel: &mut Duel,
    lang: baylee_client_core::Lang,
) -> bool {
    if !duel.writes_into_a_chooser() {
        return false;
    }
    let naming = duel.naming_a_card();
    // A key that writes is the box's, whatever else it is bound to.
    let mut wrote = false;
    let in_a_row = naming && duel.naming.search.typing_in_panel();
    let before = duel.chooser_search().text.to_string();
    let chords = crate::filterui::Chords::read(codes);
    for event in typed.read() {
        if !event.state.is_pressed() {
            continue;
        }
        wrote |= matches!(event.logical_key, Key::Character(_) | Key::Space);
        if naming {
            // The search every card list has. Enter in the box stays the
            // chooser's own, which takes the highlighted row; in a row of
            // the builder it hands the caret back.
            if let Some(gesture) = crate::filterui::gesture(event, chords)
                .filter(|gesture| duel.naming.search.typing_in_panel() || *gesture != Gesture::Done)
            {
                duel.naming.search.gesture(gesture);
            }
            continue;
        }
        match &event.logical_key {
            Key::Character(s) => duel
                .subtype_filter
                .extend(s.chars().filter(|c| !c.is_control())),
            // A space is a character here (two-word types), and `Enter`
            // takes the highlighted chip (TABLE-KEYBOARD §2), which is
            // what the button beside the question wears
            // (`ledge::keys_beside_a_box`).
            Key::Space => duel.subtype_filter.push(' '),
            Key::Backspace => {
                duel.subtype_filter.pop();
            }
            _ => {}
        }
    }
    let rows = visible_types(duel, lang);
    if duel.chooser_search().text != before {
        // The highlight follows the list. A row that has just been filtered
        // away must not stay picked, or Confirm answers a type the player can
        // no longer see.
        if let Some(first) = rows.first().map(|row| row.index)
            && let Some(i) = duel.building()
        {
            crate::choices::pick(i, first);
        }
        return true;
    }
    // So is one that a row of the builder had: what it wrote, and the key that
    // gave the caret back.
    if in_a_row && (wrote || !duel.naming.search.typing_in_panel()) {
        return true;
    }
    if fired.has(Action::Cancel) {
        // A builder row gives the caret back and the builder stays. Then the
        // typed filter; with nothing typed, `Esc` goes on down the question's
        // ladder (a cast's question is taken back there).
        if duel.naming.search.typing_in_panel() {
            duel.naming.search.gesture(Gesture::Done);
            return true;
        }
        if duel.chooser_search().text.is_empty() {
            return false;
        }
        duel.subtype_filter.clear();
        duel.naming.search.field.clear();
        return true;
    }
    // Left and right are the caret's in a box that has one.
    let along = if naming {
        0
    } else {
        i32::from(fired.has(Action::CursorRight)) - i32::from(fired.has(Action::CursorLeft))
    };
    let step =
        i32::from(fired.has(Action::CursorDown)) - i32::from(fired.has(Action::CursorUp)) + along;
    let picked = duel.interaction.as_ref().and_then(crate::choices::picked);
    if step != 0 && !rows.is_empty() {
        let at = picked
            .and_then(|p| rows.iter().position(|row| row.index == p))
            .and_then(|p| i32::try_from(p).ok())
            .unwrap_or(0);
        let len = i32::try_from(rows.len()).unwrap_or(1);
        let next = usize::try_from((at + step).rem_euclid(len)).unwrap_or(0);
        if let Some(row) = rows.get(next)
            && let Some(i) = duel.building()
        {
            crate::choices::pick(i, row.index);
        }
        return true;
    }
    if !wrote
        && (fired.has(Action::Primary) || fired.has(Action::Confirm))
        // Only a row that is still on screen: the filter may have moved on
        // since the highlight was set.
        && picked.is_some_and(|p| rows.iter().any(|row| row.index == p))
        && let Some(action) = duel.interaction.as_ref().and_then(Interaction::confirm)
    {
        duel.submit(action);
    }
    true
}

/// Takes back what is armed, and the chosen way with it.
///
/// The two are one decision: [`take_cast_row`] answers this client's question
/// and arms the run in the same press, so an `Esc` that left the answer
/// behind would take back the taps and keep the choice. It is not merely
/// untidy — the answer is spent by the *engine's* `ChooseCastMode`, and that
/// question is still reachable by another route (the free alternative the
/// engine offers with an empty pool needs no run at all), so a forgotten one
/// would be applied to a cast the player made some other way.
pub fn disarm(duel: &mut Duel) {
    let Some(armed) = duel.armed.take() else {
        return;
    };
    duel.forget_draft();
    if duel
        .cast_answer
        .is_some_and(|(card, _)| card == armed.object)
    {
        duel.cast_answer = None;
    }
}

/// An armed deed: the confirm keys send it, cancel disarms. Returns whether
/// it consumed the frame.
///
/// Cancel is listed first in `docs/keyboard-map.md`'s Escape order for a
/// reason — an armed deed is the cheapest thing in the client to undo,
/// because it is the only one with nothing on the wire yet.
pub fn armed_keys(fired: Fired, duel: &mut Duel) -> bool {
    let Some(armed) = duel.armed.as_ref().map(|a| a.object) else {
        return false;
    };
    if fired.has(Action::Cancel) {
        // A corrected draft is put back first: the suggestion is the
        // cheapest thing to restore, and the deed stays armed for it.
        if !(duel.drafting() && duel.unstage_all()) {
            disarm(duel);
        }
        return true;
    }
    // Colour or 2 life, symbol by symbol, as a click on the pay row's own
    // switches (`Duel::step_life`).
    if fired.has(Action::PayLife) && duel.step_life() {
        return true;
    }
    // The card cursor on a mana source of the draft corrects the draft, as
    // a click on it does; on anything else the key says Pay. Only the
    // keyboard's cursor, which names a card and no place (`hovered_at` is
    // `None`): the pointer resting on the land it just clicked is no
    // request to click it again, and Enter after a correction by mouse pays
    // (live QA, 09.12.2026).
    if (fired.has(Action::Primary) || fired.has(Action::ActivateCard))
        && duel.hovered_at.is_none()
        && let Some(object) = duel.hovered.filter(|o| *o != armed)
        && edit_draft_on_click(duel, object)
    {
        return true;
    }
    if fired.has(Action::Primary) || fired.has(Action::Confirm) || fired.has(Action::ActivateCard) {
        fire_armed(duel);
        return true;
    }
    false
}

/// The open ability sheet: the cursor keys walk it, the primary key or
/// confirm takes the row, cancel puts the sheet away. Returns whether it
/// consumed the frame.
///
/// The list is rebuilt from `LegalActions` here rather than trusted from the
/// frame it was drawn on — the same rule the pointer path follows, and for
/// the same reason: the engine may have withdrawn the ability since.
///
/// The cursor is two-dimensional here and on no other sheet, because this one
/// has two directions in it: a centred **row** of mana pips above a column of
/// written rows. Up and down walk everything there is, as they always have;
/// left and right are the pip strip and jump to it from wherever the cursor
/// stands. [`abilitysheet::step_down`] and [`abilitysheet::step_along`] are
/// the arithmetic and carry the reasons.
///
/// The digits are not here. They are read as *characters* by
/// [`sheet_digits`], the way the subtype filter and a number entry are,
/// because a digit is bound to no [`Action`] and nine new ones would be nine
/// rows in every player's keymap for a key whose whole meaning is the number
/// printed on it.
pub fn ability_menu_keys(fired: Fired, duel: &mut Duel) -> bool {
    let Some(object) = duel.ability_menu else {
        return false;
    };
    let Some(options) = abilities_of(duel, object).filter(|o| !o.is_empty()) else {
        // Nothing left to choose: the sheet is stale, and holding it open
        // would keep the keyboard hostage.
        duel.ability_menu = None;
        return false;
    };
    let split = crate::abilities::Split::of(&options);
    // The list can shrink under a page that was valid when it was turned to.
    duel.ability_page = abilitysheet::clamp(split.numbered().1, duel.ability_page);
    if fired.has(Action::Cancel) {
        // One step back, not all the way out. A sub-bubble was opened by a
        // press on a row of a sheet that is still the answer to the click,
        // and there is no undo in this client anywhere else either — `Esc`
        // takes back the last thing a player said, which here is "that tap".
        if duel.asking_tap().is_some() {
            duel.ability_tap = None;
            duel.ability_pick = 0;
            duel.ability_page = 0;
        } else {
            duel.ability_menu = None;
        }
        return true;
    }
    let down = i32::from(fired.has(Action::CursorDown)) - i32::from(fired.has(Action::CursorUp));
    let along =
        i32::from(fired.has(Action::CursorRight)) - i32::from(fired.has(Action::CursorLeft));
    if down != 0 || along != 0 {
        // A frame carrying both is answered by the strip, because that is the
        // gesture that names a destination rather than a direction.
        duel.ability_pick = if along == 0 {
            abilitysheet::step_down(options.len(), duel.ability_pick, down)
        } else {
            abilitysheet::step_along(options.len(), split.pips, duel.ability_pick, along)
        };
        // The cursor walks the whole list and the sheet shows nine rows of
        // it, so walking off the end of a page turns it. Deriving the page
        // from the cursor rather than moving them separately is what stops
        // the highlight from being on a row that is not drawn — and the pips
        // are drawn on every page, so a cursor on one leaves the page where
        // it was rather than sending it back to the first.
        duel.ability_page = if duel.ability_pick < split.pips && split.rows > 0 {
            duel.ability_page
        } else {
            split.page_of(duel.ability_pick)
        };
        return true;
    }
    if fired.has(Action::Primary) || fired.has(Action::Confirm) || fired.has(Action::ActivateCard) {
        if let Some(option) = options.get(duel.ability_pick).cloned()
            && arm_ability(duel, object, &option)
        {
            duel.ability_menu = None;
        }
        return true;
    }
    false
}
