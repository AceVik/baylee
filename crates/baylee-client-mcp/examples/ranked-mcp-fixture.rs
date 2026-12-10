//! Deterministic controller for the real Central Ranked integration fixture.
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::Read as _,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Invitation {
    mcp_url: String,
    enrollment_url: String,
    enrollment_token: String,
}

fn main() -> anyhow::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("exec") {
        return impersonate_codex();
    }
    let mut line = Vec::new();
    std::io::stdin().take(4096).read_to_end(&mut line)?;
    let invitation: Invitation = serde_json::from_slice(&line)?;
    anyhow::ensure!(
        invitation.mcp_url.starts_with("http://127.0.0.1:")
            && invitation.enrollment_url == format!("{}/enroll", invitation.mcp_url)
    );
    let agent = ureq::Agent::config_builder()
        .proxy(None)
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .new_agent();
    let mut response = agent
        .post(&invitation.enrollment_url)
        .header(
            "Authorization",
            &format!("Bearer {}", invitation.enrollment_token),
        )
        // Enrollment expects a fixed-length empty body. A bodyless POST
        // defaults to chunked encoding in this HTTP client.
        .send(b"")?;
    let grant: Value = response.body_mut().read_json()?;
    let token = grant["access_token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No fixture seat grant"))?;
    finish(caller(&agent, &invitation.mcp_url, token))
}

/// Stands in for `codex exec` under `baylee-mcp-codex`: the seat's URL is the
/// `-c mcp_servers.baylee.url="…"` argument, its bearer the environment's
/// `BAYLEE_SEAT_BEARER`, the prompt on stdin is read and ignored, and there is
/// no enrollment (the controller did it).
fn impersonate_codex() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let url = args
        .windows(2)
        .filter(|pair| pair[0] == "-c")
        .find_map(|pair| {
            pair[1]
                .strip_prefix("mcp_servers.baylee.url=\"")
                .and_then(|rest| rest.strip_suffix('"'))
        })
        .ok_or_else(|| anyhow::anyhow!("No mcp_servers.baylee.url override"))?
        .to_owned();
    anyhow::ensure!(url.starts_with("http://127.0.0.1:"));
    let token = std::env::var("BAYLEE_SEAT_BEARER")?;
    std::io::copy(&mut std::io::stdin(), &mut std::io::sink())?;
    let agent = ureq::Agent::config_builder()
        .proxy(None)
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .new_agent();
    finish(caller(&agent, &url, &token))
}

fn caller<'a>(
    agent: &'a ureq::Agent,
    mcp_url: &'a str,
    token: &'a str,
) -> impl Fn(&str, Value) -> anyhow::Result<Value> + 'a {
    move |tool: &str, arguments: Value| -> anyhow::Result<Value> {
        let body = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":tool,"arguments":arguments}});
        let mut response = agent
            .post(mcp_url)
            .header("Accept", "application/json, text/event-stream")
            .header("MCP-Protocol-Version", "2025-11-25")
            .header("Authorization", &format!("Bearer {token}"))
            .send_json(body)?;
        let response: Value = response.body_mut().read_json()?;
        let text = response["result"]["content"][0]["text"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("No fixture tool result"))?;
        Ok(serde_json::from_str(text)?)
    }
}

fn finish(call: impl Fn(&str, Value) -> anyhow::Result<Value>) -> anyhow::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(75);
    let mut request_id = 0;
    while Instant::now() < deadline {
        let next = call("seat_next", json!({"wait_ms":1500}))?;
        match next["status"].as_str() {
            Some("terminal") => return Ok(()),
            Some("waiting") => continue,
            Some("decision") => {}
            _ => anyhow::bail!("Unexpected Ranked seat status"),
        }
        let answer = match next["kind"].as_str() {
            Some("Mulligan") => json!({"pick":["keep"]}),
            Some("priority") => json!({"concede":"Synthetic fixture completed."}),
            _ => anyhow::bail!("Unexpected Ranked fixture decision"),
        };
        request_id += 1;
        let submit =
            json!({"decision_id":next["decision_id"],"request_id":request_id,"answer":answer});
        loop {
            let receipt = call("seat_submit", submit.clone())?;
            if receipt["status"] == "accepted" {
                break;
            }
            anyhow::ensure!(
                receipt["status"] == "receipt_pending" && Instant::now() < deadline,
                "No accepted Ranked fixture receipt"
            );
        }
    }
    anyhow::bail!("The Ranked fixture timed out.")
}
