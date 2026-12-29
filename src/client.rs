//! Batteries-included HTTP client, behind the `reqwest` feature.
//!
//! The default build stays zero-dependency; enabling `reqwest` adds
//! [`Client`], whose methods mirror the Go SDK surface and take/return
//! `serde_json::Value`.

use serde_json::Value;

/// Errors returned by [`Client`] methods.
#[derive(Debug)]
pub enum ClientError {
    /// Transport-level failure (DNS, TLS, timeout, invalid JSON body).
    Http(reqwest::Error),
    /// The API answered with a non-success status.
    Api { status: u16, body: String },
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClientError::Http(e) => write!(f, "http error: {}", e),
            ClientError::Api { status, body } => write!(f, "api error {}: {}", status, body),
        }
    }
}

impl std::error::Error for ClientError {}

impl From<reqwest::Error> for ClientError {
    fn from(e: reqwest::Error) -> Self {
        ClientError::Http(e)
    }
}

/// Blocking Furlpay API client.
pub struct Client {
    api_key: String,
    base_url: String,
    http: reqwest::blocking::Client,
}

impl Client {
    pub fn new(api_key: impl Into<String>) -> Self {
        Client::with_base_url(api_key, "https://api.furlpay.app")
    }

    pub fn with_base_url(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Client {
            api_key: api_key.into(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: reqwest::blocking::Client::new(),
        }
    }

    fn request(&self, method: reqwest::Method, path: &str, body: Option<Value>) -> Result<Value, ClientError> {
        let mut req = self
            .http
            .request(method, format!("{}{}", self.base_url, path))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Accept", "application/json");
        if let Some(body) = body {
            req = req.json(&body);
        }
        let res = req.send()?;
        let status = res.status();
        if !status.is_success() {
            return Err(ClientError::Api {
                status: status.as_u16(),
                body: res.text().unwrap_or_default(),
            });
        }
        Ok(res.json()?)
    }

    pub fn wallets_retrieve(&self) -> Result<Value, ClientError> {
        self.request(reqwest::Method::GET, "/api/wallets", None)
    }

    pub fn wallets_transfer(&self, params: Value) -> Result<Value, ClientError> {
        self.request(reqwest::Method::POST, "/api/wallets/transfer", Some(params))
    }

    pub fn investing_create_order(&self, params: Value) -> Result<Value, ClientError> {
        self.request(reqwest::Method::POST, "/api/investing/order", Some(params))
    }

    pub fn swaps_quote(&self, params: Value) -> Result<Value, ClientError> {
        self.request(reqwest::Method::POST, "/api/swaps", Some(params))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// One-shot mock server: captures the request, replies with `response`.
    fn mock_server(response: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let body = response;
            let reply = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(reply.as_bytes()).unwrap();
            request
        });
        (format!("http://{}", addr), handle)
    }

    #[test]
    fn wallets_retrieve_sends_auth_and_parses_json() {
        let (base, handle) = mock_server(r#"{"id":"wal_1","balance":"10.00"}"#);
        let client = Client::with_base_url("sk_test", base);
        let wallet = client.wallets_retrieve().unwrap();
        assert_eq!(wallet["id"], "wal_1");
        let request = handle.join().unwrap();
        assert!(request.starts_with("GET /api/wallets"), "{}", request);
        assert!(request.contains("authorization: Bearer sk_test"), "{}", request);
    }

    #[test]
    fn swaps_quote_posts_json_body() {
        let (base, handle) = mock_server(r#"{"quote":{"rate":"1.0"}}"#);
        let client = Client::with_base_url("sk_test", base);
        let quote = client
            .swaps_quote(serde_json::json!({"from": "USDC", "to": "USDT", "amount": "10"}))
            .unwrap();
        assert_eq!(quote["quote"]["rate"], "1.0");
        let request = handle.join().unwrap();
        assert!(request.starts_with("POST /api/swaps"), "{}", request);
        assert!(request.contains(r#""amount":"10""#), "{}", request);
    }
}
