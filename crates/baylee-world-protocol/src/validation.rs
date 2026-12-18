//! Validate the shape and rendering cost of an entire projection before any
//! part reaches the scene, audio or HUD. The authority still checks game rules.

use crate::{
    Actor, Event, Member, NPC_LIMIT, Npc, NpcRole, PARTY_LIMIT, Point, Quest, Snapshot, Words,
    ZONE_LIMIT,
};
use std::collections::BTreeSet;
use uuid::Uuid;

#[cfg(test)]
mod tests;

impl Point {
    /// A stop, or a unit heading scaled by 100. Rounding each component
    /// to the nearest integer can change length by less than one unit.
    #[must_use]
    pub fn valid_steering(self) -> bool {
        matches!(self.distance_squared(Self::default()), 0 | 9_801..=10_201)
    }
}

fn text(value: &str, max: usize) -> bool {
    value.len() <= max && !value.trim().is_empty() && !value.chars().any(char::is_control)
}

impl Words {
    /// Both translations contain plain displayable text of at most `max` bytes.
    #[must_use]
    pub fn valid(&self, max: usize) -> bool {
        text(&self.de, max) && text(&self.en, max)
    }
}

impl Npc {
    /// Validate model, location, stock, text and recording key. A valid key
    /// can select an installed recording, never a path supplied by a peer.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.id != 0
            && self.at.in_bounds()
            && self.appearance.valid()
            && (self.appearance.beard == 0 || self.costume.species == crate::NpcSpecies::Base)
            && (self.appearance.style < 4
                || matches!(
                    self.costume.species,
                    crate::NpcSpecies::Base
                        | crate::NpcSpecies::Angel
                        | crate::NpcSpecies::Demon
                        | crate::NpcSpecies::Dryad
                        | crate::NpcSpecies::Satyr
                ))
            && (self.role == NpcRole::Enemy || self.disposition == crate::Disposition::Neutral)
            && crate::valid_equipment(&self.equipped)
            && self.name.valid(64)
            && self.dialogue.valid(512)
            && self.voice.as_deref().is_none_or(|key| {
                !key.is_empty()
                    && key.len() <= 48
                    && key.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.')
                    })
            })
            && self.offers.len() <= crate::Item::ALL.len()
            && (self.role == NpcRole::Merchant) != self.offers.is_empty()
            && self.offers.iter().all(|offer| offer.price > 0)
            && distinct(self.offers.iter().map(|offer| offer.item))
    }
}

impl Quest {
    /// The content loader also checks references against its NPC registry.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.id != 0
            && self.from != 0
            && self.enemy.is_none_or(|id| self.win && id != 0)
            && self.to != 0
            && self.title.valid(96)
            && self.description.valid(512)
    }
}

impl Actor {
    /// Public avatar data suitable for a local scene.
    #[must_use]
    pub fn valid(&self) -> bool {
        valid_id(self.id)
            && self.at.in_bounds()
            && self.appearance.valid_player()
            && crate::valid_equipment(&self.equipped)
            && display_name(&self.name)
    }
}

impl Member {
    /// Group members can be in a different zone.
    #[must_use]
    pub fn valid(&self) -> bool {
        valid_id(self.id)
            && crate::People::PLAYABLE.contains(&self.people)
            && display_name(&self.name)
    }
}

fn valid_id(id: Uuid) -> bool {
    id.get_version_num() == 7 && id.get_variant() == uuid::Variant::RFC4122
}

// Legacy account labels can differ from a newly chosen hero name, but
// must obey the same single-line constraints on plates and chat links.
fn display_name(name: &str) -> bool {
    name.len() <= 128 && crate::valid_chat(name)
}

fn distinct<T: Ord>(mut ids: impl Iterator<Item = T>) -> bool {
    let mut seen = BTreeSet::new();
    ids.all(|id| seen.insert(id))
}

/// Motion is the frequent update. Its two bounded lists need no heap
/// allocation to rule out two positions for the same actor in one frame.
fn valid_motion<const LIMIT: usize, P, Id: Copy + Default + Ord>(
    positions: &[P],
    valid_key: impl Fn(&P) -> Option<Id>,
) -> bool {
    if positions.len() > LIMIT {
        return false;
    }
    let mut keys = [Id::default(); LIMIT];
    let keys = &mut keys[..positions.len()];
    for (key, position) in keys.iter_mut().zip(positions) {
        let Some(id) = valid_key(position) else {
            return false;
        };
        *key = id;
    }
    keys.sort_unstable();
    keys.windows(2).all(|pair| pair[0] != pair[1])
}

