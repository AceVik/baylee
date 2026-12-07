//! MCP tool transport for native Baylee integrations.
#![forbid(unsafe_code)]

use rmcp::{
    ServerHandler, ServiceExt,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData,
        Implementation, JsonObject, ListToolsResult, PaginatedRequestParams, ServerCapabilities,
        ServerConfig, Tool, ToolAnnotations,
    },
    service::{RequestContext, RoleServer},
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;

#[cfg(feature = "dev-control")]
pub mod dev;

trait Tools: Send + Sync + 'static {
    const NAME: &'static str;
    const BRIEF: &'static str;

    fn list(&self) -> Vec<Tool>;

    fn call(
        &self,
        request: CallToolRequestParams,
    ) -> impl Future<Output = Result<CallToolResult, ErrorData>> + Send;
}

struct Server<T>(T);

impl<T: Tools> ServerHandler for Server<T> {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(T::NAME, env!("CARGO_PKG_VERSION")))
            .with_instructions(T::BRIEF)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(self.0.list()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        tokio::select! {
            result = self.0.call(request) => result.map(Into::into),
            () = context.ct.cancelled() => Ok(failed("The tool call was cancelled.").into()),
        }
    }
}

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

fn tool<T: JsonSchema>(name: &'static str, description: &'static str, read_only: bool) -> Tool {
    let schema = schemars::schema_for!(T).to_value();
    let schema = schema.as_object().cloned().unwrap_or_default();
    Tool::new(name, description, schema).with_annotations(
        ToolAnnotations::new()
            .read_only(read_only)
            .destructive(false)
            .open_world(false),
    )
}

fn args<T: DeserializeOwned>(request: CallToolRequestParams) -> Result<T, ErrorData> {
    serde_json::from_value(Value::Object(
        request.arguments.unwrap_or_else(JsonObject::new),
    ))
    .map_err(|_| ErrorData::invalid_params("Invalid tool arguments.", None))
}

fn failed(message: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

#[derive(JsonSchema, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg(feature = "dev-control")]
struct Empty {}

#[cfg(any(unix, windows))]
pub mod seat;
