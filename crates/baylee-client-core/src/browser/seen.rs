//! Which cards of a pile came since the player last looked at it.

use super::zone::objects_in;
use super::{BrowseZone, Browser, ObjectId, PlayerView};
use std::collections::{BTreeMap, BTreeSet};

/// What lay in each public pile when the player last had it open.
///
/// Kept beside the sheet and not in it: what a player has seen outlives the
/// question the sheet is up for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    piles: BTreeMap<BrowseZone, BTreeSet<ObjectId>>,
    /// The piles open now, which are written down when they are left.
    open: BTreeSet<BrowseZone>,
}

impl Seen {
    /// Follows the sheet: a pile that is no longer shown is written down as
    /// it lies. Whether anything was.
    pub fn follow(&mut self, browser: &Browser, view: &PlayerView) -> bool {
        let open: BTreeSet<BrowseZone> = if browser.is_open() {
            browser
                .zones(view)
                .into_iter()
                .filter(|zone| is_public(*zone) && browser.shows(*zone))
                .collect()
        } else {
            BTreeSet::new()
        };
        let mut wrote = false;
        for zone in self.open.difference(&open) {
            let lies = objects_in(view, *zone).iter().map(|it| it.id).collect();
            self.piles.insert(*zone, lies);
            wrote = true;
        }
        self.open = open;
        wrote
    }

    /// Whether `card` came to `zone` since the player last looked there. A
    /// pile never looked at has nothing new in it: all of it would be.
    #[must_use]
    pub fn is_new(&self, zone: BrowseZone, card: ObjectId) -> bool {
        self.piles
            .get(&zone)
            .is_some_and(|seen| !seen.contains(&card))
    }
}

/// The piles that lie open for everyone and stay.
const fn is_public(zone: BrowseZone) -> bool {
    matches!(
        zone,
        BrowseZone::Graveyard(_) | BrowseZone::Exile(_) | BrowseZone::Command(_)
    )
}
