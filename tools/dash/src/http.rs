use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub struct Endpoint {
    pub host: String,
    pub port: u16,
    pub prefix: String,
}

impl Endpoint {
    pub fn parse(input: &str) -> Result<Self, String> {
        let trimmed = input.trim_end_matches('/');
        let rest = trimmed
            .strip_prefix("http://")
            .or_else(|| trimmed.strip_prefix("https://"))
            .ok_or_else(|| format!("expected http:// URL, got {input:?}"))?;
        let split = rest.find('/').unwrap_or(rest.len());
        let authority = &rest[..split];
        let prefix = &rest[split..];
        let (host, port) = match authority.rsplit_once(':') {
            Some((h, p)) => (
                h.to_owned(),
                p.parse::<u16>()
                    .map_err(|_| format!("bad port in {input:?}"))?,
            ),
            None => (authority.to_owned(), 80),
        };
        if host.is_empty() {
            return Err(format!("missing host in {input:?}"));
        }
        Ok(Self {
            host,
            port,
            prefix: prefix.to_owned(),
        })
    }

    pub fn display(&self) -> String {
        format!("http://{}:{}{}", self.host, self.port, self.prefix)
    }
}

pub struct Response {
    pub status: u16,
    pub body: String,
}

pub fn get(endpoint: &Endpoint, path: &str, timeout: Duration) -> Result<Response, String> {
    let mut stream = TcpStream::connect((endpoint.host.as_str(), endpoint.port))
        .map_err(|e| format!("connect {}:{}: {e}", endpoint.host, endpoint.port))?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|e| format!("set timeout: {e}"))?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(|e| format!("set timeout: {e}"))?;
    let request = format!(
        "GET {}{} HTTP/1.1\r\nHost: {}:{}\r\nUser-Agent: gufo-dash/0.1\r\nAccept: */*\r\nConnection: close\r\n\r\n",
        endpoint.prefix, path, endpoint.host, endpoint.port
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|e| format!("send request: {e}"))?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|e| format!("read response: {e}"))?;
    parse_response(&raw)
}

fn parse_response(raw: &[u8]) -> Result<Response, String> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "incomplete HTTP response".to_owned())?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| "missing HTTP status".to_owned())?;
    let chunked = head.lines().any(|line| {
        line.to_ascii_lowercase()
            .contains("transfer-encoding: chunked")
    });
    let body_bytes = &raw[split + 4..];
    let body = if chunked {
        decode_chunked(body_bytes)?
    } else {
        body_bytes.to_vec()
    };
    Ok(Response {
        status,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

fn decode_chunked(input: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut at = 0;
    loop {
        let end = input[at..]
            .windows(2)
            .position(|w| w == b"\r\n")
            .map(|p| at + p)
            .ok_or_else(|| "bad chunked response".to_owned())?;
        let size_text = String::from_utf8_lossy(&input[at..end]);
        let size = usize::from_str_radix(size_text.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|_| "bad chunk size".to_owned())?;
        at = end + 2;
        if size == 0 {
            return Ok(out);
        }
        if at + size > input.len() {
            return Err("truncated chunk".to_owned());
        }
        out.extend_from_slice(&input[at..at + size]);
        at += size + 2;
        if at > input.len() {
            return Err("truncated chunk".to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_endpoint() {
        let e = Endpoint::parse("http://127.0.0.1:8080/").unwrap();
        assert_eq!(e.host, "127.0.0.1");
        assert_eq!(e.port, 8080);
        assert_eq!(e.prefix, "");
        assert_eq!(Endpoint::parse("http://localhost/base").unwrap().port, 80);
        assert!(Endpoint::parse("localhost:8080").is_err());
    }

    #[test]
    fn parses_response() {
        let raw = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello";
        let r = parse_response(raw).unwrap();
        assert_eq!(r.status, 200);
        assert_eq!(r.body, "hello");
        let raw = b"HTTP/1.1 503 Unavailable\r\nRetry-After: 1\r\nContent-Length: 0\r\n\r\n";
        assert_eq!(parse_response(raw).unwrap().status, 503);
    }

    #[test]
    fn decodes_chunks() {
        let raw = b"4\r\nwiki\r\n5\r\npedia\r\n0\r\n\r\n";
        assert_eq!(decode_chunked(raw).unwrap(), b"wikipedia");
    }
}
