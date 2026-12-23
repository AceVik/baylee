//! "Any number of target players", "two target opponents": one instance of
//! "target" that names more than one player.
//!
//! The engine answers `PlayerRel::Chosen` with all of them, in turn order,
//! for an effect that acts on each player it is given. An effect that acts on
//! one player would act on the first of them alone, so a line that names
//! several is read only when each of its effects is known to reach them all,
//! or to be the controller's own.

use super::{Chain, Params, Tx};

const PLAYERS: [&str; 2] = ["TargetSpec::AnyPlayer", "TargetSpec::AnyOpponent"];

/// The effects that act on every player `PlayerRel::Chosen` names, each at
/// most once per line in its own player field.
const EACH_OF_THEM: &[&str] = &[
    "Effect::DrawCardsFor {",
    "Effect::DiscardHand {",
    "Effect::DiscardForPlayers {",
    "Effect::DiscardAmountForPlayers {",
    "Effect::Mill {",
    "Effect::LoseLife {",
    "Effect::GainLifeFor {",
    "Effect::SacrificeFilter {",
    "Effect::SacrificeAmountForPlayers {",
    "Effect::ExileGraveyard {",
    "Effect::ExileTop {",
];

/// The top cards of each of their libraries, exiled by one instruction, and
/// then what is said of those cards, whoever owns them.
const THEIR_TOPS: &str =
    "Effect::CaptureAffected { first: &[Effect::ExileTop { who: PlayerRel::Chosen, ";

/// What two of them do with each other: read only for exactly two.
const THE_TWO: &str = "Effect::TargetPlayersExchangeLifeTotals";

/// What the controller does once, whoever was named.
const YOURS: &[&str] = &[
    "Effect::DrawCards {",
    "Effect::draw(",
    "Effect::GainLife {",
    "Effect::AddMana {",
    "Effect::mana(",
    // A line that only names its targets.
    "Effect::PumpTarget { power: Amount::Fixed(0), toughness: Amount::Fixed(0), \
     keywords: KeywordSet::EMPTY,",
];

/// "They each search their library": the search acts on one library, so it is
/// repeated for each of them.
const EACH_SEARCHES: &str = "Effect::SearchLibraryOf { library: PlayerRel::Chosen, ";
const ONE_AFTER_ANOTHER: &str = "Effect::ForEachPlayer { players: PlayerRel::Chosen, effects: &[Effect::SearchLibraryOf { \
     library: PlayerRel::EventPlayer, ";

/// Whether `effect` is done by, or to, each of several chosen players. One
/// that names them outside its own player field ("equal to the cards in that
/// player's hand") has an amount of its own for each, which it cannot say.
fn reaches_each(effect: &str) -> bool {
    // "If you're the monarch, ten instead": one of two lists, for all.
    if let Some((asked, lists)) = effect
        .strip_prefix("Effect::IfCondition { condition: ")
        .and_then(|rest| rest.split_once(", then: &["))
    {
        return !asked.contains("Chosen")
            && lists.match_indices("Effect::").all(|(at, head)| {
                let one = &lists[at..];
                let end = one[head.len()..]
                    .find(head)
                    .map_or(one.len(), |next| next + head.len());
                reaches_each(&one[..end])
            });
    }
    match effect.matches("PlayerRel::Chosen").count() {
        0 => YOURS.iter().any(|head| effect.starts_with(head)),
        1 => {
            effect.starts_with(ONE_AFTER_ANOTHER)
                || (effect.starts_with(THEIR_TOPS) && effect.matches("Chosen").count() == 1)
                || (EACH_OF_THEM.iter().any(|head| effect.starts_with(head))
                    && ["who: ", "target: ", "player: "]
                        .iter()
                        .any(|field| effect.contains(&format!("{field}PlayerRel::Chosen"))))
        }
        _ => false,
    }
}

/// Whether a filter the effect points at asks about the chosen player: each
/// of several has another answer to it, and the effect takes one.
pub(super) fn filter_asks_them(statics: &str, effect: &str) -> bool {
    statics.lines().any(|line| {
        line.contains("PlayerRel::Chosen")
            && line
                .strip_prefix("static ")
                .and_then(|rest| rest.split_once(": "))
                .is_some_and(|(name, _)| {
                    effect
                        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                        .any(|word| word == name)
                })
    })
}

