//! The AI players' desk offline: what Central would answer for the made-up
//! players of the ladder.
use crate::manage::desk::Trouble;
use crate::manage::made_up::central;
use central_api::admin::ai::draft::Request;
use serde_json::{Value, json};

const NOW: i64 = 1_798_122_840;
const DAY: i64 = 86_400;

fn players() -> Result<Vec<Value>, Trouble> {
    let all: Value = serde_json::from_str(central::AI_PLAYERS).map_err(|_| Trouble::Unfit)?;
    Ok(all["players"].as_array().cloned().unwrap_or_default())
}

/// An id of its own for everything that is not somebody's account.
fn id(kind: u8, number: u8) -> [u8; 16] {
    [
        1, 162, 173, 99, kind, 0, 112, 14, 128, 14, 0, 0, 0, 0, 0, number,
    ]
}

fn cards(rows: &[(u16, &str, &str)]) -> Value {
    rows.iter()
        .map(|(count, name, section)| json!({"count":count,"name":name,"section":section}))
        .collect()
}

fn burn(version: u32) -> Value {
    cards(&[
        (4, "Lightning Strike", "main"),
        (
            4,
            if version > 2 {
                "Play with Fire"
            } else {
                "Shock"
            },
            "main",
        ),
        (4, "Monastery Swiftspear", "main"),
        (4, "Kumano Faces Kakkazan", "main"),
        (4, "Bloodthirsty Adversary", "main"),
        (4, "Phoenix Chick", "main"),
        (3, "Chandra, Dressed to Kill", "main"),
        (3, "Fable of the Mirror-Breaker", "main"),
        (4, "Den of the Bugbear", "main"),
        (26, "Mountain", "main"),
        (3, "Roiling Vortex", "side"),
        (4, "Abrade", "side"),
    ])
}

fn deck(number: u8, format: &str, name: &str, check: &Value, in_draw: bool) -> Value {
    json!({"id":id(2, number),"format":format,"name":name,"version":3,"copies":if format == "standard" { 60 } else { 100 },
        "in_draw":in_draw,"check":check,"changed_at":NOW - 2 * DAY,"by_model":number == 2,"reserve":8,"exchanges":1})
}

fn rated(rating: &Value) -> Value {
    let (league, division) = match rating["elo"].as_i64().unwrap_or_default() {
        2_000.. => ("diamond", 3),
        1_850.. => ("platinum", 2),
        1_700.. => ("gold", 2),
        _ => ("silver", 1),
    };
    let mut rating = rating.clone();
    rating["rank"] = json!({"league":league,"division":division,"champion_place":null});
    rating["by_hand"] = Value::Null;
    rating["first_games"] = Value::Null;
    rating["in_reach"] = json!(6);
    rating
}

fn setup(player: &Value) -> Value {
    let name = player["display_name"].as_str().unwrap_or_default();
    let language_model = player["kind"] == "model";
    let decks = match name {
        "Hearth" => vec![
            deck(1, "standard", "Oak and Amber", &json!("passed"), true),
            deck(3, "commander", "Winter Court", &json!("waiting"), false),
        ],
        "Quill" => vec![
            deck(2, "standard", "Ember Burn", &json!("passed"), true),
            deck(
                4,
                "highlander",
                "Hundred Roads",
                &json!({"refused":["Two copies of Mana Vault","One card is not in the pool: Ring of Ma'ruf"]}),
                false,
            ),
        ],
        _ => vec![],
    };
    let seat = (name == "Quill").then(|| {
        json!({"plan":{"league":"diamond","model":"terra","start_elo":2_050},"named":false,
            "mind_since":NOW - 9 * DAY,"others_today":2,"house_today":0,
            "paths":[{"path":"subscription","state":"working","until":null,"games_today":14,"month_cents":null,"at":NOW}]})
    });
    json!({
        "account":player["account"],"decks":decks,
        "ratings":player["ratings"].as_array().into_iter().flatten().map(rated).collect::<Vec<_>>(),
        "guidance":language_model.then_some(2),
        "changes":language_model.then(|| json!({"after_loss":1,"after_drop":2,"colours":"RW","sets":["dmu","mid"],"forbidden":["Chandra, Dressed to Kill"]})),
        "name_wanted":false,
        "names":if name == "Quill" {
            json!([{"name":"Emberwright","verdict":"fine"},{"name":"Coldharbour","verdict":"fine"},{"name":"Admin","verdict":"office"}])
        } else {
            json!([])
        },
        "seat":seat,
        "runner":player["runner"]["setup"],"read_at":player["runner"]["read_at"],"problem":player["runner"]["problem"],
    })
}

fn history(account: &Value) -> Result<Value, Trouble> {
    let admin = json!(id(1, 1));
    let player = players()?
        .into_iter()
        .find(|p| p["account"] == *account)
        .unwrap_or_default();
    let guidance = if player["kind"] == "model" {
        json!([
            {"version":2,"text":"Protect the early board, and attack as soon as the other side is tapped out.\n\nKeep two lands and a cheap creature rather than a slow seven.","by":admin,"at":NOW - 2 * DAY},
            {"version":1,"text":"Attack early.","by":admin,"at":NOW - 9 * DAY},
        ])
    } else {
        json!([])
    };
    Ok(json!({"kind":"history","guidance":guidance,"ratings":[
        {"format":"standard","before":1_640,"after":1_750,"games":58,"at_start":false,"by":admin,"at":NOW - 20 * DAY},
    ]}))
}

