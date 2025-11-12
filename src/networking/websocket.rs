/// WebSocket 프로토콜 구현
///
/// RFC 6455 WebSocket 프로토콜 스펙을 기반으로 구현
/// - HTTP Upgrade 핸드셰이크
/// - 프레임 파싱 및 생성
/// - 마스킹/언마스킹
/// - 서버 및 클라이언트 지원

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};

/// WebSocket opcode (프레임 타입)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OpCode {
    Continuation = 0x0,
    Text = 0x1,
    Binary = 0x2,
    Close = 0x8,
    Ping = 0x9,
    Pong = 0xA,
}

impl OpCode {
    /// u8에서 OpCode로 변환
    pub fn from_u8(byte: u8) -> Option<Self> {
        match byte & 0x0F {
            0x0 => Some(OpCode::Continuation),
            0x1 => Some(OpCode::Text),
            0x2 => Some(OpCode::Binary),
            0x8 => Some(OpCode::Close),
            0x9 => Some(OpCode::Ping),
            0xA => Some(OpCode::Pong),
            _ => None,
        }
    }
}

/// WebSocket 프레임 구조
#[derive(Debug, Clone)]
pub struct WebSocketFrame {
    pub fin: bool,              // 마지막 프레임 여부
    pub opcode: OpCode,         // 프레임 타입
    pub mask: bool,             // 마스킹 여부
    pub payload: Vec<u8>,       // 페이로드 데이터
}

impl WebSocketFrame {
    /// 새 프레임 생성
    pub fn new(opcode: OpCode, payload: Vec<u8>, mask: bool) -> Self {
        WebSocketFrame {
            fin: true,
            opcode,
            mask,
            payload,
        }
    }

    /// 텍스트 프레임 생성
    pub fn text(message: String, mask: bool) -> Self {
        Self::new(OpCode::Text, message.into_bytes(), mask)
    }

    /// 바이너리 프레임 생성
    pub fn binary(data: Vec<u8>, mask: bool) -> Self {
        Self::new(OpCode::Binary, data, mask)
    }

    /// Close 프레임 생성
    pub fn close(mask: bool) -> Self {
        Self::new(OpCode::Close, vec![], mask)
    }

    /// Ping 프레임 생성
    pub fn ping(data: Vec<u8>, mask: bool) -> Self {
        Self::new(OpCode::Ping, data, mask)
    }

    /// Pong 프레임 생성
    pub fn pong(data: Vec<u8>, mask: bool) -> Self {
        Self::new(OpCode::Pong, data, mask)
    }

    /// 프레임을 바이트로 직렬화
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut frame = Vec::new();

        // 첫 번째 바이트: FIN(1bit) + RSV(3bits) + OPCODE(4bits)
        let mut byte1 = self.opcode as u8;
        if self.fin {
            byte1 |= 0x80;
        }
        frame.push(byte1);

        // 두 번째 바이트: MASK(1bit) + PAYLOAD_LEN(7bits)
        let payload_len = self.payload.len();
        let mut byte2 = 0u8;
        if self.mask {
            byte2 |= 0x80;
        }

        // 페이로드 길이 인코딩
        if payload_len < 126 {
            byte2 |= payload_len as u8;
            frame.push(byte2);
        } else if payload_len < 65536 {
            byte2 |= 126;
            frame.push(byte2);
            frame.extend_from_slice(&(payload_len as u16).to_be_bytes());
        } else {
            byte2 |= 127;
            frame.push(byte2);
            frame.extend_from_slice(&(payload_len as u64).to_be_bytes());
        }

        // 마스킹 키 (클라이언트 전송 시 필요)
        let masking_key = if self.mask {
            let key = [
                rand_byte(),
                rand_byte(),
                rand_byte(),
                rand_byte(),
            ];
            frame.extend_from_slice(&key);
            Some(key)
        } else {
            None
        };

        // 페이로드 (마스킹 적용)
        if let Some(key) = masking_key {
            let masked_payload: Vec<u8> = self.payload
                .iter()
                .enumerate()
                .map(|(i, &byte)| byte ^ key[i % 4])
                .collect();
            frame.extend_from_slice(&masked_payload);
        } else {
            frame.extend_from_slice(&self.payload);
        }

