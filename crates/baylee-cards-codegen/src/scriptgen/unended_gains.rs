//! "It gains haste and "When this token dies, draw a card."", "they become
//! 3/3 artifact creatures": no end is printed.
//!
//! What is not printed to end lasts as long as the permanent does (CR
//! 611.2a). The haste of a copied token is read so where its line is
//! (`copy_haste`). An animation, a pump or a granted ability has a script line
//! of its own, and one that names no duration is read as ending with the turn;
//! whether the card says that is only in its text. This module goes over a
//! face once it is read and gives those the duration their sentence has.

use super::Tx;
use super::as_printed::without_reminders;

const ENDS: &str = "duration: Duration::UntilEndOfTurn";
const LASTS: &str = "duration: Duration::Indefinitely";

/// Whether the face makes something a creature.
fn becomes_a_creature(said: &str) -> bool {
    said.split(['.', '\n'])
        .any(|sentence| sentence.contains(" become ") && sentence.contains("creature"))
}

impl Tx<'_> {
    /// Gives the abilities that give haste or make creatures the duration they
    /// are printed with, where the face ends nothing it says. A face that ends
    /// one thing and not another keeps what was read.
    pub(super) fn gains_without_an_end(&mut self, oracle: &str) {
        let said = without_reminders(oracle).to_lowercase();
        if ["until ", "this turn", "as long as"]
            .iter()
            .any(|end| said.contains(end))
        {
            return;
        }
        let haste = ["gain haste", "gains haste"]
            .iter()
            .any(|gain| said.contains(gain));
        let becomes = becomes_a_creature(&said);
        for ability in &mut self.body.abilities {
            let gives_haste = haste
                && [
                    "keywords: KeywordSet::HASTE",
                    "AddKeyword(KeywordSet::HASTE)",
                ]
                .iter()
                .any(|gain| ability.contains(gain));
            if gives_haste || (becomes && ability.contains("Modifier::AddType(")) {
                *ability = ability.replace(ENDS, LASTS);
            }
        }
    }
}
