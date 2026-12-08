//! MCP tool transport for native Baylee integrations.
#![forbid(unsafe_code)]

use baylee_mcp::{Server, Tools, args, failed, tool};
use rmcp::ServiceExt as _;
#[cfg(feature = "dev-control")]
use schemars::JsonSchema;

#[cfg(feature = "dev-control")]
pub mod dev;

fn run_stdio(server: impl Tools) -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|_| "Could not start the MCP runtime.")?;
    let result = runtime.block_on(async move {
        let session = Server(server)
            .serve(rmcp::transport::stdio_pipes())
            .await
            .map_err(|_| "Could not initialize MCP over stdio.")?;
        session
            .waiting()
            .await
            .map_err(|_| "The MCP session ended unexpectedly.")?;
        Ok(())
    });
    runtime.shutdown_background();
    result
}

#[derive(JsonSchema, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg(feature = "dev-control")]
struct Empty {}

#[cfg(any(unix, windows))]
pub mod seat;