impl Tx<'_> {
    /// Claims the bounds of a line that targets more than one player. `true`
    /// when it did.
    pub(super) fn several_target_players(
        &self,
        p: &mut Params,
        spec: &str,
        chain: &mut Chain,
    ) -> bool {
        if !PLAYERS.contains(&spec) || p.has("DividedAsYouChoose") {
            return false;
        }
        let (Some(min), Some(max)) = (p.peek("TargetMin"), p.peek("TargetMax")) else {
            return false;
        };
        let (min, max) = (min.trim().parse::<u8>(), max.trim());
        // A maximum that counts the players the line may name is no limit.
        let every = match self.svars.get(max).map(|def| def.trim()) {
            Some("PlayerCountPlayers$Amount") => true,
            Some("PlayerCountOpponents$Amount") => spec == "TargetSpec::AnyOpponent",
            _ => false,
        };
        match (min, max.parse::<u8>()) {
            (Ok(0), Err(_)) if every => chain.target_up_to = Some(u8::MAX),
            (Ok(0), Ok(max)) if (2..u8::MAX).contains(&max) => chain.target_up_to = Some(max),
            (Ok(min), Ok(max)) if min == max && (2..u8::MAX).contains(&max) => {
                chain.target_exact = Some(max);
            }
            _ => return false,
        }
        p.take("TargetMin");
        p.take("TargetMax");
        true
    }

    /// Holds the effects of a chain that targets several players to the ones
    /// that reach each of them, and refuses the line for any other.
    pub(super) fn hold_to_several_players(&self, chain: &mut Chain) -> Option<()> {
        let several = chain
            .target
            .as_deref()
            .is_some_and(|spec| PLAYERS.contains(&spec))
            && (chain.target_up_to.is_some_and(|n| n > 1)
                || chain.target_exact.is_some_and(|n| n > 1));
        if !several {
            return Some(());
        }
        if chain.second_target.is_some() {
            return self.deny("a second target beside several target players".to_string());
        }
        for effect in &mut chain.effects {
            if effect == THE_TWO && chain.target_exact == Some(2) {
                continue;
            }
            if let Some(rest) = effect.strip_prefix(EACH_SEARCHES)
                && !rest.contains("PlayerRel::")
            {
                *effect = format!("{ONE_AFTER_ANOTHER}{rest}] }}");
            }
            if !reaches_each(effect) || filter_asks_them(&self.body.statics, effect) {
                let head = effect.split([' ', '(']).next().unwrap_or_default();
                return self.deny(format!("`{head}` for several target players"));
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::{filter_asks_them, reaches_each};

    #[test]
    fn an_effect_on_one_player_is_not_read_for_several() {
        for yes in [
            "Effect::Mill { amount: Amount::Fixed(1), target: PlayerRel::Chosen }",
            "Effect::draw(1)",
            "Effect::IfCondition { condition: Condition::IsMonarch(PlayerRel::You), then: \
             &[Effect::Mill { amount: Amount::Fixed(10), target: PlayerRel::Chosen }], \
             otherwise: &[Effect::draw(1)] }",
            "Effect::CaptureAffected { first: &[Effect::ExileTop { who: PlayerRel::Chosen, \
             count: Amount::Fixed(1) }], then: &[Effect::ForEachRemembered { filter: \
             &Filter::NONLAND, effects: &[Effect::Plot { target: TargetSpec::EventObject }] }] }",
        ] {
            assert!(reaches_each(yes), "{yes}");
        }
        for no in [
            "Effect::LookAtChosenHand",
            "Effect::CaptureAffected { first: &[Effect::ExileTop { who: PlayerRel::Chosen, \
             count: Amount::Fixed(1) }], then: &[Effect::LookAtChosenHand] }",
            "Effect::ScryFor { who: PlayerRel::Chosen, count: 2 }",
            // Its amount would be added up over all of them.
            "Effect::Mill { amount: Amount::HandSize(PlayerRel::Chosen), \
             target: PlayerRel::Chosen }",
            "Effect::Mill { amount: Amount::HandSize(PlayerRel::Chosen), \
             target: PlayerRel::You }",
            "Effect::IfCondition { condition: Condition::IsMonarch(PlayerRel::You), then: \
             &[Effect::draw(1)], otherwise: &[Effect::LookAtChosenHand] }",
            "Effect::IfCondition { condition: \
             Condition::AmountAtLeast(Amount::HandSize(PlayerRel::Chosen), 3), then: \
             &[Effect::draw(1)], otherwise: &[] }",
        ] {
            assert!(!reaches_each(no), "{no}");
        }
        let statics = "static COUNT1: Filter = Filter::ControlledBy(PlayerRel::Chosen);\n\n\
                       static COUNT11: Filter = Filter::CREATURE;\n";
        assert!(filter_asks_them(statics, "count: &COUNT1, who"));
        assert!(!filter_asks_them(statics, "count: &COUNT11, who"));
    }
}
