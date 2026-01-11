// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// 注释掉所有模块，只保留基本启动
// mod otlp_server;
// mod telemetry;
mod window_manager;

use tauri::Manager;

// use std::sync::Arc;
// use tauri::{AppHandle, Manager, State};
// use tokio::sync::Mutex;

// use otlp_server::OtlpServer;
// use telemetry::TelemetryStats;

// Shared application state
// struct AppState {
//     otlp_server: Arc<Mutex<Option<OtlpServer>>>,
//     stats: Arc<Mutex<TelemetryStats>>,
// }

// #[tauri::command]
// async fn start_telemetry_server(
//     port: u16,
//     app_handle: AppHandle,
//     state: State<'_, AppState>,
// ) -> Result<(), String> {
//     let mut server_lock = state.otlp_server.lock().await;

//     if server_lock.is_some() {
//         return Err("Server is already running".to_string());
//     }

//     let mut server = OtlpServer::new(port, app_handle.clone());
//     server.start().await.map_err(|e| e.to_string())?;

//     *server_lock = Some(server);

//     Ok(())
// }

// #[tauri::command]
// async fn stop_telemetry_server(state: State<'_, AppState>) -> Result<(), String> {
//     let mut server_lock = state.otlp_server.lock().await;

//     if let Some(server) = server_lock.take() {
//         server.stop().await.map_err(|e| e.to_string())?;
//     }

//     Ok(())
// }

// #[tauri::command]
// async fn get_telemetry_stats(state: State<'_, AppState>) -> Result<TelemetryStats, String> {
//     let stats = state.stats.lock().await;
//     Ok(stats.clone())
// }

fn main() {
    // Initialize tracing for logging
    tracing_subscriber::fmt::init();

    tauri::Builder::default()
        .setup(|app| {
            // 恢复窗口管理逻辑
            let window = app.get_webview_window("main").unwrap();

            // Setup window positioning for notch/topbar
            #[cfg(target_os = "macos")]
            window_manager::setup_macos_window(&window)?;

            #[cfg(target_os = "windows")]
            window_manager::setup_windows_window(&window)?;

            Ok(())
        })
        // 注释掉状态管理
        // .manage(AppState {
        //     otlp_server: Arc::new(Mutex::new(None)),
        //     stats: Arc::new(Mutex::new(TelemetryStats::default())),
        // })
        // 注释掉 shell 插件
        // .plugin(tauri_plugin_shell::init())
        // 注释掉命令处理
        // .invoke_handler(tauri::generate_handler![
        //     start_telemetry_server,
        //     stop_telemetry_server,
        //     get_telemetry_stats,
        // ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
