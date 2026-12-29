//! The order of a player's own triggers (CR 603.3b), between the question and
//! what is kept of its answers: the suggestion is laid out as the question
//! arrives, a rule answers for the player where one is laid down, and what the
//! answer taught goes to the player's preferences and to this device. The
//! sheet itself is the zone dialog's (`hud::tray::triggers`), and everything
//! decided here is `baylee_client_core::triggerorder`'s.

use crate::Duel;
use crate::prefs::Prefs;
use crate::settings::store;
use baylee_client_core::arrange::Row;
use baylee_client_core::interaction::Interaction;
use baylee_client_core::triggerorder::TriggerKey;
use baylee_client_core::triggerorder::book::Book;
use baylee_client_core::triggerorder::rule::{NoRule, Reach, Rule, Rules};
use baylee_client_core::triggerorder::sheet::{self, Pressing, Question, Ruled, Sheet};
use baylee_client_core::triggerorder::ways::Way;
use baylee_core::ids::{ObjectId, PlayerId};
use bevy::prelude::*;

/// The document this device keeps beside its settings. It is never sent.
const FILE: &str = "trigger-orders.json";

/// How long the note about a rule stands.
const NOTE_SECS: f32 = 6.0;

/// How long an answer may be on its way. A question that still stands then
/// is the player's to answer.
const ANSWER_SECS: f32 = 3.0;

/// How long before the clock runs out the order on show is sent. The table
/// would take the triggers as they came.
const BEFORE_ZERO: f32 = 1.5;

/// Who answered instead of the player.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Answered {
    /// A rule for one game or for always.
    Rule(Reach, Rule),
    /// The switch for everything taught (`TriggerMemory::accept_known`).
    Taught,
    /// The switch for orders that make no difference
    /// (`TriggerMemory::skip_same`).
    Same,
}

/// Who sends the order of a question.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
enum Sender {
    #[default]
    Player,
    /// Their time was up: the order on show goes out, and is kept nowhere.
    Clock,
    /// Nobody was asked.
    Unasked(Answered),
}

/// What becomes of the question when the clock runs out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AtZero {
    /// The order on show is sent.
    Shown,
    /// The table takes the triggers as they came: the order on show gives
    /// something away, and only the player may do that.
    Offered,
}

/// The note over the table: how many triggers were sorted without asking.
#[derive(Clone, PartialEq, Debug)]
pub struct Note {
    /// Triggers sorted, in every question of this turn.
    pub triggers: usize,
    /// The order of the last question, by ability and by the name the table
    /// gave it.
    pub order: Vec<(Option<TriggerKey>, String)>,
    /// Who answered them.
    pub by: Vec<Answered>,
    turn: u32,
    left: f32,
}

/// What this device keeps about sorting triggers, and what the open sheet is
/// in the middle of.
#[derive(Default)]
pub struct Triggers {
    book: Option<Book>,
    unsaved: bool,
    /// Who sent the answer that is on its way.
    sender: Sender,
    /// The question whose answer is on its way.
    sent: Option<Sent>,
    /// Nobody need be asked, but the answer could not go out: it goes with
    /// the connection.
    owed: bool,
    /// Said for a moment after a rule has answered.
    pub note: Option<Note>,
    /// The row the pointer is on: what it comes from and what it is about are
    /// lit on the table.
    pub lit: Lit,
    /// The player turned the switch for orders that make no difference: what
    /// it stands on now, until it is written to the account.
    pub skips_same: Option<bool>,
    /// The first digits of a place being typed.
    pub typed: Option<(usize, bevy::platform::time::Instant)>,
}

/// An answer the table has not shown yet.
struct Sent {
    /// What was asked. The same question comes with every new view.
    question: Question,
    /// The player was not asked.
    unasked: bool,
    /// Seconds since.
    waited: f32,
    /// It was refused, or nothing came of it: the player decides on the
    /// sheet, and nothing is sent for them again.
    returned: bool,
}

impl Sent {
    fn is_for(&self, view: Option<&baylee_view::PlayerView>) -> bool {
        view.is_some_and(|view| self.question.stands_in(view))
    }
}

/// What one row of the sheet lights on the table.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Lit {
    /// The permanents.
    pub objects: Vec<ObjectId>,
    /// The player it is about.
    pub player: Option<PlayerId>,
}

/// The object `trigger` comes from.
#[must_use]
pub const fn source_of(trigger: &baylee_view::OrderedTrigger) -> Option<ObjectId> {
    match trigger.item {
        baylee_view::StackItem::Ability { source, .. } => Some(source),
        baylee_view::StackItem::Spell => None,
    }
}

/// What `trigger` comes from and is about, to be lit on the table.
#[must_use]
pub fn lit_by(trigger: &baylee_view::OrderedTrigger) -> Lit {
    Lit {
        objects: source_of(trigger)
            .into_iter()
            .chain(trigger.about_object)
            .collect(),
        player: trigger.about_player,
    }
}

impl Triggers {
    /// The device's book, empty until it is read.
    #[must_use]
    pub const fn book(&self) -> Option<&Book> {
        self.book.as_ref()
    }

    /// Whether the question on the table has been answered without the player,
    /// so there is nothing to show them.
    #[must_use]
    pub const fn goes_unseen(&self) -> bool {
        matches!(
            self.sent,
            Some(Sent {
                unasked: true,
                returned: false,
                ..
            })
        )
    }

    /// Changes the book, which is written on the next frame. Answers what
    /// `edit` does.
    pub fn change(&mut self, edit: impl FnOnce(&mut Book) -> bool) -> bool {
        let changed = self.book.as_mut().is_some_and(edit);
        self.unsaved |= changed;
        changed
    }
}

/// Lays the suggestion out for a new question, sends it when the player
/// allowed that, and files what a sent answer taught.
///
/// Reads first and writes only on a change: a mutable borrow of the `Duel`
/// that changes nothing still reruns every `duel.is_changed()` guard.
pub fn keep_up(mut duel: ResMut<Duel>, mut prefs: ResMut<Prefs>) {
    if duel.trigger_answer.is_some() {
        file_the_answer(&mut duel, &mut prefs);
    }
    if duel.triggers.skips_same.is_some()
        && let Some(skip) = duel.triggers.skips_same.take()
        && prefs.all().trigger_order.skip_same != skip
    {
        prefs.edit().trigger_order.skip_same = skip;
    }
    if duel.watching || duel.replay.is_some() {
        return;
    }
    if duel.ending().is_some() {
        if let Some(game) = game(&duel)
            && duel
                .triggers
                .book()
                .is_some_and(|book| book.rules(&game).is_some())
        {
            duel.triggers.change(|book| book.end(&game));
        }
        return;
    }
    let asked = duel
        .interaction
        .as_ref()
        .is_some_and(|i| i.is_mine() && i.orders_triggers());
    if !asked {
        if duel.trigger_sheet.is_some() {
            duel.trigger_sheet = None;
        }
        if duel.triggers.sent.is_some() {
            duel.triggers.sent = None;
        }
        if duel.triggers.owed {
            duel.triggers.owed = false;
        }
        if duel.triggers.lit != Lit::default() {
            duel.triggers.lit = Lit::default();
        }
        return;
    }
    if let Some(sent) = duel.triggers.sent.as_ref() {
        // The question stands until the table moves on. Its answer is given
        // once, and where nothing came of it the player decides on the sheet.
        if !sent.is_for(duel.view.as_ref()) {
            duel.triggers.sent = None;
            duel.trigger_sheet = None;
        } else if !sent.returned {
            if sent.waited < ANSWER_SECS && duel.last_error.is_none() {
                return;
            }
            if let Some(sent) = duel.triggers.sent.as_mut() {
                sent.returned = true;
            }
        }
    }
    let (Some(view), Some(statics)) = (duel.view.as_ref(), duel.statics.as_ref()) else {
        return;
    };
    if duel
        .trigger_sheet
        .as_ref()
        .is_some_and(|sheet| sheet.answers(view))
    {
        note_the_order(&mut duel);
        send_what_is_owed(&mut duel);
        beat_the_clock(&mut duel);
        return;
    }
    let none = Book::default();
    let book = duel.triggers.book().unwrap_or(&none);
    let Some(sheet) = Sheet::of(view, statics, &prefs.all().trigger_order, book) else {
        return;
    };
    // Nothing is sent a second time for one question.
    let unasked = unasked(&sheet).filter(|_| duel.triggers.sent.is_none());
    let order = unasked
        .as_ref()
        .map_or_else(|| sheet.suggested().to_vec(), |(order, _)| order.clone());
    if let Some(interaction) = duel.interaction.as_mut() {
        interaction.start_arrangement(sheet.suggested());
        interaction.rearrange(&order);
    }
    duel.trigger_sheet = Some(sheet);
    duel.triggers.owed = unasked.is_some();
    send_what_is_owed(&mut duel);
}

