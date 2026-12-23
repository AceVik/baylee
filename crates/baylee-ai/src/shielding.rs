//! "Prevent the next 5 damage that would be dealt this turn to any number of
//! targets, divided as you choose": who needs a shield, and how much of it.

use baylee_cards_dsl::{DivisionAmount, Effect};
use baylee_core::ids::{Defender, ObjectId, PlayerId, TargetRef};
use baylee_engine::choice::PlayerAction;
use baylee_engine::engine::DecisionContext;
use baylee_view::{PlayerView, PublicObject, Step};

use crate::HeuristicAgent;
use crate::tactics::{Offer, damage_to_finish, material};

/// The power of `o`, as damage.
fn blow(o: &PublicObject) -> i64 {
    i64::from(o.power.unwrap_or(0).max(0))
}

/// The combat damage about to be dealt to the creature `o`: the power of
/// everything it is in a fight with. Nothing before blockers are declared.
fn dealt_to_creature(view: &PlayerView, o: ObjectId) -> i64 {
    if view.step != Step::DeclareBlockers {
        return 0;
    }
    view.combat
        .blockers
        .iter()
        .filter_map(|b| {
            if b.attacker == o {
                view.object(b.blocker)
            } else if b.blocker == o {
                view.object(b.attacker)
            } else {
                None
            }
        })
        .map(blow)
        .sum()
}

/// The combat damage about to be dealt to `player` by unblocked attackers.
fn dealt_to_player(view: &PlayerView, player: PlayerId) -> i64 {
    if view.step != Step::DeclareBlockers {
        return 0;
    }
    view.combat
        .attackers
        .iter()
        .filter(|a| !a.blocked && a.defending == Defender::Player(player))
        .filter_map(|a| view.object(a.creature))
        .map(blow)
        .sum()
}

/// The least prevention that keeps `o` alive this combat; nothing where it
/// lives anyway.
fn saves(view: &PlayerView, o: &PublicObject) -> i64 {
    (dealt_to_creature(view, o.id) - damage_to_finish(o) + 1).max(0)
}

impl HeuristicAgent {
    /// What this seat's side needs of `total` prevented damage: each creature
    /// a share of it saves, the ones worth most first, then its own life. With
    /// the worth of it all.
    fn shielded(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        total: u32,
    ) -> (i64, Vec<ObjectId>, Vec<PlayerId>) {
        let mut hurt: Vec<(&PublicObject, i64)> = offer
            .objects
            .iter()
            .filter_map(|&id| view.object(id))
            .filter(|o| !self.hostile(o.controller, view.seat))
            .map(|o| (o, saves(view, o)))
            .filter(|&(_, need)| need > 0)
            .collect();
        hurt.sort_by_key(|&(o, _)| (std::cmp::Reverse(material(o)), o.id));
        let cap = usize::try_from(offer.max).unwrap_or(usize::MAX);
        let (mut left, mut worth) = (i64::from(total), 0);
        let mut objects = Vec::new();
        for (o, need) in hurt {
            if need <= left && objects.len() < cap {
                left -= need;
                worth += material(o);
                objects.push(o.id);
            }
        }
        let mut players = Vec::new();
        let life = dealt_to_player(view, view.seat).min(left);
        if life > 0 && objects.len() < cap && offer.players.contains(&view.seat) {
            worth += life * crate::worth::life_price(view, view.seat);
            players.push(view.seat);
        }
        (worth, objects, players)
    }

    /// What a divided prevention of `total` is worth to this seat now.
    pub(crate) fn divided_prevention_worth(&self, view: &PlayerView, total: u32) -> i64 {
        let objects: Vec<ObjectId> = view.battlefield_of(view.seat).map(|o| o.id).collect();
        let offer = Offer {
            objects: &objects,
            players: &[view.seat],
            min: 0,
            max: total,
        };
        self.shielded(view, offer, total).0
    }

    /// The targets of such a prevention: those a share of it saves, else this
    /// seat itself, else what of its side it is offered, up to the least the
    /// question takes.
    pub(crate) fn divided_prevention_targets(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        let Some(Effect::PreventDamageDivided { amount }) =
            Effect::announced_division(context.effects, context.kicked)
        else {
            return None;
        };
        let total = match amount {
            DivisionAmount::Counted(_) => offer.max,
            announced => announced.total(context.x).unwrap_or(offer.max),
        };
        let (_, mut objects, mut players) = self.shielded(view, offer, total);
        if objects.is_empty() && players.is_empty() && offer.max > 0 {
            if offer.players.contains(&view.seat) {
                players.push(view.seat);
            } else {
                objects.extend(
                    offer
                        .objects
                        .iter()
                        .filter_map(|&id| view.object(id))
                        .filter(|o| !self.hostile(o.controller, view.seat))
                        .max_by_key(|o| (material(o), std::cmp::Reverse(o.id)))
                        .map(|o| o.id),
                );
            }
        }
        // Less than the question takes is no answer; the ranking gives one.
        let named = u32::try_from(objects.len() + players.len()).ok()?;
        (named >= offer.min).then_some(PlayerAction::ChooseTargets { objects, players })
    }

    /// One target's share: what saves it, and the most to this seat's life.
    pub(crate) fn prevention_share(
        view: &PlayerView,
        target: TargetRef,
        min: u32,
        max: u32,
    ) -> u32 {
        let need = match target {
            TargetRef::Object(reference) => {
                view.object(reference.object).map_or(0, |o| saves(view, o))
            }
            TargetRef::Player(player) => dealt_to_player(view, player),
        };
        u32::try_from(need).unwrap_or(max).clamp(min, max)
    }
}
