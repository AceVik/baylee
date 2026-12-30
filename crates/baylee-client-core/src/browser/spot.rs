//! Where the keyboard stands in the dialog while the search box has not got
//! it: on a row, or on one of the answers in the foot.
//!
//! A row can be stood on whether the question offers it or not, because every
//! card in the list can be read. Only an offered one can be taken.

use super::{BrowseZone, Browser};
use baylee_core::ids::ObjectId;
use baylee_view::PlayerView;

/// What the keyboard stands on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spot {
    /// A card in the list.
    Row(ObjectId),
    /// The button that takes nothing.
    Decline,
    /// The button that sends the answer.
    Send,
}

/// Which answers the foot has now.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Foot {
    /// Taking nothing is an answer.
    pub decline: bool,
    /// The answer is complete.
    pub send: bool,
}

impl Browser {
    /// What the keyboard stands on, unless it is in the search box.
    #[must_use]
    pub fn spot(&self) -> Option<Spot> {
        self.spot.filter(|_| !self.typing)
    }

    /// Puts the keyboard there and takes it from the search box.
    pub fn stand_on(&mut self, spot: Spot) {
        self.stop_typing();
        self.spot = Some(spot);
    }

    /// Walks `step` rows down the list as it is drawn (`order`), and stops at
    /// its ends. From anywhere else it comes onto the first row, or onto the
    /// row it left. Says which row it stands on now.
    pub fn walk(&mut self, order: &[ObjectId], step: isize) -> Option<ObjectId> {
        let last = order.len().checked_sub(1)?;
        let at = match self.spot {
            Some(Spot::Row(card)) => order.iter().position(|id| *id == card),
            _ => None,
        };
        let next = match at {
            Some(at) if self.typing => at,
            Some(at) => at.saturating_add_signed(step).min(last),
            None => 0,
        };
        self.stand_on(Spot::Row(order[next]));
        Some(order[next])
    }

    /// Shows the next pile alone, or the one before; all of them together is a
    /// stop on the way where no question has pinned one.
    pub fn next_pile(&mut self, view: &PlayerView, back: bool) {
        let mut stops: Vec<Option<BrowseZone>> = Vec::new();
        stops.extend(self.locked.is_none().then_some(None));
        stops.extend(self.zones(view).into_iter().map(Some));
        let now = self.peek.or(self.locked).or_else(|| self.alone());
        let count = stops.len();
        let next = match stops.iter().position(|stop| *stop == now) {
            Some(at) if back => (at + count - 1) % count,
            Some(at) => (at + 1) % count,
            None => 0,
        };
        if let Some(stop) = stops.get(next).copied().filter(|stop| *stop != now) {
            self.show(stop);
        }
    }

    /// From the search box to the list, to the answers and round again, or
    /// the other way. `boxed` says whether there is a search box.
    pub fn next_band(&mut self, order: &[ObjectId], foot: Foot, boxed: bool, back: bool) {
        let row = match self.spot {
            Some(Spot::Row(card)) if order.contains(&card) => Some(card),
            _ => order.first().copied(),
        };
        let mut bands: Vec<Option<Spot>> = Vec::with_capacity(4);
        bands.extend(boxed.then_some(None));
        bands.extend(row.map(|card| Some(Spot::Row(card))));
        bands.extend(foot.decline.then_some(Some(Spot::Decline)));
        bands.extend(foot.send.then_some(Some(Spot::Send)));
        if bands.is_empty() {
            return;
        }
        let now = self.spot();
        let at = bands.iter().position(|band| match (band, now) {
            (Some(Spot::Row(_)), Some(Spot::Row(_))) => true,
            (band, now) => *band == now,
        });
        let count = bands.len();
        let next = match at {
            Some(at) if back => (at + count - 1) % count,
            Some(at) => (at + 1) % count,
            None => 0,
        };
        match bands[next] {
            Some(spot) => self.stand_on(spot),
            None => self.start_typing(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards(n: u32) -> Vec<ObjectId> {
        (1..=n).map(|at| ObjectId::new(at, 0)).collect()
    }

    #[test]
    fn walking_goes_down_the_list_as_it_is_drawn_and_stops_at_its_ends() {
        let order = [cards(3)[2], cards(3)[0], cards(3)[1]];
        let mut dialog = Browser::default();
        dialog.start_typing();
        assert_eq!(dialog.spot(), None);
        assert_eq!(dialog.walk(&order, 1), Some(order[0]), "out of the box");
        assert_eq!(dialog.walk(&order, 1), Some(order[1]));
        assert_eq!(dialog.walk(&order, 9), Some(order[2]));
        assert_eq!(dialog.walk(&order, 1), Some(order[2]));
        dialog.start_typing();
        assert_eq!(dialog.walk(&order, 1), Some(order[2]), "back where it was");
        assert_eq!(dialog.walk(&order, -9), Some(order[0]));
        // The row went away: the walk begins again, and never on nothing.
        assert_eq!(dialog.walk(&order[1..], 1), Some(order[1]));
        assert_eq!(dialog.walk(&[], 1), None);
    }

    #[test]
    fn the_bands_go_round_both_ways_and_skip_what_is_not_there() {
        let order = cards(2);
        let both = Foot {
            decline: true,
            send: true,
        };
        let mut dialog = Browser::default();
        dialog.start_typing();
        let mut seen = Vec::new();
        for _ in 0..4 {
            dialog.next_band(&order, both, true, false);
            seen.push(dialog.spot());
        }
        let row = Some(Spot::Row(order[0]));
        assert_eq!(seen, [row, Some(Spot::Decline), Some(Spot::Send), None]);
        assert!(dialog.is_typing());
        dialog.next_band(&order, Foot::default(), true, true);
        assert_eq!(dialog.spot(), row);
        dialog.next_band(&order, Foot::default(), false, true);
        assert_eq!(dialog.spot(), row, "nowhere else to go");
    }
}
