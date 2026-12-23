//! What to keep within a total power (*Slaughter the Strong*): the most
//! valuable set of creatures whose powers fit.

use baylee_cards_dsl::{Filter, ZoneRef};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::CardTotal;
use baylee_view::PlayerView;

use crate::HeuristicAgent;

/// The largest total looked at. A real one is a small printed number, raised
/// only by powers below zero.
const LARGEST: i32 = 4096;

/// Which of `items`, each a power and a worth, are worth most together
/// without their powers adding up to more than `at_most`.
fn best(items: &[(i32, i64)], at_most: i32) -> Vec<bool> {
    let mut kept: Vec<bool> = items.iter().map(|(power, _)| *power <= 0).collect();
    let below = items.iter().map(|(power, _)| (*power).min(0)).sum::<i32>();
    let above = items.iter().map(|(power, _)| (*power).max(0)).sum::<i32>();
    let room = at_most.saturating_sub(below).min(above).min(LARGEST);
    let Ok(room) = usize::try_from(room) else {
        return kept;
    };
    let mut worth = vec![0_i64; room + 1];
    let mut taken: Vec<Vec<bool>> = Vec::with_capacity(items.len());
    for &(power, value) in items {
        let mut row = vec![false; room + 1];
        if power > 0
            && let Ok(power) = usize::try_from(power)
        {
            for total in (power..=room).rev() {
                let with = worth[total - power] + value;
                if with > worth[total] {
                    worth[total] = with;
                    row[total] = true;
                }
            }
        }
        taken.push(row);
    }
    let mut total = room;
    for (index, row) in taken.iter().enumerate().rev() {
        if row[total] {
            kept[index] = true;
            total -= usize::try_from(items[index].0).unwrap_or(0);
        }
    }
    kept
}

/// The answer to a question that states the most the chosen cards' weights
/// may add up to and nothing else about them.
pub(crate) fn answer(
    view: &PlayerView,
    options: &[ObjectId],
    max: u8,
    total: &CardTotal,
) -> Option<Vec<ObjectId>> {
    let at_most = total.at_most.filter(|_| total.at_least.is_none())?;
    let items: Vec<(i32, i64)> = options
        .iter()
        .zip(&total.weights)
        .map(|(id, weight)| {
            let worth = view
                .object(*id)
                .map_or(1, |o| HeuristicAgent::permanent_worth(view, o));
            (*weight, worth)
        })
        .collect();
    let kept: Vec<ObjectId> = options
        .iter()
        .zip(best(&items, at_most))
        .filter_map(|(id, kept)| kept.then_some(*id))
        .collect();
    (kept.len() <= usize::from(max) && total.fault(options, &kept).is_none()).then_some(kept)
}

impl HeuristicAgent {
    /// What `Effect::KeepTotalPowerAndSacrificeRest` is worth to this seat
    /// when everybody keeps the best they can.
    pub(crate) fn keep_within_power_net_worth(
        &self,
        view: &PlayerView,
        source: Option<ObjectId>,
        filter: &Filter,
        at_most: i32,
    ) -> i64 {
        let lost = |player: PlayerId| -> i64 {
            let items: Vec<(i32, i64)> = view
                .battlefield_of(player)
                .filter(|o| {
                    self.filter_matches(filter, view, o, ZoneRef::Battlefield, source)
                        != Some(false)
                })
                .map(|o| {
                    let power = i32::from(o.power.unwrap_or(0));
                    (power, Self::permanent_worth(view, o))
                })
                .collect();
            items
                .iter()
                .zip(best(&items, at_most))
                .filter_map(|((_, worth), kept)| (!kept).then_some(*worth))
                .sum()
        };
        view.seats
            .iter()
            .map(|seat| seat.player)
            .map(|player| {
                if self.hostile(player, view.seat) {
                    lost(player)
                } else if player == view.seat {
                    -lost(player)
                } else {
                    0
                }
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::best;

    #[test]
    fn the_most_valuable_set_within_the_total_is_kept() {
        // One of power 4 worth 5 against 2 + 2 worth 3 each.
        let kept = best(&[(4, 5), (2, 3), (2, 3)], 4);
        assert_eq!(kept, [false, true, true]);
        // A power below zero makes room, and is kept.
        let kept = best(&[(5, 9), (-1, 1), (3, 4)], 4);
        assert_eq!(kept, [true, true, false]);
        assert_eq!(best(&[(5, 9)], 4), [false]);
        assert_eq!(best(&[(0, 1), (5, 9)], -1), [true, false]);
    }
}
