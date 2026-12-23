//! Who sits where, and the teams spread around the table.

use super::lines::Reason;
use super::table::{Kind, Table};

/// Seats everybody as `order` says by who they are; they take their team,
/// what they start with and their fixed seat along.
pub(super) fn reseat(table: &mut Table, order: &[u8]) -> Option<()> {
    let from: Vec<usize> = order
        .iter()
        .map(|who| table.seat_of(*who).map(usize::from))
        .collect::<Option<_>>()?;
    let mut seen = from.clone();
    seen.sort_unstable();
    if !seen.iter().copied().eq(0..table.chairs.len()) {
        return None;
    }
    let chairs = from.iter().map(|&at| table.chairs[at].clone()).collect();
    table.setup.seats = from
        .iter()
        .map(|&at| table.setup.seats.get(at).cloned().unwrap_or_default())
        .collect();
    if let Some(places) = &mut table.places {
        let before = places.locked;
        places.locked = from
            .iter()
            .enumerate()
            .filter(|(_, at)| before & (1 << **at) != 0)
            .fold(0, |bits, (to, _)| bits | 1 << to);
    }
    table.chairs = chairs;
    Some(())
}

/// Whether two arrangements differ in more than which empty chair is which.
fn moves(table: &Table, order: &[u8]) -> bool {
    table.chairs.iter().zip(order).any(|(now, next)| {
        let empty = |who: u8| {
            table
                .chairs
                .iter()
                .any(|chair| chair.who == who && chair.kind == Kind::Nobody)
        };
        now.who != *next && !(empty(now.who) && empty(*next))
    })
}

pub(super) fn seats(table: &mut Table, order: &[u8]) -> Result<bool, Reason> {
    // Chairs added beside the seating keep their place at the end.
    let mut order = order.to_vec();
    for chair in &table.chairs {
        if !order.contains(&chair.who) {
            order.push(chair.who);
        }
    }
    if order.len() != table.chairs.len() {
        return Err(Reason::NoSeat);
    }
    if !moves(table, &order) {
        return Ok(false);
    }
    if table.places.is_none() {
        return Err(Reason::NoMoves);
    }
    let stays = |who: u8| {
        table
            .chairs
            .iter()
            .any(|chair| chair.who == who && !table.movable(chair))
    };
    if table
        .chairs
        .iter()
        .zip(&order)
        .any(|(now, next)| now.who != *next && (stays(now.who) || stays(*next)))
    {
        return Err(Reason::ModelStays);
    }
    reseat(table, &order).map(|()| true).ok_or(Reason::NoSeat)
}

/// The players of the teams by turns around the table: of all ways to lay
/// the teams out, one where the fewest teammates sit side by side and their
/// seats are the most even, the first team first. Within a team everybody
/// keeps their order. Empty chairs stay where they are, and so does whoever
/// the room does not move.
pub(super) fn spread(table: &mut Table) -> Result<bool, Reason> {
    let seated: Vec<usize> = (0..table.chairs.len())
        .filter(|&at| table.chairs[at].kind != Kind::Nobody)
        .collect();
    let side = |at: usize| match table.chairs[at].team {
        0 => ALONE,
        team => team,
    };
    let mut sides: Vec<u8> = seated.iter().map(|&at| side(at)).collect();
    let mut teams = sides.clone();
    teams.retain(|side| *side != ALONE);
    teams.sort_unstable();
    let players = teams.len();
    teams.dedup();
    // One side only, or nobody with a teammate.
    let count = teams.len() + seated.len() - players;
    if count < 2 || teams.len() == players {
        return Err(Reason::NoTeams);
    }
    let held: Vec<Option<u8>> = seated
        .iter()
        .map(|&at| (!table.movable(&table.chairs[at])).then(|| side(at)))
        .collect();
    let now = sides.clone();
    sides.sort_unstable();
    let mut best: Option<((usize, usize), Vec<u8>)> = None;
    loop {
        if held
            .iter()
            .zip(&sides)
            .all(|(held, side)| held.is_none_or(|h| h == *side))
        {
            let score = unevenness(&sides);
            if best.as_ref().is_none_or(|(least, _)| score < *least) {
                best = Some((score, sides.clone()));
            }
        }
        if !next_order(&mut sides) {
            break;
        }
    }
    let (_, sides) = best.ok_or(Reason::ModelStays)?;
    if sides == now {
        return Ok(false);
    }
    if table.places.is_none() {
        return Err(Reason::NoMoves);
    }
    let mut waiting: Vec<(u8, u8)> = seated
        .iter()
        .filter(|&&at| table.movable(&table.chairs[at]))
        .map(|&at| (side(at), table.chairs[at].who))
        .collect();
    let mut order: Vec<u8> = table.chairs.iter().map(|chair| chair.who).collect();
    for ((&at, next), held) in seated.iter().zip(&sides).zip(&held) {
        if held.is_none() {
            let first = waiting.iter().position(|(side, _)| side == next);
            order[at] = waiting.remove(first.ok_or(Reason::NoWay)?).1;
        }
    }
    reseat(table, &order).map(|()| true).ok_or(Reason::NoWay)
}

/// The side of whoever has no team: each of them is one of their own, and for
/// the look of a seating it does not matter which of them sits where.
const ALONE: u8 = 100;

/// How many teammates sit side by side around the table, then how unequal
/// the ways between teammates are.
fn unevenness(sides: &[u8]) -> (usize, usize) {
    let n = sides.len();
    let (mut beside, mut gaps) = (0, 0);
    for (at, side) in sides.iter().enumerate() {
        let gap = (1..n)
            .find(|step| *side != ALONE && sides[(at + step) % n] == *side)
            .unwrap_or(n);
        beside += usize::from(gap == 1);
        gaps += gap * gap;
    }
    (beside, gaps)
}

/// The next arrangement in order; false after the last.
fn next_order(sides: &mut [u8]) -> bool {
    let Some(at) = (1..sides.len()).rev().find(|&i| sides[i - 1] < sides[i]) else {
        return false;
    };
    let last = (at..sides.len())
        .rev()
        .find(|&i| sides[i] > sides[at - 1])
        .unwrap_or(at);
    sides.swap(at - 1, last);
    sides[at..].reverse();
    true
}
