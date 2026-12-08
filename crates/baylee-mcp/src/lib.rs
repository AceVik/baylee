//! Transport-independent MCP tool dispatch shared by the desktop and Gateway.
#![forbid(unsafe_code)]

use rmcp::{
    ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData,
        Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
        Tool, ToolAnnotations,
    },
    service::{RequestContext, RoleServer},
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;

#[cfg(feature = "http")]
pub mod http;

/// One tool catalog and its dispatch. The transport authenticates the caller
/// before invoking the catalog.
pub trait Tools: Send + Sync + 'static {
    /// Name used for MCP discovery.
    const NAME: &'static str;
    /// Instructions included with the server metadata.
    const BRIEF: &'static str;

    /// Tools available on this surface.
    fn list(&self) -> Vec<Tool>;

    /// Validate and run an authorized tool call.
    fn call(
        &self,
        request: CallToolRequestParams,
    ) -> impl Future<Output = Result<CallToolResult, ErrorData>> + Send;
}

/// Present a Baylee tool catalog through the MCP SDK.
pub struct Server<T>(pub T);

impl<T: Tools> ServerHandler for Server<T> {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(T::NAME, env!("CARGO_PKG_VERSION")))
            .with_instructions(T::BRIEF)
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + Send {
        std::future::ready(Ok(ListToolsResult::with_all_items(self.0.list())))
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

/// Advertise the actual Rust input schema and its side-effect annotation.
#[must_use]
pub fn tool<T: JsonSchema>(name: &'static str, description: &'static str, read_only: bool) -> Tool {
    let schema = schemars::schema_for!(T).to_value();
    let schema = schema.as_object().cloned().unwrap_or_default();
    Tool::new(name, description, schema).with_annotations(
        ToolAnnotations::new()
            .read_only(read_only)
            .open_world(false),
    )
}

/// Decode the advertised input type without echoing any invalid input.
///
/// # Errors
/// Returns an MCP invalid-arguments error if decoding fails.
pub fn args<T: DeserializeOwned>(request: CallToolRequestParams) -> Result<T, ErrorData> {
    serde_json::from_value(Value::Object(request.arguments.unwrap_or_default()))
        .map_err(|_| ErrorData::invalid_params("Invalid tool arguments.", None))
}

/// Return a bounded, application-supplied error message to the caller.
#[must_use]
pub fn failed(message: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}
