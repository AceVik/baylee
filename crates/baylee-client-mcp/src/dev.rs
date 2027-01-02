//! Development-only tools for a configured loopback test fixture.
use super::{Empty, Tools, args, failed, run_stdio, tool};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use baylee_client_e2e::devctl::Devctl;
use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock, ErrorData, Tool};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::Read;
use std::time::Duration;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Key {
    name: String,
    #[serde(default)]
    shift: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Point {
    /// Logical window coordinates.
    x: Option<f32>,
    y: Option<f32>,
    /// A card by its `object` in `dev_state`'s `cards`, in place of `x` and
    /// `y`: it is clicked where it lies now, and not while cards move.
    object: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Text {
    text: String,
}

struct Dev(Devctl);

/// Serves the development tool catalog on stdin/stdout for an owned fixture.
///
/// # Errors
/// Returns an error if no fixture answers or MCP cannot start.
pub fn serve(port: u16) -> Result<(), String> {
    let harness = Devctl::new(port);
    harness
        .get("health", Duration::from_secs(2))
        .map_err(|_| "No development fixture answered on that loopback port.")?;
    run_stdio(Dev(harness))
}

impl Tools for Dev {
    const NAME: &'static str = "baylee-client-dev";
    const BRIEF: &'static str = "Inspect and operate an isolated Baylee development fixture.";

    fn list(&self) -> Vec<Tool> {
        vec![
            tool::<Empty>("dev_state", "Read the current test client UI state.", true),
            tool::<Key>("dev_key", "Press and release a named key.", false),
            tool::<Point>(
                "dev_click",
                "Click a card by its object number, or at logical window coordinates. Name the \
                 card where there is one: its coordinates in dev_state are those of that moment.",
                false,
            ),
            tool::<Text>(
                "dev_text",
                "Type text into the focused test control.",
                false,
            ),
            tool::<Empty>(
                "dev_screenshot",
                "Capture the test client window as a PNG.",
                true,
            ),
        ]
    }

    async fn call(&self, request: CallToolRequestParams) -> Result<CallToolResult, ErrorData> {
        let harness = self.0;
        let (route, body) = match request.name.as_ref() {
            "dev_state" | "dev_screenshot" => {
                let route = if request.name == "dev_state" {
                    "state"
                } else {
                    "screenshot"
                };
                args::<Empty>(request)?;
                (route, Value::Null)
            }
            "dev_key" => {
                let Key { name, shift } = args(request)?;
                if name.is_empty() || name.len() > 64 {
                    return Ok(failed("Use a named key of at most 64 bytes."));
                }
                ("key", json!({ "name": name, "shift": shift }))
            }
            "dev_click" => {
                let body = match args(request)? {
                    Point {
                        object: Some(object),
                        x: None,
                        y: None,
                    } => json!({ "object": object, "press": true }),
                    Point {
                        object: None,
                        x: Some(x),
                        y: Some(y),
                    } => {
                        if x < 0.0 || y < 0.0 || x > 32_768.0 || y > 32_768.0 {
                            return Ok(failed("Click coordinates are out of range."));
                        }
                        json!({ "x": x, "y": y, "press": true })
                    }
                    _ => return Ok(failed("Give either an object, or x and y.")),
                };
                ("pointer", body)
            }
            "dev_text" => {
                let Text { text } = args(request)?;
                if text.len() > 4096 {
                    return Ok(failed("Text exceeds 4096 bytes."));
                }
                ("text", json!({ "text": text }))
            }
            _ => return Err(ErrorData::invalid_params("Unknown development tool.", None)),
        };
        let result = tokio::task::spawn_blocking(move || invoke(harness, route, &body))
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| failed("The local development fixture refused or timed out."));
        Ok(result)
    }
}

fn invoke(harness: Devctl, route: &str, body: &Value) -> Option<CallToolResult> {
    let timeout = Duration::from_secs(12);
    match route {
        "state" => harness
            .get(route, timeout)
            .ok()
            .map(CallToolResult::structured),
        "screenshot" => {
            const MAX_PNG: u64 = 8 * 1024 * 1024;
            let dir = tempfile::tempdir().ok()?;
            let path = dir.path().join("capture.png");
            harness
                .post_within(route, &json!({ "path": path }), timeout)
                .ok()?;
            let mut image = Vec::new();
            std::fs::File::open(path)
                .ok()?
                .take(MAX_PNG + 1)
                .read_to_end(&mut image)
                .ok()?;
            (image.len() as u64 <= MAX_PNG).then(|| {
                CallToolResult::success(vec![ContentBlock::image(
                    STANDARD.encode(image),
                    "image/png",
                )])
            })
        }
        _ => harness
            .post_within(route, body, timeout)
            .ok()
            .map(CallToolResult::structured),
    }
}