impl Snapshot {
    /// Only the initiator and heroes who opted in wait for departure.
    #[must_use]
    pub fn committed(&self) -> bool {
        self.proposal.is_some_and(|p| {
            p.initiator == self.me.id || self.party.iter().any(|m| m.id == self.me.id && m.ready)
        })
    }

    fn valid_arenas(&self) -> bool {
        let mut players = BTreeSet::new();
        let mut enemies = BTreeSet::new();
        self.arenas.len() <= self.actors.len()
            && self.arenas.iter().all(|arena| {
                let limit = if arena.enemy.is_some() {
                    PARTY_LIMIT
                } else {
                    2
                };
                (1..=limit).contains(&arena.players.len())
                    && arena.players.iter().all(|id| {
                        players.insert(*id) && self.actors.iter().any(|a| a.id == *id && a.busy)
                    })
                    && arena.reinforcements.len() < PARTY_LIMIT
                    && (arena.enemy.is_some() || arena.reinforcements.is_empty())
                    && arena
                        .enemy
                        .into_iter()
                        .chain(arena.reinforcements.iter().copied())
                        .all(|id| {
                            enemies.insert(id)
                                && self
                                    .npcs
                                    .iter()
                                    .any(|n| n.id == id && n.role == NpcRole::Enemy)
                        })
            })
    }

    fn within_region(&self) -> bool {
        let radius = self.routes.radius(self.me.zone);
        let inside = |p: Point| p.within(radius);
        inside(self.me.at)
            && self
                .exits
                .iter()
                .all(|gate| gate.to != self.me.zone && inside(gate.at) && inside(gate.edge))
            && self.actors.iter().all(|actor| inside(actor.at))
            && self.npcs.iter().all(|npc| inside(npc.at))
            && self.scenery.iter().all(|prop| inside(prop.at))
            && self.obstacles.iter().all(|obstacle| match *obstacle {
                crate::Footprint::Rect { min, max } => inside(min) && inside(max),
                crate::Footprint::Disc { center, .. } => inside(center),
            })
            && self
                .me
                .drops
                .iter()
                .all(|drop| drop.at.within(self.routes.radius(drop.zone)))
            && self
                .me
                .portal
                .is_none_or(|portal| portal.at.within(self.routes.radius(portal.origin)))
    }

    /// Check every visible collection before committing the new projection.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.actors.len() <= ZONE_LIMIT
            && crate::valid_scenery(&self.scenery)
            && self.obstacles.len() <= 32
            && self.obstacles.iter().copied().all(crate::Footprint::valid)
            && (1..crate::Zone::ALL.len()).contains(&self.exits.len())
            && self.routes.agrees(self.me.zone, &self.exits)
            && self.exits.first().is_some_and(|gate| gate.at == self.exit)
            && distinct(self.exits.iter().map(|gate| gate.to))
            && self.npcs.len() <= NPC_LIMIT
            && self.enemy_rpg.len() <= self.npcs.len()
            && self.enemy_setup.len() <= self.enemy_rpg.len()
            && distinct(self.enemy_setup.iter().map(|row| row.0))
            && self
                .enemy_setup
                .iter()
                .all(|(id, setup)| setup.valid() && self.enemy_rpg.iter().any(|row| row.0 == *id))
            && distinct(self.enemy_rpg.iter().map(|row| row.0))
            && self.enemy_rpg.iter().all(|&(id, level, xp, risk)| {
                (1..=crate::rpg::MAX_LEVEL).contains(&level)
                    && xp <= crate::rpg::MAX_XP
                    && (1..=99).contains(&risk)
                    && self
                        .npcs
                        .iter()
                        .any(|n| n.id == id && n.role == crate::NpcRole::Enemy)
            })
            && self.party.len() <= PARTY_LIMIT
            && self.me.valid()
            && self.within_region()
            && self.actors.iter().all(Actor::valid)
            && self.actors.iter().any(|a| a.id == self.me.id)
            && distinct(self.actors.iter().map(|a| a.id))
            && self.npcs.iter().all(Npc::valid)
            && distinct(self.npcs.iter().map(|n| n.id))
            && self.valid_arenas()
            && self.party.iter().all(Member::valid)
            && distinct(self.party.iter().map(|m| m.id))
            && self.invitation.as_ref().is_none_or(|offer| {
                valid_id(offer.id)
                    && offer.leader.valid()
                    && offer.leader.id != self.me.id
                    && self
                        .party
                        .first()
                        .is_none_or(|leader| leader.id == self.me.id)
                    && !self.party.iter().any(|m| m.id == offer.leader.id)
                    && offer.size > 0
                    && usize::from(offer.size) + self.party.len().max(1) <= PARTY_LIMIT
            })
            && self.quest.as_ref().is_none_or(Quest::valid)
            && self.proposal.is_none_or(|check| {
                valid_id(check.id)
                    && check.enemy != 0
                    && (1..=crate::JOIN_SECONDS).contains(&check.seconds)
                    && self.party.iter().any(|m| m.id == check.initiator)
            })
            && self.trade.is_none_or(|t| {
                let (give, receive) = if t.outgoing {
                    (t.give, t.receive)
                } else {
                    (t.receive, t.give)
                };
                valid_id(t.id)
                    && t.other != self.me.id
                    && give.valid_offer(receive)
                    && self
                        .actors
                        .iter()
                        .any(|actor| actor.id == t.other && !actor.busy)
            })
    }
}

