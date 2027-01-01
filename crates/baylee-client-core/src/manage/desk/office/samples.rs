//! Offline examples for the same reader as the native answers.
use super::{Ask, Trouble, Value};
use crate::manage::made_up::central;
use central_api::picture::PictureAdmin;
use serde_json::json;

#[expect(
    clippy::too_many_lines,
    clippy::unreadable_literal,
    reason = "one fixture per answer with the timestamps in wire format"
)]
pub(super) fn reply(ask: Ask) -> Result<Value, Trouble> {
    let accounts: Value = serde_json::from_str(central::ACCOUNTS).map_err(|_| Trouble::Unfit)?;
    let first = &accounts["accounts"][0];
    let report = json!({"id":first["id"],"account":first,"state":"open","reason":"impersonation","reporter":accounts["accounts"][1],"note":"This looks like my team portrait.","created_at":1798122840});
    Ok(match ask {
        Ask::Service {} => {
            json!({"answer":"service","status":{"version":"0.6.0","started_at":1797712200,"last_backup":1798111440,"last_sweep":1798122810,"settings":{"registrations":"open","activity":"on","retention_days":"30"},"events":["07:11 · Mail queue drained"],"mail":[["2026-12-24","login",182,2],["2026-12-24","recovery",18,0]],"assistant":[["2026-12-24",215,38]],"push_connections":84,"pool_idle":12,"pool_size":16,"database_bytes":40000000,"largest":[["accounts",15800000],["games",11400000]]}})
        }
        Ask::Registration {} => {
            json!({"answer":"registration","open":true,"changed_at":1797010800})
        }
        Ask::AssistantSettings {} => {
            json!({"answer":"assistant_settings","settings":central_api::assistant::settings::Settings::default(),"key_set":false,"changed_at":1797712200,"usage":{"today":215,"running":2}})
        }
        Ask::Telegram {} => {
            json!({"answer":"telegram","state":{"bot":"WinterClubBot","targets":[{"chat":"League desk","channel":false,"german":false,"switches":3,"automatic":true}]}})
        }
        Ask::LegacyAccounts {} => {
            json!({"answer":"legacy_accounts","deadline":1800014400,"accounts":[{"legacy_id":"winter-1","username":"cloud","display_name":"Dov","tag":1234,"progress":"pending","imported_at":1797122880,"failures":1,"banned":false,"must_change_password":true,"snapshot_bytes":1920},{"legacy_id":"winter-2","username":"finch","display_name":"Finch","tag":4321,"progress":"claimed","imported_at":1797040080,"failures":0,"banned":false,"must_change_password":false,"snapshot_bytes":4048}]})
        }
        Ask::Announcements {} => {
            json!({"answer":"announcements","items":[{"id":first["id"],"begins_at":1798120800,"ends_at":1798204800,"languages":["en","fr"],"important":true,"text":"The winter league closes at midnight."},{"id":accounts["accounts"][1]["id"],"begins_at":1798204800,"ends_at":1798377600,"languages":["en"],"important":false,"text":"New weekly challenges are ready."}]})
        }
        Ask::AiDrafts { request } => {
            use central_api::admin::ai::draft::Request;
            let reply = match request {
                Request::Offer => json!({"kind":"offer","provider":"Club assistant","left":18}),
                Request::Ask { .. } => json!({"kind":"asked","job":first["id"],"within_secs":60}),
                Request::Poll { .. } => {
                    json!({"kind":"done","drafts":{"said":"Hearth can join the next round.","drafts":[{"draft":"switch","account":first["id"],"enabled":true}]}})
                }
                Request::Cancel { .. } => json!({"kind":"cancelled"}),
            };
            json!({"answer":"ai_drafts","reply":reply})
        }
        Ask::Ai { request } => {
            let players: Value =
                serde_json::from_str(central::AI_PLAYERS).map_err(|_| Trouble::Unfit)?;
            let request = json!(request);
            let reply = match request["action"].as_str() {
                Some("setups") => {
                    json!({"kind":"setups","setups":[{"account":players["players"][0]["account"],"decks":[{"id":first["id"],"format":"standard","name":"Oak and Amber","version":4,"copies":60,"in_draw":true}],"guidance":2,"runner":"current"}]})
                }
                Some("history") => {
                    json!({"kind":"history","guidance":["Protect the early board."],"ratings":[{"format":"standard","elo":1694}]})
                }
                Some("choices") => {
                    json!({"kind":"choices","minds":[{"profile":"house:expert","seen_at":1798120800},{"profile":"house:casual","seen_at":1798120000}],"templates":[{"format":"standard","name":"Oak and Amber","source":"precon","key":"amber"}]})
                }
                Some("league") => {
                    json!({"kind":"league","board":{"models":[{"label":"Hearth","model":"winter","key":"oak"}],"leagues":[{"plan":"Winter","present":18}],"providers":[{"provider":"Club","limits":12}]}})
                }
                Some("standing") => json!({"kind":"standing","place":17,"players":82}),
                Some("deck") => json!({"kind":"deck","versions":[4,3,2,1]}),
                _ => json!({"kind":"template","template":{"name":"Oak and Amber","copies":60}}),
            };
            json!({"answer":"ai","reply":reply})
        }
        Ask::Gateway { gateway } => {
            let list: Value =
                serde_json::from_str(central::GATEWAYS).map_err(|_| Trouble::Unfit)?;
            let mut g = list["gateways"]
                .as_array()
                .and_then(|l| l.iter().find(|row| row["id"] == json!(gateway)))
                .unwrap_or(&list["gateways"][1])
                .clone();
            g["id"] = json!(gateway);
            json!({"answer":"gateway","gateway":g,"website":"club.example","owner":first["id"],"live_tokens":1,"credential_pair":false,"tokens":[{"id":first["id"],"name":"Club tables","created_at":1797090000,"expires_at":1804942800,"last_used_at":1798122840,"scopes":["games","directory"]}]})
        }
        Ask::Heartbeats { .. } => {
            json!({"answer":"heartbeats","samples":(0_i64..24).map(|i|json!({"at":(1798122840-i*30)*1_000_000,"version":"0.6.0","players":18-i%4,"games":5+i%2})).collect::<Vec<_>>(),"more":false})
        }
        Ask::AiRunnerTokens {} | Ask::ReportTokens {} => {
            json!({"answer":if matches!(ask,Ask::AiRunnerTokens{}){"ai_runner_tokens"}else{"report_tokens"},"tokens":[
            {"id":first["id"],"name":"Evening league","accounts":[first],"scopes":["read","triage"],"created_at":1797090000,"expires_at":1804942800,"last_used_at":1798122840},
            {"id":accounts["accounts"][1]["id"],"name":"Winter tests","accounts":[accounts["accounts"][1]],"scopes":["file"],"created_at":1794040000,"expires_at":1798382800,"last_used_at":1797722840,"revoked_at":1797920000}]})
        }
        Ask::ReportList { .. } => {
            let mut rows: Value =
                serde_json::from_str(central::REPORTS).map_err(|_| Trouble::Unfit)?;
            rows["answer"] = json!("report_list");
            for (i, s) in rows["reports"]
                .as_array_mut()
                .ok_or(Trouble::Unfit)?
                .iter_mut()
                .enumerate()
            {
                s["seen"] = json!(i % 3 == 1);
                s["reporter"] = json!(["Dov", "Mara", "Sel"][i % 3]);
            }
            rows
        }
        Ask::ReportDetails { report } => {
            let mut row: Value =
                serde_json::from_str(central::REPORT).map_err(|_| Trouble::Unfit)?;
            let row = &mut row["report"];
            let mut summary = row["report"].clone();
            summary["id"] = json!(report);
            summary["reporter"] = json!("Dov");
            row["summary"] = summary;
            row["client"] = json!({"received":true,"bytes":106421});
            row["record"] = json!({"received":true,"bytes":79604});
            if let Some(notes) = row["notes"].as_array_mut() {
                for (i, n) in notes.iter_mut().enumerate() {
                    n["id"] = json!(accounts["accounts"][i % 2]["id"]);
                    n["author"] = first["id"].clone();
                }
            }
            row["audit"] = json!([{"at":1798122840,"action":"triaged","actor":"Mara"}]);
            json!({"answer":"report_details","report":row})
        }
        Ask::ReportNeighbours { .. } => {
            let rows: Value = serde_json::from_str(central::REPORTS).map_err(|_| Trouble::Unfit)?;
            json!({"answer":"neighbours","neighbours":{"next":rows["reports"][1]["id"],"previous":rows["reports"][2]["id"],"position":2,"total":12}})
        }
        Ask::ReportViews {} => {
            json!({"answer":"report_views","views":[{"id":first["id"],"name":"Morning triage","query":"status=new&unseen=1"},{"id":accounts["accounts"][1]["id"],"name":"Crashes on Linux","query":"kind=crash&q=Linux"}]})
        }
        Ask::ReportAdmins {} => {
            json!({"answer":"report_admins","admins":[first,accounts["accounts"][1]]})
        }
        Ask::ReportStats {} => {
            json!({"answer":"report_stats","days":[{"day":"2026-12-24","kind":"bug","count":24},{"day":"2026-12-23","kind":"crash","count":5}]})
        }
        Ask::CrashGroups { .. } => {
            json!({"answer":"crash_groups","groups":[{"signature":"a".repeat(64),"count":12,"open":5,"message":"Texture unavailable","location":"album.rs"}]})
        }
        Ask::ReportFacets { .. } => {
            json!({"answer":"report_facets","facets":{"statuses":[{"value":"new","count":16},{"value":"resolved","count":5}],"kinds":[{"value":"crash","count":9},{"value":"bug","count":12}],"priorities":[{"value":"high","count":6}],"labels":[{"value":"mobile","count":8}]}})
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
                json!({"account":a,"country":(["DE","FR","CA","ES"][i%4]),"language":(["de","fr","en","es"][i%4]),"source":(["friend","search","twitch"][i%3]),"registered_by":"web","last_active":"2026-12-24","barred":!a["barred_until"].is_null()})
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
            "sessions":[{"kind":"game","created_at":1798122800,"expires_at":1798209200,"proven_at":1798122800},{"kind":"web","created_at":1798110000,"expires_at":1798196400}],
            "devices":[{"id":account,"platform":"Android","label":"Tablet","created_at":1797090000,"last_used_at":1798122800}],
            "chat_devices":[{"id":account,"platform":"Linux","label":"Studio","created_at":1797090100,"last_used_at":1798122400}],
            "terms":[{"subject":"Central","version":"4","accepted_at":1797705000}]}})
        }
        Ask::About { .. } => {
            json!({"answer":"about","details":{"visit":{"answers":{"source":"friend","words":"My Friday play group brought me here.","birth":"1996-04-17"},"page_language":"de","referring_host":"club.example","campaign":"winter"},
            "country":"DE","last_country":"AT","browser_language":"de","first_sign_in":1797705080,"signed_in_by":"game","registered_by":"web","client":{"system":"linux","language":"de","machine":"desktop","version":"0.6.0"},"days":["2026-12-21","2026-12-23","2026-12-24"]}})
        }
        Ask::Picture {
            request: PictureAdmin::Reports { .. },
        } => json!({"answer":"picture_reports","reports":[report],"more":false}),
        Ask::Picture {
            request: PictureAdmin::Case { .. },
        } => json!({"answer":"picture_case","reports":[report],"picture":{"sha256":vec![1;32]}}),
        _ => return Err(Trouble::Missing),
    })
}