        frame
    }

    /// 스트림에서 프레임 읽기
    pub fn from_stream(stream: &mut TcpStream) -> io::Result<Self> {
        // 첫 번째 바이트 읽기
        let mut byte1 = [0u8; 1];
        stream.read_exact(&mut byte1)?;

        let fin = (byte1[0] & 0x80) != 0;
        let opcode = OpCode::from_u8(byte1[0])
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid opcode"))?;

        // 두 번째 바이트 읽기
        let mut byte2 = [0u8; 1];
        stream.read_exact(&mut byte2)?;

        let mask = (byte2[0] & 0x80) != 0;
        let mut payload_len = (byte2[0] & 0x7F) as u64;

        // 확장 페이로드 길이 읽기
        if payload_len == 126 {
            let mut len_bytes = [0u8; 2];
            stream.read_exact(&mut len_bytes)?;
            payload_len = u16::from_be_bytes(len_bytes) as u64;
        } else if payload_len == 127 {
            let mut len_bytes = [0u8; 8];
            stream.read_exact(&mut len_bytes)?;
            payload_len = u64::from_be_bytes(len_bytes);
        }

        // 마스킹 키 읽기
        let masking_key = if mask {
            let mut key = [0u8; 4];
            stream.read_exact(&mut key)?;
            Some(key)
        } else {
            None
        };

        // 페이로드 읽기
        let mut payload = vec![0u8; payload_len as usize];
        stream.read_exact(&mut payload)?;

        // 언마스킹
        if let Some(key) = masking_key {
            for (i, byte) in payload.iter_mut().enumerate() {
                *byte ^= key[i % 4];
            }
        }

        Ok(WebSocketFrame {
            fin,
            opcode,
            mask,
            payload,
        })
    }

    /// 페이로드를 문자열로 변환
    pub fn payload_as_string(&self) -> Result<String, std::string::FromUtf8Error> {
        String::from_utf8(self.payload.clone())
    }
}

/// WebSocket 핸드셰이크 유틸리티
pub struct WebSocketHandshake;

impl WebSocketHandshake {
    /// 서버 핸드셰이크 수행
    pub fn server_handshake(stream: &mut TcpStream) -> io::Result<()> {
        // HTTP 요청 읽기
        let mut buffer = [0u8; 4096];
        let bytes_read = stream.read(&mut buffer)?;
        let request = String::from_utf8_lossy(&buffer[..bytes_read]);

        // Sec-WebSocket-Key 추출
        let key = Self::extract_websocket_key(&request)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "No WebSocket key"))?;

        // Accept 키 생성
        let accept_key = Self::generate_accept_key(&key);

        // HTTP Upgrade 응답 전송
        let response = format!(
            "HTTP/1.1 101 Switching Protocols\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Accept: {}\r\n\
             \r\n",
            accept_key
        );

        stream.write_all(response.as_bytes())?;
        stream.flush()?;

        Ok(())
    }

    /// 클라이언트 핸드셰이크 수행
    pub fn client_handshake(stream: &mut TcpStream, host: &str, path: &str) -> io::Result<()> {
        // 랜덤 키 생성 (간단한 구현)
        let key = Self::generate_client_key();

        // HTTP Upgrade 요청 전송
        let request = format!(
            "GET {} HTTP/1.1\r\n\
             Host: {}\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Key: {}\r\n\
             Sec-WebSocket-Version: 13\r\n\
             \r\n",
            path, host, key
        );

        stream.write_all(request.as_bytes())?;
        stream.flush()?;

        // 응답 읽기
        let mut buffer = [0u8; 4096];
        let bytes_read = stream.read(&mut buffer)?;
        let response = String::from_utf8_lossy(&buffer[..bytes_read]);

        // 101 Switching Protocols 확인
        if !response.starts_with("HTTP/1.1 101") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid handshake response",
            ));
        }

        Ok(())
    }

    /// HTTP 요청에서 Sec-WebSocket-Key 추출
    fn extract_websocket_key(request: &str) -> Option<String> {
        for line in request.lines() {
            if line.starts_with("Sec-WebSocket-Key:") {
                return line.split(':').nth(1).map(|s| s.trim().to_string());
            }
        }
        None
    }

    /// Sec-WebSocket-Accept 키 생성
    fn generate_accept_key(client_key: &str) -> String {
        const MAGIC_STRING: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
        let concat = format!("{}{}", client_key, MAGIC_STRING);

        // SHA-1 해시 (간단한 구현)
        let hash = simple_sha1(concat.as_bytes());
        base64_encode(&hash)
    }

    /// 클라이언트 키 생성
    fn generate_client_key() -> String {
        let bytes: [u8; 16] = [
            rand_byte(), rand_byte(), rand_byte(), rand_byte(),
            rand_byte(), rand_byte(), rand_byte(), rand_byte(),
            rand_byte(), rand_byte(), rand_byte(), rand_byte(),
            rand_byte(), rand_byte(), rand_byte(), rand_byte(),
        ];
        base64_encode(&bytes)
    }
}

