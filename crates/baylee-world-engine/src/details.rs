//! Per-inhabitant authored background and presentation safeguards.
use crate::ZoneSpec;
use baylee_world_protocol::{Footprint, valid_scenery};
use std::collections::BTreeSet;

impl ZoneSpec {
    pub(crate) fn validate_details(&self) -> Result<(), &'static str> {
        let bound = self.radius();
        if self.obstacles.iter().any(|block| match *block {
            Footprint::Rect { min, max } => !min.within(bound) || !max.within(bound),
            Footprint::Disc { center, .. } => !center.within(bound),
        }) || self.scenery.iter().any(|item| !item.at.within(bound))
        {
            return Err("scenery or obstacle outside the region");
        }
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
