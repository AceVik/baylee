//! How far to take a "−X" loyalty ability.
#[allow(clippy::wildcard_imports)] // the table's vocabulary
use super::*;

impl crate::HeuristicAgent {
    /// What paying `cost` loyalty is worth beside what the ability does:
    /// the counters themselves, and for a walker they are also its life
    /// (CR 306.8).
    pub(super) fn loyalty_spent(&self, view: &PlayerView, origin: Origin<'_>, cost: i64) -> i64 {
        let left = loyalty_of(origin);
        let mut net = cost * LOYALTY;
        if cost < 0 && left <= -cost {
            net -= 300;
        }
        // A minus that brings it into reach of what can attack it next turn
        // risks the card, and a plus that lifts it out of reach saves it.
        // Only the change counts — doing nothing leaves it where it stands —
        // so a walker in reach either way still spends itself on what it does
        // best before it goes.
        if let Some(walker) = origin.object {
            let reach = self.reach(view, walker);
            let risk = material(walker) / 2;
            let exposed = |loyalty: i64| reach > 0 && loyalty <= reach;
            net += risk * (i64::from(exposed(left)) - i64::from(exposed(left + cost)));
        }
        net
    }

    /// The X from 1 to `most` that makes a "−X" loyalty ability worth the
    /// most, the smallest of equals, and that worth; `None` for an ability
    /// this table cannot read.
    pub(crate) fn loyalty_x(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        ability: &AbilityDef,
        most: u32,
    ) -> Option<(i64, u32)> {
        let AbilityDef::Loyalty {
            cost: AbilityDef::LOYALTY_MINUS_X,
            effects,
            targets,
            second_targets: None,
            third_targets: None,
        } = ability
        else {
            return None;
        };
        let most = most.min(u32::try_from(loyalty_of(origin)).unwrap_or(0));
        (1..=most)
            .filter_map(|x| {
                let (gain, _) =
                    self.aimed(view, origin, effects, targets.as_ref(), x, Pick::Best)?;
                Some((gain + self.loyalty_spent(view, origin, -i64::from(x)), x))
            })
            .max_by_key(|&(worth, x)| (worth, std::cmp::Reverse(x)))
    }

    /// The answer to the X `context` announces, when it is a loyalty cost: 1
    /// where the table cannot read what the ability does.
    pub(crate) fn announced_loyalty_x(
        &self,
        view: &PlayerView,
        most: u32,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> Option<u32> {
        let source = context.source?;
        let ability = crate::activate::printed(view, source, context.ability_index?)?;
        matches!(
            ability,
            AbilityDef::Loyalty {
                cost: AbilityDef::LOYALTY_MINUS_X,
                ..
            }
        )
        .then(|| {
            self.loyalty_x(view, Origin::of(view, source), ability, most)
                .map_or(1, |(_, x)| x)
        })
    }
}

/// The loyalty counters on the ability's source.
fn loyalty_of(origin: Origin<'_>) -> i64 {
    origin.object.map_or(0, |object| {
        object
            .counters
            .iter()
            .filter(|c| c.kind == baylee_view::CounterKind::Loyalty)
            .map(|c| i64::from(c.count))
            .sum()
    })
}
