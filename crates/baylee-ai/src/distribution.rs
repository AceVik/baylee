//! Who gets some of the counters an effect distributes as it is applied
//! (`Effect::DistributeCounters`). How many each gets is a share like any
//! other ([`HeuristicAgent::counter_share`]).

use super::HeuristicAgent;
use baylee_cards_dsl::Effect;
use baylee_core::ids::ObjectId;
use baylee_engine::engine::DecisionContext;
use baylee_view::PlayerView;

impl HeuristicAgent {
    /// Everybody whom such a counter serves this seat on, the best first and
    /// so with the greatest share, or the least bad where it serves it on
    /// nobody. `None` for a question that is not about a distribution.
    pub(crate) fn sharers(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        min: u8,
        max: u8,
        context: &DecisionContext<'_>,
    ) -> Option<Vec<ObjectId>> {
        let mut kind = None;
        Effect::walk(context.effects, &mut 0, &mut |effect| {
            if let Effect::DistributeCounters { kind: shared, .. } = effect {
                kind = kind.or(Some(*shared));
            }
        });
        let kind = kind?;
        let mut ranked: Vec<(i64, i64, ObjectId)> = options
            .iter()
            .map(|&id| {
                view.object(id).map_or((0, 0, id), |object| {
                    let worth = self.counters(view, object, kind, 1).unwrap_or(0);
                    (worth, Self::permanent_worth(view, object), id)
                })
            })
            .collect();
        ranked.sort_by_key(|&(worth, whole, id)| {
            (std::cmp::Reverse(worth), std::cmp::Reverse(whole), id)
        });
        let served = ranked.iter().filter(|(worth, ..)| *worth > 0).count();
        ranked.truncate(served.clamp(usize::from(min), usize::from(max.max(min))));
        Some(ranked.into_iter().map(|(.., id)| id).collect())
    }
}
