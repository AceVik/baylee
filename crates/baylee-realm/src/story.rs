//! Personal epilogue. Only the single-writer coordinator touches a character.
//! A model may suggest a route and prose, never a character edit.
mod arc;
mod dialogue;
mod local;
#[cfg(test)]
mod tests;

use crate::realm::{Player, Realm};
use arc::{Cast, Draft};
use baylee_realm_store::Error;
use baylee_world_engine::World;
use baylee_world_model::Model;
use baylee_world_protocol::{Character, NpcRole, Quest, TALE_IDS};
use std::collections::BTreeMap;
use tokio::{
    task::{Id, JoinSet},
    time::Instant,
};
use uuid::Uuid;

const CAPACITY: usize = 2;

fn finished(world: &World, c: &Character) -> bool {
    c.completed.len() >= world.quests().len()
        && world.quests().iter().all(|q| c.completed.contains(&q.id))
}

// Character::valid checks lengths, sequencing, IDs and payouts on each read.
// Check the links again against the current pack before offering any step.
fn playable(world: &World, steps: &[Quest]) -> bool {
    steps.len() == TALE_IDS.len()
        && world.quests().last().is_some_and(|q| q.to == steps[0].from)
        && steps.iter().all(|q| {
            world.npc(q.to).is_some_and(|(_, npc)| {
                npc.role != NpcRole::Enemy
                    && q.description
                        .de
                        .strip_suffix('.')
                        .is_some_and(|s| s.ends_with(&npc.name.de))
                    && q.description
                        .en
                        .strip_suffix('.')
                        .is_some_and(|s| s.ends_with(&npc.name.en))
            })
        })
}

pub(super) fn available<'c>(world: &World, c: &'c Character) -> &'c [Quest] {
    if finished(world, c) && playable(world, &c.tale) {
        &c.tale
    } else {
        &[]
    }
}

// Completion is one atomic checkpoint, including the fallback if the player
// has already caught up with a pending authoring request.
pub(super) fn finish_campaign(world: &World, c: &mut Character) {
    if c.tale.is_empty()
        && finished(world, c)
        && let Some(cast) = Cast::new(world, c)
    {
        c.tale = cast.fallback(world);
    }
}

struct Ticket {
    session: Uuid,
    character: Uuid,
    cast: Cast,
}

impl Ticket {
    // Merge into the latest live state, never the state at request time.
    // A disconnected link, an active duel or an existing tale wins the race.
    fn apply(self, world: &World, player: &Player, draft: Option<Draft>) -> Option<Character> {
        if player.busy || player.c.id != self.character || !player.c.tale.is_empty() {
            return None;
        }
        let mut next = player.c.clone();
        next.tale = draft
            .and_then(|draft| self.cast.approve(world, draft))
            .unwrap_or_else(|| self.cast.fallback(world));
        (playable(world, &next.tale) && next.valid()).then_some(next)
    }
}

// One writer per process. A link failure drops the session's tasks without
// renewing the remote allowance or prompting for Keychain access again.
#[derive(Default)]
pub(super) struct Writer {
    model: Option<Model>,
    remaining: Option<u32>,
}

impl Writer {
    pub(super) fn configured() -> Self {
        let Ok(name) = std::env::var("BAYLEE_REALM_STORY_MODEL") else {
            return Self::default();
        };
        let limit = std::env::var_os("BAYLEE_REALM_STORY_REMOTE_LIMIT");
        let limit = limit
            .as_deref()
            .map(|value| value.to_str().unwrap_or_default());
        Self::configure(name, limit, Model::configured).unwrap_or_else(|reason| {
            tracing::warn!(
                reason,
                "story model disabled, using authored dialogue and epilogues"
            );
            Self::default()
        })
    }

