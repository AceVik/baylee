//! Actor loop state. The gateway assigns session IDs. Only character IDs are
//! visible in a zone, and no account key ever reaches a worker or a player.
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use baylee_realm_store::{EnemyClaim, Error, Store};
use baylee_world_engine::{Loot, World};
use baylee_world_protocol::{
    Actor, Character, Event, GatewayIn, Member, Notice, Point, RealmOut, RegionMap, Snapshot, Zone,
};
use tokio::time::Instant;
use tracing::info;
use uuid::Uuid;

use crate::{assignment::Assignments, encounters::Spawns, groups::Groups, progression};

pub(super) struct Identity {
    pub owner: String,
    pub name: String,
}

pub(super) struct Player {
    pub identity: Identity,
    pub c: Character,
    pub busy: bool,
    pub dirty: bool,
    pub checkpoint: Instant,
}

impl Player {
    pub(super) fn projection(&self) -> Character {
        let mut me = self.c.clone();
        me.tale.clear();
        if me.name.is_empty() {
            self.identity
                .character_name(&self.c)
                .clone_into(&mut me.name);
        }
        me
    }
}

pub(super) struct Reservation {
    pub owners: Vec<String>,
    pub check_at: Instant,
    /// Only an explicit practice reservation may be displayed as `PvP`.
    pub duel: bool,
    /// Old reservations predate per-enemy payouts.
    pub loot: Option<Loot>,
}

pub(super) struct Realm<'a> {
    pub world: &'a World,
    routes: RegionMap,
    pub db: &'a Store,
    pub assignments: Assignments,
    pub players: BTreeMap<Uuid, Player>,
    pub walk_speeds: BTreeMap<Uuid, crate::zones::WalkSpeed>,
    pub editors: BTreeMap<Uuid, crate::player::Editor>,
    pub positions: BTreeMap<u16, Point>,
    pub behaviour: crate::behaviour::Behaviour,
    pub groups: Groups,
    pub guilds: crate::guild::Guilds,
    pub friends: crate::friends::Directories,
    pub follows: BTreeMap<Uuid, crate::player::Follow>,
    pub rallies: &'a mut crate::player::Rallies,
    pub trades: crate::trades::Trades,
    pub duels: crate::encounters::Invitations,
    pub pending: BTreeMap<Uuid, Reservation>,
    pub spawns: Spawns,
    pub stories: crate::story::Planner<'a>,
    pub out: Vec<RealmOut>,
    refresh: BTreeSet<Uuid>,
    published: bool,
}

impl<'a> Realm<'a> {
    pub async fn new(
        world: &'a World,
        db: &'a Store,
        recovered: Vec<(Uuid, Vec<String>)>,
        claims: Vec<EnemyClaim>,
        writer: &'a mut crate::story::Writer,
        rallies: &'a mut crate::player::Rallies,
    ) -> Result<Self, Error> {
        info!(pending = recovered.len(), "rehydrating reservations");
        let now = Instant::now();
        let mut pending = recovered
            .into_iter()
            .map(|(id, owners)| {
                (
                    id,
                    Reservation {
                        owners,
                        check_at: now,
                        duel: false,
                        loot: None,
                    },
                )
            })
            .collect();
        let spawns = Spawns::recover(&mut pending, claims, now)?;
        // Old PvE reservations may lack an enemy. Never infer practice
        // status from the number of seats or a missing loot record.
        for (&id, reservation) in &mut pending {
            if reservation.loot.is_none() {
                reservation.duel = db.is_duel(id).await?;
            }
        }
        Ok(Self {
            world,
            routes: world.atlas(),
            db,
            assignments: Assignments::new(world.regions()),
            players: BTreeMap::new(),
            walk_speeds: BTreeMap::new(),
            editors: BTreeMap::new(),
            positions: BTreeMap::new(),
            behaviour: crate::behaviour::Behaviour::default(),
            groups: Groups::default(),
            guilds: crate::guild::Guilds::default(),
            friends: crate::friends::Directories::default(),
            follows: BTreeMap::new(),
            rallies,
            trades: crate::trades::Trades::default(),
            duels: crate::encounters::Invitations::default(),
            pending,
            spawns,
            stories: crate::story::Planner::new(writer),
            out: vec![],
            refresh: BTreeSet::new(),
            published: false,
        })
    }

    pub async fn receive(&mut self, packet: GatewayIn, now: Instant) -> Result<(), Error> {
        match packet {
            GatewayIn::Join {
                session,
                owner,
                name,
            } => self.join(session, Identity { owner, name }, now).await?,
            GatewayIn::Input { session, command } => self.input(session, command, now).await?,
            GatewayIn::Chat {
                session,
                request,
                channel,
            } => {
                self.out.push(crate::chat::audience(
                    &self.players,
                    &self.groups,
                    &self.guilds,
                    session,
                    request,
                    channel,
                ));
            }
            GatewayIn::Leave { session } => self.leave(session, now).await?,
            GatewayIn::Worker { worker, message } => self.worker(worker, message, now).await?,
            GatewayIn::Lost { worker } => {
                self.assignments.lost(worker);
                self.redistribute(now);
            }
            GatewayIn::Outcome {
                encounter,
                result,
                final_life,
                eliminated,
            } => {
                self.settle(encounter, result, &final_life, &eliminated, now)
                    .await?;
            }
        }
        self.publish(now);
        Ok(())
    }

