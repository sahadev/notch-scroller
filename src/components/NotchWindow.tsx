import { useState, useEffect } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { useTelemetryStore } from "@/stores/telemetryStore";
import { cn } from "@/lib/utils";
import ClosedHeader from "./ClosedHeader";
import ExpandedContent from "./ExpandedContent";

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
    if (completedCall && completedCall.status === "success" && !isAgentActive) {
      setIsPeeking(true);
      const timer = setTimeout(() => setIsPeeking(false), 3000);
      return () => clearTimeout(timer);
    }
  }, [toolCalls, isAgentActive]);

  const currentHeight = isExpanded ? 300 : isPeeking ? 80 : 32;
  const currentWidth = isExpanded ? 400 : 300;

  // Determine glow effect based on source
  const glowClass = (() => {
    if (!isAgentActive) return "";
    const latestCall = toolCalls[0];
    if (!latestCall) return "";

    switch (latestCall.source) {
      case "claudeCode":
        return "glow-claude";
      case "codex":
        return "glow-codex";
      default:
        return "";
    }
  })();

  return (
    <div
      className="notch-container rounded-b-3xl overflow-hidden"
      style={{
        height: "200px",
        width: "400px",
        backgroundColor: "#000000",
        background: "#000000",
        color: "#ffffff",
      }}
    >
      <div
        className="notch-content h-full flex flex-col"
        style={{
          backgroundColor: "#000000",
          background: "#000000",
          width: "100%",
          height: "100%",
        }}
      >
        <div
          className="flex-1 overflow-hidden"
          style={{
            backgroundColor: "#000000",
            background: "#000000",
            width: "100%",
            height: "100%",
          }}
        >
          <ExpandedContent />
        </div>
      </div>
    </div>
  );
}
