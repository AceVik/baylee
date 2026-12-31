//! The keys of the open zone dialog, all in one place.
//!
//! [`keyboard`] hands a frame here before the table reads any of it, so no key
//! means one thing in the dialog and another behind it: a key that passes at
//! the table must not send an answer here by a slip. They are fixed and no
//! actions of the key map, for a letter is always the search box's
//! (`docs/keyboard-map/zones.md` §"The zone dialog").
//!
//! In front of a question every key is the dialog's. A look round the piles
//! holds nothing up: once the search box has let the keyboard go, the keys are
//! the table's again.

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;
use crate::filterui::{Chords, gesture};
use crate::hud::tray::{TrayOrder, answers_now, stand};
use baylee_client_core::assistant::MAX_PROMPT_CHARS;
use baylee_client_core::browser::frame::Dock;
use baylee_client_core::browser::spot::Spot;
use baylee_client_core::browser::{Browser, SortKey};
use baylee_client_core::cardsearch::Gesture;

/// How many rows a page is.
const PAGE: isize = 7;

/// What a key is for in the dialog.
#[derive(Clone, PartialEq, Debug)]
enum For {
    /// This many lines down the list, and this many cards along one.
    Walk(isize, isize),
    /// The first card, or the last.
    End(bool),
    /// The next pile, or the one before.
    Pile { back: bool },
    /// The box, the list, the answers, and round again.
    Band { back: bool },
    /// Acts on what the keyboard stands on.
    Press,
    /// Sends the answer.
    Send,
    /// Shows the card large, and away again.
    Show,
    /// Takes the last change back.
    Undo,
    /// Turns the order round.
    Turn,
    /// The order the cards lie in.
    AsTheyLie,
    /// The statistics, and away again.
    Figures,
    /// Name the focused card, or take it out again.
    Compare,
    /// Return to the list for one more.
    More,
    /// The cards the question does not take, and folds them again.
    Others,
    /// The assistant, and away again.
    Helper,
    /// Large, and back.
    Grow,
    /// Against that edge, and off it again.
    Dock(Dock),
    /// The search box.
    Write(Gesture),
}

/// Where the keyboard is as a key goes down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct At {
    /// The dialog has a search box.
    pub(super) boxed: bool,
    /// It has the keyboard.
    typing: bool,
    /// Nothing is written in it.
    empty: bool,
}

impl At {
    pub(super) fn of(duel: &Duel) -> Self {
        let asked = duel.interaction.as_ref();
        let short = duel
            .view
            .as_ref()
            .is_some_and(|view| duel.browser.compact_targets(view, asked));
        let ordering =
            duel.browser.answers_here(asked) && asked.is_some_and(Interaction::is_ordering);
        Self {
            boxed: !short && !ordering,
            typing: duel.browser.types_in_the_box(),
            empty: duel.browser.filter().is_empty(),
        }
    }
}

/// What `event` is for; `None` for a key that means nothing here.
fn meant(event: &KeyboardInput, chords: Chords, at: At) -> Option<For> {
    let (shift, command) = (chords.shift, chords.command);
    let written = at.typing && !at.empty;
    Some(match &event.logical_key {
        // Words are selected with these, so with any in the box they stay its.
        Key::ArrowLeft if command && shift && !written => For::Dock(Dock::Left),
        Key::ArrowRight if command && shift && !written => For::Dock(Dock::Right),
        Key::ArrowDown if command && shift => For::Dock(Dock::Bottom),
        Key::ArrowUp if command => For::Grow,
        Key::ArrowUp => For::Walk(-1, 0),
        Key::ArrowDown => For::Walk(1, 0),
        Key::ArrowLeft if !at.typing => For::Walk(0, -1),
        Key::ArrowRight if !at.typing => For::Walk(0, 1),
        Key::PageUp if command => For::Pile { back: true },
        Key::PageDown if command => For::Pile { back: false },
        Key::PageUp => For::Walk(-PAGE, 0),
        Key::PageDown => For::Walk(PAGE, 0),
        Key::Home if !at.typing => For::End(false),
        Key::End if !at.typing => For::End(true),
        Key::Tab => For::Band { back: shift },
        Key::Enter if command => For::Send,
        Key::Enter => For::Press,
        Key::Space if !at.typing => For::Show,
        Key::Character(letter) if command => match letter.to_lowercase().as_str() {
            // The box keeps it while it has the keyboard.
            "z" if !at.typing => For::Undo,
            "r" => For::Turn,
            "0" => For::AsTheyLie,
            "i" => For::Figures,
            "d" if at.boxed => For::Compare,
            "e" => For::Others,
            "j" => For::Helper,
            _ => For::Write(gesture(event, chords)?),
        },
        _ if at.boxed => For::Write(gesture(event, chords)?),
        _ => return None,
    })
}

