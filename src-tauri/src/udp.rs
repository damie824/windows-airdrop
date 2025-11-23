use crate::config;
use crate::models::Peer;
use std::net::UdpSocket;
use std::time::Duration;

// 이용 가능한 피어를 찾습니다.
pub fn search_peers_logic(use_bradcast: bool) -> Result<Vec<Peer>, String> {
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    socket
        .set_broadcast(use_bradcast)
        .map_err(|e| e.to_string())?;
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;

    let port = config::get_port();
    let broadcast_ip = format!("255.255.255.255:{}", port);

    socket
        .send_to(b"WHO_IS_THERE", broadcast_ip)
        .map_err(|e| e.to_string())?;

    let mut peers = Vec::new();
    let mut buf = [0; 1024];
    let start = std::time::Instant::now();

    while start.elapsed() < Duration::from_secs(3) {
        if let Ok((amt, src)) = socket.recv_from(&mut buf) {
            let msg = String::from_utf8_lossy(&buf[..amt]);
            if msg.starts_with("I_AM:") {
                peers.push(Peer {
                    name: msg.replace("I_AM:", ""),
                    ip: src.ip().to_string(),
                })
            }
        }
    }
    Ok(peers)
}

// 피어 검색에 응답할 비콘을 생성합니다.
pub fn start_beacon(name: String) {
    std::thread::spawn(move || {
        let port = config::get_port();
        let listening_addr = format!("0.0.0.0:{}", port);
        let socket = UdpSocket::bind(listening_addr).expect("Faild to bind UDP beacon.");
        let mut buf = [0; 1024];
        loop {
            if let Ok((amt, src)) = socket.recv_from(&mut buf) {
                let msg = String::from_utf8_lossy(&buf[..amt]);
                if msg.trim() == "WHO_IS_THERE" {
                    let resp = format!("I_AM:{}", name);
                    socket.send_to(&resp.as_bytes(), src).unwrap_or(0);
                }
            }
        }
    });
    return;
}
