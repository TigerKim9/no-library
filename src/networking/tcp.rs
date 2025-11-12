/// TCP 네트워킹 유틸리티
///
/// std::net의 TcpListener와 TcpStream을 사용하지만,
/// 프로토콜 처리는 직접 구현합니다.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};

/// 간단한 TCP 에코 서버
pub struct TcpEchoServer {
    listener: TcpListener,
}

impl TcpEchoServer {
    /// 지정된 주소에 바인딩된 서버를 생성합니다.
    pub fn bind(addr: &str) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        Ok(TcpEchoServer { listener })
    }

    /// 서버를 실행합니다.
    pub fn run(&self) -> io::Result<()> {
        println!("TCP Echo Server listening on {}", self.listener.local_addr()?);

        for stream in self.listener.incoming() {
            match stream {
                Ok(stream) => {
                    if let Err(e) = Self::handle_client(stream) {
                        eprintln!("Error handling client: {}", e);
                    }
                }
                Err(e) => {
                    eprintln!("Connection failed: {}", e);
                }
            }
        }

        Ok(())
    }

    fn handle_client(mut stream: TcpStream) -> io::Result<()> {
        println!("New connection: {}", stream.peer_addr()?);

        let mut buffer = [0u8; 1024];

        loop {
            let bytes_read = stream.read(&mut buffer)?;

            if bytes_read == 0 {
                // 클라이언트가 연결 종료
                break;
            }

            // 받은 데이터를 그대로 다시 전송 (echo)
            stream.write_all(&buffer[..bytes_read])?;
        }

        println!("Connection closed");
        Ok(())
    }
}

/// 간단한 TCP 클라이언트
pub struct TcpClient {
    stream: TcpStream,
}

impl TcpClient {
    /// 지정된 주소로 연결합니다.
    pub fn connect(addr: &str) -> io::Result<Self> {
        let stream = TcpStream::connect(addr)?;
        Ok(TcpClient { stream })
    }

    /// 데이터를 전송합니다.
    pub fn send(&mut self, data: &[u8]) -> io::Result<usize> {
        self.stream.write(data)
    }

    /// 데이터를 수신합니다.
    pub fn receive(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.stream.read(buffer)
    }

    /// 메시지를 전송하고 응답을 받습니다.
    pub fn send_and_receive(&mut self, message: &str) -> io::Result<String> {
        self.send(message.as_bytes())?;

        let mut buffer = [0u8; 1024];
        let bytes_read = self.receive(&mut buffer)?;

        String::from_utf8(buffer[..bytes_read].to_vec())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// 메시지 프레이밍을 위한 유틸리티
/// 길이 접두사를 사용하여 메시지 경계를 구분합니다.
pub struct MessageFramer;

impl MessageFramer {
    /// 메시지에 길이 접두사를 추가합니다 (4바이트 빅엔디안).
    pub fn frame(message: &[u8]) -> Vec<u8> {
        let len = message.len() as u32;
        let mut framed = Vec::with_capacity(4 + message.len());
        framed.extend_from_slice(&len.to_be_bytes());
        framed.extend_from_slice(message);
        framed
    }

    /// 스트림에서 프레임된 메시지를 읽습니다.
    pub fn read_frame(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
        // 길이 읽기
        let mut len_bytes = [0u8; 4];
        stream.read_exact(&mut len_bytes)?;
        let len = u32::from_be_bytes(len_bytes) as usize;

        // 메시지 읽기
        let mut buffer = vec![0u8; len];
        stream.read_exact(&mut buffer)?;

        Ok(buffer)
    }

    /// 스트림에 프레임된 메시지를 쓰기
    pub fn write_frame(stream: &mut TcpStream, message: &[u8]) -> io::Result<()> {
        let framed = Self::frame(message);
        stream.write_all(&framed)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_framing() {
        let message = b"Hello, World!";
        let framed = MessageFramer::frame(message);

        // 길이 확인
        assert_eq!(framed.len(), 4 + message.len());

        // 길이 접두사 확인
        let len = u32::from_be_bytes([framed[0], framed[1], framed[2], framed[3]]);
        assert_eq!(len, message.len() as u32);

        // 메시지 내용 확인
        assert_eq!(&framed[4..], message);
    }
}
