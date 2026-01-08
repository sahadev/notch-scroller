use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TelemetrySource {
    Unknown,
    ClaudeCode,
    Codex,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolCallStatus {
    Running,
    Success,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCall {
    pub id: String,
    pub tool_name: String,
    pub status: ToolCallStatus,
    pub source: TelemetrySource,
    pub start_time: i64,
    pub end_time: Option<i64>,
    pub duration: Option<i64>,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub cache_read_tokens: Option<i64>,
    pub cache_creation_tokens: Option<i64>,
    pub cost: Option<f64>,
    pub description: Option<String>,
    pub argument: Option<String>,
    pub error: Option<String>,
}

impl ToolCall {
    pub fn new(tool_name: String, source: TelemetrySource) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            tool_name,
            status: ToolCallStatus::Running,
            source,
            start_time: chrono::Utc::now().timestamp_millis(),
            end_time: None,
            duration: None,
            input_tokens: None,
            output_tokens: None,
            cache_read_tokens: None,
            cache_creation_tokens: None,
            cost: None,
            description: None,
            argument: None,
            error: None,
        }
    }

    pub fn complete(&mut self, success: bool, error: Option<String>) {
        self.end_time = Some(chrono::Utc::now().timestamp_millis());
        self.duration = Some(self.end_time.unwrap() - self.start_time);
        self.status = if success {
            ToolCallStatus::Success
        } else {
            ToolCallStatus::Failed
        };
        self.error = error;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryStats {
    pub total_input_tokens: i64,
    pub total_output_tokens: i64,
    pub total_cache_read_tokens: i64,
    pub total_cache_creation_tokens: i64,
    pub total_cost: f64,
    pub session_duration: i64,
}

impl TelemetryStats {
    pub fn update_from_tool_call(&mut self, tool_call: &ToolCall) {
        if let Some(input) = tool_call.input_tokens {
            self.total_input_tokens += input;
        }
        if let Some(output) = tool_call.output_tokens {
            self.total_output_tokens += output;
        }
        if let Some(cache_read) = tool_call.cache_read_tokens {
            self.total_cache_read_tokens += cache_read;
        }
        if let Some(cache_creation) = tool_call.cache_creation_tokens {
            self.total_cache_creation_tokens += cache_creation;
        }
        if let Some(cost) = tool_call.cost {
            self.total_cost += cost;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryEvent {
    pub event_type: String,
    pub source: TelemetrySource,
    pub attributes: HashMap<String, serde_json::Value>,
    pub timestamp: i64,
}

impl TelemetryEvent {
    pub fn detect_source(&self) -> TelemetrySource {
        // Try to detect source from event attributes
        if let Some(service_name) = self.attributes.get("service.name") {
            if let Some(name) = service_name.as_str() {
                if name.contains("claude") {
                    return TelemetrySource::ClaudeCode;
                } else if name.contains("codex") {
                    return TelemetrySource::Codex;
                }
            }
        }

        // Fallback to event type detection
        if self.event_type.contains("claude") {
            TelemetrySource::ClaudeCode
        } else if self.event_type.contains("codex") {
            TelemetrySource::Codex
        } else {
            TelemetrySource::Unknown
        }
    }

    pub fn extract_tool_name(&self) -> Option<String> {
        self.attributes
            .get("tool.name")
            .or_else(|| self.attributes.get("name"))
            .and_then(|v| v.as_str())
            .map(String::from)
    }

    pub fn extract_tokens(&self) -> (Option<i64>, Option<i64>) {
        let input = self
            .attributes
            .get("tokens.input")
            .or_else(|| self.attributes.get("input_tokens"))
            .and_then(|v| v.as_i64());

        let output = self
            .attributes
            .get("tokens.output")
            .or_else(|| self.attributes.get("output_tokens"))
            .and_then(|v| v.as_i64());

        (input, output)
    }
}
