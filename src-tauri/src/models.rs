use serde::{Deserialize, Serialize};
use std::net::TcpStream;

// 파일 전송 헤더
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileHeader {
    pub filename: String,
    pub filesize: u64,
}

// 발견된 피어 정보
#[derive(Serialize, Clone)]
pub struct Peer {
    pub name: String,
    pub ip: String,
}

// 프론트로 보낼 요청 이벤트 페이로드
#[derive(Serialize, Clone)]
pub struct TransferRequest {
    pub sender_ip: String,
    pub header: FileHeader,
}

pub struct PendingTransfer {
    pub stream: TcpStream,
    pub header: FileHeader,
}
