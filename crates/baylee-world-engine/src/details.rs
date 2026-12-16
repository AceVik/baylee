//! Per-inhabitant authored background and presentation safeguards.
use crate::ZoneSpec;
use baylee_world_protocol::valid_scenery;
use std::collections::BTreeSet;

impl ZoneSpec {
    pub(crate) fn validate_details(&self) -> Result<(), &'static str> {
        if !valid_scenery(&self.scenery) {
            return Err(
                "invalid prop or scene budget exceeded (192 props, 40 complex kits, 8 fires)",
            );
        }
        let mut speakers = BTreeSet::new();
        if self.profiles.len() > self.npcs.len()
            || !self.profiles.iter().all(|p| {
                speakers.insert(p.id)
                    && self.npcs.iter().any(|npc| npc.id == p.id)
                    && p.personality.valid(160)
                    && p.history.valid(384)
            })
        {
            return Err("invalid, duplicate or unassigned personality profile");
        }
        Ok(())
    }
}
