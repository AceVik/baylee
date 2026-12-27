//! Gateway selection: compatible installed artifacts, never remote executable paths.
use baylee_core::preset::LoopPolicy;
use baylee_protocol::execution::{Identity, Variant};

#[cfg(test)]
mod tests;

pub(super) fn native(variant: Variant) -> Identity {
    let ai_generation = if variant == Variant::Tower {
        baylee_tower::v2::generation::CURRENT.ai_generation
    } else {
        baylee_core::preset::AIProfile::GENERATION
    };
    Identity::native(
        variant,
        baylee_build::short(),
        baylee_build::COMMIT,
        u32::from(ai_generation),
    )
}

/// The engine this gateway's own build plays ranked duels on, whether or not
/// anybody has it.
pub(crate) fn own_ranked() -> Identity {
    native(Variant::StandardLoops)
}

/// Why a gateway that starts its agent itself has no engine for ranked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoRanked {
    /// The release's package is not here (yet).
    NoRelease,
    /// This gateway was built from other source than the release.
    OtherSource,
}

/// Follows what the supervisor says of the checked release, for the choice of
/// an engine. Nothing to follow where the operator runs the agent.
pub(crate) fn follow_release(state: &crate::Shared) {
    let Some(supervised) = &state.supervised else {
        return;
    };
    let mut told = supervised.told();
    state.agents.lock().brought = Some(Vec::new());
    let state = state.clone();
    tokio::spawn(async move {
        loop {
            let engines = told
                .borrow_and_update()
                .release
                .as_ref()
                .map_or_else(Vec::new, |release| release.engines.clone());
            state.agents.lock().brought = Some(engines);
            if told.changed().await.is_err() {
                return;
            }
        }
    });
}

pub(crate) const fn standard_variant(policy: LoopPolicy) -> Variant {
    match policy {
        LoopPolicy::Off => Variant::Standard,
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => Variant::StandardLoops,
    }
}

impl super::Agents {
    /// Least busy installed exact artifact. A cohort can never fall back to this release.
    pub(crate) fn pick_exact(&self, identity: &Identity) -> Option<(String, Identity)> {
        self.connected
            .iter()
            .filter(|(_, agent)| agent.has_room() && agent.engines.contains(identity))
            .min_by(|(a_id, a), (b_id, b)| {
                a.games
                    .len()
                    .cmp(&b.games.len())
                    .then_with(|| a_id.cmp(b_id))
            })
            .map(|(id, _)| (id.clone(), identity.clone()))
    }

    /// The engine a new game that is not ranked is played on: this gateway's
    /// own build where an agent offers it, else, for a gateway that starts its
    /// agent itself, the checked release's. An operator who changed the source
    /// and built only the gateway plays on the release's engine.
    pub(crate) fn casual_identity(&self, variant: Variant) -> Identity {
        let own = native(variant);
        if self.installed_spare(&own).is_some() {
            return own;
        }
        self.brought
            .iter()
            .flatten()
            .find(|engine| {
                engine.variant == variant
                    && engine.valid()
                    && self.installed_spare(engine).is_some()
            })
            .cloned()
            .unwrap_or(own)
    }

    /// The engine a new ranked duel is played on, or why there is none here.
    ///
    /// Always this gateway's own build: the opening is the *gateway's* code
    /// (its cards, its presets), which an engine's identity does not cover, so
    /// two hosts of different source could disagree in every match. Where the
    /// gateway starts its agent itself, the engine must be the signed
    /// release's besides, which is what every other host has.
    pub(crate) fn ranked_identity(&self) -> Result<Identity, NoRanked> {
        let own = own_ranked();
        match &self.brought {
            None => Ok(own),
            Some(release) if release.contains(&own) => Ok(own),
            Some(release) if release.is_empty() => Err(NoRanked::NoRelease),
            Some(_) => Err(NoRanked::OtherSource),
        }
    }

    /// The current competitive artifact is still installed when its last slot
    /// is busy. Keeping it visible allows an occupied replica to renew its lease.
    pub(crate) fn ranked_replica_capacity(&self) -> Option<(Identity, usize)> {
        let identity = self.ranked_identity().ok()?;
        identity.ranked_compatibility()?;
        self.installed_spare(&identity).map(|free| (identity, free))
    }

