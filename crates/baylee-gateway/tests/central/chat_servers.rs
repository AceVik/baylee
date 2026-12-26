//! Real servers for the client's own chat test (`cargo dev central chat`):
//! Central, a gateway bridged to it and an agent, held up for the clients
//! that `baylee-client`'s `social::live` runs against them.
//!
//! This side owns what no client may do: it registers the synthetic accounts
//! a test asks for, and changes what an administrator or the calendar would.
//! The two sides talk through files in the run's private directory, one
//! question at a time, so no listener takes them.
#![forbid(unsafe_code)]
use super::{common, demo, fresh, integration_stores, serve};
use sea_orm::ConnectionTrait;
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tokio::runtime::Runtime;

/// The most a run may hold the servers up.
const LIMIT: Duration = Duration::from_mins(60);

#[test]
#[ignore = "requires owned PostgreSQL fixture from cargo dev central chat"]
fn chat_clients_meet_real_servers() {
    let Some(ready) = std::env::var_os("BAYLEE_CHAT_SERVERS_READY").map(PathBuf::from) else {
        panic!("`cargo dev central chat` names the file the clients wait for");
    };
    let runtime = Runtime::new().unwrap();
    let (operator, store, legacy) = runtime.block_on(integration_stores("central_chat_test"));
    let served = serve(&runtime, &store, &legacy, "central_chat", None);
    let agent = runtime.block_on(common::attach_agent(&served.gateway));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        write(
            &ready,
            &json!({
                "mode": "synthetic-only",
                "central": served.endpoint.origin(),
                "gateway": served.origin,
            }),
        );
        let ask = ready.with_extension("ask");
        let deadline = Instant::now() + LIMIT;
        while Instant::now() < deadline && !ready.with_extension("stop").exists() {
            let Ok(bytes) = std::fs::read(&ask) else {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            };
            std::fs::remove_file(&ask).unwrap();
            let asked: Value = serde_json::from_slice(&bytes).unwrap();
            let answer = match asked["do"].as_str().unwrap() {
                "register" => {
                    let name = asked["username"].as_str().unwrap();
                    let account = fresh::register_as(
                        &runtime,
                        &served.service,
                        &served.endpoint,
                        name,
                        asked["display_name"].as_str(),
                        &demo::document(&served.origin),
                    );
                    let handle = account.profile_handle().unwrap();
                    account.logout().unwrap();
                    json!({ "handle": handle })
                }
                "new_vault" => {
                    fresh::new_vault(
                        &runtime,
                        &served.service,
                        &served.endpoint,
                        &operator,
                        asked["username"].as_str().unwrap(),
                        &demo::document(&served.origin),
                    );
                    json!({})
                }
                "central" => {
                    let done = runtime
                        .block_on(operator.execute_unprepared(asked["sql"].as_str().unwrap()))
                        .unwrap();
                    json!({ "rows": done.rows_affected() })
                }
                "central_count" => {
                    let row = runtime
                        .block_on(operator.query_one_raw(sea_orm::Statement::from_string(
                            sea_orm::DbBackend::Postgres,
                            asked["sql"].as_str().unwrap(),
                        )))
                        .unwrap()
                        .unwrap();
                    json!({ "count": row.try_get_by_index::<i64>(0).unwrap() })
                }
                "gateway" => {
                    served.gateway.sql(asked["sql"].as_str().unwrap());
                    json!({})
                }
                "gateway_count" => {
                    json!({ "count": served.gateway.scalar(asked["sql"].as_str().unwrap()) })
                }
                other => panic!("the clients asked for something unknown: {other}"),
            };
            write(&ready.with_extension("answer"), &answer);
        }
    }));
    agent.abort();
    let _ = runtime.block_on(agent);
    served.close(&runtime);
    runtime.block_on(async {
        legacy.close().await.unwrap();
        store.close().await.unwrap();
        operator.close().await.unwrap();
    });
    if let Err(failure) = result {
        std::panic::resume_unwind(failure);
    }
}

/// Writes one side's word whole: the other never reads half of it.
fn write(path: &Path, value: &Value) {
    let part = path.with_extension("part");
    std::fs::write(&part, value.to_string()).unwrap();
    std::fs::rename(part, path).unwrap();
}
