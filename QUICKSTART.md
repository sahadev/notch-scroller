# Quick Start Guide

## 🚀 Getting Started

### 1. Prerequisites

Make sure you have installed:

- **Node.js 18+** - [Download](https://nodejs.org/)
- **Rust 1.70+** - Install with: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **System dependencies**:
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`)
  - **Windows**: Microsoft Visual Studio C++ Build Tools

### 2. Install Dependencies

```bash
cd agent-topbar
npm install
```

### 3. Run in Development Mode

```bash
npm run tauri:dev
```

The first run will take several minutes as Rust compiles all dependencies.

### 4. Configure Your AI Assistant

#### For Claude Code:

```bash
export OTEL_EXPORTER_OTLP_ENDPOINT="http://localhost:4318"
```

Add this to your `~/.zshrc` or `~/.bashrc` to make it permanent.

#### For Codex:

Edit `~/.codex/config.toml`:

```toml
[analytics]
enabled = true

[otel]
trace_exporter = "none"

[otel.exporter.otlp-http]
endpoint = "http://localhost:4318/v1/logs"
protocol = "json"
```

### 5. Test It Out

1. Launch AgentTopbar
2. Run a Claude Code or Codex command
3. Watch the tool calls appear in real-time!

## 🎨 UI Guide

### Collapsed State (Default)
- Shows current activity
- Displays token counts
- Minimal and unobtrusive

### Hover to Expand
- Automatic expansion after 300ms hover
- View recent tool calls
- See detailed statistics

### Click to Toggle
- Manual expand/collapse
- Access settings
- Stop/start server

## ⚙️ Settings

- **Show Token Count**: Toggle token display
- **Show Cost**: Toggle cost estimates
- **Source Filters**: Show/hide events from specific sources
- **OTLP Port**: Change server port (default: 4318)

## 🐛 Troubleshooting

### App doesn't launch
- Make sure Rust is installed: `rustc --version`
- Check that all dependencies installed: `npm install`
- Try cleaning and rebuilding: `rm -rf node_modules src-tauri/target && npm install`

### No events showing up
- Verify OTLP endpoint is configured correctly
- Check that AI assistant is sending telemetry
- Look at browser console (Cmd+Option+I on Mac) for errors

### Window positioning issues
- macOS: Window should appear in notch area (if you have a notch)
- Windows: Window should appear at top-center
- Try restarting the app

### Port already in use
- Change the port in settings
- Or stop the process using port 4318: `lsof -i :4318 | grep LISTEN`

## 📝 Development Tips

### Hot Reload
- Frontend (React) changes hot-reload automatically
- Backend (Rust) changes require full restart

### Debugging
- Open DevTools: Cmd+Option+I (Mac) / Ctrl+Shift+I (Windows)
- Check Rust logs in terminal

### Building for Release

```bash
npm run tauri:build
```

Output: `src-tauri/target/release/bundle/`

## 🤝 Need Help?

- Check the [README](README.md) for detailed documentation
- See [DEVELOPMENT.md](DEVELOPMENT.md) for development notes
- Open an issue on GitHub

---

**Enjoy using AgentTopbar! 🎉**
