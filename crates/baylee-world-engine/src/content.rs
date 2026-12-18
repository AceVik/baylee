//! Checked, versioned data shared by the realm and its workers.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex};

use baylee_world_protocol::{Exit, MAX_FRAME, NPC_LIMIT, Npc, NpcRole, Point, Quest, Zone, wire};
use sha2::{Digest, Sha256};

use crate::navigation::Navigation;

mod codec;
mod loot;
mod schema;
mod trails;
pub use codec::PackFormat;
use schema::Package;
pub use schema::{Loot, MAX_PACK_BYTES, Profile, ZoneSpec};

/// Compiled starter used by the realm, workers and local editor.
pub const STARTER_PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sonnenhain.bayworld"));

/// Exact source revision, including the container header or legacy JSON spacing.
pub fn pack_digest(bytes: &[u8]) -> String {
    let mut digest = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(digest, "{byte:02x}").expect("write to string");
    }
    digest
}

/// A malformed package never becomes a partially playable world.
#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    /// Failed to open or read the configured package.
    #[error("could not read world content: {0}")]
    Io(#[from] std::io::Error),
    /// Limit both disk reads and in-memory decoding before allocating content.
    #[error("world content exceeds {MAX_PACK_BYTES} bytes")]
    TooLarge,
    /// Invalid or incomplete binary package.
    #[error("invalid binary world package")]
    Binary,
    /// Container version independent of the authored world version.
    #[error("unsupported binary world package version {0}")]
    Format(u8),
    /// Position of a structural mistake, without echoing arbitrary file data.
    #[error("invalid world content at line {line}, column {column}")]
    Json {
        /// One-based file line.
        line: usize,
        /// One-based character column.
        column: usize,
    },
    /// Recognized package with an unsupported content contract.
    #[error("unsupported world content version {0}")]
    Version(u16),
    /// Content invariant failed. ID zero identifies a zone-wide check.
    #[error("{zone:?}, content ID {id}: {reason}")]
    Invalid {
        /// Affected zone.
        zone: Zone,
        /// NPC or quest ID.
        id: u16,
        /// Author-facing failure reason.
        reason: &'static str,
    },
    /// A quest cannot be found or completed in this world.
    #[error("quest {id}: {reason}")]
    Quest {
        /// Affected quest, zero for catalogue-wide errors.
        id: u16,
        /// Author-facing failure reason.
        reason: &'static str,
    },
}

/// An immutable content package and its precomputed routing graphs. The digest
/// covers the exact source bytes so a differently edited file cannot be used
/// on one of the simulation workers by accident.
pub struct World(Arc<WorldData>);

struct WorldData {
    digest: String,
    regions: &'static [Zone],
    areas: [Region; Zone::ALL.len()],
    residents: BTreeMap<u16, Resident>,
    quests: Vec<Quest>,
}

// Only the checked immutable package is indexed. The NPCs keep their authored
// order for client snapshots and patrols, regardless of the number of zones.
struct Resident {
    zone: Zone,
    index: usize,
    tier: u8,
}

#[derive(Default)]
struct Region {
    area: ZoneSpec,
    navigation: Navigation,
}

impl World {
    /// Share the shipped adventure's validated content and navigation graphs.
    /// Each worker still owns its mutable simulation independently.
    ///
    /// # Errors
    /// Reports an invalid package exactly as for custom content.
    pub fn builtin() -> Result<Self, ContentError> {
        // Serialize the initial build, publishing only a completely checked
        // world. An operator-supplied file always goes through validation.
        static STARTER: Mutex<Option<World>> = Mutex::new(None);
        let mut cached = STARTER
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(world) = cached.as_ref() {
            return Ok(Self(Arc::clone(&world.0)));
        }
        let world = Self::from_bytes(STARTER_PACK)?;
        *cached = Some(Self(Arc::clone(&world.0)));
        Ok(world)
    }