/// The answer that goes out without the player, and what gives it.
fn unasked(sheet: &Sheet) -> Option<(Vec<ObjectId>, Answered)> {
    let suggested = |by| (sheet.suggested().to_vec(), by);
    match sheet.ruled() {
        Ruled::Answers { reach, rule, order } => {
            Some((order.clone(), Answered::Rule(*reach, rule.clone())))
        }
        // A rule that could lose the game asks, and so does everything else
        // the player allowed.
        Ruled::Held { .. } => None,
        Ruled::Silent if sheet.goes_unasked() => Some(suggested(Answered::Taught)),
        Ruled::Silent => sheet.skips_same().then(|| suggested(Answered::Same)),
    }
}

/// Sends the answer nobody need be asked for, or keeps it until the
/// connection is back. A player who has moved a row meanwhile has taken it
/// over.
fn send_what_is_owed(duel: &mut Duel) {
    if !duel.triggers.owed || duel.link_note.is_some() {
        return;
    }
    duel.triggers.owed = false;
    let answer = duel.trigger_sheet.as_ref().and_then(unasked);
    if let Some((order, by)) = answer
        && pile(duel) == Some(order.as_slice())
    {
        send(duel, Sender::Unasked(by));
    }
}

/// Sends the order as it stands. Whose it is counts only once it has gone.
fn send(duel: &mut Duel, sender: Sender) {
    let Some(action) = duel.interaction.as_ref().and_then(Interaction::confirm) else {
        return;
    };
    duel.submit(action);
    if duel.trigger_answer.is_some() {
        duel.triggers.sender = sender;
    }
}

/// What happens to the question on show when its clock runs out, while one
/// runs.
#[must_use]
pub fn at_zero(duel: &Duel) -> Option<AtZero> {
    duel.clock.left()?;
    Some(if gives_away(duel) {
        AtZero::Offered
    } else {
        AtZero::Shown
    })
}

/// Sends the order on show just before the clock runs out, for what the
/// player sees is what they get.
fn beat_the_clock(duel: &mut Duel) {
    if duel.triggers.sent.is_none()
        && duel.clock.left().is_some_and(|left| left <= BEFORE_ZERO)
        && at_zero(duel) == Some(AtZero::Shown)
    {
        send(duel, Sender::Clock);
    }
}

/// What the player's answer leaves behind: pairs or a rule, as far as they
/// said it should reach, and a count on this device.
fn file_the_answer(duel: &mut Duel, prefs: &mut Prefs) {
    let chosen = duel.trigger_answer.take();
    let sender = std::mem::take(&mut duel.triggers.sender);
    // The sheet stands until the table moves on.
    let (Some(chosen), Some(sheet), Some(game)) = (chosen, duel.trigger_sheet.clone(), game(duel))
    else {
        return;
    };
    let before = duel.triggers.sent.as_ref();
    let returned = before.is_some_and(|sent| sent.returned && sent.question == *sheet.question());
    // A second press on the way is the same answer.
    if !returned && before.is_some_and(|sent| sent.question == *sheet.question()) {
        return;
    }
    duel.triggers.sent = Some(Sent {
        question: sheet.question().clone(),
        unasked: matches!(sender, Sender::Unasked(_)),
        waited: 0.0,
        returned: false,
    });
    if sender == Sender::Player {
        let rule = sheet.rule_for(&chosen).ok();
        let reach = reach_of(&sheet, &chosen);
        let mut memory = prefs.all().trigger_order.clone();
        let taught =
            matches!(reach, Reach::Suggest | Reach::Always) && sheet.teach(&chosen, &mut memory);
        match (reach, rule) {
            (Reach::Game, Some(rule)) => {
                duel.triggers.change(|book| book.lay(&game, rule));
            }
            (Reach::Always, Some(rule)) => {
                memory.rules.lay(rule.clone());
                // The rule of the game would speak before the one for always.
                duel.triggers
                    .change(|book| book.change(&game, |rules| rules.lift(&rule)));
            }
            _ => {}
        }
        if taught || memory.rules != prefs.all().trigger_order.rules {
            prefs.edit().trigger_order = memory;
        }
    }
    let abilities = sheet.abilities(&chosen);
    // What was sent before and came to nothing is counted already, and what
    // the clock sent is nobody's order.
    if !returned && sender != Sender::Clock && sheet.for_another().is_none() {
        let brought = sheet.brings(&chosen);
        let by_rule = matches!(sender, Sender::Unasked(_));
        duel.triggers.change(|book| {
            book.count(&game, &abilities, by_rule, brought);
            true
        });
    }
    if let Sender::Unasked(by) = sender
        && !prefs.all().trigger_order.unsaid
    {
        let turn = duel.view.as_ref().map_or(0, |view| view.turn);
        let mut note = duel
            .triggers
            .note
            .take()
            .filter(|note| note.turn == turn)
            .unwrap_or(Note {
                triggers: 0,
                order: Vec::new(),
                by: Vec::new(),
                turn,
                left: 0.0,
            });
        note.triggers += chosen.len();
        let rows = duel.view.as_ref().map(|view| &view.trigger_order);
        let name = |handle: &ObjectId| {
            rows.and_then(|rows| rows.iter().find(|row| row.handle == *handle))
                .map_or_else(String::new, |row| row.name.to_string())
        };
        note.order = abilities
            .iter()
            .copied()
            .zip(chosen.iter().map(name))
            .collect();
        note.left = NOTE_SECS;
        if !note.by.contains(&by) {
            note.by.push(by);
        }
        duel.triggers.note = Some(note);
    }
}

/// How far the answer reaches: what the player chose, or as far as it can. An
/// order that gives something away is never kept, whatever is chosen.
#[must_use]
pub fn reach_of(sheet: &Sheet, order: &[ObjectId]) -> Reach {
    if sheet.gives_away(order).is_some() {
        return Reach::Once;
    }
    match sheet.desk.reach {
        reach if reach.rules() && sheet.rule_for(order).is_err() => Reach::Suggest,
        reach => reach,
    }
}

/// What a press on "Confirm" does with the order as it stands.
#[must_use]
pub fn pressing(duel: &Duel) -> Pressing {
    duel.trigger_sheet
        .as_ref()
        .zip(pile(duel))
        .map_or(Pressing::Sends, |(sheet, pile)| sheet.pressing(pile))
}

/// The plain "Confirm" key on an order that gives the game away for certain:
/// it takes the suggestion, and the next press sends that. Answers whether it
/// did, so whoever asks sends nothing.
pub fn takes_the_suggestion(duel: &mut Duel) -> bool {
    stands(duel) && matches!(pressing(duel), Pressing::Takes(_)) && go(duel, Way::Suggested)
}

