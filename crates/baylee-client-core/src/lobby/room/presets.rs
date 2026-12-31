//! Host-only changes to starting positions. A batch is validated as a
//! whole before touching the local draft. Saving still takes a separate press.
use super::{Lobby, RoomSeatSetup, RoomSetup};
use crate::assistant::{self, DeckPlan};
use crate::deckbuilder::PoolCard;

pub(super) fn permanent(c: &PoolCard) -> bool {
    c.kinds.iter().any(|k| {
        matches!(
            k.as_str(),
            "Creature" | "Artifact" | "Enchantment" | "Land" | "Planeswalker" | "Battle"
        )
    })
}

/// Edits available in the room. No account, password, model, pairing or
/// board control action can be represented in a proposal.
#[derive(Clone, Debug)]
pub enum StartChange {
    /// Apply life per seat, optionally adding the five basic lands. Mulligans
    /// are a rule of the entire room and need every chair selected.
    Rules {
        /// Starting life override, if requested.
        life: Option<i32>,
        /// A shared opening redraw count.
        mulligans: Option<u8>,
        /// One of each basic land.
        lands: bool,
    },
    /// Add one entry per physical copy, leaving existing counters in place.
    Add(Vec<String>),
    /// Copy an entire position including printing choices and counters.
    Copy(usize),
    /// Return the selected seats to the room defaults.
    Reset,
}

impl StartChange {
    /// Calculate the candidate, including the scope checks, without changing
    /// the editor. Each bit in the mask is one zero-based seat.
    #[must_use]
    pub fn preview(&self, before: &RoomSetup, chairs: usize, mask: u8) -> Option<RoomSetup> {
        if !(2..=8).contains(&chairs) || mask == 0 || usize::from(mask) >= 1 << chairs {
            return None;
        }
        let all = usize::from(mask) == (1 << chairs) - 1;
        let mut next = before.clone();
        next.seats.resize_with(chairs, RoomSeatSetup::default);
        let source = if let Self::Copy(at) = self {
            Some(next.seats.get(*at)?.clone())
        } else {
            None
        };
        for (i, seat) in next.seats.iter_mut().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            match self {
                Self::Rules {
                    life,
                    mulligans,
                    lands,
                } => {
                    if let Some(n) = life {
                        if all {
                            next.starting_life = *n;
                            seat.life = None;
                        } else {
                            seat.life = Some(*n);
                        }
                    }
                    if let Some(n) = mulligans {
                        if !all {
                            return None;
                        }
                        next.free_mulligans = *n;
                    }
                    // The mode deals them to everybody already.
                    if *lands && !next.modes.five_lands {
                        seat.permanents.extend(
                            ["Forest", "Island", "Mountain", "Plains", "Swamp"].map(str::to_owned),
                        );
                    }
                }
                Self::Reset => *seat = RoomSeatSetup::default(),
                Self::Copy(_) => seat.clone_from(source.as_ref()?),
                Self::Add(cards) => seat.permanents.extend_from_slice(cards),
            }
        }
        next.validate(chairs).ok()?;
        Some(next)
    }
}

impl Lobby {
    /// Resolve every suggested permanent against the same local registry as
    /// the manual editor. Reject an incomplete answer as one unit.
    #[must_use]
    pub fn starting_cards(&self, plan: &DeckPlan, text: &str) -> Option<StartChange> {
        let read = assistant::read_with_prints(plan, text, self.builder());
        if !read.skipped.is_empty() || read.document.cards.is_empty() {
            return None;
        }
        self.resolve_start(read.document.cards.iter().map(baylee_deckio::Card::row))
    }

    /// Accept exact deck rows without an assistant call. Only a comma before
    /// another quantity separates rows, preserving commas in legendary names.
    #[must_use]
    pub fn starting_list(&self, input: &str) -> Option<StartChange> {
        let mut rows = Vec::new();
        for line in input.split(['\n', ';']).filter(|s| !s.trim().is_empty()) {
            let mut start = 0;
            for (at, _) in line.match_indices(',') {
                if line[at + 1..]
                    .trim_start()
                    .split_once(' ')
                    .is_some_and(|(n, _)| n.parse::<u32>().is_ok())
                {
                    rows.push(baylee_core::deckrow::parse(&line[start..at]).ok()?);
                    start = at + 1;
                }
            }
            rows.push(baylee_core::deckrow::parse(&line[start..]).ok()?);
        }
        if rows.is_empty() || rows.len() > 32 {
            return None;
        }
        self.resolve_start(rows)
    }

    /// Resolve model-suggested card names against this client's own pool.
    /// Each name is a single copy, never a row with printing or count syntax.
    pub fn starting_names(&self, names: &[String]) -> Option<StartChange> {
        let cards = names
            .iter()
            .map(|name| {
                let slot = self.builder().slot_of(name)?;
                let card = self.builder().card(slot).filter(|c| permanent(c))?;
                Some(card.english_name.clone())
            })
            .collect::<Option<Vec<_>>>()?;
        (1..=32)
            .contains(&cards.len())
            .then_some(StartChange::Add(cards))
    }

