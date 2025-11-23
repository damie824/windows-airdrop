use crate::models::PendingTransfer;
use std::sync::Mutex;

pub struct TransferState {
    pub pending_socket: Mutex<Option<PendingTransfer>>,
}

impl TransferState {
    pub fn new() -> Self {
        Self {
            pending_socket: Mutex::new(None),
        }
    }
}
