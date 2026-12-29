//! What an order leads to, row by row: the life, poison and cards of every
//! player concerned, and who falls on the way.
//!
//! It adds up what [`Facts`](super::facts::Facts) is certain of and claims
//! nothing else. A row that still waits for a target, a mode or a yes is
//! marked open and not guessed at; what the triggers set off in their turn is
//! not in it either. State-based actions are checked between resolutions, so
//! a player who falls at one row is out for every row below it, and once the
//! asking player is out, or alone, the game is over and the rest never
//! resolves.

use super::facts::{Change, Total};
use super::outcome::Totals;
use super::{Table, Waiting};
use baylee_core::ids::PlayerId;

/// One player at one row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Moved {
    /// Who.
    pub who: PlayerId,
    /// Life gained or lost here.
    pub life: i64,
    /// Poison counters given here.
    pub poison: i64,
    /// Cards drawn here.
    pub cards: i64,
    /// Life after it.
    pub life_after: i64,
    /// Poison counters after it.
    pub poison_after: i64,
    /// Whether this row puts the player out of the game.
    pub falls: bool,
}

impl Moved {
    const fn counts(&self) -> bool {
        self.life != 0 || self.poison != 0 || self.cards != 0 || self.falls
    }
}

/// One row of the sheet, copies and all.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Step {
    /// What it does to the players it is certain about, the asking player
    /// first.
    pub moved: Vec<Moved>,
    /// Something about it is still to be decided.
    pub open: bool,
    /// The game is over before it resolves.
    pub never: bool,
}

/// How the game stands once the whole order has resolved.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Ending {
    /// It goes on.
    #[default]
    GoesOn,
    /// The asking player's side has won.
    Won,
    /// The asking player is out.
    Lost,
    /// Everybody falls together.
    Drawn,
}

/// What an order leads to.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Forecast {
    /// The rows, the first to resolve first.
    pub steps: Vec<Step>,
    /// Every player it changes something for, summed up.
    pub total: Vec<Moved>,
    /// How many triggers are open, every copy counted, as the foot counts them.
    pub open: usize,
    /// How it ends.
    pub ending: Ending,
}

/// Runs an order of rows, each a list of places in the question, through the
/// totals. `open` says which triggers still wait for a decision.
#[must_use]
pub fn run(waiting: &[Waiting], open: &[bool], table: &Table, rows: &[Vec<usize>]) -> Forecast {
    let mut standing: Vec<Totals> = table.players.iter().map(Totals::of).collect();
    let mut gone = vec![false; standing.len()];
    let mut sums: Vec<Moved> = table
        .players
        .iter()
        .zip(&standing)
        .map(|(player, totals)| none(player.seat, totals))
        .collect();
    let mut forecast = Forecast::default();
    for row in rows {
        let undecided = row
            .iter()
            .filter(|at| open.get(**at).copied().unwrap_or_default())
            .count();
        let mut step = Step {
            open: undecided > 0,
            never: forecast.ending != Ending::GoesOn,
            moved: Vec::new(),
        };
        let mut here: Vec<Moved> = table
            .players
            .iter()
            .zip(&standing)
            .map(|(player, totals)| none(player.seat, totals))
            .collect();
        for at in row {
            if forecast.ending != Ending::GoesOn {
                break;
            }
            for change in &waiting[*at].facts.changes {
                let Some(seat) = table.players.iter().position(|p| p.seat == change.who) else {
                    continue;
                };
                if gone[seat] {
                    continue;
                }
                standing[seat].apply(change.what, 1);
                note(&mut here[seat], *change);
                note(&mut sums[seat], *change);
            }
            for (seat, totals) in standing.iter().enumerate() {
                if totals.out() && !gone[seat] {
                    gone[seat] = true;
                    here[seat].falls = true;
                    sums[seat].falls = true;
                }
            }
            forecast.ending = ending(table, &standing, &gone);
        }
        for (seat, totals) in standing.iter().enumerate() {
            here[seat].life_after = totals.life;
            here[seat].poison_after = totals.poison;
            sums[seat].life_after = totals.life;
            sums[seat].poison_after = totals.poison;
        }
        step.moved = mine_first(here, table.me);
        if !step.never {
            forecast.open += undecided;
        }
        forecast.steps.push(step);
    }
    forecast.total = mine_first(sums, table.me);
    forecast
}

