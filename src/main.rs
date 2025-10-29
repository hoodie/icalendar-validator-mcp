use std::future::Future;

use anyhow::Result;
use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars::JsonSchema,
    serde_json,
    service::{RequestContext, RoleServer},
    tool, tool_handler, tool_router,
};
use serde::{Deserialize, Serialize};

use icalendar_validator_mcp::validator;

#[derive(Clone)]
pub struct ICalValidator {
    tool_router: ToolRouter<ICalValidator>,
    prompts: Vec<Prompt>,
}

impl Default for ICalValidator {
    fn default() -> Self {
        let prompts = vec![];
        Self {
            tool_router: Self::tool_router(),
            prompts,
        }
    }
}

fn success_text<S: Into<String>>(text: S) -> CallToolResult {
    CallToolResult::success(vec![Content::text(text.into())])
}

fn success_json<T: serde::Serialize>(data: &T) -> CallToolResult {
    CallToolResult::success(vec![Content::json(data).unwrap()])
}

#[allow(dead_code)]
fn error_text<S: Into<String>>(text: S) -> CallToolResult {
    CallToolResult::error(vec![Content::text(text.into())])
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(description = "Validation request containing the icalendar")]
pub struct ValidateICalendarRequest {
    pub icalendar: String,
}

#[tool_router]
impl ICalValidator {
    #[tool(description = "Returns the current local time in ISO8601 (RFC3339) format.")]
    async fn now(&self) -> Result<CallToolResult, McpError> {
        let now = chrono::Local::now().to_rfc3339();
        Ok(success_text(now))
    }

    #[tool(
        description = "Validates an iCalendar string for syntax errors using icalendar.org/validator."
    )]
    async fn validate_icalendar(
        &self,
        Parameters(req): Parameters<ValidateICalendarRequest>,
    ) -> Result<CallToolResult, McpError> {
        let icalendar = req.icalendar;
        let result = validator::validate_icalendar(&icalendar)
            .await
            .map_err(|e| McpError::internal_error(format!("Validation failed: {e}"), None))?;
        Ok(success_json(&result))
    }
}

#[tool_handler]
impl ServerHandler for ICalValidator {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .enable_prompts()
                .build(),
            server_info: Implementation::from_build_env(),
            instructions: Some(String::from(
                "A server that provides iCalendar (RFC 5545) validation as a tool, using the icalendar.org/validator service. Useful for checking .ics files for syntax errors and warnings via API or agent tools.",
            )),
            ..Default::default()
        }
    }

    fn get_prompt(
        &self,
        request: GetPromptRequestParam,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<rmcp::model::GetPromptResult, ErrorData>> + Send {
        let name = request.name.clone();
        async move {
            match name.as_str() {
                "greeting" => Ok(GetPromptResult {
                    description: Some(
                        "A simple greeting prompt for the iCalendar validator".to_string(),
                    ),
                    messages: vec![
                        PromptMessage::new_text(
                            PromptMessageRole::User,
                            "Hello! Can you help me check my iCalendar file?",
                        ),
                        PromptMessage::new_text(
                            PromptMessageRole::Assistant,
                            "Hi! I can validate your iCalendar (.ics) files for syntax errors and warnings. Please paste your iCalendar data, and I'll check it for you.",
                        ),
                    ],
                }),
                "icalendar_validation_workflow" => Ok(GetPromptResult {
                    description: Some(
                        "Guide the user through submitting an iCalendar file for validation"
                            .to_string(),
                    ),
                    messages: vec![PromptMessage::new_text(
                        PromptMessageRole::Assistant,
                        "To validate your iCalendar file, please provide the contents of your .ics file. I will check it for syntax errors and warnings using the icalendar.org validator and return the results.",
                    )],
                }),
                _ => Err(McpError::invalid_params(
                    format!("Prompt '{}' not found", name),
                    None,
                )),
            }
        }
    }

    fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParam>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListPromptsResult, McpError>> + Send {
        let prompts = self.prompts.clone();
        async {
            Ok(ListPromptsResult {
                next_cursor: None,
                prompts,
            })
        }
    }
}

use rmcp::{ServiceExt, transport::stdio};
use tracing_subscriber::{self, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    tracing::info!("DVB MCP Server ");

    // Get current executable path for Inspector
    let current_exe = std::env::current_exe().map(|path| path.display().to_string())?;

    tracing::info!("To test with MCP Inspector:");
    tracing::info!("1. Run: npx @modelcontextprotocol/inspector");
    tracing::info!("2. Enter server command: {}", current_exe);

    let service = ICalValidator::default()
        .serve(stdio())
        .await
        .inspect_err(|e| {
            tracing::error!("serving error: {:?}", e);
        })?;

    service.waiting().await?;
    Ok(())
}