    /// Load a replacement package supplied by the operator.
    ///
    /// # Errors
    /// The file is missing, oversized, malformed or internally inconsistent.
    pub fn load(path: &Path) -> Result<Self, ContentError> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take((MAX_PACK_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        Self::from_bytes(&bytes)
    }

    /// Validate a binary or legacy JSON package, identified by its bytes.
    ///
    /// # Errors
    /// The package is too large, malformed or internally inconsistent.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ContentError> {
        Self::assemble(Package::parse(bytes)?, bytes)
    }

    /// Validate a legacy JSON file before accepting players.
    ///
    /// # Errors
    /// The package is too large, malformed or internally inconsistent.
    pub fn from_json(bytes: &[u8]) -> Result<Self, ContentError> {
        Self::assemble(Package::json(bytes)?, bytes)
    }

    fn assemble(mut source: Package, bytes: &[u8]) -> Result<Self, ContentError> {
        let regions = source.prepare_trails()?;
        let mut residents = BTreeMap::new();
        let mut areas = std::array::from_fn(|_| Region::default());
        for zone in Zone::ALL {
            match (regions.contains(&zone), source.take_zone(zone)) {
                (true, Some(mut area)) => {
                    if source.version >= 4 {
                        area.radius = Some(zone.radius());
                    }
                    areas[zone as usize] = area.validate(zone, &mut residents)?;
                }
                // Older content never leases these empty slots.
                (false, None) => {}
                (required, _) => {
                    return Err(ContentError::Invalid {
                        zone,
                        id: 0,
                        reason: if required {
                            "missing region required by package version"
                        } else {
                            "unexpected region for package version"
                        },
                    });
                }
            }
        }
        let world = Self(Arc::new(WorldData {
            digest: pack_digest(bytes),
            regions,
            areas,
            residents,
            quests: source.quests,
        }));
        world.validate_trails()?;
        world.validate_quests()?;
        Ok(world)
    }

    /// Lowercase hexadecimal SHA-256 of the entire accepted source.
    pub fn digest(&self) -> String {
        self.0.digest.clone()
    }

    /// Active regions that need leases. Older packs use only their own zones.
    pub fn regions(&self) -> &'static [Zone] {
        self.0.regions
    }

    /// Content for the requested region. Check [`World::regions`] before
    /// assigning a worker. Inactive regions in legacy packs have empty data.
    pub fn zone(&self, zone: Zone) -> &ZoneSpec {
        &self.0.areas[zone as usize].area
    }

    pub(crate) fn navigation(&self, zone: Zone) -> &Navigation {
        &self.0.areas[zone as usize].navigation
    }

    /// Find a globally unique NPC by stable authored ID.
    pub fn npc(&self, id: u16) -> Option<(Zone, &Npc)> {
        let resident = self.0.residents.get(&id)?;
        Some((
            resident.zone,
            &self.zone(resident.zone).npcs[resident.index],
        ))
    }

    /// Ordered, stable quest chain.
    pub fn quests(&self) -> &[Quest] {
        &self.0.quests
    }

    /// Encounter difficulty. The realm resolves a validated enemy after
    /// checking proximity. Omitted entries use the ordinary encounter (0).
    pub fn tier(&self, id: u16) -> u8 {
        self.0
            .residents
            .get(&id)
            .map_or(0, |resident| resident.tier)
    }

    fn validate_quests(&self) -> Result<(), ContentError> {
        let forest_enemy = self
            .zone(Zone::Forest)
            .npcs
            .iter()
            .any(|npc| npc.role == NpcRole::Enemy);
        let speaker = |id| {
            self.npc(id)
                .is_some_and(|(_, npc)| npc.role != NpcRole::Enemy)
        };
        if !(1..=128).contains(&self.quests().len()) {
            return Err(ContentError::Quest {
                id: 0,
                reason: "expected 1 to 128 quests",
            });
        }
        let mut ids = BTreeSet::new();
        for q in self.quests() {
            let invalid = |reason| ContentError::Quest { id: q.id, reason };
            if !(1..65_000).contains(&q.id) || !ids.insert(q.id) {
                return Err(invalid("expected a unique quest ID from 1 through 64999"));
            }
            if !speaker(q.from) || !speaker(q.to) {
                return Err(invalid("unavailable quest giver or recipient"));
            }
            if let Some(id) = q.enemy {
                if !q.win
                    || self
                        .npc(id)
                        .is_none_or(|(_, npc)| npc.role != NpcRole::Enemy)
                {
                    return Err(invalid(
                        "a named target requires a victory against an enemy",
                    ));
                }
            } else if q.win && !forest_enemy {
                return Err(invalid("no forest opponent for the victory objective"));
            }
            if !q.valid() {
                return Err(invalid("invalid title or description"));
            }
        }
        Ok(())
    }
}

