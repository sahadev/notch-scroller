use tauri::WebviewWindow;

#[cfg(target_os = "macos")]
pub fn setup_macos_window(window: &WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    use cocoa::appkit::{NSWindow, NSWindowCollectionBehavior};
    use cocoa::base::id;
    use cocoa::foundation::NSRect;
    use objc::{class, msg_send, sel, sel_impl};

    unsafe {
        let ns_window = window.ns_window().unwrap() as id;

        // Set window level to float above everything
        // NSWindowLevel::MainMenu = 24, so we use 27 to be above menu bar
        ns_window.setLevel_(27i64);

        // Set collection behavior
        let behavior = NSWindowCollectionBehavior::NSWindowCollectionBehaviorCanJoinAllSpaces
            | NSWindowCollectionBehavior::NSWindowCollectionBehaviorStationary
            | NSWindowCollectionBehavior::NSWindowCollectionBehaviorIgnoresCycle
            | NSWindowCollectionBehavior::NSWindowCollectionBehaviorFullScreenAuxiliary;
        ns_window.setCollectionBehavior_(behavior);

        // Make window transparent so frontend can control background
        ns_window.setOpaque_(cocoa::base::NO);
        ns_window.setHasShadow_(cocoa::base::NO);
        // Set background to transparent (clear)
        let clear_color: cocoa::base::id = msg_send![class!(NSColor), clearColor];
        ns_window.setBackgroundColor_(clear_color);

        // Remove title bar
        ns_window.setTitlebarAppearsTransparent_(cocoa::base::YES);

        // Note: We'll ensure window is on main screen by using main screen coordinates
        // Setting screen directly is not available in the cocoa crate API

        // Detect notch/camera area and position window
        if let Some(notch_frame) = detect_notch_frame() {
            tracing::info!("Camera/notch area detected, positioning window: {:?}", notch_frame);

            let window_frame = NSRect::new(
                cocoa::foundation::NSPoint::new(notch_frame.x, notch_frame.y),
                cocoa::foundation::NSSize::new(notch_frame.width, notch_frame.height),
            );

            tracing::info!(
                "Setting window frame: x={}, y={}, width={}, height={}",
                notch_frame.x,
                notch_frame.y,
                notch_frame.width,
                notch_frame.height
            );

            // Use setFrame_display_animate_ to ensure it's on the correct screen
            NSWindow::setFrame_display_animate_(ns_window, window_frame, cocoa::base::YES, cocoa::base::NO);
        } else {
            tracing::info!("No camera/notch area detected, positioning at top center");
            position_at_top_center(ns_window);
        }
    }

    Ok(())
}

#[cfg(target_os = "macos")]
fn detect_notch_frame() -> Option<NotchFrame> {
    use objc::runtime::{Class, Object};
    use objc::{msg_send, sel, sel_impl};

    unsafe {
        // Get main screen
        let ns_screen_class = Class::get("NSScreen").unwrap();
        let main_screen: *mut Object = msg_send![ns_screen_class, mainScreen];

        if main_screen.is_null() {
            return None;
        }

        // Try to get auxiliary top left area (available on macOS 12+)
        let aux_top_left: cocoa::foundation::NSRect =
            msg_send![main_screen, auxiliaryTopLeftArea];

        // If width > 0, we have a notch/camera area
        if aux_top_left.size.width > 0.0 {
            let frame: cocoa::foundation::NSRect = msg_send![main_screen, frame];

            // Get auxiliary top right area
            let aux_top_right: cocoa::foundation::NSRect =
                msg_send![main_screen, auxiliaryTopRightArea];

            // Calculate camera/notch area dimensions
            let camera_width = frame.size.width - aux_top_left.size.width - aux_top_right.size.width;
            let camera_height = aux_top_left.size.height.max(aux_top_right.size.height).max(32.0);

            tracing::info!(
                "Camera area detected - Left: {}px, Camera: {}px wide, Right: {}px, Height: {}px",
                aux_top_left.size.width,
                camera_width,
                aux_top_right.size.width,
                camera_height
            );

            // Position window IN the camera/notch area (not avoiding it)
            // Use larger size: 400x200
            let window_width = 400.0;
            let window_height = 200.0;

            // Center horizontally at the top (same as camera area position)
            // Use frame.origin to get screen position in global coordinate system
            let x = frame.origin.x + (frame.size.width - window_width) / 2.0;
            // Position at top of screen (same y as camera area)
            // macOS uses bottom-left origin, so y = origin.y + height - window_height
            let y = frame.origin.y + frame.size.height - window_height;

            tracing::info!(
                "Positioning window in camera area - Screen frame: origin=({}, {}), size={}x{}, Window: {}x{} at ({}, {}), Camera: {}x{}",
                frame.origin.x,
                frame.origin.y,
                frame.size.width,
                frame.size.height,
                window_width,
                window_height,
                x,
                y,
                camera_width,
                camera_height
            );

            return Some(NotchFrame {
                x,
                y,
                width: window_width,
                height: window_height,
            });
        }
    }

    None
}

#[cfg(target_os = "macos")]
fn position_at_top_center(ns_window: cocoa::base::id) {
    use cocoa::appkit::NSWindow;
    use objc::{class, msg_send, sel, sel_impl};

    unsafe {
        let screen: cocoa::base::id = msg_send![class!(NSScreen), mainScreen];
        let screen_frame: cocoa::foundation::NSRect = msg_send![screen, frame];

        let window_width = 400.0;
        let window_height = 200.0;

        // macOS uses bottom-left origin, so y = 0 is at the bottom
        // Use frame.origin to get screen position in global coordinate system
        let x = screen_frame.origin.x + (screen_frame.size.width - window_width) / 2.0;
        let y = screen_frame.origin.y + screen_frame.size.height - window_height;

        tracing::info!(
            "Positioning window at top center - Screen frame: origin=({}, {}), size={}x{}, Window: {}x{}, Position: ({}, {})",
            screen_frame.origin.x,
            screen_frame.origin.y,
            screen_frame.size.width,
            screen_frame.size.height,
            window_width,
            window_height,
            x,
            y
        );

        // Note: We'll ensure window is on main screen by using main screen coordinates

        let window_frame = cocoa::foundation::NSRect::new(
            cocoa::foundation::NSPoint::new(x, y),
            cocoa::foundation::NSSize::new(window_width, window_height),
        );

        // Use setFrame_display_animate_ to ensure it's on the correct screen
        NSWindow::setFrame_display_animate_(ns_window, window_frame, cocoa::base::YES, cocoa::base::NO);
    }
}

#[cfg(target_os = "macos")]
#[derive(Debug)]
struct NotchFrame {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[cfg(target_os = "windows")]
pub fn setup_windows_window(window: &WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::MonitorFromWindow;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
    use windows::Win32::UI::WindowsAndMessaging::*;

    unsafe {
        let hwnd = HWND(window.hwnd()?.0 as isize);

        // Set window to be always on top
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        )?;

        // Set extended window style for layered, transparent window
        let ex_style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style.0 as isize);

        // Position at top center of screen
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
        let mut monitor_info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };

        if GetMonitorInfoW(monitor, &mut monitor_info).as_bool() {
            let screen_width = monitor_info.rcMonitor.right - monitor_info.rcMonitor.left;
            let window_width = 300;
            let x = (screen_width - window_width) / 2;

            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                0,
                window_width,
                32,
                SWP_SHOWWINDOW,
            )?;
        }
    }

    Ok(())
}

// Stub for other platforms
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn setup_macos_window(_window: &WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn setup_windows_window(_window: &WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}
