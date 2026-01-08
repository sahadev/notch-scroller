use tauri::WebviewWindow;

#[cfg(target_os = "macos")]
pub fn setup_macos_window(window: &WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
    use cocoa::appkit::{NSWindow, NSWindowCollectionBehavior};
    use cocoa::base::{id, nil, BOOL};
    use cocoa::foundation::NSRect;

    unsafe {
        let ns_window = window.ns_window().unwrap() as id;

        // Set window level to float above everything
        ns_window.setLevel_(cocoa::appkit::NSWindowLevel::MainMenu as i64 + 3);

        // Set collection behavior
        let behavior = NSWindowCollectionBehavior::NSWindowCollectionBehaviorCanJoinAllSpaces
            | NSWindowCollectionBehavior::NSWindowCollectionBehaviorStationary
            | NSWindowCollectionBehavior::NSWindowCollectionBehaviorIgnoresCycle
            | NSWindowCollectionBehavior::NSWindowCollectionBehaviorFullScreenAuxiliary;
        ns_window.setCollectionBehavior_(behavior);

        // Make background transparent
        ns_window.setOpaque_(cocoa::base::NO);
        ns_window.setHasShadow_(cocoa::base::NO);
        ns_window.setBackgroundColor_(cocoa::appkit::NSColor::clearColor(nil));

        // Remove title bar
        ns_window.setTitlebarAppearsTransparent_(cocoa::base::YES);

        // Detect notch and position window
        if let Some(notch_frame) = detect_notch_frame() {
            tracing::info!("Notch detected at: {:?}", notch_frame);

            let window_frame = NSRect::new(
                cocoa::foundation::NSPoint::new(notch_frame.x, notch_frame.y),
                cocoa::foundation::NSSize::new(300.0, 32.0),
            );

            NSWindow::setFrame_display_(ns_window, window_frame, cocoa::base::YES);
        } else {
            tracing::info!("No notch detected, positioning at top center");
            position_at_top_center(ns_window);
        }
    }

    Ok(())
}

#[cfg(target_os = "macos")]
fn detect_notch_frame() -> Option<NotchFrame> {
    use core_graphics::display::CGDisplay;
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

        // If width > 0, we have a notch
        if aux_top_left.size.width > 0.0 {
            let frame: cocoa::foundation::NSRect = msg_send![main_screen, frame];

            // Get auxiliary top right area
            let aux_top_right: cocoa::foundation::NSRect =
                msg_send![main_screen, auxiliaryTopRightArea];

            // Calculate notch position (centered between left and right auxiliary areas)
            let notch_x = aux_top_left.size.width;
            let notch_width = frame.size.width - aux_top_left.size.width - aux_top_right.size.width;
            let notch_height = aux_top_left.size.height.max(32.0);

            // Position at center of notch area
            let x = notch_x + (notch_width - 300.0) / 2.0;
            let y = frame.size.height - notch_height;

            return Some(NotchFrame {
                x,
                y,
                width: notch_width,
                height: notch_height,
            });
        }
    }

    None
}

#[cfg(target_os = "macos")]
fn position_at_top_center(ns_window: cocoa::base::id) {
    use cocoa::appkit::NSWindow;
    use objc::{msg_send, sel, sel_impl};

    unsafe {
        let screen: cocoa::base::id = msg_send![class!(NSScreen), mainScreen];
        let screen_frame: cocoa::foundation::NSRect = msg_send![screen, frame];

        let window_width = 300.0;
        let window_height = 32.0;

        let x = (screen_frame.size.width - window_width) / 2.0;
        let y = screen_frame.size.height - window_height;

        let window_frame = cocoa::foundation::NSRect::new(
            cocoa::foundation::NSPoint::new(x, y),
            cocoa::foundation::NSSize::new(window_width, window_height),
        );

        NSWindow::setFrame_display_(ns_window, window_frame, cocoa::base::YES);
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