fn board() -> Value {
    let plan = |league: &str, players: u8, effort: &str, present: u32, decks: Value| json!({"plan":{"league":league,"players":players,"effort":effort},"present":present,"decks":decks});
    let decks = json!([["standard", 12], ["commander", 8]]);
    let path = |path: &str, state: &str, until: Option<i64>, games: u32, cents: Option<u32>| json!({"path":path,"state":state,"until":until,"games_today":games,"month_cents":cents,"at":NOW});
    json!({
        "leagues":[
            plan("platinum", 3, "low", 3, decks.clone()),
            plan("diamond", 4, "low", 4, decks.clone()),
            plan("master", 4, "medium", 2, decks.clone()),
            plan("grandmaster", 5, "medium", 5, decks.clone()),
            plan("champion", 5, "high", 5, decks),
        ],
        "models":[
            {"key":"terra","provider":"openai","model":"gpt-6.1-terra","label":"Terra","from":"platinum","paths":["subscription","key"],"plays":true,"substitute":1},
            {"key":"haiku","provider":"anthropic","model":"claude-haiku-5-5","label":"Haiku","from":"platinum","paths":["subscription","key"],"plays":true,"substitute":2},
            {"key":"sonnet","provider":"anthropic","model":"claude-sonnet-5-6","label":"Sonnet","from":"master","paths":["subscription","key"],"plays":true,"substitute":null},
            {"key":"helium","provider":"google","model":"gemini-helium","label":"Helium","from":"platinum","paths":["key"],"plays":false,"substitute":3},
        ],
        "providers":[
            {"limits":{"provider":"anthropic","subscription_daily":120,"subscription_at_once":4,"month_cents":5_000,"day_cents":400},
                "paths":[path("subscription", "working", None, 61, None), path("key", "working", None, 3, Some(1_240))]},
            {"limits":{"provider":"openai","subscription_daily":null,"subscription_at_once":6,"month_cents":null,"day_cents":null},
                "paths":[path("subscription", "quota_used", Some(NOW + DAY), 148, None)]},
            {"limits":{"provider":"google","subscription_daily":null,"subscription_at_once":1,"month_cents":2_000,"day_cents":200},
                "paths":[path("key", "sign_in_refused", None, 0, Some(0))]},
        ],
    })
}

pub(super) fn reply(request: &Value) -> Result<Value, Trouble> {
    Ok(match request["action"].as_str() {
        Some("setups") => {
            json!({"kind":"setups","setups":players()?.iter().map(setup).collect::<Vec<_>>()})
        }
        Some("history") => history(&request["account"])?,
        Some("choices") => json!({"kind":"choices",
        "minds":[
            {"profile":"house:expert","seen_at":NOW - 2_040},
            {"profile":"house:casual","seen_at":NOW - 2_840},
            {"profile":"model:terra","seen_at":NOW - 300},
            {"profile":"net:two","seen_at":null},
        ],
        "templates":[
            {"format":"standard","name":"Oak and Amber","source":"template","key":"amber"},
            {"format":"standard","name":"Ember Burn","source":"template","key":"ember"},
            {"format":"highlander","name":"Hundred Roads","source":"house","key":"roads"},
            {"format":"commander","name":"Winter Court","source":"house","key":"winter"},
        ]}),
        Some("league") => json!({"kind":"league","board":board()}),
        Some("standing") => {
            json!({"kind":"standing","rank":{"league":"gold","division":2,"champion_place":null},"place":17,"players":82})
        }
        Some("deck") => {
            let version = |version: u32, moved: u32, by_model: bool, note: Option<&str>| {
                json!({"version":version,"cards":burn(version),"moved":moved,"by_model":by_model,
                    "by":(!by_model).then(|| id(1, 1)),"note":note,"at":NOW - i64::from(4 - version) * 2 * DAY,"check":"passed"})
            };
            json!({"kind":"deck","versions":[
                version(3, 4, true, Some("Shock was too small against the green decks I lost to.")),
                version(2, 2, false, None),
                version(1, 0, false, None),
            ],"reserve":cards(&[(4, "Shock", "main"), (4, "Ancestral Anger", "main")])})
        }
        Some("template") => {
            json!({"kind":"template","template":{"source":request["source"],"key":request["key"],"format":request["format"],"name":"Oak and Amber","cards":burn(3)}})
        }
        _ => return Err(Trouble::Missing),
    })
}

pub(super) fn drafts(request: &Request) -> Result<Value, Trouble> {
    let players = players()?;
    let account = |name: &str| {
        players
            .iter()
            .find(|p| p["display_name"] == name)
            .map_or(Value::Null, |p| p["account"].clone())
    };
    Ok(match request {
        Request::Offer => json!({"kind":"offer","provider":"DeepSeek","left":18}),
        Request::Ask { .. } => json!({"kind":"asked","job":id(3, 1),"within_secs":60}),
        Request::Poll { .. } => json!({"kind":"done","left":17,"drafts":{
        "said":"Ember is switched off and Quill attacks too late. Three changes would help.",
        "drafts":[
            {"draft":"switch","account":account("Ember"),"enabled":true},
            {"draft":"guidance","account":account("Quill"),"base":2,"text":"Attack on turn two whenever the board is empty.\n\nDo not hold burn back for a later turn."},
            {"draft":"changes","account":account("Quill"),"rules":{"after_loss":1,"after_drop":3,"colours":"R","sets":[],"forbidden":[]}},
        ]}}),
        Request::Cancel { .. } => json!({"kind":"cancelled"}),
    })
}
