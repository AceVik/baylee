//! Offline examples for the same reader as the native answers.
use super::{Ask, Trouble, Value};
use crate::manage::made_up::central;
use central_api::picture::PictureAdmin;
use serde_json::json;

mod ai;

/// Somebody as an administrator's lists name them.
fn named(account: &Value) -> Value {
    json!({"id":account["id"],"display_name":account["display_name"],"tag":account["tag"]})
}

/// A report with everything the whole desk shows of it.
fn summary(report: &Value, reporter: &str, assignee: Option<&Value>, seen: bool) -> Value {
    let mut of = report.clone();
    let recorded = report["has_record"] == true;
    of["reporter"] = json!(reporter);
    of["assignee"] = json!(assignee);
    of["seen"] = json!(seen);
    of["record_complete"] = json!(recorded);
    of["record_bytes"] = json!(recorded.then_some(79_604));
    for unset in ["duplicate_of", "signature", "done_at", "deleted_at"] {
        of[unset] = Value::Null;
    }
    of["times"] = json!(1);
    of
}

#[expect(
    clippy::too_many_lines,
    clippy::unreadable_literal,
    reason = "one fixture per answer with the timestamps in wire format"
)]
pub(super) fn reply(ask: Ask) -> Result<Value, Trouble> {
    let accounts: Value = serde_json::from_str(central::ACCOUNTS).map_err(|_| Trouble::Unfit)?;
    let first = &accounts["accounts"][0];
    let report = json!({"id":first["id"],"account":named(first),"sha256":vec![1;32],"current":vec![2;16],"moving":false,"state":"open","reason":"impersonation","reporter":named(&accounts["accounts"][1]),"note":"This looks like my team portrait.","created_at":1798122840,"decided_at":null});
    Ok(match ask {
        Ask::Service {} => {
            json!({"answer":"service","status":{"version":"0.6.0","started_at":1797712200,"last_backup":1798111440,"last_sweep":1798122810,
                "settings":{"about_you":"false","admin_ranked_players":"true","ranked_table_decks":"true","web_play":"true","web_play_referrer":"true",
                    "deployment":"production","database":"set","mcp":"set","listen":"set","bridge":"set","opaque_setup":"set","token_keys":"set",
                    "official_address":"set","browser":"set","page":"set","countries":"set","legacy":"set","mail":"set","pictures":"set","telegram":"set","push":"set"},
                "events":["07:11:04 INFO mail: queue drained","07:00:10 INFO sweep: 14 sessions ended"],
                "mail":[["2026-12-24","login",182,2],["2026-12-24","recovery",18,0]],"assistant":[["2026-12-24",215,38],["2026-12-23",188,31]],
                "push_connections":84,"pool_idle":12,"pool_size":16,"database_bytes":740000000,"largest":[["central_identity.ranked_games",315800000],["central_identity.audit_events",111400000]]}})
        }
        Ask::Registration {} => {
            json!({"answer":"registration","open":true,"changed_at":1797010800})
        }
        Ask::AssistantSettings {} => {
            let mut settings = json!(central_api::assistant::settings::Settings::default());
            settings["enabled"] = json!(true);
            json!({"answer":"assistant_settings","settings":settings,"key_set":true,"changed_at":1797712200,
                "usage":{"offered":true,"resting":false,"today":215,"accounts":38,"running":2}})
        }
        Ask::Telegram {} => {
            json!({"answer":"telegram","state":{"bot":"WinterClubBot","targets":[{"chat":"Mara","channel":false,"german":false,"switches":511,"automatic":true},{"chat":"Winter Club","channel":true,"german":false,"switches":112,"automatic":false}],"issued":null}})
        }
        Ask::LegacyAccounts {} => {
            json!({"answer":"legacy_accounts","deadline":1800014400,"accounts":[{"legacy_id":"winter-1","username":"cloud","display_name":"Dov","tag":1234,"progress":"unstarted","imported_at":1797122880,"failures":1,"locked_until":null,"banned":false,"must_change_password":true,"snapshot_bytes":1920},{"legacy_id":"winter-2","username":"finch","display_name":"Finch","tag":4321,"progress":"reserved","imported_at":1797040080,"failures":0,"locked_until":null,"banned":false,"must_change_password":false,"snapshot_bytes":4048}]})
        }
        Ask::Announcements {} => {
            json!({"answer":"announcements","items":[{"id":first["id"],"begins_at":1798120800,"ends_at":1798204800,"languages":["en","fr"],"important":true,"text":"The winter league closes at midnight."},{"id":accounts["accounts"][1]["id"],"begins_at":1798204800,"ends_at":1798377600,"languages":["en"],"important":false,"text":"New weekly challenges are ready."}]})
        }
        Ask::AiDrafts { request } => {
            json!({"answer":"ai_drafts","reply":ai::drafts(&request)?})
        }
        Ask::Ai { request } => json!({"answer":"ai","reply":ai::reply(&json!(request))?}),
        Ask::Gateway { gateway } => {
            let list: Value =
                serde_json::from_str(central::GATEWAYS).map_err(|_| Trouble::Unfit)?;
            let mut g = list["gateways"]
                .as_array()
                .and_then(|l| l.iter().find(|row| row["id"] == json!(gateway)))
                .unwrap_or(&list["gateways"][1])
                .clone();
            g["id"] = json!(gateway);
            json!({"answer":"gateway","gateway":g,"website":"https://club.example","owner":first["id"],"live_tokens":1,"credential_pair":false,"tokens":[{"id":first["id"],"name":"Club tables","created_at":1797090000,"expires_at":1804942800,"last_used_at":1798122840,"scopes":{"sso":true,"listing":true,"ranked":false}}]})
        }
        Ask::Heartbeats { .. } => {
            json!({"answer":"heartbeats","samples":(0_i64..24).map(|i|json!({"at":(1798122840-i*30)*1_000_000,"version":"0.6.0","players":18-i%4,"games":5+i%2})).collect::<Vec<_>>(),"more":false})
        }
        Ask::AiRunnerTokens {} => {
            let players: Value =
                serde_json::from_str(central::AI_PLAYERS).map_err(|_| Trouble::Unfit)?;
            let player = |at: usize| {
                let p = &players["players"][at];
                json!({"id":p["account"],"display_name":p["display_name"],"tag":p["tag"]})
            };
            json!({"answer":"ai_runner_tokens","tokens":[
                {"id":first["id"],"name":"Evening league","accounts":[player(0),player(1)],"created_at":1797090000,"expires_at":1804942800,"last_used_at":1798122840},
                {"id":accounts["accounts"][1]["id"],"name":"Trained player","accounts":[player(2)],"created_at":1794040000,"expires_at":1798382800,"last_used_at":1797722840,"revoked_at":1797920000}]})
        }
        Ask::ReportTokens {} => {
            let by = |t: Value| {
                let mut t = t;
                t["created_by"] = first["id"].clone();
                t["created_by_name"] = first["display_name"].clone();
                t["created_by_tag"] = first["tag"].clone();
                t
            };
            json!({"answer":"report_tokens","tokens":[
                by(json!({"id":first["id"],"name":"Nightly build","scopes":["file"],"suspended":false,"created_at":1797090000,"expires_at":1804942800,"last_used_at":1798122840})),
                by(json!({"id":accounts["accounts"][3]["id"],"name":"Morning triage","scopes":["read","triage"],"suspended":false,"created_at":1797190000,"expires_at":1804942800,"last_used_at":null})),
                by(json!({"id":accounts["accounts"][1]["id"],"name":"Winter tests","scopes":["read"],"suspended":false,"created_at":1794040000,"expires_at":1798382800,"last_used_at":1797722840,"revoked_at":1797920000}))]})
        }
        Ask::ReportList { .. } => {
            let rows: Value = serde_json::from_str(central::REPORTS).map_err(|_| Trouble::Unfit)?;
            let listed: Vec<Value> = rows["reports"]
                .as_array()
                .ok_or(Trouble::Unfit)?
                .iter()
                .enumerate()
                .map(|(i, report)| {
                    let assignee = (i % 4 == 1).then(|| first["id"].clone());
                    summary(
                        report,
                        ["Dov", "Mara", "Sel"][i % 3],
                        assignee.as_ref(),
                        i % 3 == 1,
                    )
                })
                .collect();
            json!({"answer":"report_list","total":rows["total"],"reports":listed})
        }
        Ask::ReportDetails { report } => {
            let page: Value = serde_json::from_str(central::REPORT).map_err(|_| Trouble::Unfit)?;
            let page = &page["report"];
            let mut of = summary(&page["report"], "Dov", Some(&first["id"]), true);
            of["id"] = json!(report);
            let notes: Vec<Value> = page["notes"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(i, note)| {
                    let program = note["by_token"] == true;
                    json!({"id":accounts["accounts"][i % 2]["id"],"at":note["at"],"author":first["id"],
                        "token":program.then_some("Morning triage"),"text":note["text"]})
                })
                .collect();
            json!({"answer":"report_details","report":{"summary":of,"text":page["text"],"game_id":page["game"],"gateway_url":"https://play.example",
                "commit":page["commit"],"crash_location":page["crash_location"],"client":{"received":true,"bytes":106421},"record":{"received":true,"bytes":79604},
                "notes":notes,"older":false,"sightings":[],"audit":[
                    {"at":1798122840,"actor":first["id"],"action":"report.changed","detail":"status: new → triaged"},
                    {"at":1798128000,"actor":null,"token":"Morning triage","action":"report.noted","detail":""}]}})
        }
        Ask::ReportNeighbours { .. } => {
            let rows: Value = serde_json::from_str(central::REPORTS).map_err(|_| Trouble::Unfit)?;
            json!({"answer":"neighbours","neighbours":{"next":rows["reports"][1]["id"],"previous":rows["reports"][2]["id"],"position":2,"total":12}})
        }
        Ask::ReportViews {} => {
            json!({"answer":"report_views","views":[{"id":first["id"],"name":"Morning triage","query":"status=new&unseen=1"},{"id":accounts["accounts"][1]["id"],"name":"Crashes on Linux","query":"kind=crash&q=Linux"}]})
        }
        Ask::ReportAdmins {} => {
            json!({"answer":"report_admins","admins":[named(first),named(&accounts["accounts"][1])]})
        }
        Ask::ReportStats {} => {
            json!({"answer":"report_stats","days":[{"day":"2026-12-24","kind":"bug","count":24},{"day":"2026-12-23","kind":"crash","count":5}]})
        }
        Ask::CrashGroups { .. } => {
            json!({"answer":"crash_groups","groups":[{"signature":"a".repeat(64),"count":12,"open":5,"first":1797722840,"last":1798122840,"latest":first["id"],"message":"Texture unavailable","location":"crates/baylee-client/src/album.rs:120"}]})
        }
        Ask::ReportFacets { .. } => {
            json!({"answer":"report_facets","facets":{"statuses":[{"value":"new","count":16},{"value":"resolved","count":5}],"kinds":[{"value":"crash","count":9},{"value":"bug","count":12}],"priorities":[{"value":"high","count":6},{"value":null,"count":15}],"assignees":[{"value":null,"count":17},{"value":first["id"],"count":4}],"labels":[{"value":"mobile","count":8}],"gateways":[{"value":"https://play.example","count":21}],"tokens":[{"value":{"id":first["id"],"name":"Nightly build"},"count":2}],"channels":[{"value":"gateway","count":19},{"value":"token","count":2}],"reporters":[{"value":"Dov","count":9}],"total":21}})
        }
        Ask::Registrations { .. } => {
            let mut groups = Vec::new();
            for (dimension, values) in [
                ("registered", vec![("", 320)]),
                ("signed_in", vec![("", 275)]),
                ("played", vec![("", 170)]),
                ("fifth", vec![("", 119)]),
                (
                    "country",
                    vec![("DE", 144), ("FR", 96), ("ES", 77), ("CA", 3)],
                ),
                (
                    "language",
                    vec![("de", 142), ("fr", 94), ("es", 61), ("en", 23)],
                ),
                ("age", vec![("18–24", 111), ("25–34", 140), ("35–44", 69)]),
                ("campaign", vec![("winter", 142), ("tavern", 107)]),
                ("host", vec![("club.example", 86), ("cards.example", 71)]),
                (
                    "source",
                    vec![("friend", 130), ("search", 108), ("twitch", 82)],
                ),
                (
                    "system",
                    vec![("windows", 185), ("android", 91), ("linux", 44)],
                ),
            ] {
                for (key, n) in values {
                    groups.push(
                        json!({"dimension":dimension,"value":key,"count":(n>=5).then_some(n)}),
                    );
                }
            }
            for (i, key) in ["2026-11-30", "2026-12-07", "2026-12-14", "2026-12-21"]
                .into_iter()
                .enumerate()
            {
                for (dimension, n) in [
                    ("week", 65 + i * 10),
                    ("day1", 54 + i * 4),
                    ("day7", 30 + i * 3),
                    ("day30", 0),
                ] {
                    groups.push(
                        json!({"dimension":dimension,"value":key,"count":(n>=5).then_some(n)}),
                    );
                }
            }
            json!({"answer":"registrations","groups":groups})
        }
        Ask::People { filter } => {
            let mut rows:Vec<_>=accounts["accounts"].as_array().ok_or(Trouble::Unfit)?.iter().enumerate().map(|(i,a)|{
                let mut a=a.clone();
                a["admin"]=json!(i==1);
                json!({"account":a,"country":(["DE","FR","CA","ES"][i%4]),"language":(["de","fr","en","es"][i%4]),"source":(["friend","search","twitch"][i%3]),"registered_by":(["website","unknown"][i%2]),"last_active":"2026-12-24","barred":!a["barred_until"].is_null()})
            }).collect();
            rows.retain(|p| {
                (!filter.admin || p["account"]["admin"] == true)
                    && (!filter.barred || p["barred"] == true)
                    && filter.query.as_ref().is_none_or(|q| {
                        p["account"]["display_name"]
                            .as_str()
                            .unwrap_or("")
                            .to_lowercase()
                            .contains(&q.to_lowercase())
                    })
            });
            json!({"answer":"people","people":rows,"more":false})
        }
        Ask::AccountAccess { account } => {
            json!({"answer":"account_access","access":{"username":"dov-cloud","admin":false,"recovery":true,
            "sessions":[{"kind":"native","created_at":1798122800,"expires_at":1798209200,"proven_at":1798122800},{"kind":"browser","created_at":1798110000,"expires_at":1798196400,"proven_at":null}],
            "devices":[{"id":account,"platform":"android","label":"Tablet","created_at":1797090000,"last_used_at":1798122800}],
            "chat_devices":[{"id":account,"platform":"linux","label":"Studio","created_at":1797090100,"last_used_at":1798122400}],
            "terms":[{"subject":"central","version":"4","accepted_at":1797705000}]}})
        }
        Ask::About { .. } => {
            json!({"answer":"about","details":{"visit":{"answers":{"source":"friend","words":"My Friday play group brought me here.","birth":"1996-04-17"},"page_language":"de","referring_host":"club.example","campaign":"winter"},
            "country":"DE","last_country":"AT","browser_language":"de","first_sign_in":1797705080,"signed_in_by":"client","registered_by":"website","client":{"system":"linux","language":"de","machine":"desktop","version":"0.6.0"},"days":["2026-12-21","2026-12-23","2026-12-24"]}})
        }
        Ask::Picture {
            request: PictureAdmin::Reports { .. },
        } => json!({"answer":"picture_reports","reports":[report],"more":false}),
        Ask::Picture {
            request: PictureAdmin::Case { .. },
        } => {
            json!({"answer":"picture_case","account":named(first),"reports":[report],"picture":{"key":vec![2;16],"side":256,"avif_bytes":14200,"png_bytes":61000,"sequence_bytes":null,"sha256":vec![1;32],"set_at":1798022840},"notice":null,"block":null})
        }
        _ => return Err(Trouble::Missing),
    })
}
