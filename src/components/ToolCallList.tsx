import { useTelemetryStore } from '@/stores/telemetryStore';
import { formatDuration, cn } from '@/lib/utils';
import { CheckCircle2, XCircle, Loader2 } from 'lucide-react';
import type { ToolCallStatus } from '@/types/telemetry';

export default function ToolCallList() {
  const { toolCalls, settings } = useTelemetryStore();

  // Filter by source settings
  const filteredCalls = toolCalls.filter((call) => {
    switch (call.source) {
      case 'claudeCode':
        return settings.showSourceClaudeCode;
      case 'codex':
        return settings.showSourceCodex;
      case 'unknown':
        return settings.showSourceUnknown;
      default:
        return true;
    }
  });

  if (filteredCalls.length === 0) {
    return (
      <div className="text-center text-gray-500 text-xs py-4">
        No tool calls yet
      </div>
    );
  }

  return (
    <div className="space-y-2 overflow-y-auto max-h-40">
      {filteredCalls.map((call) => (
        <ToolCallItem key={call.id} call={call} />
      ))}
    </div>
  );
}

function ToolCallItem({ call }: { call: any }) {
  const statusIcon = {
    running: <Loader2 className="w-3 h-3 animate-spin text-blue-400" />,
    success: <CheckCircle2 className="w-3 h-3 text-green-400" />,
    failed: <XCircle className="w-3 h-3 text-red-400" />,
  }[call.status as ToolCallStatus];

  const sourceColor = {
    claudeCode: 'border-claude',
    codex: 'border-codex',
    unknown: 'border-blue-300',
  }[call.source] || 'border-gray-500';

  return (
    <div
      className={cn(
        'flex items-center gap-2 p-2 rounded-lg',
        'bg-white/5 border-l-2',
        sourceColor,
        'hover:bg-white/10 transition-colors'
      )}
    >
      <div className="flex-shrink-0">{statusIcon}</div>
      <div className="flex-1 min-w-0">
        <div className="text-xs font-medium text-white truncate">
          {call.toolName}
        </div>
        {call.description && (
          <div className="text-xs text-gray-400 truncate">
            {call.description}
          </div>
        )}
      </div>
      <div className="flex-shrink-0 text-xs text-gray-400">
        {call.duration !== undefined && formatDuration(call.duration)}
      </div>
    </div>
  );
}
