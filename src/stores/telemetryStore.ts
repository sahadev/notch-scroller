import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { ToolCall, TelemetryStats, AppSettings, TelemetrySource } from '@/types/telemetry';

interface TelemetryStore {
  // State
  toolCalls: ToolCall[];
  stats: TelemetryStats;
  isServerRunning: boolean;
  isAgentActive: boolean;
  settings: AppSettings;
  error: string | null;

  // Actions
  startServer: () => Promise<void>;
  stopServer: () => Promise<void>;
  updateSettings: (settings: Partial<AppSettings>) => void;
  clearHistory: () => void;
}

const defaultSettings: AppSettings = {
  otlpPort: 4318,
  showTokenCount: true,
  showCost: true,
  showSourceClaudeCode: true,
  showSourceCodex: true,
  showSourceUnknown: false,
  autoStartServer: true,
};

const defaultStats: TelemetryStats = {
  totalInputTokens: 0,
  totalOutputTokens: 0,
  totalCacheReadTokens: 0,
  totalCacheCreationTokens: 0,
  totalCost: 0,
  sessionDuration: 0,
};

export const useTelemetryStore = create<TelemetryStore>((set, get) => ({
  toolCalls: [],
  stats: defaultStats,
  isServerRunning: false,
  isAgentActive: false,
  settings: defaultSettings,
  error: null,

  startServer: async () => {
    try {
      const { settings } = get();
      await invoke('start_telemetry_server', { port: settings.otlpPort });
      set({ isServerRunning: true, error: null });

      // Set up event listeners
      await setupEventListeners();
    } catch (error) {
      const errorMsg = error instanceof Error ? error.message : String(error);
      set({ error: errorMsg, isServerRunning: false });
      console.error('Failed to start telemetry server:', error);
    }
  },

  stopServer: async () => {
    try {
      await invoke('stop_telemetry_server');
      set({ isServerRunning: false, error: null });
    } catch (error) {
      const errorMsg = error instanceof Error ? error.message : String(error);
      set({ error: errorMsg });
      console.error('Failed to stop telemetry server:', error);
    }
  },

  updateSettings: (newSettings) => {
    set((state) => ({
      settings: { ...state.settings, ...newSettings },
    }));
  },

  clearHistory: () => {
    set({ toolCalls: [], stats: defaultStats });
  },
}));

// Event listener setup
async function setupEventListeners() {
  // Listen for tool call events from Rust backend
  await listen<ToolCall>('tool-call-started', (event) => {
    useTelemetryStore.setState((state) => ({
      toolCalls: [event.payload, ...state.toolCalls].slice(0, 10),
      isAgentActive: true,
    }));
  });

  await listen<ToolCall>('tool-call-completed', (event) => {
    useTelemetryStore.setState((state) => {
      const updatedCalls = state.toolCalls.map((call) =>
        call.id === event.payload.id ? event.payload : call
      );
      return { toolCalls: updatedCalls };
    });
  });

  await listen<TelemetryStats>('telemetry-stats-updated', (event) => {
    useTelemetryStore.setState({ stats: event.payload });
  });

  await listen<{ source: TelemetrySource }>('agent-activity', (event) => {
    useTelemetryStore.setState({ isAgentActive: true });

    // Auto-clear active state after 30 seconds of inactivity
    setTimeout(() => {
      useTelemetryStore.setState({ isAgentActive: false });
    }, 30000);
  });

  await listen<string>('telemetry-error', (event) => {
    useTelemetryStore.setState({ error: event.payload });
  });
}