    fn resolve_start(
        &self,
        rows: impl IntoIterator<Item = baylee_core::deckrow::Row>,
    ) -> Option<StartChange> {
        let mut cards = Vec::new();
        for mut row in rows {
            let count = usize::try_from(row.count).ok()?;
            if count == 0 || count > 32 - cards.len() {
                return None;
            }
            let named = self.builder().named(&row.name);
            let found = self
                .builder()
                .card(named.slot()?)
                .filter(|c| permanent(c))?;
            // A line naming its card by a flavor name keeps none of the
            // flavor print, as a deck row does.
            row.print = named.keeps(row.print);
            row.note = None;
            row.name.clone_from(&found.english_name);
            row.count = 1;
            let name = row.to_string().strip_prefix("1 ")?.to_owned();
            cards.extend(std::iter::repeat_n(name, count));
        }
        Some(StartChange::Add(cards))
    }

    /// Compare the preview's source to the current local draft before staging
    /// it. A changed room, chair count or draft requires another preview.
    pub fn stage_start(
        &mut self,
        id: &str,
        chairs: usize,
        before: &RoomSetup,
        next: RoomSetup,
    ) -> bool {
        let Some(draft) = self.room_edit.as_mut().filter(|d| d.host && d.id == id) else {
            return false;
        };
        if draft.update.chairs != chairs
            || &draft.update.setup != before
            || self.room_saving
            || next.validate(chairs).is_err()
            || !self
                .games
                .iter()
                .any(|g| g.id == id && g.yours && g.state == "waiting" && g.seats.len() == chairs)
        {
            return false;
        }
        draft.update.setup = next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::preset::StartingCounter;

    #[test]
    fn selected_seats_copy_whole_positions_and_never_partially_overflow() {
        let mut before = RoomSetup::default();
        before.seats.resize_with(8, RoomSeatSetup::default);
        before.seats[0] = RoomSeatSetup {
            life: Some(31),
            permanents: vec!["Forest".into()],
            counters: vec![vec![StartingCounter {
                kind: "charge".into(),
                amount: 2,
            }]],
        };
        let copied = StartChange::Copy(0)
            .preview(&before, 8, 0b1000_0010)
            .unwrap();
        assert_eq!(copied.seats[7], before.seats[0]);
        assert_eq!(copied.seats[1], before.seats[0]);
        assert_eq!(copied.seats[2], before.seats[2]);
        let rules = StartChange::Rules {
            life: Some(25),
            mulligans: Some(2),
            lands: true,
        };
        assert!(rules.preview(&before, 8, 1).is_none());
        let next = rules.preview(&before, 8, 255).unwrap();
        assert_eq!((next.starting_life, next.free_mulligans), (25, 2));
        assert_eq!(next.seats[0].counters, before.seats[0].counters);
        assert!(
            next.seats
                .iter()
                .all(|s| s.life.is_none() && s.permanents.len() >= 5)
        );
        // Where the mode deals the lands, the boards get none beside them.
        before.modes.five_lands = true;
        let moded = rules.preview(&before, 8, 255).unwrap();
        assert_eq!(moded.starting_life, 25);
        assert_eq!(moded.seats[0].permanents, ["Forest"]);
        assert!(moded.seats[1..].iter().all(|s| s.permanents.is_empty()));
        assert!(
            StartChange::Add(vec!["Forest".into(); 32])
                .preview(&before, 8, 255)
                .is_none()
        );
        assert!(StartChange::Reset.preview(&before, 8, 0).is_none());
        assert!(
            StartChange::Reset
                .preview(&RoomSetup::default(), 4, 16)
                .is_none()
        );
    }

    /// A starting permanent typed by its flavor name is the card, without
    /// the flavor print the line gave; its finish stays. A fixture pool.
    #[test]
    fn a_starting_card_named_by_its_flavor_name_drops_the_flavor_print() {
        let mut lobby = Lobby::default();
        lobby.builder_mut().set_pool(
            vec![PoolCard {
                index: 1,
                name: "Valakut, the Molten Pinnacle".into(),
                english_name: "Valakut, the Molten Pinnacle".into(),
                kinds: vec!["Land".into()],
                flavor_names: vec!["Volcano of Roku's Island".into()],
                ..PoolCard::default()
            }],
            false,
        );
        let Some(StartChange::Add(cards)) =
            lobby.starting_list("2 Volcano of Roku's Island (TLE) 61 *F*")
        else {
            panic!("the line names a pool card");
        };
        let expected = baylee_core::deckrow::Row {
            count: 1,
            name: "Valakut, the Molten Pinnacle".into(),
            print: baylee_core::deckrow::PrintChoice {
                finish: Some(baylee_core::preset::Finish::Foil),
                ..baylee_core::deckrow::PrintChoice::default()
            },
            note: None,
        }
        .to_string();
        let expected = expected.strip_prefix("1 ").expect("one copy");
        assert_eq!(cards, [expected, expected]);
        assert!(cards.iter().all(|c| !c.contains("TLE")), "{cards:?}");
    }
}
