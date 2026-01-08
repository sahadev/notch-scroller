import { useTelemetryStore } from '@/stores/telemetryStore';
import { Settings, Square, X } from 'lucide-react';
import ToolCallList from './ToolCallList';
import StatsDisplay from './StatsDisplay';

export default function ExpandedContent() {
  const { stopServer, clearHistory } = useTelemetryStore();

  const handleStop = async () => {
    await stopServer();
  };

  const handleClose = () => {
    // This will be handled by parent component's click handler
  };

  return (
    <div className="flex flex-col h-full p-4 gap-3">
      {/* Header with controls */}
      <div className="flex items-center justify-between">
        <h2 className="text-sm font-semibold text-white">AgentTopbar</h2>
        <div className="flex items-center gap-2">
          <button
            onClick={handleStop}
            className="p-1 hover:bg-white/10 rounded transition-colors"
            title="Stop server"
          >
            <Square className="w-4 h-4 text-red-400" />
          </button>
          <button
            onClick={clearHistory}
            className="p-1 hover:bg-white/10 rounded transition-colors"
            title="Clear history"
          >
            <X className="w-4 h-4 text-gray-400" />
          </button>
          <button
            className="p-1 hover:bg-white/10 rounded transition-colors"
            title="Settings"
          >
            <Settings className="w-4 h-4 text-gray-400" />
          </button>
        </div>
      </div>

      {/* Recent tools section */}
      <div className="flex-1 overflow-hidden">
        <h3 className="text-xs font-medium text-gray-400 mb-2">Recent Tools</h3>
        <ToolCallList />
      </div>

      {/* Stats footer */}
      <StatsDisplay />
    </div>
  );
}
