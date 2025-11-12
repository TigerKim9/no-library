/// HTTP 프로토콜 파싱 및 구축
///
/// 간단한 HTTP/1.1 요청과 응답을 파싱하고 구축합니다.

use std::collections::HashMap;
use std::fmt;

/// HTTP 메서드
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Head,
    Options,
    Patch,
}

impl HttpMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "GET" => Some(HttpMethod::Get),
            "POST" => Some(HttpMethod::Post),
            "PUT" => Some(HttpMethod::Put),
            "DELETE" => Some(HttpMethod::Delete),
            "HEAD" => Some(HttpMethod::Head),
            "OPTIONS" => Some(HttpMethod::Options),
            "PATCH" => Some(HttpMethod::Patch),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
            HttpMethod::Put => "PUT",
            HttpMethod::Delete => "DELETE",
            HttpMethod::Head => "HEAD",
            HttpMethod::Options => "OPTIONS",
            HttpMethod::Patch => "PATCH",
        }
    }
}

/// HTTP 요청
#[derive(Debug)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
    pub version: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    /// 원시 바이트에서 HTTP 요청을 파싱합니다.
    pub fn parse(raw: &[u8]) -> Result<Self, String> {
        let text = String::from_utf8_lossy(raw);
        let mut lines = text.lines();

        // 요청 라인 파싱
        let request_line = lines.next().ok_or("Empty request")?;
        let parts: Vec<&str> = request_line.split_whitespace().collect();

        if parts.len() != 3 {
            return Err("Invalid request line".to_string());
        }

        let method = HttpMethod::from_str(parts[0])
            .ok_or_else(|| format!("Unknown method: {}", parts[0]))?;
        let path = parts[1].to_string();
        let version = parts[2].to_string();

        // 헤더 파싱
        let mut headers = HashMap::new();
        let mut body_start = 0;

        for (i, line) in lines.clone().enumerate() {
            if line.is_empty() {
                body_start = i + 1;
                break;
            }

            if let Some(colon_pos) = line.find(':') {
                let key = line[..colon_pos].trim().to_string();
                let value = line[colon_pos + 1..].trim().to_string();
                headers.insert(key, value);
            }
        }

        // 본문 파싱
        let body_text: String = lines.skip(body_start).collect::<Vec<&str>>().join("\n");
        let body = body_text.as_bytes().to_vec();

        Ok(HttpRequest {
            method,
            path,
            version,
            headers,
            body,
        })
    }

    /// HTTP 요청을 바이트로 변환합니다.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut result = Vec::new();

        // 요청 라인
        let request_line = format!("{} {} {}\r\n", self.method.as_str(), self.path, self.version);
        result.extend_from_slice(request_line.as_bytes());

        // 헤더
        for (key, value) in &self.headers {
            let header_line = format!("{}: {}\r\n", key, value);
            result.extend_from_slice(header_line.as_bytes());
        }

        // 빈 줄
        result.extend_from_slice(b"\r\n");

        // 본문
        result.extend_from_slice(&self.body);

        result
    }
}

impl fmt::Display for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}",
            self.method.as_str(),
            self.path,
            self.version
        )
    }
}

/// HTTP 응답
#[derive(Debug)]
pub struct HttpResponse {
    pub version: String,
    pub status_code: u16,
    pub status_text: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// 새로운 HTTP 응답을 생성합니다.
    pub fn new(status_code: u16, status_text: String) -> Self {
        HttpResponse {
            version: "HTTP/1.1".to_string(),
            status_code,
            status_text,
            headers: HashMap::new(),
            body: Vec::new(),
        }
    }

    /// 200 OK 응답을 생성합니다.
    pub fn ok() -> Self {
        Self::new(200, "OK".to_string())
    }

    /// 404 Not Found 응답을 생성합니다.
    pub fn not_found() -> Self {
        Self::new(404, "Not Found".to_string())
    }

    /// 500 Internal Server Error 응답을 생성합니다.
    pub fn internal_error() -> Self {
        Self::new(500, "Internal Server Error".to_string())
    }

    /// 헤더를 추가합니다.
    pub fn add_header(&mut self, key: String, value: String) {
        self.headers.insert(key, value);
    }

