use std::sync::Arc;

mod commands;
mod config;
mod models;
mod state;
mod tcp;
mod udp;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let my_device_name = hostname::get()
        .map(|val| val.to_string_lossy().to_string())
        .unwrap_or_else(|_| "UNKNOWN".to_string());
    udp::start_beacon(my_device_name.clone());
    let app_state = Arc::new(state::TransferState::new());

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state.clone())
        .setup(move |app| {
            let handle = app.handle().clone();
            tcp::start_tcp_listener(handle, app_state);
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::search_peers,
            commands::send_file,
            commands::accept_transfer,
            commands::reject_transfer,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
