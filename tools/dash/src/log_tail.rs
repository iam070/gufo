use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LogFields {
    pub prefill_tps: Option<f64>,
    pub decode_tps: Option<f64>,
    pub ttft_ms: Option<f64>,
    pub queue_ms: Option<f64>,
    pub prompt_tokens: Option<f64>,
    pub generated_tokens: Option<f64>,
    pub cached_tokens: Option<f64>,
    pub cache: Option<String>,
}

pub struct Tail {
    file: Option<File>,
    pending: Vec<u8>,
}

impl Tail {
    pub fn new(path: Option<&str>) -> Self {
        let file = path
            .and_then(|p| File::open(Path::new(p)).ok())
            .and_then(|mut f| f.seek(SeekFrom::End(0)).ok().map(|_| f));
        Self {
            file,
            pending: Vec::new(),
        }
    }

    pub fn available(&self) -> bool {
        self.file.is_some()
    }

    pub fn read_new(&mut self) -> Vec<LogFields> {
        let Some(file) = self.file.as_mut() else {
            return Vec::new();
        };
        let mut chunk = Vec::new();
        if file.read_to_end(&mut chunk).is_err() {
            return Vec::new();
        }
        self.pending.extend_from_slice(&chunk);
        let mut found = Vec::new();
        let mut start = 0;
        loop {
            let Some(offset) = self.pending[start..]
                .iter()
                .position(|&b| b == b'\n')
                .map(|p| start + p)
            else {
                break;
            };
            let line = String::from_utf8_lossy(&self.pending[start..offset]);
            if let Some(fields) = parse_line(&line) {
                found.push(fields);
            }
            start = offset + 1;
        }
        if start > 0 {
            self.pending.drain(..start);
        }
        found
    }
}

pub fn value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let prefix = format!("{key}=");
    line.split_whitespace()
        .find_map(|word| word.strip_prefix(&prefix))
}

fn number(line: &str, key: &str) -> Option<f64> {
    value(line, key).and_then(|v| v.parse::<f64>().ok())
}

pub fn parse_line(line: &str) -> Option<LogFields> {
    if !line.contains("event=completed") || value(line, "path").is_none() {
        return None;
    }
    Some(LogFields {
        prefill_tps: number(line, "prefill_tps"),
        decode_tps: number(line, "decode_tps"),
        ttft_ms: number(line, "ttft_ms"),
        queue_ms: number(line, "queue_ms"),
        prompt_tokens: number(line, "prompt_tokens"),
        generated_tokens: number(line, "generated_tokens"),
        cached_tokens: number(line, "cached_tokens"),
        cache: value(line, "cache").map(str::to_owned),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_request_log() {
        let line = "2026-11-28 12:00:00 [INFO] [http] request=abc event=completed method=POST path=/v1/chat/completions status=200 duration_ms=2100.0 outcome=completed prompt_tokens=1000 prefill_tokens=600 generated_tokens=50 ttft_ms=110.0 prefill_tps=6000.0 decode_tps=25.0 cache=memory cached_tokens=400 queue_ms=12.0 rss_mib=100";
        let f = parse_line(line).unwrap();
        assert_eq!(f.prefill_tps, Some(6000.0));
        assert_eq!(f.decode_tps, Some(25.0));
        assert_eq!(f.ttft_ms, Some(110.0));
        assert_eq!(f.queue_ms, Some(12.0));
        assert_eq!(f.prompt_tokens, Some(1000.0));
        assert_eq!(f.generated_tokens, Some(50.0));
        assert_eq!(f.cached_tokens, Some(400.0));
        assert_eq!(f.cache.as_deref(), Some("memory"));
    }

    #[test]
    fn ignores_progress_lines() {
        let line = "request=abc phase=decode tokens=10/50 chunk_tps=25 avg_tps=24";
        assert!(parse_line(line).is_none());
    }
}
