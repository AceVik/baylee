//! The zone browser's keyboard and soft keys.

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;
use baylee_client_core::browser::spot::Spot;
use baylee_client_core::interaction::Pick;

/// Browsing starts in search; a small complete target offer starts on its first row.
///
/// Every application with a search field does this, and §6's reading of the
/// dialog is the same one — *„ein Ort, an dem man arbeitet"*. It was the
/// other way round until the owner paid for it: the box took the keyboard
/// only on a click in it, so a search term typed into a panel that had just
/// been opened was fifteen bound letters fired at the table instead. One of
/// them (`T`) latched the text view on and *persisted* it, which is how every
/// card in a duel came to be drawn as its own rules text; `K`/`B` and `Y`/`N`
/// reach the engine, and there is no undo there.
///
/// `Esc` takes the keyboard out of the box and the sheet goes on standing,
/// which is what lets a graveyard stay open through a turn.
///
/// Three things it will not do. **Not on a platform that owns the typing**,
/// because there `is_typing` is what raises a phone's keyboard
/// ([`browser_softkeys`]) and a tap on a pile would put it over the graveyard
/// the player meant to read. **Not for an ordering**, which draws no
/// filter box at all (`hud::tray`: the row says what to do instead) — a
/// keyboard handed to a field that is not on screen is a keyboard nobody can
/// get back. And **not for a question about cards the sheet only shows**
/// (`Browser::about_the_shown`: a commander drawn and asked home, CR 903.9b;
/// Fact or Fiction's piles), which nothing in the sheet answers: the shelf's
/// `Y` and `N` were typed into the box and the question stood unanswered
/// (live QA 09.12.2026, Llanowar Elves drawn as a commander).
pub fn browser_takes_the_keyboard(mut duel: ResMut<Duel>, mut stood: Local<Option<u64>>) {
    // A second question straight after the first opens the dialog anew.
    let stands = duel.browser.is_open().then_some(duel.question_number);
    let opening = stands.is_some() && *stood != stands;
    *stood = stands;
    if stands.is_none() || duel.browser.gathers() || duel.browser.compares() {
        return;
    }
    if !super::zone_keys::At::of(&duel).boxed {
        if duel.browser.is_typing() {
            duel.browser.stop_typing();
        }
        if opening {
            stand_on_the_first(&mut duel);
        }
        return;
    }
    if !opening || crate::softkeys::SoftKeyboard::owns_typing() {
        return;
    }
    if let (Some(view), Some(interaction)) = (duel.view.as_ref(), duel.interaction.as_ref())
        && baylee_client_core::browser::Browser::about_the_shown(view, interaction)
    {
        return;
    }
    // A handful stands there as cards, all in sight: there is nothing to look
    // for, and the arrows are the shorter way.
    if duel.browser.answering() && crate::hud::tray::stand::is_few(&duel) {
        stand_on_the_first(&mut duel);
        return;
    }
    duel.browser.start_typing();
}

/// The keys start on the first card that is offered, or on the one an order
/// stands on.
fn stand_on_the_first(duel: &mut Duel) {
    if duel.browser.spot().is_none()
        && let Some(Pick::Object(card)) = duel.interaction.as_ref().and_then(Interaction::aim)
    {
        duel.browser.stand_on(Spot::Row(card));
    }
}

/// The platform's own text input, pointed at the browser's filter box.
///
/// Only the browser has one, and it is the only thing that raises a phone's
/// keyboard — a canvas never does. The lobby's form does this for its fields;
/// the table has exactly one field, and without this the pile a player wanted
/// to search was searchable on a desktop and not on the device the tray's
/// scrolling and 44-pixel targets were sized for.
///
/// Focus is an *edge*: `typing_epoch` counts how many times the box has been
/// given the keyboard, because pointing the input at the field on every frame
/// would fight the player for the caret.
pub fn browser_softkeys(
    mut keys: ResMut<crate::softkeys::SoftKeyboard>,
    mut duel: ResMut<Duel>,
    mut epoch: Local<u64>,
    mut had_focus: Local<bool>,
    order: Option<Res<crate::hud::tray::TrayOrder>>,
    finger: Option<Res<crate::shellkit::InputClass>>,
) {
    // A question that wants a name reads keys, on every platform, and so does a
    // row of the builder.
    if duel.writes_into_a_chooser() {
        let kind = baylee_client_core::lobby::FieldKind::Name;
        let search = &duel.naming.search;
        let row = search.panel().and_then(FilterPanel::typing);
        if !duel.naming_a_card() {
            let words = baylee_client_core::textbuf::TextBuffer::new(&duel.subtype_filter);
            keys.serve(crate::softkeys::Place::Chooser, kind, &words);
        } else if let Some(row) = row {
            keys.serve(crate::softkeys::Place::PileRow, kind, row.field());
        } else {
            keys.serve(crate::softkeys::Place::Chooser, kind, &search.field);
        }
    }
    if duel.browser.writes_to_helper() {
        keys.serve(
            crate::softkeys::Place::Helper,
            baylee_client_core::lobby::FieldKind::Message,
            duel.browser.helper_field(),
        );
    }
    if let Some(row) = duel.browser.builder().and_then(FilterPanel::typing) {
        keys.serve(
            crate::softkeys::Place::PileRow,
            baylee_client_core::lobby::FieldKind::Name,
            row.field(),
        );
    }
    if !crate::softkeys::SoftKeyboard::owns_typing() {
        return;
    }
    let mut keys = keys.by(crate::softkeys::Owner::Pile);
    let typing = duel.browser.types_in_the_box();
    if typing && (*epoch != duel.browser.typing_epoch() || keys.returned()) {
        *epoch = duel.browser.typing_epoch();
        keys.open(
            baylee_client_core::lobby::FieldKind::Name,
            duel.browser.filter(),
        );
    }
    if !typing {
        if *had_focus {
            keys.close();
        }
        *had_focus = false;
        return;
    }
    *had_focus = true;
    for key in keys.drain() {
        match key {
            // Not a keystroke: autofill and paste arrive as a whole value,
            // and with the caret and selection the element is holding — the
            // `<input>` owns both, and the box draws both now.
            crate::softkeys::SoftKey::Text {
                value,
                cursor,
                anchor,
            } => duel.browser.set_filter_state(&value, cursor, anchor),
            // A caret that moved inside unchanged text is exactly what the
            // arrow keys do on a page, and it used to change nothing here
            // because there was no caret to move.
            crate::softkeys::SoftKey::Caret { cursor, anchor } => {
                duel.browser.place_filter_caret(cursor, anchor);
            }
            // Nothing to submit — the rows are already narrowed, so the
            // action key means "done".
            crate::softkeys::SoftKey::Submit => {
                duel.browser.stop_typing();
                keys.close();
                // The key goes on to the first card, as it does where the
                // client reads it itself; a finger points at one.
                if finger.as_deref() != Some(&crate::shellkit::InputClass::Touch)
                    && let Some(order) = order.as_deref()
                {
                    duel.browser.walk(&order.cards, 0);
                }
            }
            // Escape, arriving the long way round because the `<input>` has
            // the focus and the canvas never sees the key: out of the box, and
            // what is written stays.
            crate::softkeys::SoftKey::Dismiss => {
                duel.browser.stop_typing();
                keys.close();
            }
        }
    }
}
