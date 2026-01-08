import { useTelemetryStore } from '@/stores/telemetryStore';
import { formatTokens } from '@/lib/utils';
import { Activity } from 'lucide-react';

export default function ClosedHeader() {
  const { toolCalls, stats, isAgentActive, settings } = useTelemetryStore();
  const currentCall = toolCalls[0];

  // Get source indicator color
  const getSourceColor = () => {
    if (!currentCall) return 'text-gray-400';
    switch (currentCall.source) {
      case 'claudeCode':
        return 'text-claude';
      case 'codex':
        return 'text-codex';
      default:
        return 'text-blue-300';
    }
  };

  return (
    <div className="h-8 px-4 flex items-center justify-between text-xs text-white/90">
      {/* Left: Current activity */}
      <div className="flex items-center gap-2">
        {isAgentActive && (
          <Activity className={`w-3 h-3 ${getSourceColor()} animate-pulse`} />
        )}
        <span className="font-medium">
          {currentCall ? currentCall.toolName : 'AgentTopbar'}
        </span>
      </div>

      {/* Right: Stats */}
      <div className="flex items-center gap-3">
        {settings.showTokenCount && (
          <div className="flex items-center gap-1">
            <span className="text-gray-400">⬆</span>
            <span>{formatTokens(stats.totalInputTokens)}</span>
            <span className="text-gray-400 ml-1">⬇</span>
            <span>{formatTokens(stats.totalOutputTokens)}</span>
          </div>
        )}
        {currentCall?.duration && (
          <span className="text-gray-400">
            {currentCall.duration}ms
          </span>
        )}
      </div>
    </div>
  );
}
