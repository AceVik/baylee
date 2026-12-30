//! Private desktop engine messages and the seat envelopes they carry.
mod messages;
mod snapshot;
pub use messages::{Applied, HostMessage, ResumePoint};

pub mod envelopes;
pub mod external;
pub mod wire;

/// The seat's decklist in `preset`.
#[must_use]
pub fn own_deck(
    preset: &baylee_core::preset::GamePreset,
    seat: baylee_core::ids::PlayerId,
) -> Vec<baylee_core::ids::CardIndex> {
    preset
        .seats
        .get(seat.get() as usize)
        .map_or_default(|spec| spec.deck.iter().map(|entry| entry.card).collect())
}