/// What the dialog's keys act on beside the duel.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Around<'w, 's> {
    order: Option<Res<'w, TrayOrder>>,
    glide: Option<ResMut<'w, TrayGlide>>,
    windows: Query<'w, 's, &'static Window>,
    ui: Option<Res<'w, UiScale>>,
    help: Option<ResMut<'w, crate::zonehelp::ZoneHelp>>,
    pub(super) clipboard: Option<ResMut<'w, bevy::clipboard::Clipboard>>,
    /// The card that is carried across it.
    drag: Option<ResMut<'w, crate::hud::tray::drag::CardDrag>>,
}

/// The keys of the open dialog. Whether they are taken: then nothing behind
/// it reads the frame.
///
/// `Esc` is only half here. It takes the keyboard out of the search box; what
/// comes after, the preview, a card taken up and then the dialog itself, is
/// the one ladder every panel stands on ([`answer_the_question`]).
pub(super) fn zone_keys(
    fired: Fired,
    pad: Option<&crate::pad::PadAsks>,
    codes: &ButtonInput<KeyCode>,
    typed: &mut MessageReader<KeyboardInput>,
    duel: &mut Duel,
    settings: &mut ClientSettings,
    around: &mut Around,
) -> bool {
    if !duel.browser.is_open() || crate::triggersheet::stands(duel) {
        return false;
    }
    // While a card is carried the keys are its own: `Esc` puts it back, and
    // the rest wait until it lies somewhere.
    if let Some(drag) = around.drag.as_mut().filter(|drag| drag.carries()) {
        typed.clear();
        if fired.has(Action::Cancel) {
            drag.give_up();
        }
        return true;
    }
    let answering = duel.browser.answers_here(duel.interaction.as_ref());
    let in_a_row = |browser: &Browser| browser.builder().is_some_and(|it| it.typing().is_some());
    let was_typing = duel.browser.is_typing();
    if !answering
        && !was_typing
        && duel.browser.spot().is_none()
        && !in_a_row(&duel.browser)
        && !duel.browser.gathers()
        && !duel.browser.compares()
    {
        return false;
    }
    let events: Vec<KeyboardInput> = typed
        .read()
        .filter(|event| event.state.is_pressed())
        .cloned()
        .collect();
    let chords = Chords::read(codes);
    // A row of the builder and the box are editors of one string, and one of
    // them has the caret.
    if in_a_row(&duel.browser) {
        if fired.has(Action::Cancel) {
            duel.browser.in_builder(FilterPanel::stop_typing);
            return true;
        }
        for event in &events {
            if let Some(gesture) = gesture(event, chords) {
                duel.browser.gesture(gesture);
            }
        }
        return true;
    }
    if duel.browser.writes_to_helper() {
        write_to_the_helper(fired, &events, codes, duel, around);
        return true;
    }
    let letters = |event: &KeyboardInput| matches!(event.logical_key, Key::Character(_));
    if fired.has(Action::Cancel) && !(was_typing && events.iter().any(letters)) {
        duel.browser.stop_typing();
        // What stands beside the list goes after the card shown large and
        // the card taken up, and before the dialog itself.
        let held = duel.interaction.as_ref().and_then(|it| it.arrangement());
        let inner = duel.hovered.is_some() || held.is_some_and(|it| it.held().is_some());
        if !was_typing && duel.browser.end_compare() {
            return true;
        }
        if !was_typing && !inner && duel.browser.has_aside() {
            duel.browser.close_aside();
            return true;
        }
        return was_typing;
    }
    // The system's own keyboard writes into a field of its own, and has told
    // the box already (`browser_softkeys`).
    if was_typing && crate::softkeys::SoftKeyboard::owns_typing() {
        return true;
    }
    if events.is_empty() {
        // Without one either, the key was a letter for the box on the frame
        // that opened it, and is nobody's.
        return match pad.filter(|pad| !pad.table.is_empty()) {
            Some(pad) => answering && pad_asks(pad, duel) || was_typing,
            None => true,
        };
    }
    for event in &events {
        let more = duel.browser.compares()
            && !was_typing
            && matches!(&event.logical_key, Key::Character(letter) if letter == "+");
        let Some(what) = (if more {
            Some(For::More)
        } else {
            meant(event, chords, At::of(duel))
        }) else {
            continue;
        };
        let goes_on = matches!(what, For::Walk(..) | For::Write(_));
        if !event.repeat || goes_on {
            act(what, duel, settings, around);
        }
    }
    true
}

