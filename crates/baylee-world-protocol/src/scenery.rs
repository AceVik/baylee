//! Renderer-independent asset vocabulary. No remote resource names or paths.
mod clearance;

use crate::Point;
use serde::{Deserialize, Serialize};

/// A finite kit whose meshes, materials and code ship with the game.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum Model {
    House,
    Wall,
    Roof,
    Door,
    Arch,
    Pillar,
    Tree,
    Pine,
    Boulder,
    Crate,
    Brazier,
    Stall,
    Fence,
}

/// One author-controlled instance. Distances use the same units as movement.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prop {
    /// Local mesh identifier.
    pub model: Model,
    /// Ground anchor.
    pub at: Point,
    /// Positive rotation around the up axis in whole degrees.
    pub yaw: u16,
    /// Percentage of the model's original size.
    pub scale: u16,
}

/// Bounds total draw cost before the first mesh is built. Count high-cost kits
/// and dynamic lights separately so even unusual combinations remain bounded.
#[must_use]
pub fn valid_scenery(items: &[Prop]) -> bool {
    items.len() <= 192
        && items
            .iter()
            .all(|p| p.at.in_bounds() && p.yaw < 360 && (25..=300).contains(&p.scale))
        && items.iter().filter(|p| p.model == Model::Brazier).count() <= 8
        && items
            .iter()
            .filter(|p| {
                matches!(
                    p.model,
                    Model::House | Model::Stall | Model::Tree | Model::Pine
                )
            })
            .count()
            <= 40
}

/// Public collision footprint. The simulation owns routing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Footprint {
    /// Building, bank or dungeon masonry.
    Rect {
        /// North-west.
        min: Point,
        /// South-east.
        max: Point,
    },
    /// Tree, column or fountain.
    Disc {
        /// Centre.
        center: Point,
        /// Radius in decimetres.
        radius: i16,
    },
}

impl Footprint {
    /// Reject inverted or out-of-range geometry before tessellation.
    #[must_use]
    pub fn valid(self) -> bool {
        match self {
            Self::Rect { min, max } => {
                min.in_bounds() && max.in_bounds() && min.x < max.x && min.z < max.z
            }
            Self::Disc { center, radius } => center.in_bounds() && (1..=240).contains(&radius),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_assets_are_not_paths_or_unbounded_light_sources() {
        let fire = Prop {
            model: Model::Brazier,
            at: Point::default(),
            scale: 100,
            yaw: 0,
        };
        assert!(valid_scenery(&[fire; 8]));
        assert!(!valid_scenery(&[fire; 9]));
        assert!(!valid_scenery(&[Prop { yaw: 360, ..fire }]));
        assert!(!valid_scenery(&[Prop { scale: 0, ..fire }]));
        assert!(serde_json::from_str::<Model>(r#""../House""#).is_err());
    }
}
