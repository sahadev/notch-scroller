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
        </div>
      </div>

      {/* Recent tools section */}
      <div className="flex-1 overflow-hidden">
        <h3 className="text-xs font-medium text-gray-400 mb-2">Recent Tools</h3>
        <ToolCallList />
      </div>

      {/* Stats footer */}
    </div>
  );
}