    /// 본문을 설정합니다.
    pub fn set_body(&mut self, body: Vec<u8>) {
        let len = body.len();
        self.body = body;
        self.headers
            .insert("Content-Length".to_string(), len.to_string());
    }

    /// 텍스트 본문을 설정합니다.
    pub fn set_text_body(&mut self, text: String) {
        self.set_body(text.into_bytes());
        self.headers
            .insert("Content-Type".to_string(), "text/plain".to_string());
    }

    /// HTML 본문을 설정합니다.
    pub fn set_html_body(&mut self, html: String) {
        self.set_body(html.into_bytes());
        self.headers
            .insert("Content-Type".to_string(), "text/html".to_string());
    }

    /// JSON 본문을 설정합니다.
    pub fn set_json_body(&mut self, json: String) {
        self.set_body(json.into_bytes());
        self.headers
            .insert("Content-Type".to_string(), "application/json".to_string());
    }

    /// HTTP 응답을 바이트로 변환합니다.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut result = Vec::new();

        // 상태 라인
        let status_line = format!(
            "{} {} {}\r\n",
            self.version, self.status_code, self.status_text
        );
        result.extend_from_slice(status_line.as_bytes());

        // 헤더
        for (key, value) in &self.headers {
            let header_line = format!("{}: {}\r\n", key, value);
            result.extend_from_slice(header_line.as_bytes());
        }

        // 빈 줄
        result.extend_from_slice(b"\r\n");

        // 본문
        result.extend_from_slice(&self.body);

        result
    }

    /// 원시 바이트에서 HTTP 응답을 파싱합니다.
    pub fn parse(raw: &[u8]) -> Result<Self, String> {
        let text = String::from_utf8_lossy(raw);
        let mut lines = text.lines();

        // 상태 라인 파싱
        let status_line = lines.next().ok_or("Empty response")?;
        let parts: Vec<&str> = status_line.splitn(3, ' ').collect();

        if parts.len() < 3 {
            return Err("Invalid status line".to_string());
        }

        let version = parts[0].to_string();
        let status_code = parts[1]
            .parse::<u16>()
            .map_err(|_| "Invalid status code")?;
        let status_text = parts[2].to_string();

        // 헤더 파싱
        let mut headers = HashMap::new();
        let mut body_start = 0;

        for (i, line) in lines.clone().enumerate() {
            if line.is_empty() {
                body_start = i + 1;
                break;
            }

            if let Some(colon_pos) = line.find(':') {
                let key = line[..colon_pos].trim().to_string();
                let value = line[colon_pos + 1..].trim().to_string();
                headers.insert(key, value);
            }
        }

        // 본문 파싱
        let body_text: String = lines.skip(body_start).collect::<Vec<&str>>().join("\n");
        let body = body_text.as_bytes().to_vec();

        Ok(HttpResponse {
            version,
            status_code,
            status_text,
            headers,
            body,
        })
    }
}

impl fmt::Display for HttpResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}",
            self.version, self.status_code, self.status_text
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_method() {
        assert_eq!(HttpMethod::from_str("GET"), Some(HttpMethod::Get));
        assert_eq!(HttpMethod::from_str("post"), Some(HttpMethod::Post));
        assert_eq!(HttpMethod::Get.as_str(), "GET");
    }

    #[test]
    fn test_http_response_creation() {
        let mut response = HttpResponse::ok();
        response.set_text_body("Hello, World!".to_string());

        assert_eq!(response.status_code, 200);
        assert_eq!(response.headers.get("Content-Type"), Some(&"text/plain".to_string()));
    }

    #[test]
    fn test_http_request_parsing() {
        let raw = b"GET /index.html HTTP/1.1\r\nHost: example.com\r\n\r\n";
        let request = HttpRequest::parse(raw).unwrap();

        assert_eq!(request.method, HttpMethod::Get);
        assert_eq!(request.path, "/index.html");
        assert_eq!(request.version, "HTTP/1.1");
        assert_eq!(request.headers.get("Host"), Some(&"example.com".to_string()));
    }
}
