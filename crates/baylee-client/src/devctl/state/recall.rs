//! `/state.recall`: the run at the question that stands, and what the client
//! remembers does about it (`crate::recall`).

use crate::Duel;
use crate::recall::Said;
use baylee_client_core::interaction::Interaction;

/// Whether the question is one the memory files, how much of the run is
/// aimed, whether a remembered answer is on its way or why it is not, and
/// the note over the table. `null` with no question and no note.
pub(super) fn recall_json(duel: &Duel) -> serde_json::Value {
    let recall = &duel.recall;
    let i = duel.interaction.as_ref();
    if recall.asked.is_none() && recall.note.is_none() {
        return serde_json::Value::Null;
    }
    serde_json::json!({
        "asked": recall.asked.map(|asked| format!("{:?}", asked.question.subject)),
        "waiting": i.and_then(Interaction::series).map_or(1, |series| series.waiting),
        "picked": i.map_or(0, Interaction::pick_count),
        "suggested": i.is_some_and(Interaction::is_suggested),
        "answering": recall.is_answering(),
        "new": recall.is_new(),
        "why": duel.why_asked().map(|why| format!("{why:?}")),
        "stopped": duel.remembered_is_stopped(),
        "note": recall.note.as_ref().map(|note| match note.said {
            Said::Answered(times) => serde_json::json!({"answered": times}),
            Said::Learned(span) => serde_json::json!({"learned": format!("{span:?}")}),
        }),
    })
}
