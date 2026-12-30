//! A made-up account for the harness (`/shell {"assistant":…}`): the zone
//! dialog's assistant is driven and photographed without Central and without
//! a model.

use crate::lobby::{LobbyState, assistant::finish};
use baylee_client_core::assistant::zone::ZoneAnswer;
use baylee_client_core::assistant::{Answer, Ask, Offer, SearchPlan, Task, Tier, TierOffer};
use baylee_client_core::i18n::Lang;

/// `full` offers every task the dialog has, `search` only the filter, `off`
/// nothing; `answer` answers the ask that is out. Whether it was done.
pub(crate) fn stage(state: &mut LobbyState, what: &str) -> bool {
    let tasks = match what {
        "full" => vec![Task::Search, Task::ZoneHelp],
        "search" => vec![Task::Search],
        "off" => {
            state.assist.core.offer = None;
            return true;
        }
        "answer" => return answer(state),
        _ => return false,
    };
    state.assist.core.offer = Some(Offer {
        provider: "Example".into(),
        tasks,
        tiers: [Tier::Low, Tier::Medium, Tier::High]
            .map(|tier| TierOffer {
                tier,
                within_secs: 25,
            })
            .to_vec(),
        left: 37,
        daily: 40,
    });
    true
}

fn answer(state: &mut LobbyState) -> bool {
    let german = state.lobby.lang() == Lang::De;
    let say = |de: &str, en: &str| if german { de } else { en }.to_owned();
    let Some(job) = state.assist.core.job.as_ref() else {
        return false;
    };
    let made = match &job.ask {
        Ask::Search(_) => Answer::Search(SearchPlan {
            query: "t:creature mv<=2".into(),
            note: Some(say(
                "Kreaturen, die höchstens zwei Mana kosten.",
                "Creatures that cost two mana or less.",
            )),
        }),
        Ask::ZoneHelp(ask) => {
            let marks = ask.board().map_or(ask.cards.len(), |board| {
                board.offered.iter().filter(|it| it.legal).count()
            });
            let why = [
                say(
                    "Räumt den Tisch, bevor der Gegner gewinnt.",
                    "Clears the table before the opponent wins.",
                ),
                say(
                    "Kostet wenig und hilft schon im nächsten Zug.",
                    "Costs little and helps next turn already.",
                ),
                say(
                    "Holt später eine Karte zurück.",
                    "Gets a card back later on.",
                ),
            ];
            let marks: Vec<_> = why
                .iter()
                .take(marks)
                .enumerate()
                .map(|(at, why)| serde_json::json!([at, why]))
                .collect();
            let help = serde_json::from_value::<ZoneAnswer>(serde_json::json!({
                "marks": marks,
                "say": say(
                    "Die erste ist am sichersten, solange du sie im nächsten Zug bezahlen kannst.",
                    "The first is the safest as long as you can pay for it next turn.",
                ),
            }));
            let Ok(help) = help else {
                return false;
            };
            Answer::ZoneHelp(help)
        }
        _ => return false,
    };
    let id = [1; 16];
    state.assist.core.started(id, 25);
    finish(state, id, made, 36);
    true
}