/// WebSocket 서버
pub struct WebSocketServer {
    listener: TcpListener,
}

impl WebSocketServer {
    /// 서버 생성
    pub fn bind(addr: &str) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        Ok(WebSocketServer { listener })
    }

    /// 서버 실행 (콜백 기반)
    pub fn run<F>(&self, mut handler: F) -> io::Result<()>
    where
        F: FnMut(WebSocketConnection) -> io::Result<()>,
    {
        println!("WebSocket Server listening on {}", self.listener.local_addr()?);

        for stream in self.listener.incoming() {
            match stream {
                Ok(stream) => {
                    let conn = WebSocketConnection::accept(stream)?;
                    if let Err(e) = handler(conn) {
                        eprintln!("Error handling connection: {}", e);
                    }
                }
                Err(e) => {
                    eprintln!("Connection failed: {}", e);
                }
            }
        }

        Ok(())
    }
}

/// WebSocket 연결
pub struct WebSocketConnection {
    stream: TcpStream,
}

impl WebSocketConnection {
    /// 서버: 연결 수락
    pub fn accept(mut stream: TcpStream) -> io::Result<Self> {
        WebSocketHandshake::server_handshake(&mut stream)?;
        Ok(WebSocketConnection { stream })
    }

    /// 클라이언트: 연결 시작
    pub fn connect(addr: &str) -> io::Result<Self> {
        let mut stream = TcpStream::connect(addr)?;

        // 주소에서 호스트 추출
        let host = addr.split(':').next().unwrap_or("localhost");

        WebSocketHandshake::client_handshake(&mut stream, host, "/")?;
        Ok(WebSocketConnection { stream })
    }

    /// 프레임 전송
    pub fn send_frame(&mut self, frame: WebSocketFrame) -> io::Result<()> {
        let bytes = frame.to_bytes();
        self.stream.write_all(&bytes)?;
        self.stream.flush()?;
        Ok(())
    }

    /// 텍스트 메시지 전송
    pub fn send_text(&mut self, message: &str) -> io::Result<()> {
        let frame = WebSocketFrame::text(message.to_string(), false);
        self.send_frame(frame)
    }

    /// 바이너리 메시지 전송
    pub fn send_binary(&mut self, data: Vec<u8>) -> io::Result<()> {
        let frame = WebSocketFrame::binary(data, false);
        self.send_frame(frame)
    }

    /// 프레임 수신
    pub fn receive_frame(&mut self) -> io::Result<WebSocketFrame> {
        WebSocketFrame::from_stream(&mut self.stream)
    }

    /// 텍스트 메시지 수신
    pub fn receive_text(&mut self) -> io::Result<String> {
        let frame = self.receive_frame()?;

        match frame.opcode {
            OpCode::Text => frame.payload_as_string()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
            OpCode::Close => Err(io::Error::new(io::ErrorKind::ConnectionReset, "Connection closed")),
            _ => Err(io::Error::new(io::ErrorKind::InvalidData, "Not a text frame")),
        }
    }

    /// 연결 종료
    pub fn close(&mut self) -> io::Result<()> {
        let frame = WebSocketFrame::close(false);
        self.send_frame(frame)
    }
}

/// 간단한 랜덤 바이트 생성 (학습용)
fn rand_byte() -> u8 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos % 256) as u8
}

