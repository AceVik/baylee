//! The Ring, the emblem a player gets when "the Ring tempts you" (CR 701.54).
//!
//! No card on the table shows what it does, so its abilities stand here once,
//! beside the dungeons' rooms ([`crate::dungeon`]), for everyone who has to
//! say them: the client's sheet and the language-model seat's narrator.

/// The Ring's four abilities in the order it gains them. The first, second
/// and fourth are said as CR 701.54c says them; in the third "that creature's
/// controller" stands for the rule's "the blocking creature's controller".
pub const ABILITIES: [&str; 4] = [
    "Your Ring-bearer is legendary and can't be blocked by creatures with greater power.",
    "Whenever your Ring-bearer attacks, draw a card, then discard a card.",
    "Whenever your Ring-bearer becomes blocked by a creature, that creature's controller \
     sacrifices it at end of combat.",
    "Whenever your Ring-bearer deals combat damage to a player, each opponent loses 3 life.",
];

/// How many of the [`ABILITIES`] are in force for a player the Ring has
/// tempted `temptations` times: one more each time, and all four from the
/// fourth on (CR 701.54c).
#[must_use]
pub const fn level(temptations: u8) -> u8 {
    if temptations < 4 { temptations } else { 4 }
}

/// The abilities in force at `level`.
#[must_use]
pub fn in_force(level: u8) -> &'static [&'static str] {
    &ABILITIES[..usize::from(level).min(ABILITIES.len())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_temptation_adds_an_ability_and_the_fifth_none() {
        let force: Vec<usize> = (0..=5).map(|times| in_force(level(times)).len()).collect();
        assert_eq!(force, [0, 1, 2, 3, 4, 4]);
        assert_eq!(level(u8::MAX), 4);
        assert_eq!(in_force(u8::MAX).len(), 4);
    }
}