/// This game's name in the book.
#[must_use]
pub fn game(duel: &Duel) -> Option<String> {
    duel.statics.as_ref().map(sheet::game_of)
}

/// Whatever moved a row, it can be undone.
fn note_the_order(duel: &mut Duel) {
    let changed = pile(duel)
        .zip(duel.trigger_sheet.as_ref())
        .is_some_and(|(pile, sheet)| sheet.desk.carried.is_empty() && !sheet.has_seen(pile));
    if changed && let Some(now) = pile(duel).map(<[ObjectId]>::to_vec) {
        let sheet = duel.trigger_sheet.as_mut().expect("looked at just now");
        sheet.look(&now);
    }
}

/// Reads the book once and writes it when it changed; and lets the note go.
/// A file that is none of ours is put aside, and the book begins anew.
pub fn keep_the_book(mut duel: ResMut<Duel>, time: Res<Time>) {
    if duel.triggers.book.is_none() {
        let book = store::read_named(FILE).map_or_else(Book::default, |text| {
            Book::read(&text).unwrap_or_else(|| {
                store::set_aside(FILE);
                Book::default()
            })
        });
        duel.triggers.book = Some(book);
    }
    if duel.triggers.unsaved {
        duel.triggers.unsaved = false;
        if let Some(book) = duel.triggers.book() {
            store::write_named(FILE, &book.text());
        }
    }
    // The clocks run past change detection: only their end is a change, and
    // the end of the one for an answer is `keep_up`'s to see.
    if let Some(sent) = duel.bypass_change_detection().triggers.sent.as_mut() {
        sent.waited += time.delta_secs();
    }
    let over = duel
        .bypass_change_detection()
        .triggers
        .note
        .as_mut()
        .is_some_and(|note| {
            note.left -= time.delta_secs();
            note.left <= 0.0
        });
    if over {
        duel.triggers.note = None;
    }
}

/// The rules this game keeps for sorting triggers.
#[must_use]
pub fn rules_here(duel: &Duel) -> usize {
    game(duel)
        .and_then(|game| Some(duel.triggers.book()?.rules(&game)?.len()))
        .unwrap_or_default()
}

/// Lets this game's rules go.
pub fn forget_here(duel: &mut Duel) {
    if let Some(game) = game(duel) {
        duel.triggers.change(|book| {
            book.change(&game, |rules| {
                let some = !rules.is_empty();
                *rules = Rules::default();
                some
            })
        });
    }
}

/// The player wants to be asked again: what the note names is lifted.
pub fn ask_again(duel: &mut Duel, prefs: Option<&mut Prefs>) {
    let Some(note) = duel.triggers.note.take() else {
        return;
    };
    let mut memory = prefs
        .as_ref()
        .map(|prefs| prefs.all().trigger_order.clone());
    for by in &note.by {
        match by {
            Answered::Rule(Reach::Game, rule) => {
                if let Some(game) = game(duel) {
                    duel.triggers
                        .change(|book| book.change(&game, |rules| rules.lift(rule)));
                }
                if let Some(memory) = memory.as_mut() {
                    memory.teach_order(rule.keys());
                }
            }
            Answered::Rule(_, rule) => {
                if let Some(memory) = memory.as_mut() {
                    memory.rules.lift(rule);
                    memory.teach_order(rule.keys());
                }
            }
            Answered::Taught => {
                if let Some(memory) = memory.as_mut() {
                    memory.accept_known = false;
                }
            }
            Answered::Same => {
                if let Some(memory) = memory.as_mut() {
                    memory.skip_same = false;
                }
            }
        }
    }
    if let (Some(memory), Some(prefs)) = (memory, prefs)
        && memory != prefs.all().trigger_order
    {
        prefs.edit().trigger_order = memory;
    }
}

/// The order as it stands.
#[must_use]
pub fn pile(duel: &Duel) -> Option<&[ObjectId]> {
    Some(
        duel.interaction
            .as_ref()?
            .arrangement()?
            .cards(Row::Pile(0)),
    )
}

/// The sheet's rows as they stand.
#[must_use]
pub fn runs(duel: &Duel) -> Option<Vec<Vec<ObjectId>>> {
    let rows = &duel.view.as_ref()?.trigger_order;
    Some(duel.trigger_sheet.as_ref()?.runs(pile(duel)?, rows))
}

/// Whether the sheet stands and takes a press: a control of a sheet that has
/// been replaced cannot change a different set of triggers.
#[must_use]
pub fn stands(duel: &Duel) -> bool {
    !duel.watching
        && duel
            .view
            .as_ref()
            .zip(duel.trigger_sheet.as_ref())
            .is_some_and(|(view, sheet)| sheet.answers(view))
        && duel
            .interaction
            .as_ref()
            .is_some_and(|i| i.is_mine() && i.orders_triggers())
}

fn rearrange(duel: &mut Duel, order: Option<Vec<ObjectId>>) -> bool {
    match (order, duel.interaction.as_mut()) {
        (Some(order), Some(interaction)) => interaction.rearrange(&order),
        _ => false,
    }
}

/// One of the quick orders.
pub fn go(duel: &mut Duel, way: Way) -> bool {
    if !stands(duel) {
        return false;
    }
    let order = duel
        .trigger_sheet
        .as_ref()
        .zip(pile(duel))
        .map(|(sheet, pile)| sheet.way(way, pile));
    rearrange(duel, order)
}

/// Back one change, or forward again.
pub fn undo(duel: &mut Duel, again: bool) -> bool {
    if !stands(duel) {
        return false;
    }
    let order = duel
        .trigger_sheet
        .as_mut()
        .and_then(|sheet| if again { sheet.redo() } else { sheet.undo() });
    rearrange(duel, order)
}

/// Folds the triggers of one ability into one row, or apart again.
pub fn group(duel: &mut Duel) -> bool {
    if !stands(duel) {
        return false;
    }
    let order = pile(duel).map(<[ObjectId]>::to_vec);
    let (Some(order), Some(sheet)) = (order, duel.trigger_sheet.as_mut()) else {
        return false;
    };
    sheet.desk.grouped = !sheet.desk.grouped;
    let order = sheet.desk.grouped.then(|| sheet.gathered(&order));
    rearrange(duel, order);
    true
}

/// How far the answer reaches, from here on.
pub fn choose_reach(duel: &mut Duel, reach: Reach) -> bool {
    if !stands(duel)
        || gives_away(duel)
        || reach.rules() && rule_now(duel).is_none_or(|rule| rule.is_err())
    {
        return false;
    }
    let Some(sheet) = duel.trigger_sheet.as_mut() else {
        return false;
    };
    // What another player's triggers do is nothing to keep.
    if sheet.for_another().is_some() && reach != Reach::Once {
        return false;
    }
    sheet.desk.reach = reach;
    true
}

/// The next reach that can be had: the key's way through the choice.
pub fn next_reach(duel: &mut Duel) -> bool {
    let can = rule_now(duel).is_some_and(|rule| rule.is_ok());
    let Some((sheet, order)) = duel.trigger_sheet.as_ref().zip(pile(duel)) else {
        return false;
    };
    let now = reach_of(sheet, order);
    let all: Vec<Reach> = Reach::ALL
        .into_iter()
        .filter(|reach| can || !reach.rules())
        .collect();
    let at = all.iter().position(|reach| *reach == now).unwrap_or(0);
    choose_reach(duel, all[(at + 1) % all.len()])
}

/// Whether the order as it stands gives something away.
fn gives_away(duel: &Duel) -> bool {
    duel.trigger_sheet
        .as_ref()
        .zip(pile(duel))
        .is_some_and(|(sheet, order)| sheet.gives_away(order).is_some())
}