    fn configure(
        name: String,
        limit: Option<&str>,
        load: impl FnOnce(String) -> Result<Model, &'static str>,
    ) -> Result<Self, &'static str> {
        let remaining = if Model::is_deepseek(&name) {
            let count = limit
                .unwrap_or("10")
                .parse::<u32>()
                .map_err(|_| "invalid BAYLEE_REALM_STORY_REMOTE_LIMIT")?;
            if count == 0 {
                return Ok(Self::default());
            }
            Some(count)
        } else {
            None
        };
        let model = load(name)?;
        if let Some(requests) = remaining {
            tracing::info!(
                requests,
                "DeepSeek dialogue and epilogues enabled for this process"
            );
        }
        Ok(Self {
            model: Some(model),
            remaining,
        })
    }

    fn reserve(&mut self) -> Option<Model> {
        let model = self.model.clone()?;
        if let Some(remaining) = &mut self.remaining {
            *remaining = remaining.checked_sub(1)?;
            if *remaining == 0 {
                self.model = None;
                tracing::info!(
                    "remote story request limit reached, further stories use authored text"
                );
            }
        }
        Some(model)
    }
}

pub(super) struct Planner<'a> {
    writer: &'a mut Writer,
    lines: dialogue::Lines,
    tasks: JoinSet<Option<Draft>>,
    pending: BTreeMap<Id, Ticket>,
}

impl<'a> Planner<'a> {
    pub(super) fn new(writer: &'a mut Writer) -> Self {
        Self {
            writer,
            lines: dialogue::Lines::default(),
            tasks: JoinSet::new(),
            pending: BTreeMap::new(),
        }
    }

    /// A replacement pack may move the end of the campaign, remove a speaker
    /// or change its role. Keep all paid IDs even when replanning the route.
    /// Called only on entry or after a reservation has settled.
    pub(super) fn restore(&self, world: &World, c: &mut Character) -> bool {
        let mut changed = false;
        if !c.tale.is_empty() && !playable(world, &c.tale) {
            c.tale = Cast::new(world, c).map_or_else(Vec::new, |cast| cast.fallback(world));
            changed = true;
        }
        if c.active.is_some_and(|id| TALE_IDS.contains(&id))
            && (c.tale.is_empty() || !finished(world, c))
        {
            c.active = None;
            c.won = false;
            changed = true;
        }
        // Never charge a remote request just for restoring an old save.
        // A completed hero must have a route even if another session spends
        // the final allowance between this restore and the next tick.
        if (self.writer.model.is_none() || self.writer.remaining.is_some()) && c.tale.is_empty() {
            finish_campaign(world, c);
            changed |= !c.tale.is_empty();
        }
        changed
    }

    fn submit<F: Future<Output = Option<Draft>> + Send + 'static>(
        &mut self,
        world: &World,
        session: Uuid,
        player: &Player,
        write: impl FnOnce(Model, arc::Facts) -> F,
    ) {
        let c = &player.c;
        if player.busy
            || !c.tale.is_empty()
            || self.full()
            || (c.met.is_empty() && !finished(world, c))
            || self.pending.values().any(|ticket| ticket.character == c.id)
        {
            return;
        }
        let Some(cast) = Cast::new(world, c) else {
            return;
        };
        let Some(model) = self.writer.reserve() else {
            return;
        };
        let facts = cast.facts(world, c);
        // The serialized facts contain no session, owner, hero ID or free
        // text from a player. The job cannot obtain the character or store.
        let handle = self.tasks.spawn(write(model, facts));
        self.pending.insert(
            handle.id(),
            Ticket {
                session,
                character: c.id,
                cast,
            },
        );
    }

    fn poll(&mut self) -> Option<(Ticket, Option<Draft>)> {
        let (id, draft) = self
            .tasks
            .try_join_next_with_id()?
            .unwrap_or_else(|e| (e.id(), None));
        self.pending.remove(&id).map(|ticket| (ticket, draft))
    }
}

impl Realm<'_> {
    pub(super) async fn plan_stories(&mut self, now: Instant) -> Result<(), Error> {
        self.deliver_greetings();
        // Even the last allowed request must still be collected.
        while let Some((ticket, draft)) = self.stories.poll() {
            let session = ticket.session;
            if let Some(player) = self.players.get(&session)
                && let Some(next) = ticket.apply(self.world, player, draft)
            {
                self.commit(session, next, now).await?;
                self.refresh(session);
            }
        }
        for (&session, player) in &self.players {
            if self.stories.writer.model.is_none() || self.stories.full() {
                break;
            }
            self.stories
                .submit(self.world, session, player, local::plan);
        }
        Ok(())
    }
}
