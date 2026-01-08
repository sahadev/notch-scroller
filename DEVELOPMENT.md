# Development Notes

## Setup Checklist

- [x] Project structure created
- [x] Frontend components implemented
- [x] Rust backend implemented
- [x] OTLP server configured
- [x] Window manager for notch detection
- [ ] Icons generated
- [ ] Dependencies installed
- [ ] First successful build

## Next Steps

1. **Install Dependencies**
   ```bash
   npm install
   ```

2. **Test Development Mode**
   ```bash
   npm run tauri:dev
   ```

3. **Configure AI Assistant**
   - Set OTEL_EXPORTER_OTLP_ENDPOINT for Claude Code
   - Or configure Codex config.toml

4. **Verify Functionality**
   - [ ] App launches successfully
   - [ ] Window positions correctly (notch on Mac, top-center otherwise)
   - [ ] OTLP server starts on port 4318
   - [ ] Events are received and displayed
   - [ ] UI animations work smoothly

## Known Issues / TODOs

- [ ] Need to generate proper app icons
- [ ] May need to adjust window transparency on different macOS versions
- [ ] Windows positioning may need fine-tuning
- [ ] Add protobuf support for OTLP (currently JSON only)
- [ ] Add settings persistence (local storage or config file)
- [ ] Add system tray icon and menu
- [ ] Add auto-update functionality

## Platform-Specific Notes

### macOS
- Notch detection uses `NSScreen.auxiliaryTopLeftArea` API (macOS 12+)
- Window uses highest z-level (MainMenu + 3)
- Collection behaviors prevent Cmd+Tab interference

### Windows
- Uses HWND_TOPMOST for always-on-top
- WS_EX_LAYERED for transparency
- Positioned at screen top-center

## Performance Considerations

- Maximum 10 tool calls kept in memory
- Events auto-expire after 30 seconds
- UI uses Framer Motion for smooth animations
- Rust backend runs async with Tokio runtime