/// The keys of what is written to the assistant: a line of text, `Enter`
/// sends it, `Esc` takes the caret out, and the chord that opened it shuts it.
fn write_to_the_helper(
    fired: Fired,
    events: &[KeyboardInput],
    codes: &ButtonInput<KeyCode>,
    duel: &mut Duel,
    around: &mut Around,
) {
    if fired.has(Action::Cancel) {
        duel.browser.stop_typing();
        return;
    }
    for event in events {
        match &event.logical_key {
            Key::Character(letter)
                if Chords::read(codes).command && letter.eq_ignore_ascii_case("j") =>
            {
                if !event.repeat {
                    duel.browser.close_helper();
                }
                return;
            }
            Key::Enter => duel.browser.send_to_helper(),
            Key::Tab => duel.browser.stop_typing(),
            _ => {
                let Some(help) = around.help.as_deref_mut() else {
                    return;
                };
                let clipboard = around.clipboard.as_deref_mut();
                duel.browser.edit_helper(|text| {
                    help.edits
                        .key(text, event, codes, clipboard, MAX_PROMPT_CHARS);
                });
            }
        }
    }
}

/// A controller goes from control to control and presses them as a pointer
/// does (`crate::pad::reach`). What it asks for beside that and is the
/// dialog's; the cards behind it are nobody's while it asks.
fn pad_asks(pad: &crate::pad::PadAsks, duel: &mut Duel) -> bool {
    let fired = Fired::of_actions(&pad.table);
    if fired.has(Action::Primary) {
        send(duel);
        return true;
    }
    if fired.has(Action::UndoDraft) {
        undo(duel);
        return true;
    }
    arrange_keys(fired, duel)
        || [
            Action::CursorUp,
            Action::CursorDown,
            Action::CursorLeft,
            Action::CursorRight,
            Action::ActivateCard,
            Action::ActivateGroup,
        ]
        .into_iter()
        .any(|walks| fired.has(walks))
}

/// A controller's ring stands on a card as long as it is at the table, so the
/// card it shows is no step on the way back: with a question put aside, Back
/// goes to the question.
pub(super) fn ring_is_no_preview(pad: Option<&crate::pad::PadAsks>, duel: &mut Duel) {
    if duel.question_is_aside()
        && pad.is_some_and(|pad| Fired::of_actions(&pad.table).has(Action::Cancel))
    {
        duel.hovered = None;
        duel.hovered_at = None;
    }
}

