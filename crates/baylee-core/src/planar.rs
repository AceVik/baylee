//! The planar die of a Planechase game (CR 901.3).

/// The face the planar die shows: one planeswalk face, one chaos face and
/// four blank ones on its six sides (CR 901.3a).
///
/// Its own type and no number, because a planar roll has no numerical
/// result an effect could read (CR 901.9d). The engine's journal and the
/// game log carry the same type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PlanarFace {
    /// Nothing happens (CR 901.9a).
    Blank,
    /// Chaos ensues (CR 901.9b).
    Chaos,
    /// The planeswalking ability triggers (CR 901.9c).
    Planeswalk,
}

impl PlanarFace {
    /// Every face once, blank first.
    pub const ALL: [Self; 3] = [Self::Blank, Self::Chaos, Self::Planeswalk];
}