impl Event {
    /// Validate one complete decoded event. The caller must enforce the
    /// encoded size limit before deserialization and never log seat payloads.
    #[must_use]
    pub fn valid(&self) -> bool {
        match self {
            Self::Create | Self::Notice(_) => true,
            Self::Roster(heroes) => {
                (1..=crate::HERO_LIMIT).contains(&heroes.len())
                    && heroes.iter().all(crate::Hero::valid)
                    && distinct(heroes.iter().map(|hero| hero.id))
                    && distinct(heroes.iter().map(|hero| hero.name.to_lowercase()))
            }
            Self::Dialogue(id) => *id != 0,
            Self::Reunion { id, greeting } => *id != 0 && greeting.valid(640),
            Self::Greeting { id, greeting } => {
                *id != 0
                    && greeting.valid(180)
                    && crate::valid_chat(&greeting.de)
                    && crate::valid_chat(&greeting.en)
            }
            Self::View(snapshot) => snapshot.me.tale.is_empty() && snapshot.valid(),
            Self::Chat(message) => message.valid(),
            Self::DuelInvitation(invite) => invite
                .as_ref()
                .is_none_or(|offer| valid_id(offer.id) && offer.challenger.valid()),
            Self::Friends { me, entries } => {
                valid_id(*me)
                    && entries.len() <= crate::FRIEND_LIMIT
                    && distinct(entries.iter().map(|f| f.id))
                    && entries
                        .iter()
                        .all(|f| f.id != *me && valid_id(f.id) && display_name(&f.name))
            }
            Self::Guild(view) => view.valid(),
            Self::Market(view) => view.valid(),
            Self::Motion { zone, actors, npcs } => {
                valid_motion::<ZONE_LIMIT, _, _>(actors, |p| {
                    (valid_id(p.id) && p.at.within(zone.radius())).then_some(p.id)
                }) && valid_motion::<NPC_LIMIT, _, _>(npcs, |p| {
                    (p.id != 0 && p.at.within(zone.radius())).then_some(p.id)
                })
            }
            Self::Watch { game } => valid_game(game),
            Self::Seat {
                reinforcements,
                game,
                token,
                seat,
                rival,
            } => {
                usize::from(*seat) < PARTY_LIMIT
                    && reinforcements.len() < PARTY_LIMIT
                    && reinforcements
                        .iter()
                        .all(|r| r.zone == rival.zone && r.name.valid(64))
                    && (rival.name.valid(64) || rival.is_character_name())
                    && valid_game(game)
                    && token.len() == 64
                    && token
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            }
        }
    }
}

fn valid_game(game: &str) -> bool {
    game.len() == 36 && Uuid::try_parse(game).is_ok_and(|id| valid_id(id) && id.to_string() == game)
}