fn act(what: For, duel: &mut Duel, settings: &mut ClientSettings, around: &mut Around) {
    let none = TrayOrder::default();
    let order = around.order.as_deref().unwrap_or(&none);
    match what {
        For::Walk(lines, along) => {
            if !carry(duel, lines, along) {
                let step = step_in(order, duel.browser.spot(), lines, along);
                walk(duel, &order.cards, step);
            }
        }
        For::End(last) => {
            let far = order.cards.len().cast_signed();
            walk(duel, &order.cards, if last { far } else { -far });
        }
        For::Pile { back } => {
            if let Some(view) = duel.view.as_ref() {
                duel.browser.next_pile(view, back);
            }
        }
        For::Band { back } => {
            let asked = duel.none_is_asked();
            let foot = duel
                .interaction
                .as_ref()
                .filter(|asked| duel.browser.answers_here(Some(asked)))
                .map_or_default(|it| answers_now(it, asked));
            let boxed = At::of(duel).boxed;
            duel.browser.next_band(&order.cards, foot, boxed, back);
        }
        For::Press => match duel.browser.spot() {
            // The compact offer can already have an aim before the first
            // list is drawn. Once drawn, a filtered-out row is no target.
            Some(Spot::Row(card)) if around.order.is_none() || order.cards.contains(&card) => {
                take(duel, card);
            }
            Some(Spot::Row(_)) | None => walk(duel, &order.cards, 0),
            // Asked back, the way back stands where "none" stood, and "none"
            // where the answer is sent.
            Some(Spot::Decline) if duel.none_is_asked() => duel.takes_none_back(),
            Some(Spot::Decline) => decline(duel),
            Some(Spot::Send) => send(duel),
        },
        For::Send => send(duel),
        For::Show => {
            if let Some(Spot::Row(card)) = duel.browser.spot() {
                duel.hovered = (duel.hovered != Some(card)).then_some(card);
                duel.hovered_at = None;
            }
        }
        For::Undo => undo(duel),
        For::Turn => {
            duel.browser.reverse();
            stand::keep_the_order(&duel.browser, settings);
        }
        For::AsTheyLie => {
            duel.browser.sort_as(SortKey::Place, false);
            stand::keep_the_order(&duel.browser, settings);
        }
        For::Figures => duel.browser.toggle_figures(),
        For::Compare => compare(duel, order),
        For::More => duel.browser.compare_further(),
        For::Others => duel.browser.show_others(),
        For::Helper => {
            let help = around.help.as_deref();
            let boxed = At::of(duel).boxed;
            let door = help.and_then(|help| crate::zonehelp::door(&help.offered, boxed));
            if let Some(door) = duel.browser.helper().or(door) {
                duel.browser.toggle_helper(door);
            }
        }
        For::Grow => {
            let band = crate::hud::band_of(&around.windows, around.ui.as_deref());
            grow_or_restore(duel, settings, around.glide.as_deref_mut(), band);
        }
        For::Dock(edge) => {
            let band = crate::hud::band_of(&around.windows, around.ui.as_deref());
            put_against(edge, duel, settings, around.glide.as_deref_mut(), band);
        }
        For::Write(gesture) => {
            duel.browser.start_typing();
            duel.browser.gesture(gesture);
        }
    }
}

fn compare(duel: &mut Duel, order: &TrayOrder) {
    let Some(view) = duel.view.as_ref() else {
        return;
    };
    if !duel.browser.offers_compare(
        view,
        duel.interaction.as_ref(),
        order.listed.iter().copied(),
    ) {
        return;
    }
    if let Some(Spot::Row(card)) = duel.browser.spot()
        && order.cards.contains(&card)
    {
        if duel.browser.compares() {
            duel.browser.remove_compared(card);
        } else {
            if !duel.browser.gathers() {
                duel.browser.toggle_compare();
            }
            gather(duel, card);
        }
    } else {
        duel.browser.toggle_compare();
    }
}