/// SHA-1 해시 구현 (RFC 3174)
///
/// WebSocket 핸드셰이크에 필요한 SHA-1 해시를 처음부터 구현
fn simple_sha1(data: &[u8]) -> Vec<u8> {
    // SHA-1 초기 해시 값
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xEFCDAB89;
    let mut h2: u32 = 0x98BADCFE;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xC3D2E1F0;

    // 메시지 패딩
    let mut message = data.to_vec();
    let original_len_bits = (data.len() as u64) * 8;

    // 0x80 추가
    message.push(0x80);

    // 0으로 패딩 (메시지 길이가 512비트의 배수 - 64비트가 되도록)
    while (message.len() % 64) != 56 {
        message.push(0x00);
    }

    // 원본 메시지 길이를 64비트 빅엔디안으로 추가
    message.extend_from_slice(&original_len_bits.to_be_bytes());

    // 512비트(64바이트) 블록씩 처리
    for chunk in message.chunks(64) {
        let mut w = [0u32; 80];

        // 첫 16개 워드 초기화
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }

        // 나머지 64개 워드 확장
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        // 작업 변수 초기화
        let mut a = h0;
        let mut b = h1;
        let mut c = h2;
        let mut d = h3;
        let mut e = h4;

        // 메인 루프
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                60..=79 => (b ^ c ^ d, 0xCA62C1D6),
                _ => unreachable!(),
            };

            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);

            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }

        // 해시 값 업데이트
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    // 최종 해시 값을 바이트 배열로 변환
    let mut result = Vec::with_capacity(20);
    result.extend_from_slice(&h0.to_be_bytes());
    result.extend_from_slice(&h1.to_be_bytes());
    result.extend_from_slice(&h2.to_be_bytes());
    result.extend_from_slice(&h3.to_be_bytes());
    result.extend_from_slice(&h4.to_be_bytes());

    result
}

/// 간단한 Base64 인코딩 (학습용)
fn base64_encode(data: &[u8]) -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();

    let mut i = 0;
    while i < data.len() {
        let b1 = data[i];
        let b2 = if i + 1 < data.len() { data[i + 1] } else { 0 };
        let b3 = if i + 2 < data.len() { data[i + 2] } else { 0 };

        result.push(CHARSET[(b1 >> 2) as usize] as char);
        result.push(CHARSET[(((b1 & 0x03) << 4) | (b2 >> 4)) as usize] as char);

        if i + 1 < data.len() {
            result.push(CHARSET[(((b2 & 0x0F) << 2) | (b3 >> 6)) as usize] as char);
        } else {
            result.push('=');
        }

        if i + 2 < data.len() {
            result.push(CHARSET[(b3 & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }

        i += 3;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opcode_conversion() {
        assert_eq!(OpCode::from_u8(0x1), Some(OpCode::Text));
        assert_eq!(OpCode::from_u8(0x2), Some(OpCode::Binary));
        assert_eq!(OpCode::from_u8(0x8), Some(OpCode::Close));
        assert_eq!(OpCode::from_u8(0x9), Some(OpCode::Ping));
        assert_eq!(OpCode::from_u8(0xA), Some(OpCode::Pong));
    }

    #[test]
    fn test_frame_creation() {
        let frame = WebSocketFrame::text("Hello".to_string(), false);
        assert_eq!(frame.opcode, OpCode::Text);
        assert_eq!(frame.fin, true);
        assert_eq!(frame.mask, false);
        assert_eq!(frame.payload, b"Hello");
    }

    #[test]
    fn test_frame_serialization() {
        let frame = WebSocketFrame::text("Hi".to_string(), false);
        let bytes = frame.to_bytes();

        // FIN=1, OPCODE=1 (Text)
        assert_eq!(bytes[0] & 0xF0, 0x80);
        assert_eq!(bytes[0] & 0x0F, 0x01);

        // MASK=0, LEN=2
        assert_eq!(bytes[1], 0x02);

        // Payload
        assert_eq!(&bytes[2..], b"Hi");
    }

    #[test]
    fn test_base64_encode() {
        let result = base64_encode(b"Hello");
        assert!(result.len() > 0);
        assert!(result.chars().all(|c| c.is_alphanumeric() || c == '+' || c == '/' || c == '='));
    }

    #[test]
    fn test_websocket_key_extraction() {
        let request = "GET / HTTP/1.1\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n";
        let key = WebSocketHandshake::extract_websocket_key(request);
        assert_eq!(key, Some("dGhlIHNhbXBsZSBub25jZQ==".to_string()));
    }
}
