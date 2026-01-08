import { useState, useEffect } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { useTelemetryStore } from '@/stores/telemetryStore';
import { cn } from '@/lib/utils';
import ClosedHeader from './ClosedHeader';
import ExpandedContent from './ExpandedContent';

export default function NotchWindow() {
  const [isExpanded, setIsExpanded] = useState(false);
  const [isPeeking, setIsPeeking] = useState(false);
  const { isAgentActive, toolCalls } = useTelemetryStore();

  // Auto-expand on hover with delay
  const handleMouseEnter = () => {
    const timer = setTimeout(() => setIsExpanded(true), 300);
    return () => clearTimeout(timer);
  };

  const handleMouseLeave = () => {
    const timer = setTimeout(() => setIsExpanded(false), 150);
    return () => clearTimeout(timer);
  };

  // Show completion notification (peeking)
  useEffect(() => {
    const completedCall = toolCalls[0];
    if (completedCall && completedCall.status === 'success' && !isAgentActive) {
      setIsPeeking(true);
      const timer = setTimeout(() => setIsPeeking(false), 3000);
      return () => clearTimeout(timer);
    }
  }, [toolCalls, isAgentActive]);

  const currentHeight = isExpanded ? 300 : isPeeking ? 80 : 32;
  const currentWidth = isExpanded ? 400 : 300;

  // Determine glow effect based on source
  const glowClass = (() => {
    if (!isAgentActive) return '';
    const latestCall = toolCalls[0];
    if (!latestCall) return '';

    switch (latestCall.source) {
      case 'claudeCode':
        return 'glow-claude';
      case 'codex':
        return 'glow-codex';
      default:
        return '';
    }
  })();

  return (
    <motion.div
      className={cn(
        'notch-container',
        'bg-black/90 backdrop-blur-md',
        'rounded-b-3xl overflow-hidden',
        glowClass
      )}
      initial={{ height: 32, width: 300 }}
      animate={{
        height: currentHeight,
        width: currentWidth,
      }}
      transition={{
        type: 'spring',
        stiffness: 300,
        damping: 30,
        mass: 0.8
      }}
      onMouseEnter={handleMouseEnter}
      onMouseLeave={handleMouseLeave}
      onClick={() => setIsExpanded(!isExpanded)}
    >
      <div className="notch-content h-full flex flex-col">
        {/* Always visible closed header */}
        <ClosedHeader />

        {/* Expanded or peeking content */}
        <AnimatePresence mode="wait">
          {(isExpanded || isPeeking) && (
            <motion.div
              initial={{ opacity: 0, y: -10 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -10 }}
              transition={{ duration: 0.2 }}
              className="flex-1 overflow-hidden"
            >
              {isPeeking && !isExpanded ? (
                <div className="p-4 text-center">
                  <div className="text-green-400 font-medium">
                    ✓ Task Complete
                  </div>
                  {toolCalls[0] && (
                    <div className="text-sm text-gray-400 mt-1">
                      {toolCalls[0].toolName}: {toolCalls[0].duration}ms
                    </div>
                  )}
                </div>
              ) : (
                <ExpandedContent />
              )}
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </motion.div>
  );
}
