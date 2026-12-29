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
    /// something away, and only the player may do that, or the table refused
    /// it once already.
    Offered,
    /// The same, and the player loses with the order they came in.
    Loses,
    /// The same, as far as is known.
    MayLose,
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

/// What became of an answer. Unless it is under way the player decides on the
/// sheet, and no rule answers for them again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Became {
    /// It is on its way.
    UnderWay,
    /// Nothing came of it in time. It may be there already, and another one
    /// would meet the next question.
    Late,
    /// The table said no, so the question still stands.
    Refused,
}

/// An answer the table has not shown yet.
struct Sent {
    /// What was asked. The same question comes with every new view.
    question: Question,
    /// The player was not asked.
    unasked: bool,
    /// Seconds since.
    waited: f32,
    /// What became of it.
    became: Became,
    /// The clock sent it.
    by_clock: bool,
}

impl Sent {
    fn is_for(&self, view: Option<&baylee_view::PlayerView>) -> bool {
        view.is_some_and(|view| self.question.stands_in(view))
    }

    /// Whether the clock may send the order on show once more: once, and only
    /// where the table refused what the player or a rule sent.
    const fn leaves_the_clock_a_turn(&self) -> bool {
        matches!(self.became, Became::Refused) && !self.by_clock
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
                became: Became::UnderWay,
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
        if sent.is_for(duel.view.as_ref()) {
            let became = match sent.became {
                Became::Refused => Became::Refused,
                _ if duel.last_error.is_some() => Became::Refused,
                Became::UnderWay if sent.waited < ANSWER_SECS => return,
                _ => Became::Late,
            };
            if became != sent.became
                && let Some(sent) = duel.triggers.sent.as_mut()
            {
                sent.became = became;
            }
        } else {
            duel.triggers.sent = None;
            duel.trigger_sheet = None;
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
    let comes = duel
        .triggers
        .sent
        .as_ref()
        .is_none_or(|sent| sent.became == Became::UnderWay || sent.leaves_the_clock_a_turn());
    if comes && !gives_away(duel) {
        return Some(AtZero::Shown);
    }
    let sheet = duel.trigger_sheet.as_ref();
    Some(match sheet.filter(|sheet| sheet.loses(sheet.offered())) {
        None => AtZero::Offered,
        Some(sheet) if sheet.is_certain() => AtZero::Loses,
        Some(_) => AtZero::MayLose,
    })
}

/// Sends the order on show just before the clock runs out, for what the
/// player sees is what they get.
fn beat_the_clock(duel: &mut Duel) {
    let its_turn = duel
        .triggers
        .sent
        .as_ref()
        .is_none_or(Sent::leaves_the_clock_a_turn);
    if its_turn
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
    let returned = before
        .is_some_and(|sent| sent.became != Became::UnderWay && sent.question == *sheet.question());
    // A second press on the way is the same answer.
    if !returned && before.is_some_and(|sent| sent.question == *sheet.question()) {
        return;
    }
    duel.triggers.sent = Some(Sent {
        question: sheet.question().clone(),
        unasked: matches!(sender, Sender::Unasked(_)),
        waited: 0.0,
        became: Became::UnderWay,
        by_clock: sender == Sender::Clock,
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
    if !returned && sender != Sender::Clock && sheet.is_own() {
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
                .map_or_else(String::new, |row| row.name.clone())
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
    if !sheet.is_own() && reach != Reach::Once {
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
pub(crate) mod tests;
