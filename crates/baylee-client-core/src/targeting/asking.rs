//! Which ability of a card a target question belongs to, whether that one
//! asks once for each player, and whether it waits for a yes as it resolves.

use baylee_cards::lines::{self, AbilityLine};
use baylee_cards_dsl::{AbilityDef, SpellMode};
use baylee_view::TargetingContext;

/// Whether the ability asking chooses its targets player by player ("for each
/// opponent, up to one target creature that player controls", CR 601.2c).
///
/// A card may print one that does beside one that does not, so the question's
/// own line decides. A line that is no ability's own is that of a trigger an
/// ability creates ("when you do, …"). Where the host names no line, the
/// answer is yes only if it is yes for every ability with targets.
pub(super) fn asks_player_by_player(context: &TargetingContext) -> bool {
    let Some(rules) = context.source.rules else {
        return false;
    };
    let face = usize::from(rules.face);
    let Some((card, printed)) =
        baylee_cards::by_index(rules.card).and_then(|card| Some((card, card.faces.get(face)?)))
    else {
        return false;
    };
    let abilities = card.abilities_for_face(face);
    let second = context.second;
    if context.whole_spell {
        return !second
            && printed
                .kicked_targets
                .is_some_and(|req| req.asks_player_by_player())
            || abilities.iter().any(|ability| {
                matches!(ability, AbilityDef::Spell { .. })
                    && ability.asks_player_by_player(second) == Some(true)
            });
    }
    let modes = lines::face_modes(abilities);
    let Some(text) = context.text else {
        let mut own = abilities
            .iter()
            .filter_map(|ability| ability.asks_player_by_player(second))
            .chain(
                modes
                    .iter()
                    .filter_map(|mode| mode.asks_player_by_player(second)),
            )
            .peekable();
        return if own.peek().is_some() {
            own.all(|asks| asks)
        } else {
            abilities
                .iter()
                .any(AbilityDef::trigger_asks_player_by_player)
        };
    };
    let here = |line: Option<AbilityLine>| {
        text.face == rules.face
            && line.is_some_and(|line| line.line == text.line && line.of == text.of)
    };
    let mut asking = abilities
        .iter()
        .enumerate()
        .filter(|&(index, _)| {
            u32::try_from(index)
                .is_ok_and(|index| here(lines::ability_line(rules.card, face, index)))
        })
        .map(|(_, ability)| {
            ability
                .asks_player_by_player(second)
                .unwrap_or_else(|| ability.trigger_asks_player_by_player())
        })
        .chain(
            modes
                .iter()
                .enumerate()
                .filter(|&(index, _)| here(lines::mode_line(rules.card, face, index)))
                .map(|(_, mode)| {
                    mode.asks_player_by_player(second)
                        .unwrap_or_else(|| mode.trigger_asks_player_by_player())
                }),
        )
        .peekable();
    if asking.peek().is_some() {
        asking.any(|asks| asks)
    } else {
        abilities
            .iter()
            .any(AbilityDef::trigger_asks_player_by_player)
            || modes.iter().any(SpellMode::trigger_asks_player_by_player)
    }
}

/// The abilities and modes the question's own sentence belongs to. Empty
/// where the host names no sentence.
fn asking(context: &TargetingContext) -> (Vec<&'static AbilityDef>, Vec<&'static SpellMode>) {
    let none = (Vec::new(), Vec::new());
    let Some(rules) = context.source.rules else {
        return none;
    };
    let face = usize::from(rules.face);
    let Some(card) = baylee_cards::by_index(rules.card).filter(|card| card.faces.len() > face)
    else {
        return none;
    };
    let abilities = card.abilities_for_face(face);
    if context.whole_spell {
        // A kicked spell asks for other targets, and the question does not
        // say whether this one was.
        if card.faces[face].kicked_targets.is_some() {
            return none;
        }
        let spells = abilities
            .iter()
            .filter(|ability| matches!(ability, AbilityDef::Spell { .. }))
            .collect();
        return (spells, Vec::new());
    }
    let Some(text) = context.text.filter(|text| text.face == rules.face) else {
        return none;
    };
    let here = |line: Option<AbilityLine>| {
        line.is_some_and(|line| line.line == text.line && line.of == text.of)
    };
    let listed = (0..)
        .zip(abilities)
        .filter(|&(index, _)| here(lines::ability_line(rules.card, face, index)))
        .map(|(_, ability)| ability)
        .collect();
    let modes = lines::face_modes(abilities)
        .iter()
        .enumerate()
        .filter(|&(index, _)| here(lines::mode_line(rules.card, face, index)))
        .map(|(_, mode)| mode)
        .collect();
    (listed, modes)
}

/// Whether the ability asking names its targets now and does nothing unless
/// its controller says yes as it resolves (CR 603.5): "you may destroy target
/// artifact". A player who would rather not is not being forced, and nothing
/// else in the question says so.
///
/// No wherever the host names no line, or abilities that differ share it.
#[must_use]
pub fn decided_as_it_resolves(context: &TargetingContext) -> bool {
    let (abilities, modes) = asking(context);
    let second = context.second;
    !(abilities.is_empty() && modes.is_empty())
        && abilities
            .iter()
            .all(|ability| ability.decided_as_it_resolves(second))
        && modes.iter().all(|mode| mode.decided_as_it_resolves(second))
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{ACIDIC_SLIME, TUKTUK_SCRAPPER};
    use baylee_core::ids::CardIndex;

    /// The question the first ability of `card` asks, as the host sends it.
    fn asked_by(card: CardIndex, ability: u32) -> TargetingContext {
        let line = lines::ability_line(card, 0, ability).expect("the ability has a line");
        let mut source = crate::test_support::printed(2, 0, "source", 1);
        source.rules = Some(baylee_view::RulesFace { card, face: 0 });
        TargetingContext {
            source,
            text: Some(baylee_view::StackText {
                face: 0,
                line: line.line,
                of: line.of,
            }),
            whole_spell: false,
            second: false,
            batch_count: 1,
            side: None,
        }
    }

    /// "You may destroy target artifact" (Tuktuk Scrapper) names its target
    /// first and asks as it resolves; "destroy target …" (Acidic Slime) asks
    /// nothing more.
    #[test]
    fn only_a_may_ability_is_decided_as_it_resolves() {
        let may = asked_by(TUKTUK_SCRAPPER, 0);
        assert!(decided_as_it_resolves(&may));
        let slime = baylee_cards::by_index(ACIDIC_SLIME).expect("the card");
        let aims = slime
            .abilities
            .iter()
            .position(|ability| ability.asks_player_by_player(false).is_some())
            .expect("it targets");
        let must = asked_by(ACIDIC_SLIME, u32::try_from(aims).expect("few"));
        assert!(!decided_as_it_resolves(&must));
        assert!(
            !decided_as_it_resolves(&TargetingContext { text: None, ..may }),
            "the host named no line"
        );
    }
}