impl ZoneSpec {
    /// Only authored patrols may move. Other inhabitants keep their home.
    pub fn patrols(&self, id: u16) -> bool {
        self.patrols.iter().any(|patrol| patrol.id == id)
    }

    fn validate(
        self,
        zone: Zone,
        residents: &mut BTreeMap<u16, Resident>,
    ) -> Result<Region, ContentError> {
        let invalid = |id, reason| ContentError::Invalid { zone, id, reason };
        if self.obstacles.len() > 32 || self.obstacles.iter().any(|block| !block.valid()) {
            return Err(invalid(0, "invalid geometry or more than 32 obstacles"));
        }
        if self.npcs.len() > NPC_LIMIT || self.patrols.len() > self.npcs.len() {
            return Err(invalid(0, "too many inhabitants or patrols"));
        }
        self.validate_details().map_err(|why| invalid(0, why))?;
        let nav = Navigation::new(&self);
        for (index, npc) in self.npcs.iter().enumerate() {
            let resident = Resident {
                zone,
                index,
                tier: 0,
            };
            if npc.id == 0 || residents.insert(npc.id, resident).is_some() {
                return Err(invalid(npc.id, "duplicate or zero NPC ID"));
            }
            if !npc.valid() {
                return Err(invalid(
                    npc.id,
                    "invalid NPC model, stock, text, voice or coordinates",
                ));
            }
            if nav.route(&self, self.spawn, npc.at).is_none() {
                return Err(invalid(npc.id, "unreachable home position"));
            }
        }
        // Reserve half the relay frame for the player, other actors, quest,
        // party, movement offsets and the gateway's routing envelope.
        if wire::encode(&self.npcs).map_or(true, |v| v.len() > MAX_FRAME / 2) {
            return Err(invalid(0, "NPC catalogue exceeds the snapshot budget"));
        }
        self.validate_loot(zone)?;
        let mut enemies = BTreeSet::new();
        for row in &self.tiers {
            let Some(resident) = residents
                .get_mut(&row.id)
                .filter(|r| r.zone == zone && self.npcs[r.index].role == NpcRole::Enemy)
            else {
                return Err(invalid(row.id, "expected a local enemy for tier"));
            };
            if row.tier > 2 || !enemies.insert(row.id) {
                return Err(invalid(row.id, "expected one tier 0..2 per local enemy"));
            }
            resident.tier = row.tier;
        }
        let mut patrols = BTreeSet::new();
        for patrol in &self.patrols {
            let Some(npc) = self.npcs.iter().find(|npc| npc.id == patrol.id) else {
                return Err(invalid(patrol.id, "patrol has no local NPC"));
            };
            if !patrols.insert(npc.id) || !(1..=16).contains(&patrol.route.len()) {
                return Err(invalid(
                    npc.id,
                    "duplicate patrol or invalid waypoint count",
                ));
            }
            let mut last = npc.at;
            for &next in patrol.route.iter().chain([&npc.at]) {
                if last == next || nav.route(&self, last, next).is_none() {
                    return Err(invalid(npc.id, "repeated or unreachable patrol stop"));
                }
                last = next;
            }
        }
        Ok(Region {
            area: self,
            navigation: nav,
        })
    }
}