    pub async fn tick(&mut self, now: Instant) -> Result<(), Error> {
        self.redistribute(now);
        self.rallies.expire(now);
        for id in self.spawns.respawn(now) {
            if let Some((zone, _)) = self.world.npc(id) {
                self.refresh_zone(zone);
            }
        }
        if self.groups.expire(now) {
            self.refresh_all();
        }
        for host in self.groups.due(now) {
            self.launch(host, now).await?;
        }
        for &zone in self.world.regions() {
            self.react(zone, now).await?;
            // Idle workers omit empty frames. Finish a throttled retarget
            // even if the other hero stopped during the last interval.
            self.track_followers(zone, now);
        }
        // Bound recovery traffic after an outage. A result always refers to
        // the immutable reservation even if all its people have gone away.
        let mut pending: Vec<_> = self
            .pending
            .iter_mut()
            .filter(|(_, r)| r.check_at <= now)
            .collect();
        pending.sort_unstable_by_key(|(id, r)| (r.check_at, **id));
        for (&encounter, res) in pending.into_iter().take(4) {
            self.out.push(RealmOut::Reconcile { encounter });
            res.check_at = now + Duration::from_secs(8);
        }
        let mut due: Vec<_> = self
            .players
            .iter()
            .filter(|(_, p)| p.dirty && !p.busy && p.checkpoint <= now)
            .map(|(&id, p)| (p.checkpoint, id))
            .collect();
        due.sort_unstable();
        for (_, id) in due.into_iter().take(8) {
            self.checkpoint(id, now).await?;
        }
        self.plan_stories(now).await?;
        self.publish(now);
        Ok(())
    }

    pub fn send(&mut self, session: Uuid, event: Event) {
        self.out.push(RealmOut::Player { session, event });
    }
    pub fn notify(&mut self, session: Uuid, notice: Notice) {
        self.send(session, Event::Notice(notice));
    }

    pub fn refresh(&mut self, session: Uuid) {
        self.refresh.insert(session);
    }

    pub fn refresh_zone(&mut self, zone: Zone) {
        self.refresh.extend(
            self.players
                .iter()
                .filter(|(_, p)| p.c.zone == zone)
                .map(|(&id, _)| id),
        );
    }

    pub fn refresh_all(&mut self) {
        self.refresh.extend(self.players.keys());
    }

    fn publish(&mut self, now: Instant) {
        self.prune_trades(now);
        self.prune_duels(now);
        let ready = self.assignments.ready();
        if self.published != ready {
            self.published = ready;
            self.out.push(RealmOut::Ready(ready));
            info!(ready, "world availability changed");
        }
        // Coalesce roster and private refreshes within the transition.
        for session in std::mem::take(&mut self.refresh) {
            if let Some(player) = self.players.get(&session) {
                self.send(
                    session,
                    Event::View(Box::new(self.snapshot(session, player, now))),
                );
            }
        }
        self.guilds.publish(&self.players, now, &mut self.out);
        self.publish_friends();
    }

    pub fn session_for(&self, avatar: Uuid) -> Option<Uuid> {
        self.players
            .iter()
            .find(|(_, p)| p.c.id == avatar)
            .map(|(&id, _)| id)
    }

    pub(super) fn member(&self, session: Uuid) -> Option<Member> {
        let p = self.players.get(&session)?;
        Some(Member {
            id: p.c.id,
            name: p.identity.character_name(&p.c).to_owned(),
            zone: p.c.zone,
            ready: false,
            people: p.c.appearance.people,
            battling: p.busy,
        })
    }

    fn snapshot(&self, session: Uuid, player: &Player, now: Instant) -> Snapshot {
        let zone = player.c.zone;
        let area = self.world.zone(zone);
        let (arenas, npcs) = self.battlefield(zone);
        let actors = self
            .players
            .values()
            .filter(|p| p.c.zone == zone)
            .map(|p| Actor {
                id: p.c.id,
                name: p.identity.character_name(&p.c).to_owned(),
                appearance: p.c.appearance,
                equipped: p.c.equipped.clone(),
                at: p.c.at,
                busy: p.busy,
            })
            .collect();
        let me = player.projection();
        let quest = progression::quest(self.world, &player.c);
        let quest_zone = quest.and_then(|q| {
            let target = if me.active != Some(q.id) {
                q.from
            } else if q.win && !me.won {
                let Some(enemy) = q.enemy else {
                    return Some(Zone::Forest);
                };
                enemy
            } else {
                q.to
            };
            self.world.npc(target).map(|(zone, _)| zone)
        });
        let mut enemy_rpg = Vec::new();
        let mut enemy_setup = Vec::new();
        for npc in npcs
            .iter()
            .filter(|n| n.role == baylee_world_protocol::NpcRole::Enemy)
        {
            enemy_rpg.push(progression::encounter_rewards(self.world, &me, npc.id));
            if let Some(loot) = self.world.loot(npc.id)
                && loot.enemy_setup() != baylee_world_protocol::EnemySetup::default()
            {
                enemy_setup.push((npc.id, loot.enemy_setup()));
            }
        }
        let proposal = self.groups.prompt(session, now);
        Snapshot {
            enemy_rpg,
            enemy_setup,
            me,
            actors,
            arenas,
            npcs,
            exit: area.exit,
            exits: area.exits.clone(),
            routes: self.routes,
            scenery: area.scenery.clone(),
            obstacles: area.obstacles.clone(),
            quest: quest.cloned(),
            quest_zone,
            party: self
                .groups
                .roster(session)
                .iter()
                .filter_map(|&id| {
                    let mut member = self.member(id)?;
                    member.ready = proposal.is_some() && self.groups.ready_for(session, id);
                    Some(member)
                })
                .collect(),
            invitation: self.groups.invitation(session).and_then(|offer| {
                Some(baylee_world_protocol::PartyInvitation {
                    id: offer.id,
                    leader: self.member(offer.leader)?,
                    size: offer.size,
                })
            }),
            proposal,
            trade: self.trade(session),
            battling: player.busy,
            paused: self.assignments.get(zone).is_none(),
        }
    }
}