/// The rule for the order as it stands, or why there is none.
#[must_use]
pub fn rule_now(duel: &Duel) -> Option<Result<Rule, NoRule>> {
    Some(duel.trigger_sheet.as_ref()?.rule_for(pile(duel)?))
}

/// Moves `card`'s row one row earlier or later.
pub fn step(duel: &mut Duel, card: ObjectId, later: bool) -> bool {
    let order = runs(duel).and_then(|runs| sheet::stepped(&runs, card, later));
    moved(duel, order)
}

/// Puts a moved row's order in force, and lets the list go where it stands.
fn moved(duel: &mut Duel, order: Option<Vec<ObjectId>>) -> bool {
    let changed = stands(duel) && rearrange(duel, order);
    if changed && let Some(sheet) = duel.trigger_sheet.as_mut() {
        sheet.desk.steps = sheet.desk.steps.wrapping_add(1);
    }
    changed
}

/// Stands `card`'s row at this place among the rows.
pub fn place(duel: &mut Duel, card: ObjectId, to: usize) -> bool {
    if !stands(duel) {
        return false;
    }
    let order = runs(duel).and_then(|runs| sheet::placed(&runs, card, to));
    if let Some(interaction) = duel.interaction.as_mut() {
        interaction.focus_arrangement_on(card);
    }
    moved(duel, order)
}

/// Takes `card`'s row into the hand, or lets go of the one in it. While one
/// is carried its order is a draft: what it leads to is said as it moves,
/// and the way back is one step.
pub fn carry(duel: &mut Duel, card: Option<ObjectId>) {
    // A row is let go of whatever became of the sheet, and only taken up from
    // one that stands.
    let card = card.filter(|_| stands(duel));
    let row = card.map_or_else(Vec::new, |card| {
        runs(duel)
            .and_then(|runs| runs.into_iter().find(|run| run.contains(&card)))
            .unwrap_or_default()
    });
    let changes = duel
        .trigger_sheet
        .as_ref()
        .is_some_and(|sheet| sheet.desk.carried != row);
    if changes && let Some(sheet) = duel.trigger_sheet.as_mut() {
        sheet.desk.carried = row;
    }
}

/// Walks the keyboard one row along the sheet.
pub fn walk(duel: &mut Duel, later: bool) -> bool {
    if !stands(duel) {
        return false;
    }
    let at = duel
        .interaction
        .as_ref()
        .and_then(|i| i.arrangement()?.focused());
    let next = at.and_then(|at| sheet::neighbour(&runs(duel)?, at, later));
    match (next, duel.interaction.as_mut()) {
        (Some(next), Some(interaction)) => {
            interaction.focus_arrangement_on(next);
            true
        }
        _ => false,
    }
}

