//! A disposable max-level projection. This module has no client, command
//! queue or storage access. Closing the sheet discards the entire plan.
use super::{Page, eligible, expedition};
use baylee_world_protocol::{
    Character, Zone, decks,
    rpg::{MAX_XP, Progress, Rpg, Talent, TalentEdit},
};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    hero: Uuid,
    rpg: Rpg,
    deck: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Preview {
    Start,
    Close,
    Edit(Progress),
    Deck(u8),
    Path(Talent),
}

impl Plan {
    pub(crate) fn belongs_to(self, hero: &Character) -> bool {
        self.hero == hero.id
    }

    pub(super) fn project(self, hero: &Character) -> Character {
        let mut next = hero.clone();
        next.zone = Zone::Town;
        next.rpg = self.rpg;
        next.rpg.xp = MAX_XP;
        next.rpg.life = None;
        next.rpg.recovery = 0;
        next.starter = self.deck;
        next
    }
}

/// A path is all-or-nothing. Shared parents are charged only once and
/// an already trained multi-rank prerequisite stays at its current rank.
fn learn(me: &mut Character, node: Talent) -> bool {
    if me.rpg.talents.rank(node) > 0 {
        return true;
    }
    for parent in node.prerequisite().into_iter().chain(node.second_parent()) {
        if !learn(me, parent) {
            return false;
        }
    }
    Progress::Talent(TalentEdit::Learn(node)).apply(me)
}

pub(super) fn route(me: &Character, node: Talent) -> Option<(Rpg, u8)> {
    if me.rpg.talents.rank(node) > 0
        || (node == Talent::Echo && expedition::size(me, me.starter).is_none())
    {
        return None;
    }
    let mut next = me.clone();
    if !learn(&mut next, node) {
        return None;
    }
    let cost = next
        .rpg
        .talents
        .spent()
        .checked_sub(me.rpg.talents.spent())?;
    Some((next.rpg, cost))
}

impl Preview {
    pub(crate) fn apply(self, plan: &mut Option<Plan>, me: &Character, page: Page) {
        if self == Self::Close {
            *plan = None;
            return;
        }
        if self == Self::Start && plan.is_none() {
            *plan = Some(Plan {
                hero: me.id,
                rpg: me.rpg,
                deck: me.starter,
            });
            return;
        }
        let Some(plan) = plan.as_mut().filter(|v| v.belongs_to(me)) else {
            return;
        };
        let mut next = plan.project(me);
        match self {
            Self::Deck(slot) if decks::usable(&next, slot) => plan.deck = slot,
            Self::Edit(change) if change != Progress::Rest && eligible(&next, change) => {
                if change.apply(&mut next) {
                    plan.rpg = next.rpg;
                }
            }
            Self::Path(node) if page.node == node => {
                if let Some((rpg, _)) = route(&next, node) {
                    plan.rpg = rpg;
                }
            }
            _ => {}
        }
    }
}
