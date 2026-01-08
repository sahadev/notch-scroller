# AgentTopbar

<p align="center">
  <strong>Cross-platform AI coding assistant telemetry display for macOS and Windows</strong>
</p>

---

## What is AgentTopbar?

AgentTopbar is a modern desktop application built with **Tauri** that displays real-time telemetry from AI coding assistants like **Claude Code** and **OpenAI Codex**. It shows tool calls, token usage, and activity status in a sleek overlay window positioned at the top of your screen (in the notch area on MacBooks with notch, or top-center on other devices).

## Features

### 🎯 **Real-Time Tool Tracking**
- See every tool call as it happens (file reads, edits, shell commands, etc.)
- Visual indicators for active operations
- Tool execution duration tracking

### 📊 **Token & Cost Monitoring**
- Track input/output token usage in real-time
- Monitor cache hits (cache read tokens)
- Estimated cost tracking

### 🎨 **Source-Aware Design**
- **Orange** indicator for Claude Code
- **Blue** indicator for Codex
- Visual distinction at a glance

### 💻 **Cross-Platform Support**
- **macOS**: Displays in the notch area (MacBook Pro 14"/16" 2021+) or top-center
- **Windows**: Displays at top-center of screen

### ⚡ **Lightweight & Native**
- Built with Tauri + Rust for minimal resource usage (~3-5MB)
- Fast, efficient, and battery-friendly
- Transparent overlay with smooth animations

### ⚙️ **Configurable**
- Show/hide token counts
- Show/hide cost estimates
- Filter by source (Claude Code/Codex)
- Customizable OTLP port

## Tech Stack

- **Frontend**: React + TypeScript + Tailwind CSS
- **UI Components**: Custom components with Framer Motion animations
- **State Management**: Zustand
- **Backend**: Rust + Tauri
- **HTTP Server**: Axum (for OTLP endpoint)
- **Window Management**: Platform-specific native APIs

## Installation

### Prerequisites

- Node.js 18+ and npm
- Rust 1.70+ (install from [rustup.rs](https://rustup.rs))

### Building from Source

```bash
# Clone the repository
git clone <your-repo-url>
cd agent-topbar

# Install frontend dependencies
npm install

# Run in development mode
npm run tauri:dev

# Build for production
npm run tauri:build
```

## Usage

### Setup with Claude Code

Configure Claude Code to send telemetry to AgentTopbar:

```bash
export OTEL_EXPORTER_OTLP_ENDPOINT="http://localhost:4318"
```

### Setup with Codex

Add to your `~/.codex/config.toml`:

```toml
[analytics]
enabled = true

[otel]
trace_exporter = "none"

[otel.exporter.otlp-http]
endpoint = "http://localhost:4318/v1/logs"
protocol = "json"
```

### Using the Application

1. **Launch** - AgentTopbar appears at the top of your screen
2. **Hover** - Expand to see recent tool calls with details
3. **Click** - Toggle expanded/collapsed view
4. **Activity** - Watch real-time tool execution with visual feedback

## Project Structure

```
agent-topbar/
├── src/                          # React frontend
│   ├── components/               # UI components
│   │   ├── NotchWindow.tsx       # Main window container
│   │   ├── ClosedHeader.tsx      # Collapsed state header
│   │   ├── ExpandedContent.tsx   # Expanded state content
│   │   ├── ToolCallList.tsx      # Tool call list display
│   │   └── StatsDisplay.tsx      # Token/cost statistics
│   ├── stores/
│   │   └── telemetryStore.ts     # Zustand state management
│   ├── types/
│   │   └── telemetry.ts          # TypeScript type definitions
│   └── lib/
│       └── utils.ts              # Utility functions
│
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs               # Tauri application entry
│   │   ├── otlp_server.rs        # OTLP HTTP server (Axum)
│   │   ├── window_manager.rs     # Window positioning (notch detection)
│   │   └── telemetry.rs          # Telemetry data structures
│   ├── Cargo.toml                # Rust dependencies
│   └── tauri.conf.json           # Tauri configuration
│
├── index.html                    # HTML entry point
├── vite.config.ts                # Vite configuration
├── tailwind.config.js            # Tailwind CSS configuration
└── package.json                  # NPM dependencies
```

## Development

### Running in Dev Mode

```bash
npm run tauri:dev
```

This will:
1. Start the Vite dev server (frontend)
2. Launch the Tauri app with hot reload
3. Enable DevTools for debugging

### Building for Production

```bash
npm run tauri:build
```

Builds are output to `src-tauri/target/release/bundle/`

### Key Commands

- `npm run dev` - Start Vite dev server only
- `npm run build` - Build frontend only
- `npm run tauri:dev` - Run full Tauri app in dev mode
- `npm run tauri:build` - Build production app

## Architecture

### macOS Notch Detection

AgentTopbar uses native macOS APIs to detect the notch:

```rust
// Check for NSScreen.auxiliaryTopLeftArea
// If available -> position in notch center
// Otherwise -> position at top center
```

### OTLP Server

The app runs an embedded HTTP server (Axum) listening on port 4318:

```
POST /v1/logs    -> Parse OTLP log events
POST /v1/metrics -> Parse OTLP metric events
```

Events are decoded from JSON format and processed to extract:
- Tool names and execution status
- Token counts (input/output/cache)
- Timestamps and durations
- Source identification (Claude Code vs Codex)

### Event Flow

```
AI Assistant (Claude/Codex)
    ↓ OTLP HTTP
Rust Backend (Axum Server)
    ↓ Parse & Process
Tauri Event System
    ↓ IPC
React Frontend (Zustand Store)
    ↓ Render
UI Components
```

## Configuration

The app auto-starts the OTLP server on launch. Configuration options are available in the expanded view:

- **OTLP Port**: Default 4318 (configurable)
- **Display Options**: Toggle token counts, costs, sources
- **Source Filters**: Show/hide events from specific sources

## Requirements

### macOS
- macOS 10.15 (Catalina) or later
- Works on all Macs (optimized for notch on MacBook Pro 14"/16" 2021+)

### Windows
- Windows 10 or later

## Privacy

AgentTopbar runs **100% locally**. No data is sent to external servers. It only receives telemetry from your local AI coding assistants via OTLP.

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## License

MIT License - see LICENSE file for details

---

<p align="center">
  Built with ❤️ using Tauri, React, and Rust
</p>
