//! The tools over MCP and stateless Streamable HTTP.

use std::sync::Arc;

use rmcp::{
    ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Json, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
    },
};
use tokio_util::sync::CancellationToken;

use crate::{ArrangeRequest, ArrangeResult, SimulateRequest, Snapshot, arrange, simulate};

/// The MCP tool handler. It holds only the static tool table, never desktop state.
#[derive(Clone, Debug)]
pub struct McsapiServer {
    tool_router: ToolRouter<Self>,
}

impl Default for McsapiServer {
    fn default() -> Self {
        Self::new()
    }
}

#[tool_router]
impl McsapiServer {
    /// Creates a handler.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    /// Replays desktop operations on a fresh desktop.
    #[tool(
        description = "Create an mcsapi desktop from workspace IDs, apply operations in order \
                       (insert, remove, focus, focus_next, focus_previous, promote_focused, \
                       switch_to, move_window, set_layout), and return every workspace's \
                       windows in tiling order, focus, layout, the active workspace, and, \
                       when bounds are given, the active workspace's placements. Stateless: \
                       send the full operation history on every call."
    )]
    pub async fn simulate(
        &self,
        Parameters(request): Parameters<SimulateRequest>,
    ) -> Result<Json<Snapshot>, String> {
        simulate(&request).map(Json)
    }

    /// Lays out windows with a single layout.
    #[tool(
        description = "Compute logical window geometry for a spiral, tall or monocle layout. \
                       Windows are in tiling order; the first is the main pane."
    )]
    pub async fn arrange(
        &self,
        Parameters(request): Parameters<ArrangeRequest>,
    ) -> Result<Json<ArrangeResult>, String> {
        arrange(&request).map(Json)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for McsapiServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("mcsapi", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "mcsapi is xmonad-like tiling policy for Smithay compositors. These tools \
                 are stateless: each call builds a new desktop, so pass all operations \
                 every time. IDs are nonzero integers. Geometry is in logical pixels.",
            )
    }
}

/// Returns an axum router serving the tools at `/mcp` without sessions.
///
/// Every POST is answered on its own with a JSON body, so instances can be
/// restarted or load-balanced freely. Cancelling `shutdown` stops the service.
pub fn router(shutdown: CancellationToken) -> axum::Router {
    let mut config = StreamableHttpServerConfig::default();
    config.legacy_session_mode = false;
    config.json_response = true;
    config.cancellation_token = shutdown;
    let service = StreamableHttpService::new(
        || Ok(McsapiServer::new()),
        Arc::new(NeverSessionManager::default()),
        config,
    );
    axum::Router::new().nest_service("/mcp", service)
}
