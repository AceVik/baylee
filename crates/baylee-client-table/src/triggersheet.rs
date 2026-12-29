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
use baylee_client_core::triggerorder::book::Book;
use baylee_client_core::triggerorder::rule::{NoRule, Reach, Rule, Rules};
use baylee_client_core::triggerorder::sheet::{self, Pressing, Ruled, Sheet};
use baylee_client_core::triggerorder::ways::Way;
use baylee_core::ids::{ObjectId, PlayerId};
use bevy::prelude::*;

/// The document this device keeps beside its settings. It is never sent.
const FILE: &str = "trigger-orders.json";

/// How long the note about a rule stands.
const NOTE_SECS: f32 = 6.0;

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

/// The note over the table: how many triggers were sorted without asking.
#[derive(Clone, PartialEq, Debug)]
pub struct Note {
    /// Triggers sorted, in every question of this turn.
    pub triggers: usize,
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
    /// Who sent the answer that is on its way, where it was not the player.
    by: Option<Answered>,
    /// The question whose answer is on its way.
    sent: Option<Sent>,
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
#[derive(Clone, Copy)]
struct Sent {
    /// The view that asked.
    seq: u64,
    /// The player was not asked.
    unasked: bool,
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
        matches!(self.sent, Some(Sent { unasked: true, .. }))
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
        if duel.triggers.lit != Lit::default() {
            duel.triggers.lit = Lit::default();
        }
        return;
    }
    if let Some(sent) = duel.triggers.sent {
        // The question stands until the table moves on. Its answer is given
        // once, and where it was refused the player decides on the sheet.
        let stands = duel.view.as_ref().is_some_and(|view| view.seq == sent.seq);
        if stands && duel.last_error.is_none() {
            return;
        }
        duel.triggers.sent = None;
        if !stands {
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
        return;
    }
    let none = Book::default();
    let book = duel.triggers.book().unwrap_or(&none);
    let Some(sheet) = Sheet::of(view, statics, &prefs.all().trigger_order, book) else {
        return;
    };
    let (order, by) = match sheet.ruled() {
        Ruled::Answers { reach, rule, order } => {
            (order.clone(), Some(Answered::Rule(*reach, rule.clone())))
        }
        // A rule that would lose the game asks, and so does everything else
        // the player allowed.
        Ruled::Held { .. } => (sheet.suggested().to_vec(), None),
        Ruled::Silent => (
            sheet.suggested().to_vec(),
            if sheet.goes_unasked() {
                Some(Answered::Taught)
            } else {
                sheet.skips_same().then_some(Answered::Same)
            },
        ),
    };
    if let Some(interaction) = duel.interaction.as_mut() {
        interaction.start_arrangement(sheet.suggested());
        interaction.rearrange(&order);
    }
    duel.trigger_sheet = Some(sheet);
    if by.is_some()
        && let Some(action) = duel.interaction.as_ref().and_then(Interaction::confirm)
    {
        duel.triggers.by = by;
        duel.submit(action);
    }
}

/// What the player's answer leaves behind: pairs or a rule, as far as they
/// said it should reach, and a count on this device.
fn file_the_answer(duel: &mut Duel, prefs: &mut Prefs) {
    let chosen = duel.trigger_answer.take();
    let by = duel.triggers.by.take();
    // The sheet stands until the table moves on.
    let (Some(chosen), Some(sheet), Some(game), Some(seq)) = (
        chosen,
        duel.trigger_sheet.clone(),
        game(duel),
        duel.view.as_ref().map(|view| view.seq),
    ) else {
        return;
    };
    // A second press on the way is the same answer.
    if duel.triggers.sent.is_some_and(|sent| sent.seq == seq) {
        return;
    }
    duel.triggers.sent = Some(Sent {
        seq,
        unasked: by.is_some(),
    });
    if by.is_none() {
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
    let brought = sheet.brings(&chosen);
    duel.triggers.change(|book| {
        book.count(&game, &abilities, by.is_some(), brought);
        true
    });
    if let Some(by) = by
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
                by: Vec::new(),
                turn,
                left: 0.0,
            });
        note.triggers += chosen.len();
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
    // The clock runs past change detection: only its end is a change.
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
    if gives_away(duel) || reach.rules() && rule_now(duel).is_none_or(|rule| rule.is_err()) {
        return false;
    }
    let Some(sheet) = duel.trigger_sheet.as_mut() else {
        return false;
    };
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
    let changed = rearrange(duel, order);
    if changed && let Some(sheet) = duel.trigger_sheet.as_mut() {
        sheet.desk.steps = sheet.desk.steps.wrapping_add(1);
    }
    changed
}

/// Stands `card`'s row at this place among the rows.
pub fn place(duel: &mut Duel, card: ObjectId, to: usize) -> bool {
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

    /// Whatever the totals, what a rule sends never loses a game another
    /// order keeps, nor misses a win; where it would, the sheet stands and
    /// says that it was held back.
    #[test]
    fn a_rule_never_answers_with_an_order_that_gives_the_game_away() {
        let (mut sent, mut held) = (0, 0);
        for always in [true, false] {
            for (first, then) in [(ANKH, GEOPEDE), (GEOPEDE, ANKH)] {
                let rule = rule_of(first, then);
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
                    let order = pile(&world);
                    let sheet = sheet(&world);
                    assert_eq!(sheet.gives_away(&order), None, "{first} at {mine}:{theirs}");
                    if world.resource::<Duel>().trigger_answer.is_some() {
                        sent += 1;
                        assert!(matches!(sheet.ruled(), Ruled::Answers { .. }));
                    } else {
                        held += 1;
                        assert!(matches!(sheet.ruled(), Ruled::Held { .. }));
                        assert_eq!(order, sheet.suggested());
                    }
                }
            }
        }
        assert!(sent > 0 && held > 0, "{sent} sent, {held} held");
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
}
