//! Checked, versioned data shared by the realm and its workers.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Read;
use std::path::Path;

use baylee_world_protocol::{Exit, MAX_FRAME, NPC_LIMIT, Npc, NpcRole, Point, Quest, Zone};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::Obstacle;
use crate::navigation::Navigation;

mod loot;
mod trails;
pub use loot::Loot;

const BUILTIN: &[u8] = include_bytes!("../content/sonnenhain.json");
const MAX_BYTES: usize = 512 * 1024;

/// A malformed package never becomes a partially playable world.
#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    /// Failed to open or read the configured package.
    #[error("could not read world content: {0}")]
    Io(#[from] std::io::Error),
    /// Limit both disk reads and in-memory decoding before allocating content.
    #[error("world content exceeds {MAX_BYTES} bytes")]
    TooLarge,
    /// Position of a structural mistake, without echoing arbitrary file data.
    #[error("invalid world content at line {line}, column {column}")]
    Json {
        /// One-based file line.
        line: usize,
        /// One-based character column.
        column: usize,
    },
    /// Recognized JSON with an unsupported content contract.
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
pub struct World {
    digest: String,
    regions: &'static [Zone],
    town: Region,
    forest: Region,
    dungeon: Region,
    quests: Vec<Quest>,
}

struct Region {
    area: ZoneSpec,
    navigation: Navigation,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Package {
    version: u16,
    town: ZoneSpec,
    forest: ZoneSpec,
    dungeon: Option<ZoneSpec>,
    quests: Vec<Quest>,
}

/// The immutable geometry and inhabitants of a single region.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneSpec {
    /// First arrival or fallback if a saved checkpoint is obsolete.
    pub spawn: Point,
    /// Primary interaction point.
    pub exit: Point,
    /// All gates and the walkable paths beyond them.
    #[serde(default)]
    pub exits: Vec<Exit>,
    /// Visual props. Only explicit obstacle footprints block movement.
    #[serde(default)]
    pub scenery: Vec<baylee_world_protocol::Prop>,
    /// Optional dialogue context retained by the server.
    #[serde(default)]
    pub profiles: Vec<crate::Profile>,
    /// Physical footprints in decimetres, before clearance for pedestrians.
    pub obstacles: Vec<Obstacle>,
    /// Home positions, dialogue, model and shop inventory.
    pub npcs: Vec<Npc>,
    #[serde(default)]
    pub(crate) patrols: Vec<Patrol>,
    #[serde(default)]
    tiers: Vec<EnemyTier>,
    #[serde(default)]
    loot: Vec<Loot>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EnemyTier {
    id: u16,
    tier: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Patrol {
    pub(crate) id: u16,
    pub(crate) route: Vec<Point>,
}

impl World {
    /// Load the shipped adventure.
    ///
    /// # Errors
    /// Reports an invalid package exactly as for custom content.
    pub fn builtin() -> Result<Self, ContentError> {
        Self::from_json(BUILTIN)
    }

    /// Load a replacement package supplied by the operator.
    ///
    /// # Errors
    /// The file is missing, oversized, malformed or internally inconsistent.
    pub fn load(path: &Path) -> Result<Self, ContentError> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take((MAX_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        Self::from_json(&bytes)
    }

    /// Validate and index an entire content file before accepting players.
    ///
    /// # Errors
    /// The package is too large, malformed or internally inconsistent.
    pub fn from_json(bytes: &[u8]) -> Result<Self, ContentError> {
        if bytes.len() > MAX_BYTES {
            return Err(ContentError::TooLarge);
        }
        let mut source: Package =
            serde_json::from_slice(bytes).map_err(|e| ContentError::Json {
                line: e.line(),
                column: e.column(),
            })?;
        let regions = source.prepare_trails()?;
        let mut ids = BTreeSet::new();
        let town = source.town.validate(Zone::Town, &mut ids)?;
        let forest = source.forest.validate(Zone::Forest, &mut ids)?;
        let dungeon = if let Some(area) = source.dungeon {
            area.validate(Zone::Dungeon, &mut ids)?
        } else {
            // Version 1 has no lease, gate, inhabitants or quests here.
            let area = ZoneSpec::default();
            Region {
                navigation: Navigation::new(&area),
                area,
            }
        };
        let mut digest = String::with_capacity(64);
        for byte in Sha256::digest(bytes) {
            write!(digest, "{byte:02x}").expect("write to string");
        }
        let world = Self {
            digest,
            regions,
            town,
            forest,
            dungeon,
            quests: source.quests,
        };
        world.validate_trails()?;
        world.validate_quests()?;
        Ok(world)
    }

    /// Lowercase hexadecimal SHA-256 of the entire accepted source.
    pub fn digest(&self) -> String {
        self.digest.clone()
    }

    /// Active regions that need leases. Two for legacy content, three for v2.
    pub fn regions(&self) -> &'static [Zone] {
        self.regions
    }

    fn region(&self, zone: Zone) -> &Region {
        match zone {
            Zone::Town => &self.town,
            Zone::Forest => &self.forest,
            Zone::Dungeon => &self.dungeon,
        }
    }

    /// Content for the requested region.
    pub fn zone(&self, zone: Zone) -> &ZoneSpec {
        &self.region(zone).area
    }

    pub(crate) fn navigation(&self, zone: Zone) -> &Navigation {
        &self.region(zone).navigation
    }

    /// Find a globally unique NPC by stable authored ID.
    pub fn npc(&self, id: u16) -> Option<(Zone, &Npc)> {
        self.regions.iter().find_map(|&zone| {
            self.zone(zone)
                .npcs
                .iter()
                .find(|npc| npc.id == id)
                .map(|npc| (zone, npc))
        })
    }

    /// Ordered, stable quest chain.
    pub fn quests(&self) -> &[Quest] {
        &self.quests
    }

    /// Encounter difficulty. The realm resolves a validated enemy after
    /// checking proximity. Omitted entries use the ordinary encounter (0).
    pub fn tier(&self, id: u16) -> u8 {
        self.regions
            .iter()
            .flat_map(|&zone| &self.zone(zone).tiers)
            .find(|row| row.id == id)
            .map_or(0, |row| row.tier)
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

    fn validate(self, zone: Zone, ids: &mut BTreeSet<u16>) -> Result<Region, ContentError> {
        let invalid = |id, reason| ContentError::Invalid { zone, id, reason };
        if self.obstacles.len() > 32 || self.obstacles.iter().any(|block| !block.valid()) {
            return Err(invalid(0, "invalid geometry or more than 32 obstacles"));
        }
        if self.npcs.len() > NPC_LIMIT || self.patrols.len() > self.npcs.len() {
            return Err(invalid(0, "too many inhabitants or patrols"));
        }
        self.validate_details().map_err(|why| invalid(0, why))?;
        let nav = Navigation::new(&self);
        for npc in &self.npcs {
            if npc.id == 0 || !ids.insert(npc.id) {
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
        if serde_json::to_vec(&self.npcs).map_or(true, |v| v.len() > MAX_FRAME / 2) {
            return Err(invalid(0, "NPC catalogue exceeds the snapshot budget"));
        }
        self.validate_loot(zone)?;
        let mut enemies = BTreeSet::new();
        for row in &self.tiers {
            if row.tier > 2
                || !enemies.insert(row.id)
                || !self
                    .npcs
                    .iter()
                    .any(|n| n.id == row.id && n.role == NpcRole::Enemy)
            {
                return Err(invalid(row.id, "expected one tier 0..2 per local enemy"));
            }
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
