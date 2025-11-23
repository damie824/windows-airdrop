use crate::config;
use crate::models::{FileHeader, PendingTransfer};
use crate::state::TransferState;
use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

// 파일 보내기
pub fn send_file_logic(target_ip: String, file_path: String) -> Result<String, String> {
    std::thread::spawn(move || {
        let result: Result<(), String> = (|| {
            let path = PathBuf::from(file_path);
            let file = File::open(&path).map_err(|err| err.to_string())?;
            let filesize = file.metadata().map_err(|err| err.to_string())?.len();
            let filename = path.file_name().unwrap().to_string_lossy().to_string();

            let header = FileHeader { filename, filesize };
            let header_json = serde_json::to_vec(&header).map_err(|e| e.to_string())?;
            let header_len = (header_json.len() as u32).to_be_bytes();

            let port = config::get_port();
            let mut stream =
                TcpStream::connect(format!("{}:{}", target_ip, port)).map_err(|e| e.to_string())?;

            stream.write_all(&header_len).map_err(|e| e.to_string())?;
            stream.write_all(&header_json).map_err(|e| e.to_string())?;

            let mut ack_buf = [0u8; 1];
            stream
                .read_exact(&mut ack_buf)
                .map_err(|e| format!("Connection defused : {:?}", e))?;

            if ack_buf[0] != b'0' {
                return Err("Target refused transfer.".to_string());
            }

            let mut reader = BufReader::new(file);
            io::copy(&mut reader, &mut stream).map_err(|e| e.to_string())?;

            Ok(())
        })();

        if let Err(e) = result {
            eprintln!("Failed to send file: {}", e);
        }
    });

    Ok("File transfer initiated".to_string())
}

// 수신 리스너 (백그라운드)
pub fn start_tcp_listener(app: AppHandle, state: Arc<TransferState>) {
    std::thread::spawn(move || {
        let port = config::get_port();
        let addr = format!("0.0.0.0:{}", port);

        let listener = match TcpListener::bind(&addr) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("Failed to bind tcp listener : {}", e);
                return;
            }
        };
        println!("Tcp listener is currently listening on {}", addr);

        for stream in listener.incoming() {
            match stream {
                Ok(mut socket) => {
                    let peer_addr = match socket.peer_addr() {
                        Ok(addr) => addr.ip().to_string(),
                        Err(_) => "Unknown".to_string(),
                    };

                    println!("Recieved new TCP Connection: {}", peer_addr);

                    let mut len_buf = [0u8; 4];
                    if let Err(e) = socket.read_exact(&mut len_buf) {
                        eprintln!("Failed to read header length : {}", e);
                        continue;
                    }
                    let header_len = u32::from_be_bytes(len_buf) as usize;

                    let mut header_buf = vec![0u8; header_len];
                    if let Err(e) = socket.read_exact(&mut header_buf) {
                        eprintln!("Failed to read header data : {}", e);
                        continue;
                    }

                    let header: FileHeader = match serde_json::from_slice(&header_buf) {
                        Ok(h) => h,
                        Err(e) => {
                            eprintln!("Failed to parse json file : {}", e);
                            continue;
                        }
                    };

                    {
                        let mut guard = state.pending_socket.lock().unwrap();

                        if let Ok(cloned_socket) = socket.try_clone() {
                            *guard = Some(PendingTransfer {
                                stream: cloned_socket,
                                header: header.clone(),
                            });
                        }
                    }

                    let _ = app.emit(
                        "request-file-transfer",
                        crate::models::TransferRequest {
                            sender_ip: peer_addr,
                            header: header,
                        },
                    );
                }
                Err(e) => eprintln!("Connection failed: {}", e),
            }
        }
    });
}

pub fn accept_transfer_logic(state: State<Arc<TransferState>>) -> Result<String, String> {
    let mut pending_socket_guard = state.inner().pending_socket.lock().unwrap();
    if let Some(pending) = pending_socket_guard.take() {
        let mut stream = pending.stream;
        stream.write_all(&[b'0']).map_err(|e| e.to_string())?; // 수락 신호 전송

        let save_dir = dirs_next::document_dir()
            .ok_or_else(|| "Failed to find documents directory".to_string())?
            .join("airdropped");

        std::fs::create_dir_all(&save_dir).map_err(|e| e.to_string())?;

        let final_path = save_dir.join(pending.header.filename);
        let mut file = File::create(final_path).map_err(|e| e.to_string())?;

        let mut reader = BufReader::new(stream);
        io::copy(&mut reader, &mut file).map_err(|e| e.to_string())?;

        Ok("File received successfully".to_string())
    } else {
        Err("No pending transfer".to_string())
    }
}

pub fn reject_transfer_logic(state: State<Arc<TransferState>>) -> Result<String, String> {
    let mut pending_socket_guard = state.inner().pending_socket.lock().unwrap();
    if let Some(pending) = pending_socket_guard.take() {
        let mut stream = pending.stream;
        stream.write_all(&[b'1']).map_err(|e| e.to_string())?; // 거절 신호 전송
        Ok("Transfer rejected".to_string())
    } else {
        Err("No pending transfer".to_string())
    }
}
