import { useTelemetryStore } from '@/stores/telemetryStore';
import { formatTokens, formatCost, formatDuration } from '@/lib/utils';
import { Clock, Coins } from 'lucide-react';

export default function StatsDisplay() {
  const { stats, settings } = useTelemetryStore();

  return (
    <div className="border-t border-white/10 pt-3 mt-auto">
      <div className="flex items-center justify-between text-xs">
        {/* Session duration */}
        <div className="flex items-center gap-1 text-gray-400">
          <Clock className="w-3 h-3" />
          <span>{formatDuration(stats.sessionDuration)}</span>
        </div>

        {/* Token counts */}
        {settings.showTokenCount && (
          <div className="flex items-center gap-3">
            <div className="flex items-center gap-1">
              <span className="text-gray-400">⬆</span>
              <span className="text-white">
                {formatTokens(stats.totalInputTokens)}
              </span>
            </div>
            <div className="flex items-center gap-1">
              <span className="text-gray-400">⬇</span>
              <span className="text-white">
                {formatTokens(stats.totalOutputTokens)}
              </span>
            </div>
            {stats.totalCacheReadTokens > 0 && (
              <div className="flex items-center gap-1">
                <span className="text-green-400">💾</span>
                <span className="text-green-400">
                  {formatTokens(stats.totalCacheReadTokens)}
                </span>
              </div>
            )}
          </div>
        )}

        {/* Cost */}
        {settings.showCost && stats.totalCost > 0 && (
          <div className="flex items-center gap-1 text-yellow-400">
            <Coins className="w-3 h-3" />
            <span>{formatCost(stats.totalCost)}</span>
          </div>
        )}
      </div>
    </div>
  );
}