/// Walk down the left pile, then the right. Across the divide aim for
/// the same row, stopping at the last card of a shorter pile.
fn step_in(order: &TrayOrder, spot: Option<Spot>, lines: isize, along: isize) -> isize {
    let stride = order.across.max(1);
    if along != 0
        && let Some(right) = order.right
        && let Some(Spot::Row(card)) = spot
        && let Some(at) = order.cards.iter().position(|id| *id == card)
    {
        if at < right && along > 0 && (at + 1 == right || (at + 1).is_multiple_of(stride)) {
            let to = (right + at / stride * stride).min(order.cards.len() - 1);
            return to.cast_signed() - at.cast_signed();
        }
        if at >= right && right > 0 && along < 0 && (at - right).is_multiple_of(stride) {
            let to = (at - right + stride - 1).min(right - 1);
            return to.cast_signed() - at.cast_signed();
        }
    }
    lines * stride.cast_signed() + along
}

/// Moves the card of an arrangement that is taken up. Whether one is.
pub(super) fn carry(duel: &mut Duel, lines: isize, along: isize) -> bool {
    let Some(asked) = duel.building() else {
        return false;
    };
    if asked.arrangement().and_then(Arrangement::held).is_none() {
        return false;
    }
    // Past either end of its pile it goes on into the next one, which stands
    // beside it.
    match (lines.signum(), along.signum()) {
        (0, -1) => asked.nudge(Nudge::Earlier) || asked.nudge(Nudge::PrevRow),
        (0, _) => asked.nudge(Nudge::Later) || asked.nudge(Nudge::NextRow),
        (-1, _) => asked.nudge(Nudge::PrevRow),
        _ => asked.nudge(Nudge::NextRow),
    };
    true
}

/// Walks the list; a card shown large gives way to the one walked to.
fn walk(duel: &mut Duel, order: &[ObjectId], step: isize) {
    let was = duel.browser.spot();
    let Some(card) = duel.browser.walk(order, step) else {
        return;
    };
    if matches!(was, Some(Spot::Row(was)) if duel.hovered == Some(was)) {
        duel.hovered = Some(card);
        duel.hovered_at = None;
    }
}

/// The same press from a key, a finger, the pointer or a controller. Even a
/// face that just went away consumes the press while gathering.
pub(super) fn gather(duel: &mut Duel, card: ObjectId) -> bool {
    if !duel.browser.gathers() {
        return false;
    }
    // The row may be gone before the pointer leaves it. Its old preview
    // would cover the very cards the player has just put side by side.
    duel.hovered = None;
    duel.hovered_at = None;
    if let Some(view) = &duel.view {
        duel.browser.compare_card(view, card);
    }
    true
}

/// `Enter` on a card: it is taken, or let go of again. Where one card is the
/// whole answer, a second press on it sends it.
fn take(duel: &mut Duel, card: ObjectId) {
    if gather(duel, card) {
        return;
    }
    // A card somebody is only shown is read and never played.
    if duel.hidden_card(card).is_some() {
        return;
    }
    if one_card_answers(duel) && super::activation::line_is_taken(duel, card) {
        send(duel);
    } else if duel.own_press() {
        activate_row(duel, card);
    }
}

/// Whether the dialog asks for one card and no more.
pub(super) fn one_card_answers(duel: &Duel) -> bool {
    duel.interaction.as_ref().is_some_and(|asked| {
        duel.browser.answers_here(Some(asked))
            && !asked.is_ordering()
            && asked.bounds().is_some_and(|(_, most)| most == 1)
    })
}

fn send(duel: &mut Duel) {
    if duel.none_is_asked() {
        decline(duel);
        return;
    }
    if !duel.own_press() {
        return;
    }
    match committed_answer(duel) {
        Some(action) => {
            duel.submit(action);
        }
        None => say_why_held_back(duel),
    }
}