    /// How many more games of exactly this engine could start; `None` where no
    /// agent has it.
    pub(crate) fn installed_spare(&self, required: &Identity) -> Option<usize> {
        self.connected
            .values()
            .filter(|a| a.engines.contains(required))
            .map(|a| {
                if a.capacity == 0 {
                    64
                } else {
                    (a.capacity as usize).saturating_sub(a.games.len()).min(64)
                }
            })
            .reduce(|total, free| (total + free).min(64))
    }

    /// Installed compatibility survives full agents; availability is a separate subset.
    /// Only this build's protocol: an older Tower build an agent keeps is no
    /// artifact a new run may be put on.
    pub(crate) fn tower_inventory(&self) -> Option<TowerInventory> {
        let mut installed = Vec::new();
        let mut available = Vec::new();
        for agent in self.connected.values() {
            for identity in &agent.engines {
                if identity.variant != Variant::Tower || !identity.valid() {
                    continue;
                }
                if !installed.contains(identity) {
                    installed.push(identity.clone());
                    if installed.len() > baylee_protocol::execution::MAX_CAPABILITIES {
                        return None;
                    }
                }
                if agent.has_room() && !available.contains(identity) {
                    available.push(identity.clone());
                }
            }
        }
        installed.sort_by_key(Identity::to_metadata);
        available.sort_by_key(Identity::to_metadata);
        (installed.is_empty() || baylee_protocol::execution::valid_capabilities(&installed))
            .then_some(TowerInventory {
                installed,
                available,
            })
    }

    /// Least busy compatible agent, deterministic tie break, and its exact artifact.
    /// Retained certified v1 challenges freeze a build; ordinary games use this release.
    ///
    /// A challenge's build is the whole of its contract beside the variant
    /// its preset needs and this gateway's protocol: that build's rules, AI
    /// generation and features are what certified the task, and they are
    /// that build's own, not this release's. Asking a retained engine for
    /// this release's AI generation refused every task the moment the house
    /// AI moved on (0.3.1, generation 33), and no Daily or Weekly started.
    pub(crate) fn pick_variant(
        &self,
        variant: Variant,
        executor: Option<&str>,
    ) -> Option<(String, Identity)> {
        let expected = self.casual_identity(variant);
        self.connected
            .iter()
            .filter(|(_, agent)| agent.has_room())
            .filter_map(|(id, agent)| {
                let engine = agent.engines.iter().find(|identity| {
                    if let Some(build) = executor {
                        identity.valid()
                            && identity.build == build
                            && identity.variant == expected.variant
                    } else {
                        **identity == expected
                    }
                })?;
                Some((id, agent, engine))
            })
            .min_by(|(id_a, a, _), (id_b, b, _)| {
                a.games
                    .len()
                    .cmp(&b.games.len())
                    .then_with(|| id_a.cmp(id_b))
            })
            .map(|(id, _, engine)| (id.clone(), engine.clone()))
    }
}

impl super::Agents {
    /// The builds of every connected competitive (`standard-loops`) engine,
    /// with each one's AI, for the log line of a challenge no agent can run.
    /// Builds and generations only: no path, name or address.
    pub(crate) fn standard_loops_builds(&self) -> Vec<String> {
        let mut builds: Vec<String> = self
            .connected
            .values()
            .flat_map(|agent| &agent.engines)
            .filter(|identity| identity.variant == Variant::StandardLoops)
            .map(|identity| format!("{} [{}]", identity.build, identity.ai))
            .collect();
        builds.sort();
        builds.dedup();
        builds
    }
}

pub(crate) struct TowerInventory {
    pub installed: Vec<Identity>,
    pub available: Vec<Identity>,
}

/// Every field must agree, including the legacy build used by record/challenge readers.
/// An older build an agent keeps matches the game it was ordered for: one an
/// older build began and goes on with.
pub(crate) fn matches(
    expected: Option<&Identity>,
    hello: &baylee_protocol::v1::EngineHello,
) -> bool {
    expected.is_some_and(|expected| {
        hello.build == expected.build
            && Identity::from_hostable_metadata(&hello.execution).as_ref() == Some(expected)
    })
}
