use crate::models::Peer;
use crate::state::TransferState;
use crate::{tcp, udp};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn search_peers(use_broadcast_option: bool) -> Result<Vec<Peer>, String> {
    udp::search_peers_logic(use_broadcast_option)
}

#[tauri::command]
pub fn send_file(target_ip: String, file_path: String) -> Result<String, String> {
    tcp::send_file_logic(target_ip, file_path)
}

#[tauri::command]
pub fn accept_transfer(app_handle: AppHandle) -> Result<String, String> {
    let state: State<Arc<TransferState>> = app_handle.state();
    tcp::accept_transfer_logic(state)
}

#[tauri::command]
pub fn reject_transfer(app_handle: AppHandle) -> Result<String, String> {
    let state: State<Arc<TransferState>> = app_handle.state();
    tcp::reject_transfer_logic(state)
}