/// Puts the keyboard on the row at this place.
pub fn walk_to(duel: &mut Duel, to: usize) -> bool {
    if !stands(duel) {
        return false;
    }
    let row = runs(duel).and_then(|runs| runs.get(to.min(runs.len() - 1))?.first().copied());
    match (row, duel.interaction.as_mut()) {
        (Some(row), Some(interaction)) => {
            interaction.focus_arrangement_on(row);
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::Interaction;
    use baylee_client_core::prefs::Preferences;
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_client_core::triggerorder::{Reason, TriggerKey};
    use baylee_core::ids::{AbilityRef, PlayerId};
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending, PlayerAction};
    use baylee_view::{GameStatic, OrderedTrigger, SeatIdentity, StackItem};
    use bevy::ecs::system::RunSystemOnce as _;

    const ME: PlayerId = PlayerId::new(0);
    const THEM: PlayerId = PlayerId::new(1);

    fn card(name: &str) -> AbilityRef {
        let card = baylee_cards::all()
            .find(|card| card.faces[0].name == name)
            .expect("in the pool");
        AbilityRef::new(card.index, 0)
    }

    fn row(place: u32, name: &str, about: PlayerId) -> OrderedTrigger {
        OrderedTrigger {
            handle: ObjectId::queued_trigger(place),
            item: StackItem::Ability {
                source: ObjectId::new(place + 1, 0),
                ability: Some(card(name)),
                text: None,
                rules: None,
                token: None,
            },
            name: name.into(),
            twin: place,
            about_object: None,
            about_name: None,
            about_player: Some(about),
            amount: None,
            asks_targets: false,
            modal: false,
        }
    }

    /// The question, asked as the view and the pending bring it.
    fn asked(rows: Vec<OrderedTrigger>) -> Duel {
        let mut view = ViewBuilder::new(2).build();
        let cards: Vec<ObjectId> = rows.iter().map(|row| row.handle).collect();
        view.trigger_order = rows;
        let count = u32::try_from(cards.len()).unwrap();
        let pending = Pending::Arrange {
            player: ME,
            cards,
            piles: vec![ArrangePile::all_of(ArrangePlace::Stack, count)],
            prompt: ArrangePrompt::TriggerOrder,
        };
        Duel {
            view: Some(view),
            interaction: Some(Interaction::new(pending, ME)),
            statics: Some(GameStatic {
                decision_secs: None,
                reconnect_secs: None,
                table_seed: 0,
                view_version: baylee_view::VIEW_VERSION,
                game_id: "g".into(),
                your_seat: ME,
                seats: [ME, THEM]
                    .map(|player| SeatIdentity {
                        player,
                        display_name: "A player".into(),
                        is_ai: false,
                        away: false,
                        team: None,
                        guest: false,
                    })
                    .to_vec(),
                prints: vec![],
            }),
            ..Duel::default()
        }
    }

    fn world(duel: Duel, preferences: Preferences) -> World {
        let mut prefs = crate::prefs::Prefs::default();
        *prefs.edit() = preferences;
        let mut world = World::new();
        world.insert_resource(duel);
        world.insert_resource(prefs);
        world
    }

    fn pile(world: &World) -> Vec<ObjectId> {
        world
            .resource::<Duel>()
            .interaction
            .as_ref()
            .and_then(Interaction::arrangement)
            .expect("the question stands")
            .cards(Row::Pile(0))
            .to_vec()
    }

    fn egg_about(place: u32, who: PlayerId) -> OrderedTrigger {
        row(place, "Dingus Egg", who)
    }

    /// The offer hits the player first; the sheet opens with the opponent
    /// hit first, the row a player sees before touching anything.
    #[test]
    fn the_suggestion_is_what_the_question_opens_on() {
        let mut world = world(
            asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
            Preferences::default(),
        );
        world.run_system_once(keep_up).unwrap();
        assert_eq!(
            pile(&world),
            vec![ObjectId::queued_trigger(1), ObjectId::queued_trigger(0)]
        );
        let duel = world.resource::<Duel>();
        let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
        assert_eq!(sheet.reason(), Reason::OpponentFirst);
    }

    /// A second frame leaves what the player is building alone.
    #[test]
    fn the_sheet_is_laid_out_once_and_keeps_what_the_player_moved() {
        let mut world = world(
            asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
            Preferences::default(),
        );
        world.run_system_once(keep_up).unwrap();
        let mut duel = world.resource_mut::<Duel>();
        assert!(step(&mut duel, ObjectId::queued_trigger(1), true));
        world.run_system_once(keep_up).unwrap();
        assert_eq!(
            pile(&world),
            vec![ObjectId::queued_trigger(0), ObjectId::queued_trigger(1)]
        );
    }

    #[test]
    fn the_quick_orders_change_the_draft_and_send_nothing() {
        let mut world = world(
            asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
            Preferences::default(),
        );
        world.run_system_once(keep_up).unwrap();
        let order = pile(&world);
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
        assert_eq!(pile(&world), [order[1], order[0]]);
        world.run_system_once(keep_up).unwrap();
        assert!(undo(&mut world.resource_mut::<Duel>(), false));
        assert_eq!(pile(&world), order);
        world.run_system_once(keep_up).unwrap();
        assert!(undo(&mut world.resource_mut::<Duel>(), true));
        assert_eq!(pile(&world), [order[1], order[0]]);
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Suggested));
        assert_eq!(pile(&world), order);
        assert!(world.resource::<Duel>().outbox().is_empty());
    }

    fn answer(world: &mut World) {
        let mut duel = world.resource_mut::<Duel>();
        let action = duel
            .interaction
            .as_ref()
            .and_then(Interaction::confirm)
            .expect("a whole answer");
        assert!(matches!(action, PlayerAction::Arrange { .. }));
        duel.submit(action);
    }

    fn memory(world: &World) -> baylee_client_core::triggerorder::memory::TriggerMemory {
        world
            .resource::<crate::prefs::Prefs>()
            .all()
            .trigger_order
            .clone()
    }

    /// Two different cards, the order turned around: it is learned, and the
    /// next question opens on it, marked.
    #[test]
    fn what_the_player_turned_around_is_learned_and_opens_the_next_question() {
        let rows = || vec![row(0, "Copper Tablet", ME), row(1, "Phyrexian Arena", ME)];
        let mut world = world(asked(rows()), Preferences::default());
        world.run_system_once(keep_up).unwrap();
        let first = pile(&world);
        let mut duel = world.resource_mut::<Duel>();
        assert!(step(&mut duel, first[1], false));
        answer(&mut world);
        world.run_system_once(keep_up).unwrap();
        let learned = memory(&world);
        assert_eq!(learned.len(), 1);
        let key = |name| TriggerKey::Card(card(name));
        assert_eq!(
            learned.knows(key("Phyrexian Arena"), key("Copper Tablet")),
            Some(first[1] == ObjectId::queued_trigger(1))
        );

        let preferences = Preferences {
            trigger_order: learned,
            ..Preferences::default()
        };
        let mut world = self::world(asked(rows()), preferences);
        world.run_system_once(keep_up).unwrap();
        let duel = world.resource::<Duel>();
        let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
        assert_eq!(sheet.reason(), Reason::Remembered);
        assert!(sheet.is_remembered(ObjectId::queued_trigger(0)));
    }

    /// A plain confirmation writes nothing: the account is not touched by a
    /// player who agreed.
    #[test]
    fn a_plain_confirmation_touches_no_preferences() {
        let mut world = world(
            asked(vec![
                row(0, "Copper Tablet", ME),
                row(1, "Phyrexian Arena", ME),
            ]),
            Preferences::default(),
        );
        world.run_system_once(keep_up).unwrap();
        answer(&mut world);
        world.run_system_once(keep_up).unwrap();
        assert!(memory(&world).is_empty());
        assert!(world.resource::<Duel>().trigger_answer.is_none());
    }

    /// Off by default, and with it on only a question fully known goes.
    #[test]
    fn a_known_question_goes_unasked_only_when_the_player_allowed_it() {
        let rows = || vec![row(0, "Copper Tablet", ME), row(1, "Phyrexian Arena", ME)];
        let key = |name| Some(TriggerKey::Card(card(name)));
        let mut preferences = Preferences::default();
        preferences.trigger_order.learn(
            &[key("Copper Tablet"), key("Phyrexian Arena")],
            &[key("Phyrexian Arena"), key("Copper Tablet")],
        );
        let mut world_off = world(asked(rows()), preferences.clone());
        world_off.run_system_once(keep_up).unwrap();
        assert!(
            world_off.resource::<Duel>().trigger_answer.is_none(),
            "asked as ever"
        );

        preferences.trigger_order.accept_known = true;
        let mut world_on = world(asked(rows()), preferences);
        world_on.run_system_once(keep_up).unwrap();
        assert!(
            world_on.resource::<Duel>().trigger_answer.is_some(),
            "sent by itself"
        );
    }

    /// The question stands until the host's next view: a rule answers it once
    /// all the same, nothing is shown meanwhile, and a refusal is the
    /// player's to look at.
    #[test]
    fn a_rule_answers_a_question_once() {
        let rows = || vec![row(0, "Copper Tablet", ME), row(1, "Phyrexian Arena", ME)];
        let mut world = world(asked(rows()), Preferences::default());
        world.run_system_once(keep_up).unwrap();
        let rule = {
            let duel = world.resource::<Duel>();
            let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
            sheet.rule_for(sheet.suggested()).expect("a rule")
        };
        let mut preferences = Preferences::default();
        preferences.trigger_order.rules.lay(rule);
        let mut world = self::world(asked(rows()), preferences);
        for _ in 0..4 {
            world.run_system_once(keep_up).unwrap();
        }
        let duel = world.resource::<Duel>();
        assert_eq!(duel.outbox().len(), 1);
        assert_eq!(duel.triggers.note.as_ref().expect("a note").triggers, 2);
        assert!(duel.triggers.goes_unseen());

        world.resource_mut::<Duel>().last_error = Some(baylee_client_core::i18n::Refusal::Said(
            baylee_client_core::i18n::Phrase::PlanQuestionChanged,
        ));
        for _ in 0..3 {
            world.run_system_once(keep_up).unwrap();
        }
        let duel = world.resource::<Duel>();
        assert_eq!(duel.outbox().len(), 1, "nothing is sent a second time");
        assert!(!duel.triggers.goes_unseen() && duel.trigger_sheet.is_some());
    }

    /// However many places a carried row passes, one step takes it back; and
    /// asking to let go when nothing is held changes nothing.
    #[test]
    fn a_carry_is_taken_back_in_one_step() {
        let rows = vec![
            row(0, "Copper Tablet", ME),
            row(1, "Phyrexian Arena", ME),
            row(2, "Soul Warden", ME),
        ];
        let mut world = world(asked(rows), Preferences::default());
        world.run_system_once(keep_up).unwrap();
        let before = pile(&world);
        carry(&mut world.resource_mut::<Duel>(), Some(before[0]));
        for to in [1, 2] {
            assert!(place(&mut world.resource_mut::<Duel>(), before[0], to));
            world.run_system_once(keep_up).unwrap();
        }
        carry(&mut world.resource_mut::<Duel>(), None);
        world.run_system_once(keep_up).unwrap();
        let moved = pile(&world);
        assert_eq!(moved, [before[1], before[2], before[0]]);
        assert!(undo(&mut world.resource_mut::<Duel>(), false));
        let back = pile(&world);
        assert_eq!(back, before);
    }

    /// A question that ends unanswered by this client (the clock's) leaves
    /// no sheet behind it to teach from.
    #[test]
    fn a_sheet_goes_with_its_question() {
        let mut world = world(
            asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
            Preferences::default(),
        );
        world.run_system_once(keep_up).unwrap();
        world.resource_mut::<Duel>().interaction = None;
        world.run_system_once(keep_up).unwrap();
        assert!(world.resource::<Duel>().trigger_sheet.is_none());
    }

    /// A question of these cards' triggers, about the player, at these totals.
    fn at_life(names: &[&str], mine: i32, theirs: i32) -> Duel {
        let rows = names.iter().zip(0..).map(|(name, at)| row(at, name, ME));
        let mut duel = asked(rows.collect());
        for seat in &mut duel.view.as_mut().expect("a view").seats {
            seat.life = if seat.player == ME { mine } else { theirs };
        }
        duel
    }

    fn sheet(world: &World) -> &Sheet {
        let duel = world.resource::<Duel>();
        duel.trigger_sheet.as_ref().expect("the sheet")
    }

    /// The rule that gives this order of the two cards again.
    fn rule_of(first: &str, then: &str) -> Rule {
        let mut world = world(at_life(&[first, then], 40, 40), Preferences::default());
        world.run_system_once(keep_up).unwrap();
        let order = [ObjectId::queued_trigger(0), ObjectId::queued_trigger(1)];
        sheet(&world).rule_for(&order).expect("a rule")
    }

    /// Hits its controller for two, and the opponent for one.
    const ANKH: &str = "Ankh of Mishra";
    const GEOPEDE: &str = "Tunneling Geopede";

    /// Plays the order out by the cards' own words: the Ankh hits its
    /// controller for two, the Geopede the opponent for one, and the first at
    /// nothing has lost. Answers whether the player wins, loses, or neither.
    fn played(order: &[&str], mut mine: i32, mut theirs: i32) -> i32 {
        for name in order {
            if *name == ANKH {
                mine -= 2;
            } else {
                theirs -= 1;
            }
            if mine <= 0 {
                return -1;
            }
            if theirs <= 0 {
                return 1;
            }
        }
        0
    }

    /// Whatever the totals, what a rule sends never loses a game another
    /// order keeps, nor misses a win; where it would, the sheet stands and
    /// says that it was held back. Held against the cards played out by hand.
    #[test]
    fn a_rule_never_answers_with_an_order_that_gives_the_game_away() {
        let (mut sent, mut held) = (0, 0);
        for always in [true, false] {
            for order in [[ANKH, GEOPEDE], [GEOPEDE, ANKH]] {
                let rule = rule_of(order[0], order[1]);
                for (mine, theirs) in (1..=4).flat_map(|m| (1..=3).map(move |t| (m, t))) {
                    let mut preferences = Preferences::default();
                    let mut duel = at_life(&[ANKH, GEOPEDE], mine, theirs);
                    if always {
                        preferences.trigger_order.rules.lay(rule.clone());
                    } else {
                        let mut book = Book::default();
                        book.lay(&game(&duel).expect("a game"), rule.clone());
                        duel.triggers.book = Some(book);
                    }
                    let mut world = world(duel, preferences);
                    world.run_system_once(keep_up).unwrap();
                    let own = played(&order, mine, theirs);
                    let other = played(&[order[1], order[0]], mine, theirs);
                    let gives_away = own < other;
                    let went = world.resource::<Duel>().trigger_answer.is_some();
                    assert_eq!(went, !gives_away, "{order:?} at {mine}:{theirs}");
                    if went {
                        sent += 1;
                        let first = ObjectId::queued_trigger(u32::from(order[0] == GEOPEDE));
                        assert_eq!(pile(&world)[0], first);
                    } else {
                        held += 1;
                        assert!(matches!(sheet(&world).ruled(), Ruled::Held { .. }));
                    }
                }
            }
        }
        assert!(sent > 0 && held > 0, "{sent} sent, {held} held");
    }

    /// The same where not everything is certain. At one life the Carrier
    /// costs the game unless the Attendant is asked first and accepted, which
    /// no number says: the rule never answers there, whichever way it goes.
    #[test]
    fn a_rule_never_answers_where_a_choice_could_save_the_game() {
        const CARRIER: &str = "Maggot Carrier";
        const ATTENDANT: &str = "Soul's Attendant";
        for (first, then) in [(CARRIER, ATTENDANT), (ATTENDANT, CARRIER)] {
            for (mine, goes) in [(1, false), (2, true), (20, true)] {
                let duel = at_life(&[CARRIER, ATTENDANT], mine, 20);
                let mut world = ruled(first, then, duel);
                runs_of(&mut world, 2);
                assert_eq!(sent(&world), usize::from(goes), "{first} at {mine}");
            }
        }
    }

    /// The switch answers only what is known to the end: nothing to choose,
    /// to aim or to decline, nobody who could fall, and only once it is on.
    #[test]
    fn the_switch_for_no_difference_never_answers_with_anything_open() {
        const WARDENS: [&str; 2] = ["Soul Warden", "Essence Warden"];
        let answered = |duel: Duel, on: bool| {
            let mut preferences = Preferences::default();
            preferences.trigger_order.skip_same = on;
            let mut world = world(duel, preferences);
            world.run_system_once(keep_up).unwrap();
            let sent = world.resource::<Duel>().trigger_answer.is_some();
            assert!(!sent || sheet(&world).makes_no_difference());
            sent
        };
        assert!(answered(at_life(&WARDENS, 20, 20), true));
        assert!(
            !answered(at_life(&WARDENS, 20, 20), false),
            "off by default"
        );
        for names in [
            // "You may", a target, a choice of cards, and a line that sets
            // another permanent off.
            ["Soul Warden", "Soul's Attendant"],
            ["Soul Warden", "Warstorm Surge"],
            ["Impact Tremors", "Terror of the Peaks"],
            ["Soul Warden", "Genesis Chamber"],
        ] {
            assert!(!answered(at_life(&names, 20, 20), true), "{names:?}");
        }
        let spoilt = |change: fn(&mut OrderedTrigger)| {
            let mut duel = at_life(&WARDENS, 20, 20);
            change(&mut duel.view.as_mut().expect("a view").trigger_order[1]);
            duel
        };
        assert!(!answered(spoilt(|t| t.asks_targets = true), true));
        assert!(!answered(spoilt(|t| t.modal = true), true));
        let nameless = spoilt(|t| {
            t.item = StackItem::Ability {
                source: ObjectId::new(9, 0),
                ability: None,
                text: None,
                rules: None,
                token: None,
            };
        });
        assert!(!answered(nameless, true), "what cannot be read is open");
        // Somebody could fall on the way.
        for (mine, theirs) in [(1, 20), (2, 20), (20, 1)] {
            assert!(!answered(at_life(&[ANKH, GEOPEDE], mine, theirs), true));
        }
        assert!(answered(at_life(&[ANKH, GEOPEDE], 20, 20), true));
    }

    /// An order that loses is not sent by the plain key, which lays out the
    /// suggestion instead; sent all the same, it is kept nowhere.
    #[test]
    fn an_order_that_loses_is_sent_only_on_purpose_and_never_kept() {
        let mut world = world(at_life(&[ANKH, GEOPEDE], 2, 1), Preferences::default());
        world.run_system_once(keep_up).unwrap();
        let right = pile(&world);
        assert_eq!(pressing(world.resource::<Duel>()), Pressing::Sends);
        assert!(choose_reach(
            &mut world.resource_mut::<Duel>(),
            Reach::Always
        ));
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
        assert!(matches!(
            pressing(world.resource::<Duel>()),
            Pressing::Takes(_)
        ));
        assert!(takes_the_suggestion(&mut world.resource_mut::<Duel>()));
        assert_eq!(pile(&world), right);
        assert!(
            !takes_the_suggestion(&mut world.resource_mut::<Duel>()),
            "the next press sends"
        );
        assert!(world.resource::<Duel>().outbox().is_empty());

        assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
        answer(&mut world);
        world.run_system_once(keep_up).unwrap();
        assert!(memory(&world).is_empty());
        assert_eq!(rules_here(world.resource::<Duel>()), 0);
    }

    /// Where every order loses there is no better one to take, and the plain
    /// key goes on sending.
    #[test]
    fn where_every_order_loses_the_plain_key_sends() {
        let mut world = world(at_life(&[ANKH, GEOPEDE], 2, 20), Preferences::default());
        world.run_system_once(keep_up).unwrap();
        for way in [Way::Reverse, Way::Reverse] {
            assert_eq!(pressing(world.resource::<Duel>()), Pressing::Sends);
            assert!(go(&mut world.resource_mut::<Duel>(), way));
        }
    }

    /// A rule for the game is in the device's book, so a client started anew
    /// answers with it, in that game and in no other.
    #[test]
    fn a_rule_of_the_game_answers_after_a_restart() {
        let mut first = world(at_life(&[ANKH, GEOPEDE], 40, 40), Preferences::default());
        first.resource_mut::<Duel>().triggers.book = Some(Book::default());
        first.run_system_once(keep_up).unwrap();
        assert!(choose_reach(&mut first.resource_mut::<Duel>(), Reach::Game));
        answer(&mut first);
        first.run_system_once(keep_up).unwrap();
        let sent = pile(&first);
        assert_eq!(rules_here(first.resource::<Duel>()), 1);
        assert!(memory(&first).is_empty(), "the account keeps nothing of it");
        let kept = first
            .resource::<Duel>()
            .triggers
            .book()
            .expect("a book")
            .text();

        for (id, answers) in [("g", true), ("h", false)] {
            let mut duel = at_life(&[ANKH, GEOPEDE], 40, 40);
            duel.statics.as_mut().expect("a table").game_id = id.into();
            duel.triggers.book = Book::read(&kept);
            let mut again = world(duel, Preferences::default());
            again.run_system_once(keep_up).unwrap();
            let duel = again.resource::<Duel>();
            assert_eq!(duel.trigger_answer.is_some(), answers, "{id}");
            assert_eq!(pile(&again), sent);
        }
    }

    /// Who only looks on is asked nothing: no sheet, no answer, and nothing
    /// is counted for them.
    #[test]
    fn a_watcher_gets_no_sheet_and_sends_nothing() {
        let mut preferences = Preferences::default();
        preferences.trigger_order.rules.lay(rule_of(ANKH, GEOPEDE));
        preferences.trigger_order.skip_same = true;
        preferences.trigger_order.accept_known = true;
        let mut duel = at_life(&[ANKH, GEOPEDE], 40, 40);
        duel.watching = true;
        let mut world = world(duel, preferences);
        for _ in 0..3 {
            world.run_system_once(keep_up).unwrap();
        }
        let duel = world.resource::<Duel>();
        assert!(duel.trigger_sheet.is_none() && duel.trigger_answer.is_none());
        assert!(duel.outbox().is_empty() && duel.triggers.note.is_none());
    }

    /// The switch in the sheet's foot is the account's: it is kept at once,
    /// and what the note asks again for turns it off.
    #[test]
    fn asking_again_turns_the_switch_off() {
        let mut preferences = Preferences::default();
        preferences.trigger_order.skip_same = true;
        let mut world = world(
            at_life(&["Soul Warden", "Essence Warden"], 20, 20),
            preferences,
        );
        world.run_system_once(keep_up).unwrap();
        world.run_system_once(keep_up).unwrap();
        assert_eq!(
            world
                .resource::<Duel>()
                .triggers
                .note
                .as_ref()
                .expect("a note")
                .by,
            [Answered::Same]
        );
        world.resource_scope(|world, mut prefs: Mut<Prefs>| {
            ask_again(&mut world.resource_mut::<Duel>(), Some(&mut prefs));
        });
        assert!(!memory(&world).skip_same);
    }

    /// A world whose account keeps this order of the two cards for ever, with
    /// an empty book, and the question asked.
    fn ruled(first: &str, then: &str, duel: Duel) -> World {
        let mut preferences = Preferences::default();
        preferences.trigger_order.rules.lay(rule_of(first, then));
        let mut world = world(duel, preferences);
        world.resource_mut::<Duel>().triggers.book = Some(Book::default());
        world
    }

    fn runs_of(world: &mut World, frames: usize) {
        for _ in 0..frames {
            world.run_system_once(keep_up).unwrap();
        }
    }

    fn sent(world: &World) -> usize {
        world.resource::<Duel>().outbox().len()
    }

    /// How many questions the book says a rule has answered.
    fn answered(world: &World) -> u64 {
        let duel = world.resource::<Duel>();
        let game = game(duel).expect("a game");
        let book = duel.triggers.book().expect("a book");
        book.counted(&game, &[]).answered.1
    }

    /// The host sends the same question again with every later view: the rule
    /// has answered it, and neither answers nor counts a second time.
    #[test]
    fn the_same_question_in_a_later_view_is_answered_already() {
        let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
        runs_of(&mut world, 2);
        assert_eq!((sent(&world), answered(&world)), (1, 1));
        for _ in 0..3 {
            let mut duel = world.resource_mut::<Duel>();
            duel.view.as_mut().expect("a view").seq += 1;
            runs_of(&mut world, 2);
            assert_eq!((sent(&world), answered(&world)), (1, 1));
            assert!(world.resource::<Duel>().triggers.goes_unseen());
        }
        // Another one with the same handles is another question.
        let mut duel = world.resource_mut::<Duel>();
        let view = duel.view.as_mut().expect("a view");
        view.seq += 1;
        view.trigger_order[0].about_object = Some(ObjectId::new(77, 0));
        runs_of(&mut world, 2);
        assert_eq!((sent(&world), answered(&world)), (2, 2));
    }

    /// An answer that comes to nothing leaves the question to the player: it
    /// is shown, and the rule stays out of it.
    #[test]
    fn a_question_that_stands_too_long_is_shown() {
        let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
        world.init_resource::<Time>();
        runs_of(&mut world, 2);
        assert!(world.resource::<Duel>().triggers.goes_unseen());
        for (seconds, unseen) in [(ANSWER_SECS - 0.5, true), (1.0, false), (9.0, false)] {
            world
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f32(seconds));
            world.run_system_once(keep_the_book).unwrap();
            runs_of(&mut world, 2);
            let duel = world.resource::<Duel>();
            assert_eq!(duel.triggers.goes_unseen(), unseen, "{seconds}");
            assert!(duel.trigger_sheet.is_some());
            assert_eq!((sent(&world), answered(&world)), (1, 1));
        }
        // The player's own answer goes out, and the question is counted once.
        answer(&mut world);
        runs_of(&mut world, 1);
        assert_eq!((sent(&world), answered(&world)), (2, 1));
    }

    /// With the connection gone nothing is sent, and nothing is said to have
    /// been: the rule answers once it is back.
    #[test]
    fn a_rule_waits_for_the_connection() {
        let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
        world.resource_mut::<Duel>().link_note = Some(baylee_client_core::reconnect::link_note());
        runs_of(&mut world, 3);
        assert_eq!((sent(&world), answered(&world)), (0, 0));
        let duel = world.resource::<Duel>();
        assert!(duel.triggers.note.is_none() && !duel.triggers.goes_unseen());
        world.resource_mut::<Duel>().link_note = None;
        runs_of(&mut world, 3);
        assert_eq!((sent(&world), answered(&world)), (1, 1));
        assert!(world.resource::<Duel>().triggers.note.is_some());

        // What the player has moved meanwhile is theirs, and so is the answer.
        let mut world = ruled(ANKH, GEOPEDE, at_life(&[ANKH, GEOPEDE], 20, 20));
        world.resource_mut::<Duel>().link_note = Some(baylee_client_core::reconnect::link_note());
        runs_of(&mut world, 1);
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
        world.resource_mut::<Duel>().link_note = None;
        runs_of(&mut world, 2);
        assert_eq!(sent(&world), 0);
        answer(&mut world);
        runs_of(&mut world, 1);
        assert_eq!((sent(&world), answered(&world)), (1, 0));
        assert!(world.resource::<Duel>().triggers.note.is_none());
    }

    fn with_seconds_left(world: &mut World, seconds: f32) {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let left = (seconds * 1000.0) as u32;
        world.resource_mut::<Duel>().clock.sync(Some(left), true);
    }

    /// Just before the clock runs out the order on show goes, and not the one
    /// the triggers came in. It teaches nothing and lays no rule, whatever
    /// the reach stands on, and is nobody's order in the counts.
    #[test]
    fn the_order_on_show_is_sent_before_the_clock_runs_out() {
        let mut world = world(at_life(&[ANKH, GEOPEDE], 20, 20), Preferences::default());
        world.resource_mut::<Duel>().triggers.book = Some(Book::default());
        with_seconds_left(&mut world, 30.0);
        runs_of(&mut world, 1);
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Came));
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
        assert!(choose_reach(
            &mut world.resource_mut::<Duel>(),
            Reach::Always
        ));
        let shown = pile(&world);
        runs_of(&mut world, 2);
        assert_eq!(sent(&world), 0, "there is time");
        assert_eq!(at_zero(world.resource::<Duel>()), Some(AtZero::Shown));
        with_seconds_left(&mut world, BEFORE_ZERO - 0.1);
        runs_of(&mut world, 4);
        assert_eq!(
            world.resource::<Duel>().outbox(),
            [PlayerAction::Arrange { piles: vec![shown] }]
        );
        assert!(memory(&world).is_empty());
        assert_eq!(rules_here(world.resource::<Duel>()), 0);
        assert_eq!(answered(&world), 0);
        assert!(world.resource::<Duel>().triggers.note.is_none());
    }

    /// What the clock could not send is not the clock's: with the connection
    /// back the player's own answer is theirs, and is kept as they say.
    #[test]
    fn what_could_not_be_sent_leaves_the_answer_to_the_player() {
        let mut world = world(at_life(&[ANKH, GEOPEDE], 20, 20), Preferences::default());
        runs_of(&mut world, 1);
        world.resource_mut::<Duel>().link_note = Some(baylee_client_core::reconnect::link_note());
        with_seconds_left(&mut world, 0.4);
        runs_of(&mut world, 3);
        assert_eq!(sent(&world), 0);
        with_seconds_left(&mut world, 30.0);
        world.resource_mut::<Duel>().link_note = None;
        assert!(choose_reach(
            &mut world.resource_mut::<Duel>(),
            Reach::Always
        ));
        answer(&mut world);
        runs_of(&mut world, 2);
        assert_eq!(sent(&world), 1);
        assert!(!memory(&world).is_empty(), "the player's rule was not laid");
    }

    /// Where the order on show gives the game away the clock is let run out,
    /// and the sheet says so; without a clock there is nothing to say.
    #[test]
    fn the_clock_never_sends_an_order_that_gives_the_game_away() {
        let mut world = world(at_life(&[ANKH, GEOPEDE], 2, 1), Preferences::default());
        runs_of(&mut world, 1);
        assert_eq!(at_zero(world.resource::<Duel>()), None);
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
        with_seconds_left(&mut world, 0.4);
        runs_of(&mut world, 3);
        assert_eq!(at_zero(world.resource::<Duel>()), Some(AtZero::Offered));
        assert_eq!(sent(&world), 0);
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Suggested));
        runs_of(&mut world, 1);
        assert_eq!(sent(&world), 1);
    }

    /// Triggers of a player this one decides for are asked about every time,
    /// and nothing is kept or counted of them, whatever the account allows.
    #[test]
    fn anothers_triggers_are_always_asked_about_and_never_kept() {
        let mut duel = at_life(&[ANKH, GEOPEDE], 20, 20);
        let view = duel.view.as_mut().expect("a view");
        view.awaiting = Some(ME);
        view.decision_player = Some(THEM);
        let mut world = ruled(ANKH, GEOPEDE, duel);
        {
            let mut prefs = world.resource_mut::<crate::prefs::Prefs>();
            let mut all = prefs.edit();
            all.trigger_order.skip_same = true;
            all.trigger_order.accept_known = true;
        }
        let before = memory(&world);
        runs_of(&mut world, 3);
        assert_eq!(sent(&world), 0);
        for reach in [Reach::Suggest, Reach::Game, Reach::Always] {
            assert!(!choose_reach(&mut world.resource_mut::<Duel>(), reach));
        }
        assert!(go(&mut world.resource_mut::<Duel>(), Way::Reverse));
        answer(&mut world);
        runs_of(&mut world, 1);
        assert_eq!(memory(&world), before);
        let duel = world.resource::<Duel>();
        assert_eq!(rules_here(duel), 0);
        let game = game(duel).expect("a game");
        let keys = [ANKH, GEOPEDE].map(|name| Some(TriggerKey::Card(card(name))));
        let book = duel.triggers.book().expect("a book");
        assert_eq!(book.counted(&game, &keys).in_all, 0);
    }

    /// A sheet whose question is over moves nothing, and lets go of the row
    /// in the player's hand all the same.
    #[test]
    fn nothing_moves_on_a_sheet_that_is_over() {
        let mut world = world(at_life(&[ANKH, GEOPEDE], 20, 20), Preferences::default());
        runs_of(&mut world, 1);
        let before = pile(&world);
        let mut duel = world.resource_mut::<Duel>();
        carry(&mut duel, Some(before[0]));
        duel.view.as_mut().expect("a view").trigger_order[0].twin = 9;
        assert!(!place(&mut duel, before[0], 1));
        assert!(!step(&mut duel, before[0], true));
        assert!(!walk(&mut duel, true) && !walk_to(&mut duel, 1));
        carry(&mut duel, None);
        let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
        assert!(sheet.desk.carried.is_empty());
        carry(&mut duel, Some(before[0]));
        let sheet = duel.trigger_sheet.as_ref().expect("the sheet");
        assert!(sheet.desk.carried.is_empty(), "nothing is taken up either");
        assert_eq!(pile(&world), before);
    }

    /// Presses a key through the client's own reader of the keyboard.
    fn types(world: &mut World, code: KeyCode, key: bevy::input::keyboard::Key) {
        use bevy::input::ButtonState;
        use bevy::input::keyboard::KeyboardInput;
        let mut pressed = ButtonInput::<KeyCode>::default();
        pressed.press(code);
        world.insert_resource(pressed);
        world.insert_resource(Messages::<KeyboardInput>::default());
        world.write_message(KeyboardInput {
            key_code: code,
            logical_key: key,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        world.run_system_once(crate::input::keyboard).unwrap();
    }

    /// Folded the order is out of sight, so no key changes it but the one
    /// that brings the sheet back.
    #[test]
    fn a_folded_sheet_takes_no_key_but_the_way_back() {
        use bevy::input::keyboard::Key;
        let letter = |c: &str| Key::Character(c.into());
        let mut world = world(
            asked(vec![egg_about(0, ME), egg_about(1, THEM)]),
            Preferences::default(),
        );
        world.init_resource::<crate::table::CameraRig>();
        world.init_resource::<crate::settings::ClientSettings>();
        world.run_system_once(keep_up).unwrap();
        types(&mut world, KeyCode::KeyR, letter("r"));
        let turned = pile(&world);
        types(&mut world, KeyCode::KeyR, letter("r"));
        let shown = pile(&world);
        assert_ne!(shown, turned, "open, R reverses");

        types(&mut world, KeyCode::KeyX, letter("x"));
        assert!(sheet(&world).desk.folded);
        let duel = &mut *world.resource_mut::<Duel>();
        let interaction = duel.interaction.as_mut().unwrap();
        interaction.focus_arrangement_on(shown[0]);
        interaction.toggle(shown[0]);
        for (code, key) in [
            (KeyCode::KeyR, letter("r")),
            (KeyCode::Digit2, letter("2")),
            (KeyCode::End, Key::End),
            (KeyCode::KeyM, letter("m")),
            (KeyCode::ArrowDown, Key::ArrowDown),
        ] {
            let reach = reach_of(sheet(&world), &shown);
            types(&mut world, code, key);
            assert_eq!(pile(&world), shown, "{code:?} moved a row out of sight");
            assert_eq!(reach_of(sheet(&world), &shown), reach, "{code:?}");
        }
        types(&mut world, KeyCode::KeyX, letter("x"));
        assert!(!sheet(&world).desk.folded);
    }
}
