use rmcp::{
    handler::server::wrapper::Parameters, model::*, tool, tool_handler, tool_router,
    transport::stdio, ErrorData as McpError, ServerHandler, ServiceExt,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Clone)]
pub struct QuickLookServer {
    tool_router: rmcp::handler::server::tool::ToolRouter<Self>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct PreviewFileInput {
    /// The path to the file to preview
    file_path: String,
}

#[tool_router]
impl QuickLookServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Preview a file using macOS Quick Look. Accepts a file_path argument and displays the file using qlmanage.")]
    async fn preview_file(
        &self,
        Parameters(input): Parameters<PreviewFileInput>,
    ) -> Result<CallToolResult, McpError> {
        let file_path = &input.file_path;

        // Validate that the file exists and canonicalize the path
        let path = match Path::new(file_path).canonicalize() {
            Ok(p) => p,
            Err(e) => {
                return Ok(CallToolResult::error(vec![Content::text(format!(
                    "File does not exist or cannot be accessed: {} - {}",
                    file_path, e
                ))]));
            }
        };

        // Call qlmanage to preview the file
        // Note: Command::arg() does not perform shell expansion, so this is safe from injection
        // Using spawn() instead of output() to avoid blocking while Quick Look window is open
        match Command::new("qlmanage").arg("-p").arg(&path).spawn() {
            Ok(_child) => {
                // The child process is intentionally not tracked or waited on.
                // This allows Quick Look to remain open even if the MCP server closes,
                // which is the expected behavior for a preview tool.
                Ok(CallToolResult::success(vec![Content::text(format!(
                    "Successfully opened Quick Look preview for: {}",
                    path.display()
                ))]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!(
                "Failed to open Quick Look preview for {}: {}",
							  path.display(),
                e
            ))])),
        }
    }
}

#[tool_handler]
impl ServerHandler for QuickLookServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "quick-look-mcp-server".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                title: None,
                icons: None,
                website_url: None,
            },
            instructions: Some(
                "A macOS MCP server that allows previewing files using Quick Look. Tool: preview_file (takes a file_path).".into(),
            ),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = QuickLookServer::new()
        .serve(stdio())
        .await
        .inspect_err(|e| {
            eprintln!("Error starting server: {}", e);
        })?;

    service.waiting().await?;
    Ok(())
}
