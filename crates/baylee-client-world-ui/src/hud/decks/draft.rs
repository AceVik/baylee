//! Unsaved changes stay in their own slot for this character. A server
//! projection clears only changes it actually confirms.
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Character, Command,
    decks::{self, CARDS, Counts},
};
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Edit {
    Select(u8),
    Add(u8),
    Cut(u8),
    Restore,
    Revert,
    Save,
}

#[derive(Default)]
pub(crate) struct Draft {
    owner: Option<Uuid>,
    selected: Option<u8>,
    changes: [Option<Counts>; 3],
    submitted: [Option<(u64, Counts)>; 3],
    pub(crate) revision: u64,
}

fn saved(me: &Character, slot: u8) -> Counts {
    me.decks[usize::from(slot)]
        .as_slice()
        .try_into()
        .unwrap_or_else(|_| decks::starter(slot, me.earned).expect("known Adventure slot"))
}

impl Draft {
    pub(crate) fn sync(&mut self, me: &Character) {
        if self.owner != Some(me.id) {
            *self = Self {
                owner: Some(me.id),
                ..Self::default()
            };
        }
        for (slot, (change, submitted)) in
            (0u8..).zip(self.changes.iter_mut().zip(&mut self.submitted))
        {
            if change.is_none() {
                continue;
            }
            let confirmed = saved(me, slot);
            if submitted.is_some_and(|(revision, list)| me.revision > revision && list == confirmed)
            {
                *submitted = None;
            }
            // Until the last save arrives even an edit back to the old list
            // is a new choice, e.g. Restore immediately after Save.
            if submitted.is_none() && *change == Some(confirmed) {
                *change = None;
            }
        }
    }

    pub(crate) fn follow_active(&mut self) {
        self.selected = None;
    }

    pub(super) fn slot(&self, me: &Character) -> u8 {
        self.selected.unwrap_or(me.starter)
    }

    pub(super) fn dirty(&self, slot: u8) -> bool {
        self.changes[usize::from(slot)].is_some()
    }

    pub(super) fn counts(&self, me: &Character) -> Counts {
        let slot = self.slot(me);
        self.changes[usize::from(slot)].unwrap_or_else(|| saved(me, slot))
    }

    pub(crate) fn perform(&mut self, client: &mut WorldClient, edit: Edit) {
        let Some(view) = client.view.as_deref() else {
            return;
        };
        let me = &view.me;
        if self.owner != Some(me.id) || view.battling || view.paused || view.proposal.is_some() {
            return;
        }
        let slot = self.slot(me);
        let at = usize::from(slot);
        let mut counts = self.counts(me);
        match edit {
            Edit::Select(i) => {
                if usize::from(i) < self.changes.len() {
                    self.selected = Some(i);
                }
            }
            Edit::Revert => {
                self.changes[at] = None;
                self.submitted[at] = None;
            }
            Edit::Restore => self.changes[at] = decks::starter(slot, me.earned),
            Edit::Add(i) | Edit::Cut(i) => {
                let i = usize::from(i);
                if i >= CARDS.len() {
                    return;
                }
                if matches!(edit, Edit::Add(_)) {
                    let owned = decks::collection(me.earned, me.victories);
                    if counts[i] >= owned[i] || total(&counts) >= *decks::SIZE.end() {
                        return;
                    }
                    counts[i] += 1;
                } else {
                    counts[i] = counts[i].saturating_sub(1);
                }
                self.changes[at] = Some(counts);
            }
            Edit::Save => {
                if !decks::valid_counts(&counts, me.earned, me.victories) {
                    return;
                }
                let command = if self.dirty(slot) {
                    self.submitted[at] = Some((me.revision, counts));
                    let counts = if Some(counts) == decks::starter(slot, me.earned) {
                        Vec::new()
                    } else {
                        counts.to_vec()
                    };
                    Command::SaveDeck { slot, counts }
                } else {
                    Command::UseDeck(slot)
                };
                client.send(command);
                return;
            }
        }
        self.sync(me);
        self.revision = self.revision.wrapping_add(1);
    }
}

pub(super) fn total(counts: &Counts) -> usize {
    counts.iter().map(|&n| usize::from(n)).sum()
}
