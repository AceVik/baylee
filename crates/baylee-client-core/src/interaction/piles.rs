//! A compact declaration or target list, in engine order. A displayed pile
//! edits one real offer. Expanding it restores the exact original indices.

use super::{BlockRow, Interaction, Mode, ObjectId, Pending, PlayerId, PlayerView};
use crate::board::{Lookup, separate_objects};
use crate::targeting::{self, Target};
use baylee_core::ids::Defender;
use std::collections::{HashMap, HashSet};

/// Outside all legal option, page and seat-filter namespaces.
pub const TOGGLE: usize = usize::MAX - 300;

/// One reversible choice and the number of copies it currently represents.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Offer {
    /// Original position in the question, never a filtered position.
    pub index: usize,
    /// The public card or player at that position.
    pub target: Target,
    /// Always one in the detailed list.
    pub copies: usize,
}

/// Sections share a page control, each section clamping to its own last page.
#[derive(Default, Debug)]
pub struct Offers {
    /// Player, planeswalker and battle controls on the attack sheet.
    pub defenders: usize,
    /// Incoming attackers when blocking. Other prompts have their own controls.
    pub incoming: Vec<Offer>,
    /// Creatures to send or block with, or all filtered legal targets.
    pub choices: Vec<Offer>,
    /// Whether a switch between grouped and individual rows is useful.
    pub switch: bool,
}

impl Offers {
    /// Number of pages occupied by the longest section.
    #[must_use]
    pub fn pages(&self) -> usize {
        self.incoming
            .len()
            .max(self.choices.len())
            .max(self.defenders)
            .div_ceil(targeting::PAGE_SIZE)
            .max(1)
    }
}

impl Interaction {
    /// Selected objects from every page and seat. Keep the summary compact
    /// even while the player is inspecting individual copies in the list.
    #[must_use]
    pub fn selected_piles(&self, view: &PlayerView) -> Vec<Offer> {
        let Pending::ChooseTargets {
            options,
            player_options,
            ..
        } = self.pending()
        else {
            return Vec::new();
        };
        let mut selected = self
            .selected()
            .filter_map(|id| {
                let index = player_options.len() + options.iter().position(|o| *o == id)?;
                Some(Offer {
                    index,
                    target: Target::Object(id),
                    copies: 1,
                })
            })
            .collect::<Vec<_>>();
        if selected.len() > 1 {
            Context::new(self, view).collapse(&mut selected);
        }
        selected
    }

    /// A per-question presentation preference. Changing it never edits a draft.
    pub fn toggle_choice_detail(&mut self) {
        self.split_choices = !self.split_choices;
    }

    /// Whether every member is shown individually.
    #[must_use]
    pub const fn choice_detail(&self) -> bool {
        self.split_choices
    }

    /// Group before pagination. A missing view or unknown object is always
    /// left as an individual offer, so a late picture never loses a choice.
    #[must_use]
    pub fn offers(&self, view: Option<&PlayerView>, filter: Option<PlayerId>) -> Offers {
        let mut rows = Offers::default();
        if !self.is_mine() {
            return rows;
        }
        let mut push = |index, target, incoming| {
            let list = if incoming {
                &mut rows.incoming
            } else {
                &mut rows.choices
            };
            list.push(Offer {
                index,
                target,
                copies: 1,
            });
        };
        match (&self.mode, &self.pending) {
            (
                Mode::Attackers {
                    candidates,
                    defenders,
                    ..
                },
                _,
            ) => {
                rows.defenders = defenders.len();
                // Aim controls, AddRemaining and WithdrawAll precede the cards.
                for (offset, &id) in candidates.iter().enumerate() {
                    push(defenders.len() + 2 + offset, Target::Object(id), false);
                }
            }
            (Mode::Blockers { .. }, _) => {
                for (index, row) in self.block_rows().into_iter().enumerate() {
                    let (BlockRow::Aim(id) | BlockRow::Toggle(id)) = row;
                    push(index, Target::Object(id), matches!(row, BlockRow::Aim(_)));
                }
            }
            (_, Pending::ChooseTargets { .. }) => {
                if let Some(view) = view {
                    for (index, target) in targeting::filtered(self.pending(), view, filter) {
                        push(index, target, false);
                    }
                } else {
                    for (index, target) in
                        targeting::options(self.pending()).into_iter().enumerate()
                    {
                        push(index, target, false);
                    }
                }
            }
            _ => return rows,
        }
        if self.split_choices {
            rows.switch = true;
        } else if let Some(view) = view
            && rows.incoming.len().max(rows.choices.len()) > 1
        {
            let context = Context::new(self, view);
            let incoming = context.collapse(&mut rows.incoming);
            let choices = context.collapse(&mut rows.choices);
            rows.switch = incoming || choices;
        }
        rows
    }
}

