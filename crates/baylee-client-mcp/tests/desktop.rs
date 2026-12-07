//! Invokes the feature-gated MCP companion against a real owned client.
#![cfg(feature = "dev-control")]

use anyhow::{Context, ensure};
use baylee_client_e2e::prelude::*;
use rmcp::{ServiceExt, model::CallToolRequestParams};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

#[test]
#[ignore = "opens a client window with dev-control"]
fn dev_mcp_operates_and_captures_the_owned_desktop_client() {
    e2e::run_with(
        Launch::new()
            .lang("en")
            .setting("reduce_motion", true.into()),
        |client| {
            let binary = PathBuf::from(
                std::env::var_os("BAYLEE_E2E_CLIENT")
                    .context("Select the dev-control client binary")?,
            );
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?;
            rt.block_on(async move {
                let mut child = tokio::process::Command::new(binary)
                    .arg("--mcp-dev")
                    .arg(client.devctl().port().to_string())
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .kill_on_drop(true)
                    .spawn()?;
                let stdout = child.stdout.take().context("missing MCP stdout")?;
                let stdin = child.stdin.take().context("missing MCP stdin")?;
                let test = async {
                    let tools = ().serve((stdout, stdin)).await?;
                    let list = tools.list_all_tools().await?;
                    ensure!(
                        list.len() == 5 && list.iter().all(|tool| tool.name.starts_with("dev_"))
                    );
                    for _ in 0..2 {
                        let state = tools
                            .call_tool(CallToolRequestParams::new("dev_state"))
                            .await?;
                        ensure!(state.structured_content.is_some());
                    }
                    client.play_the_house()?;
                    let key = CallToolRequestParams::new("dev_key").with_arguments(
                        serde_json::from_value(serde_json::json!({"name":"KeyK"}))?,
                    );
                    let pressed = tools.call_tool(key).await?;
                    ensure!(pressed.is_error != Some(true));
                    client.wait_until("the opening hand was kept via MCP", |s| {
                        s.control("Keep").is_none()
                    })?;
                    let image = tools
                        .call_tool(CallToolRequestParams::new("dev_screenshot"))
                        .await?;
                    ensure!(image.content.iter().any(|entry| entry.as_image().is_some()));
                    let state = tools
                        .call_tool(CallToolRequestParams::new("dev_state"))
                        .await?;
                    ensure!(state.structured_content.is_some());
                    tools.cancel().await?;
                    Ok::<_, anyhow::Error>(())
                };
                let result = tokio::time::timeout(Duration::from_secs(85), test).await;
                if tokio::time::timeout(Duration::from_secs(2), child.wait())
                    .await
                    .is_err()
                {
                    child.kill().await?;
                    child.wait().await?;
                }
                result.context("MCP desktop fixture timed out")?
            })
        },
    );
}
