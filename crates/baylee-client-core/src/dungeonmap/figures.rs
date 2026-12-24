//! What tells the figures on a map apart: a colour and, always, a sign.

use baylee_core::ids::PlayerId;

/// Colours for the seats neither the reader's nor a team's, in turn order
/// after the reader, sRGB. No two of them, nor one and the reader's own, fall
/// together for a red-green blind eye.
const OTHERS: [[f32; 3]; 7] = [
    [0.34, 0.71, 0.91],
    [0.84, 0.37, 0.00],
    [0.00, 0.62, 0.45],
    [0.80, 0.47, 0.65],
    [0.00, 0.45, 0.70],
    [0.94, 0.89, 0.26],
    [0.22, 0.22, 0.26],
];

/// The colour of `player`'s figure at a table of `seats` as `reader` sees it.
#[must_use]
pub fn colour(reader: PlayerId, player: PlayerId, seats: usize) -> [f32; 3] {
    let after = usize::from(player.get()) + seats - usize::from(reader.get()).min(seats);
    OTHERS[(after % seats.max(1)).saturating_sub(1) % OTHERS.len()]
}

/// One sign for each of `names`: its first letter, or the seat's number where
/// two would share one.
#[must_use]
pub fn signs(names: &[(PlayerId, String)]) -> Vec<String> {
    let first = |name: &str| {
        name.chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().collect::<String>())
    };
    let letters: Vec<_> = names.iter().map(|(_, name)| first(name)).collect();
    names
        .iter()
        .zip(&letters)
        .map(|((player, _), letter)| match letter {
            Some(own) if letters.iter().filter(|other| *other == letter).count() == 1 => {
                own.clone()
            }
            _ => (player.get() + 1).to_string(),
        })
        .collect()
}