/// Keep every difference in legal pairings and in the draft. The public
/// summary already includes power, status, controller, counters and grants.
#[derive(PartialEq, Eq, Hash)]
enum Role<'a> {
    Target(bool),
    Attack {
        at: Option<Defender>,
        required: bool,
        limits: Option<&'a [Defender]>,
    },
    Block {
        at: Option<ObjectId>,
        options: &'a [ObjectId],
    },
    Incoming {
        at: Option<Defender>,
        blockers: &'a [ObjectId],
    },
}

struct Context<'a> {
    question: &'a Interaction,
    cards: HashMap<ObjectId, &'a baylee_view::PublicObject>,
    separate: HashSet<ObjectId>,
    attackers: HashMap<ObjectId, Vec<ObjectId>>,
    blockers: HashMap<ObjectId, &'a [ObjectId]>,
    destinations: HashMap<ObjectId, Defender>,
}

impl<'a> Context<'a> {
    fn new(question: &'a Interaction, view: &'a PlayerView) -> Self {
        let blocking = matches!(question.pending(), Pending::ChooseBlockers { .. });
        let mut context = Self {
            question,
            cards: view.battlefield.iter().map(|o| (o.id, o)).collect(),
            separate: separate_objects(view, &Lookup::new(view), !blocking)
                .into_keys()
                .collect(),
            attackers: HashMap::new(),
            blockers: HashMap::new(),
            destinations: HashMap::new(),
        };
        match question.pending() {
            Pending::ChooseAttackers { alone, .. } => context.separate.extend(alone),
            Pending::ChooseBlockers {
                blockers,
                bounds,
                capacity,
                demands,
                ..
            } => {
                // Keep exceptional requirements, bands and every already
                // assigned incoming attacker individually addressable.
                context.separate.extend(view.combat.bands.iter().flatten());
                context.separate.extend(bounds.iter().map(|b| b.attacker));
                context.separate.extend(capacity.iter().map(|b| b.blocker));
                context
                    .separate
                    .extend(demands.iter().flat_map(|d| [d.blocker, d.attacker]));
                if let Mode::Blockers { pairs, .. } = &question.mode {
                    context.separate.extend(pairs.iter().map(|&(_, a)| a));
                }
                context.separate.extend(question.block_aim());
                context.destinations.extend(
                    view.combat
                        .attackers
                        .iter()
                        .map(|a| (a.creature, a.defending)),
                );
                for option in blockers {
                    context.blockers.insert(option.blocker, &option.attackers);
                    for &attacker in &option.attackers {
                        context
                            .attackers
                            .entry(attacker)
                            .or_default()
                            .push(option.blocker);
                    }
                }
            }
            _ => {}
        }
        context
    }

    fn role(&self, id: ObjectId) -> Option<Role<'_>> {
        let question = self.question;
        match question.pending() {
            Pending::ChooseTargets { .. } => Some(Role::Target(question.is_selected(id))),
            Pending::ChooseAttackers {
                required, limits, ..
            } => Some(Role::Attack {
                at: match question.assignment(id) {
                    Some(super::CombatFocus::Defender(d)) => Some(d),
                    _ => None,
                },
                required: required.contains(&id),
                limits: limits
                    .iter()
                    .find(|l| l.creature == id)
                    .map(|l| l.defenders.as_slice()),
            }),
            Pending::ChooseBlockers { .. } => {
                if let Some(options) = self.blockers.get(&id) {
                    Some(Role::Block {
                        at: question.blocking(id),
                        options,
                    })
                } else {
                    Some(Role::Incoming {
                        at: self.destinations.get(&id).copied(),
                        blockers: self.attackers.get(&id)?,
                    })
                }
            }
            _ => None,
        }
    }

    fn collapse(&self, list: &mut Vec<Offer>) -> bool {
        let mut index = HashMap::new();
        let count = list.len();
        let mut used = 0;
        for at in 0..count {
            let row = list[at];
            if let Target::Object(id) = row.target
                && let Some(card) = self.cards.get(&id)
                && !card.status.is_face_down()
                && !self.separate.contains(&id)
                && let Some(role) = self.role(id)
            {
                let first = *index.entry((card.summary_key(), role)).or_insert(used);
                if first < used {
                    let pile = &mut list[first];
                    pile.copies += 1;
                    // Draw past the first, as the board's toggle_group does.
                    // The unpicked tile stays under the pointer for repeated taps.
                    if pile.copies == 2 || self.question.is_selected(id) {
                        pile.index = row.index;
                        pile.target = row.target;
                    }
                    continue;
                }
            }
            list[used] = row;
            used += 1;
        }
        list.truncate(used);
        used < count
    }
}

#[cfg(test)]
mod tests;
