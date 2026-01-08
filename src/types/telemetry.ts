export enum TelemetrySource {
  Unknown = 'unknown',
  ClaudeCode = 'claudeCode',
  Codex = 'codex',
}

export enum ToolCallStatus {
  Running = 'running',
  Success = 'success',
  Failed = 'failed',
}

export interface ToolCall {
  id: string;
  toolName: string;
  status: ToolCallStatus;
  source: TelemetrySource;
  startTime: number;
  endTime?: number;
  duration?: number;
  inputTokens?: number;
  outputTokens?: number;
  cacheReadTokens?: number;
  cacheCreationTokens?: number;
  cost?: number;
  description?: string;
  argument?: string;
  error?: string;
}

export interface TelemetryStats {
  totalInputTokens: number;
  totalOutputTokens: number;
  totalCacheReadTokens: number;
  totalCacheCreationTokens: number;
  totalCost: number;
  sessionDuration: number;
}

export interface AppSettings {
  otlpPort: number;
  showTokenCount: boolean;
  showCost: boolean;
  showSourceClaudeCode: boolean;
  showSourceCodex: boolean;
  showSourceUnknown: boolean;
  autoStartServer: boolean;
}

export interface NotchState {
  isExpanded: boolean;
  isPeeking: boolean;
}
