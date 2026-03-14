import { useEffect, useRef, useState } from "react";

interface ScrollingTextProps {
  texts: string[];
  speed?: number; // characters per second (each character's display time)
  direction?: "up" | "down";
  className?: string;
}

export default function ScrollingText({
  texts,
  speed = 0.25, // seconds per character (default: 0.25s per character = 4 chars per second = 240 chars per minute, matching human reading speed)
  direction = "up",
  className = "",
}: ScrollingTextProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const contentRef = useRef<HTMLDivElement>(null);
  const itemRefs = useRef<(HTMLDivElement | null)[]>([]);
  const [animationDuration, setAnimationDuration] = useState(0);
  const [highlightedIndex, setHighlightedIndex] = useState<number | null>(null);

  // Calculate character counts
  const charCounts = texts.map((text) => text.length);
  const maxChars = Math.max(...charCounts, 1); // Maximum character count for normalization
  const minChars = Math.min(...charCounts, 1); // Minimum character count for normalization

  useEffect(() => {
    if (!contentRef.current || !containerRef.current) return;

    const contentHeight = contentRef.current.scrollHeight;
    // Calculate total display time based on character counts
    // Each character should take 'speed' seconds to display
    const totalChars = charCounts.reduce((sum, count) => sum + count, 0);
    const totalDisplayTime = totalChars * speed;
    
    // We duplicate the content, so we need to scroll half the total height
    const totalDistance = contentHeight / 2;
    // Calculate duration: distance / (distance / time) = time
    const duration = totalDisplayTime;
    setAnimationDuration(duration);
  }, [texts, speed, charCounts]);

  // Track which item is currently at the center position
  useEffect(() => {
    if (!containerRef.current || itemRefs.current.length === 0) return;

    const checkHighlightedItem = () => {
      if (!containerRef.current) return;

      const containerRect = containerRef.current.getBoundingClientRect();
      const containerTop = containerRect.top;
      const containerBottom = containerRect.bottom;
      const containerCenter = containerTop + containerRect.height / 2;

      // Find the item closest to the center
      let closestIndex: number | null = null;
      let minDistance = Infinity;

      itemRefs.current.forEach((item, index) => {
        if (!item) return;
        const itemRect = item.getBoundingClientRect();
        const itemCenter = itemRect.top + itemRect.height / 2;

        // Check if item is visible in container
        if (
          itemRect.bottom >= containerTop &&
          itemRect.top <= containerBottom
        ) {
          const distance = Math.abs(itemCenter - containerCenter);
          if (distance < minDistance) {
            minDistance = distance;
            closestIndex = index;
          }
        }
      });

      setHighlightedIndex(closestIndex);
    };

    // Check periodically
    const interval = setInterval(checkHighlightedItem, 50);
    checkHighlightedItem();

    return () => clearInterval(interval);
  }, [texts, animationDuration]);

  // Duplicate content for seamless loop
  const duplicatedTexts = [...texts, ...texts];

  return (
    <div
      ref={containerRef}
      className={`overflow-hidden ${className}`}
      style={{
        height: "100%",
        width: "100%",
        position: "relative",
      }}
    >
      <div
        ref={contentRef}
        className="scrolling-text-content"
        style={{
          animation: `scroll-${direction} ${animationDuration}s linear infinite`,
        }}
      >
        {duplicatedTexts.map((text, index) => {
          const isHighlighted = highlightedIndex === index;
          // Calculate vertical space based on character count
          // Each character should occupy proportional space
          const originalIndex = index % texts.length;
          const charCount = charCounts[originalIndex];
          
          // Base height per character (in pixels)
          // This ensures each character gets equal display time
          // Adjusted for comfortable reading: ~30px per character gives good spacing
          const pixelsPerChar = 30; // Height per character for comfortable reading
          const basePadding = 12; // Base padding for visual spacing
          const charBasedHeight = charCount * pixelsPerChar;
          const verticalPadding = basePadding;
          
          return (
            <div
              key={index}
              ref={(el) => {
                itemRefs.current[index] = el;
              }}
              className="px-4 transition-all duration-300 flex items-center"
              style={{
                lineHeight: "1.5",
                fontSize: isHighlighted ? "18px" : "14px",
                fontWeight: isHighlighted ? "600" : "400",
                color: isHighlighted ? "#ffffff" : "rgba(255, 255, 255, 0.4)",
                paddingTop: `${verticalPadding}px`,
                paddingBottom: `${verticalPadding}px`,
                minHeight: `${charBasedHeight}px`, // Height proportional to character count
              }}
            >
              {text}
            </div>
          );
        })}
      </div>

      <style>{`
        @keyframes scroll-up {
          0% {
            transform: translateY(0);
          }
          100% {
            transform: translateY(-50%);
          }
        }
        
        @keyframes scroll-down {
          0% {
            transform: translateY(-50%);
          }
          100% {
            transform: translateY(0);
          }
        }
        
        .scrolling-text-content {
          will-change: transform;
        }
      `}</style>
    </div>
  );
}
