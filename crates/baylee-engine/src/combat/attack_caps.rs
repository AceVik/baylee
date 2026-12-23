//! "No more than N creatures can attack you / this planeswalker each combat"
//! (CR 508.1c) beside the requirements to attack (CR 508.1d).
//!
//! A cap on one defender takes nothing from the others, so how many creatures
//! that must attack can do so together is a question of seats: each creature
//! takes one at a defender where it obeys the most of its requirements. The
//! creatures that must attack hardest are seated first and an earlier one moves
//! over when that makes room, which seats the greatest total there is.
//! Defenders at which a creature would obey fewer requirements than at its best
//! are left out, so the total can come out too low and never too high: a
//! declaration the rules allow is not refused.

use super::attack::AttackRules;
use baylee_core::ids::{Defender, ObjectId, PlayerId};

/// A creature, what its requirements are worth, and the seat it took.
type Seated = (ObjectId, u32, Defender);

/// The seats taken so far; only those at a capped defender can run out.
#[derive(Default)]
struct Seats {
    capped: Vec<Seated>,
    open: Vec<Seated>,
}

impl Seats {
    fn at(&self, defender: Defender) -> usize {
        self.capped.iter().filter(|s| s.2 == defender).count()
    }
}

impl AttackRules<'_> {
    /// Whether anybody can be attacked by only so many creatures. One that finds
    /// its place taken may then attack where it obeys less.
    pub(crate) fn caps_a_defender(&self) -> bool {
        !self.defender_caps().is_empty()
    }

    fn cap_of(&self, defender: Defender) -> Option<usize> {
        self.defender_caps()
            .iter()
            .find(|(capped, _)| *capped == defender)
            .map(|&(_, count)| count)
    }

    /// Whether no defender is attacked by more creatures than can attack it.
    #[must_use]
    pub fn within_defender_caps(&self, attackers: &[(ObjectId, Defender)]) -> bool {
        self.defender_caps().iter().all(|&(capped, count)| {
            attackers
                .iter()
                .filter(|(_, attacked)| *attacked == capped)
                .count()
                <= count
        })
    }

    /// Which of `scored` can attack together under the caps, each at a defender
    /// where it obeys its full score.
    pub(super) fn seated(&self, scored: &[(ObjectId, u32)], legal: &[Defender]) -> Vec<Seated> {
        let mut order = scored.to_vec();
        order.sort_by_key(|&(_, score)| std::cmp::Reverse(score));
        let mut seats = Seats::default();
        for creature in order {
            self.take_seat(creature, legal, &mut seats, &mut Vec::new());
        }
        seats.capped.append(&mut seats.open);
        seats
            .capped
            .sort_by_key(|&(_, score, _)| std::cmp::Reverse(score));
        seats.capped
    }

    /// Seats one creature, moving earlier ones over where that makes room. Each
    /// capped defender is tried once per creature.
    fn take_seat(
        &self,
        (creature, score): (ObjectId, u32),
        legal: &[Defender],
        seats: &mut Seats,
        tried: &mut Vec<Defender>,
    ) -> bool {
        let mut full = Vec::new();
        for &d in legal {
            // One that is asked to move over does not sit down again where it was.
            if tried.contains(&d)
                || !self.untaxed_allows(creature, d)
                || self.requirement_score(creature, d) < score
            {
                continue;
            }
            match self.cap_of(d) {
                None => {
                    seats.open.push((creature, score, d));
                    return true;
                }
                Some(cap) if seats.at(d) < cap => {
                    seats.capped.push((creature, score, d));
                    return true;
                }
                Some(_) => full.push(d),
            }
        }
        for d in full {
            if tried.contains(&d) {
                continue;
            }
            tried.push(d);
            for at in 0..seats.capped.len() {
                let earlier = seats.capped[at];
                if earlier.2 != d {
                    continue;
                }
                seats.capped.remove(at);
                if self.take_seat((earlier.0, earlier.1), legal, seats, tried) {
                    seats.capped.push((creature, score, d));
                    return true;
                }
                seats.capped.insert(at, earlier);
            }
        }
        false
    }

    /// The creatures that must attack and how many of them at least, the seated
    /// ones first (`Pending::ChooseAttackers`).
    pub(super) fn capped_plan(
        &self,
        scored: &[(ObjectId, u32)],
        player: PlayerId,
        legal: &[Defender],
    ) -> (Vec<ObjectId>, u32) {
        let least = self.max_total_requirement_score(player, legal);
        if least == 0 {
            return (Vec::new(), 0);
        }
        let together: Vec<(ObjectId, u32)> = scored
            .iter()
            .copied()
            .filter(|&(id, _)| !self.attacks_alone(id))
            .collect();
        let mut seated: Vec<(ObjectId, u32)> = self
            .seated(&together, legal)
            .into_iter()
            .map(|(id, score, _)| (id, score))
            .collect();
        seated.truncate(self.max_attackers().unwrap_or(usize::MAX));
        let group: Vec<ObjectId> = seated.iter().map(|&(id, _)| id).collect();
        let total: u32 = seated.iter().map(|&(_, score)| score).sum();
        if total < least || !self.satisfies_group(&group) {
            // One that attacks alone does it, or nobody is held to a group.
            let alone: Vec<ObjectId> = scored
                .iter()
                .filter(|&&(id, score)| self.attacks_alone(id) && score >= least)
                .map(|&(id, _)| id)
                .collect();
            let count = u32::from(!alone.is_empty());
            return (alone, count);
        }
        let count = u32::try_from(group.len()).unwrap_or(u32::MAX);
        // Where all ask for the same, any of them will do.
        let mut required = group;
        if together.windows(2).all(|pair| pair[0].1 == pair[1].1) {
            for &(id, _) in &together {
                if !required.contains(&id) {
                    required.push(id);
                }
            }
        }
        (required, count)
    }

    /// Names each creature that must attack its own seat first, so that an
    /// answer made of the first defender each may attack is a legal one.
    pub fn seat_the_required_first(
        &self,
        required: &[ObjectId],
        legal: &[Defender],
        limits: &mut Vec<crate::choice::AttackLimit>,
    ) {
        if !self.caps_a_defender() {
            return;
        }
        let scored: Vec<(ObjectId, u32)> = required
            .iter()
            .map(|&id| (id, self.max_free_requirement_score(id, legal)))
            .collect();
        for (creature, _, seat) in self.seated(&scored, legal) {
            let at = limits
                .iter()
                .position(|l| l.creature == creature)
                .unwrap_or_else(|| {
                    limits.push(crate::choice::AttackLimit {
                        creature,
                        defenders: legal.to_vec(),
                    });
                    limits.len() - 1
                });
            limits[at].defenders.sort_by_key(|&d| d != seat);
        }
    }
}
