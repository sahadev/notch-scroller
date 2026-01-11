use axum::{
    body::Bytes,
    extract::State,
    http::StatusCode,
    routing::post,
    Router,
};
use serde_json::Value;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tower_http::compression::CompressionLayer;
use tower_http::cors::CorsLayer;

use crate::telemetry::{TelemetryEvent, TelemetrySource, ToolCall};

#[derive(Clone)]
struct ServerState {
    app_handle: AppHandle,
    active_tools: Arc<Mutex<Vec<ToolCall>>>,
}

pub struct OtlpServer {
    port: u16,
    app_handle: AppHandle,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl OtlpServer {
    pub fn new(port: u16, app_handle: AppHandle) -> Self {
        Self {
            port,
            app_handle,
            shutdown_tx: None,
        }
    }

    pub async fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let state = ServerState {
            app_handle: self.app_handle.clone(),
            active_tools: Arc::new(Mutex::new(Vec::new())),
        };

        let app = Router::new()
            .route("/v1/logs", post(handle_logs))
            .route("/v1/metrics", post(handle_metrics))
            .layer(CompressionLayer::new())
            .layer(CorsLayer::permissive())
            .with_state(state);

        let addr = format!("0.0.0.0:{}", self.port);
        let listener = tokio::net::TcpListener::bind(&addr).await?;

        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();
        self.shutdown_tx = Some(shutdown_tx);

        tracing::info!("OTLP server listening on {}", addr);

        // Spawn server in background
        tokio::spawn(async move {
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    shutdown_rx.await.ok();
                })
                .await
                .unwrap();
        });

        Ok(())
    }

    pub async fn stop(self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(tx) = self.shutdown_tx {
            let _ = tx.send(());
        }
        Ok(())
    }
}

#[axum::debug_handler]
async fn handle_logs(
    body: Bytes,
    State(state): State<ServerState>,
) -> StatusCode {
    tracing::debug!("Received OTLP logs request, size: {} bytes", body.len());

    // For now, we'll parse as JSON (most OTLP exporters support JSON)
    // In production, you'd want to support protobuf too
    match parse_otlp_logs(&body) {
        Ok(events) => {
            for event in events {
                process_telemetry_event(event, &state).await;
            }
            StatusCode::OK
        }
        Err(e) => {
            tracing::error!("Failed to parse OTLP logs: {}", e);
            StatusCode::BAD_REQUEST
        }
    }
}

#[axum::debug_handler]
async fn handle_metrics(
    body: Bytes,
    State(state): State<ServerState>,
) -> StatusCode {
    tracing::debug!("Received OTLP metrics request, size: {} bytes", body.len());

    match parse_otlp_metrics(&body) {
        Ok(events) => {
            for event in events {
                process_telemetry_event(event, &state).await;
            }
            StatusCode::OK
        }
        Err(e) => {
            tracing::error!("Failed to parse OTLP metrics: {}", e);
            StatusCode::BAD_REQUEST
        }
    }
}

fn parse_otlp_logs(body: &[u8]) -> Result<Vec<TelemetryEvent>, Box<dyn std::error::Error + Send + Sync>> {
    // Try JSON parsing first
    let json: Value = serde_json::from_slice(body)?;

    let mut events = Vec::new();

    // OTLP JSON structure: resourceLogs[].scopeLogs[].logRecords[]
    if let Some(resource_logs) = json.get("resourceLogs").and_then(|v| v.as_array()) {
        for resource_log in resource_logs {
            if let Some(scope_logs) = resource_log.get("scopeLogs").and_then(|v| v.as_array()) {
                for scope_log in scope_logs {
                    if let Some(log_records) = scope_log.get("logRecords").and_then(|v| v.as_array()) {
                        for record in log_records {
                            if let Some(event) = parse_log_record(record) {
                                events.push(event);
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(events)
}

fn parse_log_record(record: &Value) -> Option<TelemetryEvent> {
    let event_type = record
        .get("body")
        .and_then(|v| v.get("stringValue"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    let mut attributes = std::collections::HashMap::new();

    if let Some(attrs) = record.get("attributes").and_then(|v| v.as_array()) {
        for attr in attrs {
            if let (Some(key), Some(value)) = (
                attr.get("key").and_then(|v| v.as_str()),
                attr.get("value"),
            ) {
                attributes.insert(key.to_string(), value.clone());
            }
        }
    }

    let timestamp = record
        .get("timeUnixNano")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<i64>().ok())
        .map(|nano| nano / 1_000_000) // Convert to milliseconds
        .unwrap_or_else(|| chrono::Utc::now().timestamp_millis());

    Some(TelemetryEvent {
        event_type,
        source: TelemetrySource::Unknown,
        attributes,
        timestamp,
    })
}

fn parse_otlp_metrics(_body: &[u8]) -> Result<Vec<TelemetryEvent>, Box<dyn std::error::Error + Send + Sync>> {
    // Similar to parse_otlp_logs, but for metrics
    // For now, we'll just return empty to keep it simple
    Ok(Vec::new())
}

async fn process_telemetry_event(mut event: TelemetryEvent, state: &ServerState) {
    // Detect source
    event.source = event.detect_source();

    // Emit activity signal to frontend
    let _ = state
        .app_handle
        .emit("agent-activity", serde_json::json!({ "source": event.source }));

    // Check if this is a tool call event
    if let Some(tool_name) = event.extract_tool_name() {
        let is_start = event.event_type.contains("start")
            || event.event_type.contains("decision")
            || event.event_type.contains("request");

        if is_start {
            // Create new tool call
            let mut tool_call = ToolCall::new(tool_name.clone(), event.source.clone());

            // Extract tokens if available
            let (input, output) = event.extract_tokens();
            tool_call.input_tokens = input;
            tool_call.output_tokens = output;

            // Emit to frontend
            let _ = state.app_handle.emit("tool-call-started", tool_call.clone());

            // Store in active tools
            let mut active_tools = state.active_tools.lock().await;
            active_tools.push(tool_call);
        } else {
            // Try to find and complete existing tool call
            let mut active_tools = state.active_tools.lock().await;

            if let Some(tool_call) = active_tools
                .iter_mut()
                .find(|t| t.tool_name == tool_name && matches!(t.status, crate::telemetry::ToolCallStatus::Running))
            {
                let success = !event.event_type.contains("error") && !event.event_type.contains("fail");
                let error = if !success {
                    event.attributes.get("error").and_then(|v| v.as_str()).map(String::from)
                } else {
                    None
                };

                tool_call.complete(success, error);

                // Update tokens if available
                let (input, output) = event.extract_tokens();
                if input.is_some() {
                    tool_call.input_tokens = input;
                }
                if output.is_some() {
                    tool_call.output_tokens = output;
                }

                // Emit completion to frontend
                let _ = state.app_handle.emit("tool-call-completed", tool_call.clone());
            }
        }
    }
}
