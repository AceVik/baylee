//! A choice between two sentences that another player makes for the card:
//! "faces a villainous choice — A, or B" (CR 701.55) and "target opponent may
//! have you A. If they don't, B". Both are one
//! `Effect::PlayersChooseMode` whose branches name who chose as
//! `PlayerRel::EventPlayer`, and the card's own words for the two.

use super::{Chain, Params, Tx};

/// The two halves of a sentence in which a player chooses, as printed.
struct Halves<'a> {
    first: &'a str,
    second: &'a str,
}

/// "… faces a villainous choice — A, or B": the first ", or " is the one
/// between the two; a list in the second half comes after it.
fn villainous(line: &str) -> Option<Halves<'_>> {
    let (_, choice) = line.split_once("faces a villainous choice \u{2014} ")?;
    let (first, second) = choice.split_once(", or ")?;
    Some(Halves { first, second })
}

/// "… may have you A. If they don't, B": the player who may is the one who
/// was named, so the first half starts with what they may have done.
fn may_have(line: &str) -> Option<Halves<'_>> {
    let at = line.find(" may have you ")? + " may ".len();
    let (first, rest) = line[at..].split_once(". If ")?;
    let (who, second) = rest.split_once(", ")?;
    matches!(
        who,
        "they don't" | "the player doesn't" | "that player doesn't"
    )
    .then_some(Halves { first, second })
}

/// `half` as a row of its own: from its first letter to its last word,
/// without the reminder text behind it.
fn row(half: &str) -> Option<String> {
    let half = half.split(" (").next()?.trim().trim_end_matches('.');
    let mut letters = half.chars();
    let first = letters.next()?;
    Some(format!("{}{}", first.to_uppercase(), letters.as_str()))
}

impl Tx<'_> {
    /// What the two rows of the choice say. A card with two such sentences is
    /// refused: a question only names its card, not which of them it is about.
    fn lane_effects2_faced_words(&self, villain: bool) -> Option<[String; 2]> {
        let oracle = self.oracle.replace("\\n", "\n");
        let read = if villain { villainous } else { may_have };
        let mut found = oracle.lines().filter_map(read);
        let halves = found.next()?;
        if found.next().is_some() {
            return None;
        }
        Some([row(halves.first)?, row(halves.second)?])
    }

    /// `VillainousChoice`, and `GenericChoice` made by a target.
    pub(super) fn lane_effects2_faced_choice(
        &mut self,
        api: &str,
        p: &Params,
        targets_here: bool,
        chain: &mut Chain,
    ) -> Option<()> {
        let villain = api == "VillainousChoice";
        let mut p = p.clone();
        let choices = p.take("Choices")?;
        let [first, second] = choices.split(',').collect::<Vec<_>>()[..] else {
            return None;
        };
        let players = match p.take("Defined") {
            None if targets_here
                && chain.target.as_deref().is_some_and(|t| {
                    matches!(t, "TargetSpec::AnyOpponent" | "TargetSpec::AnyPlayer")
                }) =>
            {
                "PlayerRel::Chosen"
            }
            Some(defined) if villain && !targets_here => {
                self.wave11_player_of_line(Some(&defined), chain.target.as_deref(), false)?
            }
            _ => return None,
        };
        if !p.exhausted() {
            return None;
        }
        let words = self.lane_effects2_faced_words(villain)?;
        // Several players face it one at a time, each with all that follows
        // from their choice (CR 701.55d).
        let single = Self::is_single_player_rel(players);
        let chooser = if single {
            players
        } else {
            "PlayerRel::EventPlayer"
        };
        let first = self.lane_effects2_faced_branch(first, villain, chain)?;
        let second = self.lane_effects2_faced_branch(second, villain, chain)?;
        let choice = format!(
            "Effect::PlayersChooseMode(MultiPlayerChoice {{ players: {chooser}, \
             labels: &[{:?}, {:?}], branches: &[&[{first}] as &[Effect], &[{second}] as &[Effect]], \
             secret: false, aggregate: MultiPlayerChoiceAggregate::PerModeChooser }})",
            words[0], words[1]
        );
        chain.effects.push(if single {
            choice
        } else {
            format!("Effect::ForEachPlayer {{ players: {players}, effects: &[{choice}] }}")
        });
        Some(())
    }

    /// What one of the two does, with who chose as the event's player.
    fn lane_effects2_faced_branch(
        &mut self,
        name: &str,
        villain: bool,
        chain: &mut Chain,
    ) -> Option<String> {
        let body = self.svars.get(name.trim())?.clone();
        let statics = self.body.statics.len();
        let unclaimed = self.unclaimed.borrow().clone();
        let mut inner = Chain {
            target: chain.target.clone(),
            ..Chain::default()
        };
        let looped = std::mem::replace(&mut self.in_repeat_player, villain);
        let whole = self.chain(&body, &mut inner);
        self.in_repeat_player = looped;
        if whole.is_none() || inner.target != chain.target || inner.second_target.is_some() {
            self.body.statics.truncate(statics);
            *self.unclaimed.borrow_mut() = unclaimed;
            inner = Chain::default();
            let mut next = Some(name.trim().to_string());
            let mut left = 6;
            while let Some(step) = next.take() {
                left -= 1;
                let body = self.svars.get(step.trim())?.clone();
                let (api, _) = Params::parse(&body)?;
                if left == 0 || api == "Cleanup" {
                    break;
                }
                let (effects, sub) = self.compile_wave8_scoped_step(
                    &body,
                    super::effects::Wave8Scope::RepeatPlayer,
                    None,
                    false,
                )?;
                inner.effects.extend(effects);
                next = sub;
            }
            if left == 0 {
                return None;
            }
        }
        if inner.effects.is_empty() {
            return None;
        }
        chain.could_add_mana |= inner.could_add_mana;
        chain.moves_library |= inner.moves_library;
        Some(inner.effects.join(", "))
    }
}
