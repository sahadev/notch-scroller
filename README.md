# NotchScroller

<p align="center">
  <strong>Dynamic text scroller for MacBook notch area and Windows top bar</strong>
</p>

---

## What is NotchScroller?

NotchScroller is a lightweight desktop application built with **Tauri** that displays scrolling text in the MacBook notch area (or top-center on Windows). Perfect for displaying important information, notifications, status updates, or any custom messages right where you can always see them.

## Features

### 📜 **Smooth Text Scrolling**
- Marquee-style text animation in the notch area
- Configurable scroll speed and direction
- Auto-expand on hover to show more content
- Click to toggle expanded/collapsed views

### 🎨 **Customizable Display**
- Custom text colors and styles
- Source-aware color coding support
- Smooth animations with Framer Motion
- Transparent overlay design

### 💻 **Cross-Platform Support**
- **macOS**: Intelligently positions in the notch area (MacBook Pro 14"/16" 2021+) or top-center
- **Windows**: Displays at top-center of screen
- Automatic notch detection on supported devices

### ⚡ **Lightweight & Native**
- Built with Tauri + Rust for minimal resource usage (~3-5MB)
- Fast, efficient, and battery-friendly
- Always-on-top overlay window
- No performance impact on your system

### ⚙️ **Flexible Input**
- HTTP API for updating text content
- OTLP endpoint support for telemetry data
- Real-time content updates
- Configurable server port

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
git clone https://github.com/yourusername/notch-scroller.git
cd notch-scroller

# Install frontend dependencies
npm install

# Run in development mode
npm run tauri:dev

# Build for production
npm run tauri:build
```

## Usage

### Basic Usage

1. **Launch** - NotchScroller appears at the top of your screen
2. **Hover** - Expand to see full content
3. **Click** - Toggle expanded/collapsed view
4. **Watch** - See your text scroll smoothly in the notch area

### Updating Display Content

**Option 1: Using the HTTP API**

```bash
# Update displayed text via POST request
curl -X POST http://localhost:4318/api/text \
  -H "Content-Type: application/json" \
  -d '{"text": "Your scrolling message here"}'
```

**Option 2: Using OTLP endpoint**

Configure your application to send OTLP logs:

```bash
export OTEL_EXPORTER_OTLP_ENDPOINT="http://localhost:4318"
```

The scroller will automatically display relevant information from the logs.

### Use Cases

- **Status Updates**: Display build status, deployment progress, or CI/CD updates
- **Notifications**: Show important alerts or reminders
- **System Monitoring**: Display CPU, memory, or network usage
- **Custom Messages**: Show any text you want in a persistent, visible location
- **Productivity**: Display current task, timer, or focus session info

## Project Structure

```
agent-topbar/
├── src/                          # React frontend
│   ├── components/               # UI components
│   │   ├── NotchWindow.tsx       # Main window container
│   │   ├── ClosedHeader.tsx      # Collapsed state with scrolling text
│   │   ├── ExpandedContent.tsx   # Expanded state content
│   │   ├── ToolCallList.tsx      # Content list display
│   │   └── StatsDisplay.tsx      # Status information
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
│   │   ├── otlp_server.rs        # HTTP server (Axum)
│   │   ├── window_manager.rs     # Window positioning (notch detection)
│   │   └── telemetry.rs          # Data structures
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

NotchScroller uses native macOS APIs to detect the notch:

```rust
// Check for NSScreen.auxiliaryTopLeftArea
// If available -> position in notch center
// Otherwise -> position at top center
```

### HTTP Server

The app runs an embedded HTTP server (Axum) listening on port 4318:

```
POST /v1/logs     -> Parse OTLP log events
POST /v1/metrics  -> Parse OTLP metric events
POST /api/text    -> Update displayed text directly
```

Events are decoded from JSON format and processed to extract displayable content.

### Data Flow

```
External Source (API/OTLP)
    ↓ HTTP
Rust Backend (Axum Server)
    ↓ Parse & Process
Tauri Event System
    ↓ IPC
React Frontend (Zustand Store)
    ↓ Render
Scrolling Text Display
```

## Configuration

The app auto-starts the HTTP server on launch. Configuration options:

- **Server Port**: Default 4318 (configurable)
- **Display Options**: Toggle text styles, colors, scroll speed
- **Content Sources**: Configure what data to display
- **Scroll Settings**: Adjust animation speed and direction

## Requirements

### macOS
- macOS 10.15 (Catalina) or later
- Works on all Macs (optimized for notch on MacBook Pro 14"/16" 2021+)

### Windows
- Windows 10 or later

## Privacy

NotchScroller runs **100% locally**. No data is sent to external servers. It only receives content via local HTTP API or OTLP endpoint.

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## License

MIT License - see LICENSE file for details

---

<p align="center">
  Built with ❤️ using Tauri, React, and Rust
</p>
