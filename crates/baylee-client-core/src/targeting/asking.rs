//! Which ability of a card a target question belongs to, and whether that one
//! asks once for each player.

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