fn decline(duel: &mut Duel) {
    if duel.own_press() && !duel.decline_target() {
        take_none(duel);
    }
}

fn undo(duel: &mut Duel) {
    if let Some(asked) = duel.building() {
        asked.undo_last_edit();
    }
}

/// Against `edge`, or off it where it stands there already.
fn put_against(
    edge: Dock,
    duel: &mut Duel,
    settings: &mut ClientSettings,
    glide: Option<&mut TrayGlide>,
    band: (f32, f32),
) {
    if !stand::is_the_players(duel) {
        return;
    }
    let was = stand::docked(duel, settings);
    let free = stand::free(duel, settings, band);
    let place = |dock: Option<Dock>| dock.map_or(free, |d| Placement::docked(d, band, None));
    let next = (was != Some(edge)).then_some(edge);
    stand::put(duel, settings, free, next, band);
    settings.save();
    if let Some(glide) = glide {
        glide.fly(place(was), place(next));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::textbuf::{Dir, Step};
    use bevy::input::ButtonState;

    fn key(key: Key) -> KeyboardInput {
        KeyboardInput {
            key_code: KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Unidentified),
            logical_key: key,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        }
    }

    fn held(codes: &[KeyCode]) -> Chords {
        let mut input = ButtonInput::default();
        for code in codes {
            input.press(*code);
        }
        Chords::read(&input)
    }

    const BOX: At = At {
        boxed: true,
        typing: true,
        empty: false,
    };
    const LIST: At = At {
        boxed: true,
        typing: false,
        empty: false,
    };

    /// The box has every key a text needs, and the ones that lead out of it
    /// are none of those.
    #[test]
    fn a_key_is_the_boxes_or_the_lists() {
        let plain = held(&[]);
        let command = held(&[KeyCode::ControlLeft]);
        let both = held(&[KeyCode::ControlLeft, KeyCode::ShiftLeft]);
        let letter = || Key::Character("z".into());
        for (name, chords, in_the_box, on_a_row) in [
            (Key::ArrowDown, plain, For::Walk(1, 0), For::Walk(1, 0)),
            (Key::ArrowUp, command, For::Grow, For::Grow),
            (
                Key::ArrowLeft,
                plain,
                For::Write(Gesture::Move(Step::Char, Dir::Left, false)),
                For::Walk(0, -1),
            ),
            (
                Key::ArrowLeft,
                both,
                For::Write(Gesture::Move(Step::Word, Dir::Left, true)),
                For::Dock(Dock::Left),
            ),
            (
                Key::Space,
                plain,
                For::Write(Gesture::Insert(" ".into())),
                For::Show,
            ),
            (Key::Enter, plain, For::Press, For::Press),
            (Key::Enter, command, For::Send, For::Send),
            (
                letter(),
                plain,
                For::Write(Gesture::Insert("z".into())),
                For::Write(Gesture::Insert("z".into())),
            ),
        ] {
            assert_eq!(meant(&key(name.clone()), chords, BOX), Some(in_the_box));
            assert_eq!(meant(&key(name), chords, LIST), Some(on_a_row));
        }
        assert_eq!(meant(&key(letter()), command, BOX), None);
        assert_eq!(meant(&key(letter()), command, LIST), Some(For::Undo));
        // An order of cards has no box: a letter is nobody's there.
        let none = At {
            boxed: false,
            ..LIST
        };
        let compare = key(Key::Character("d".into()));
        for chord in [command, held(&[KeyCode::SuperLeft])] {
            assert_eq!(meant(&compare, chord, LIST), Some(For::Compare));
            assert_eq!(meant(&compare, chord, none), None);
        }
        assert_eq!(meant(&key(letter()), plain, none), None);
        assert_eq!(meant(&key(letter()), command, none), Some(For::Undo));
    }
}