const fn none(who: PlayerId, totals: &Totals) -> Moved {
    Moved {
        who,
        life: 0,
        poison: 0,
        cards: 0,
        life_after: totals.life,
        poison_after: totals.poison,
        falls: false,
    }
}

fn note(moved: &mut Moved, change: Change) {
    match change.what {
        Total::Life(by) => moved.life += i64::from(by),
        Total::Poison(by) => moved.poison += i64::from(by),
        Total::Draws(cards) => moved.cards += i64::from(cards),
        Total::Loses | Total::Wins => {}
    }
}

fn mine_first(moved: Vec<Moved>, me: PlayerId) -> Vec<Moved> {
    let mut moved: Vec<Moved> = moved.into_iter().filter(Moved::counts).collect();
    moved.sort_by_key(|one| one.who != me);
    moved
}

fn ending(table: &Table, standing: &[Totals], gone: &[bool]) -> Ending {
    let mut me_out = false;
    let mut won = false;
    let mut against = 0;
    let mut against_out = 0;
    for ((player, totals), gone) in table.players.iter().zip(standing).zip(gone) {
        if player.seat == table.me {
            me_out = *gone;
            won = totals.won;
        } else if !player.ally {
            against += 1;
            against_out += usize::from(*gone);
        }
    }
    match (me_out, won || (against > 0 && against == against_out)) {
        (true, true) => Ending::Drawn,
        (true, false) => Ending::Lost,
        (false, true) => Ending::Won,
        (false, false) => Ending::GoesOn,
    }
}

#[cfg(test)]
mod tests {
    use super::super::Standing;
    use super::super::facts::Facts;
    use super::*;

    const ME: PlayerId = PlayerId::new(0);
    const THEM: PlayerId = PlayerId::new(1);

    fn table(mine: i32, theirs: i32) -> Table {
        let player = |seat, life| Standing {
            seat,
            life,
            poison: 0,
            library: 30,
            ally: seat == ME,
        };
        Table {
            me: ME,
            players: vec![player(THEM, theirs), player(ME, mine)],
        }
    }

    fn trigger(changes: &[(PlayerId, Total)]) -> Waiting {
        Waiting {
            key: None,
            source: None,
            twin: 0,
            facts: Facts {
                changes: changes
                    .iter()
                    .map(|(who, what)| Change {
                        who: *who,
                        what: *what,
                    })
                    .collect(),
                ..Facts::default()
            },
        }
    }

    #[test]
    fn every_row_says_where_it_leaves_the_players() {
        let waiting = [
            trigger(&[(ME, Total::Life(1))]),
            trigger(&[(THEM, Total::Life(-2)), (ME, Total::Draws(1))]),
        ];
        let run = run(
            &waiting,
            &[false, true],
            &table(20, 20),
            &[vec![0], vec![1]],
        );
        assert_eq!(run.steps[0].moved.len(), 1);
        assert_eq!(
            (run.steps[0].moved[0].life, run.steps[0].moved[0].life_after),
            (1, 21)
        );
        assert_eq!(run.steps[1].moved[0].who, ME, "the player first");
        assert_eq!(run.steps[1].moved[0].cards, 1);
        assert_eq!(run.steps[1].moved[1].life_after, 18);
        assert_eq!(run.open, 1);
        assert_eq!(run.total.len(), 2);
        assert_eq!(run.ending, Ending::GoesOn);
    }

    #[test]
    fn copies_in_one_row_are_open_one_by_one() {
        let waiting = [trigger(&[]), trigger(&[]), trigger(&[])];
        let rows = [vec![0, 1], vec![2]];
        let run = run(&waiting, &[true, true, false], &table(20, 20), &rows);
        assert!(run.steps[0].open && !run.steps[1].open);
        assert_eq!(run.open, 2);
    }

    #[test]
    fn the_game_ends_at_the_row_that_ends_it() {
        let hit = |who| trigger(&[(who, Total::Life(-2))]);
        let waiting = [hit(ME), hit(THEM)];
        let table = table(2, 2);
        let lost = run(&waiting, &[false; 2], &table, &[vec![0], vec![1]]);
        assert_eq!(lost.ending, Ending::Lost);
        assert!(lost.steps[0].moved[0].falls);
        assert!(lost.steps[1].never && lost.steps[1].moved.is_empty());
        assert_eq!(lost.total.len(), 1, "what never resolves is not summed up");
        let won = run(&waiting, &[false; 2], &table, &[vec![1], vec![0]]);
        assert_eq!(won.ending, Ending::Won);
    }
}
