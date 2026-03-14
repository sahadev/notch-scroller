import ScrollingText from "./ScrollingText";

export default function ExpandedContent() {
  // Example texts - you can replace this with dynamic content
  const texts = [
    "欢迎使用 AgentTopbar",
    "这是一个滚动文本展示组件",
    "支持上下滚动动画",
    "可以循环播放多条文案",
    "文本会自动滚动显示",
  ];

  return (
    <div className="h-full w-full">
      <ScrollingText texts={texts} speed={0.25} direction="up" />
    </div>
  );
}
