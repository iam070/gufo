use std::collections::VecDeque;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use crate::http::{self, Endpoint};
use crate::json;
use crate::log_tail::Tail;
use crate::metrics::{self, Metrics};
use crate::render::{Activity, Request, Series, View};

pub struct Config {
    pub endpoint: Endpoint,
    pub interval_ms: u64,
    pub log_path: Option<String>,
    pub once: bool,
    pub history: usize,
}

impl Config {
    pub fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut endpoint = "http://127.0.0.1:8080".to_owned();
        let mut interval_ms = 1000;
        let mut log_path = None;
        let mut once = false;
        let mut history = 8;
        let mut args = args;
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--help" | "-h" => return Err("help".to_owned()),
                "--once" => once = true,
                "--url" | "--host" => {
                    endpoint = args.next().ok_or("--url needs a value")?;
                }
                "--interval" => {
                    let value = args.next().ok_or("--interval needs milliseconds")?;
                    interval_ms = value.parse::<u64>().map_err(|_| "bad interval")?.max(50);
                }
                "--log" => log_path = Some(args.next().ok_or("--log needs a path")?),
                "--history" => {
                    let value = args.next().ok_or("--history needs a count")?;
                    history = value
                        .parse::<usize>()
                        .map_err(|_| "bad history")?
                        .clamp(1, 64);
                }
                other => return Err(format!("unknown option {other:?}")),
            }
        }
        Ok(Self {
            endpoint: Endpoint::parse(&endpoint)?,
            interval_ms,
            log_path,
            once,
            history,
        })
    }
}

pub fn help() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "gufo-dash - floating Gufo prefill/decode monitor");
    out.push('\n');
    let _ = writeln!(
        out,
        "  --url URL        gufo HTTP endpoint (default http://127.0.0.1:8080)"
    );
    let _ = writeln!(out, "  --interval MS    poll interval (default 1000)");
    let _ = writeln!(
        out,
        "  --log PATH       also tail gufo request logs for ttft/cache details"
    );
    let _ = writeln!(out, "  --history N      retained completions (default 8)");
    let _ = writeln!(out, "  --once           print a plain snapshot and exit");
    out.push('\n');
    let _ = writeln!(
        out,
        "GUI: Ctrl+Alt+G show/hide, Ctrl+Alt+E cycle edge, Ctrl+Alt+P pin"
    );
    let _ = writeln!(
        out,
        "     left-click pin/close, right-click cycle edge, hover to reveal"
    );
    out
}

pub struct Monitor {
    endpoint: Endpoint,
    interval_ms: u64,
    history: usize,
    tail: Tail,
    started: Instant,
    last_poll: Option<Instant>,
    metrics: Metrics,
    prompt: Series,
    decode: Series,
    activity: Activity,
    requests: VecDeque<Request>,
    model: String,
    tick: u64,
    pub status: String,
    pub poll_ms: u128,
    pub errors: u32,
}

impl Monitor {
    pub fn new(config: Config) -> Self {
        Self {
            endpoint: config.endpoint,
            interval_ms: config.interval_ms,
            history: config.history,
            tail: Tail::new(config.log_path.as_deref()),
            started: Instant::now(),
            last_poll: None,
            metrics: Metrics::default(),
            prompt: Series::new(),
            decode: Series::new(),
            activity: Activity::default(),
            requests: VecDeque::new(),
            model: "loading...".to_owned(),
            tick: 0,
            status: "starting".to_owned(),
            poll_ms: 0,
            errors: 0,
        }
    }

    pub fn view(&self) -> View {
        View {
            endpoint: self.endpoint.display(),
            model: self.model.clone(),
            interval_ms: self.interval_ms,
            elapsed: self.started.elapsed(),
            prompt: self.prompt.clone(),
            decode: self.decode.clone(),
            activity: self.activity.clone(),
            requests: self.requests.iter().take(self.history).cloned().collect(),
            status: self.status.clone(),
            poll_ms: self.poll_ms,
            errors: self.errors,
            log_enabled: self.tail.available(),
        }
    }

    pub fn poll(&mut self) {
        let start = Instant::now();
        let timeout = Duration::from_millis(self.interval_ms.clamp(100, 900));
        let now = self.started.elapsed().as_secs_f64();
        match http::get(&self.endpoint, "/metrics", timeout) {
            Ok(response) if response.status == 200 => {
                let parsed = metrics::parse(&response.body);
                let seconds = self
                    .last_poll
                    .map(|p| p.elapsed().as_secs_f64())
                    .unwrap_or(0.0);
                self.apply(parsed, seconds, now);
                self.status = "ok".to_owned();
            }
            Ok(response) => {
                let _ = write!(self.status, "http {}", response.status);
                self.errors += 1;
            }
            Err(error) => {
                self.status = truncate(&error, 42);
                self.errors += 1;
            }
        }
        self.last_poll = Some(Instant::now());
        self.poll_ms = start.elapsed().as_millis();
        self.tick += 1;
        if self.tick % 4 == 1 {
            self.poll_metadata(timeout);
        }
        for fields in self.tail.read_new() {
            let recent = self
                .requests
                .front_mut()
                .filter(|r| now - r.received <= 3.0);
            if let Some(row) = recent {
                row.prefill_tps = row.prefill_tps.or(fields.prefill_tps);
                row.decode_tps = row.decode_tps.or(fields.decode_tps);
                row.ttft_ms = row.ttft_ms.or(fields.ttft_ms);
                row.queue_ms = row.queue_ms.or(fields.queue_ms);
                row.cache = row.cache.clone().or(fields.cache);
                row.prompt_tokens = row.prompt_tokens.or(fields.prompt_tokens);
                row.gen_tokens = row.gen_tokens.or(fields.generated_tokens);
            } else {
                self.requests.push_front(Request {
                    time: stamp(now),
                    received: now,
                    prefill_tps: fields.prefill_tps,
                    decode_tps: fields.decode_tps,
                    prompt_tokens: fields.prompt_tokens,
                    gen_tokens: fields.generated_tokens,
                    ttft_ms: fields.ttft_ms,
                    queue_ms: fields.queue_ms,
                    cache: fields.cache,
                });
            }
        }
        while self.requests.len() > self.history {
            self.requests.pop_back();
        }
    }

    fn poll_metadata(&mut self, timeout: Duration) {
        if let Ok(response) = http::get(&self.endpoint, "/props", timeout) {
            if response.status == 200 {
                if let Some(name) = json::string_field(&response.body, "model_alias") {
                    self.model = truncate(&name, 28);
                }
                if let Some(total) = json::number_field(&response.body, "total_slots") {
                    self.activity.slots_total = total.max(0.0) as usize;
                }
            }
        }
        if let Ok(response) = http::get(&self.endpoint, "/slots", timeout) {
            if response.status == 200 {
                self.activity.slots_total = json::count_key(&response.body, "id");
                self.activity.slots_busy = json::count_true(&response.body, "is_processing");
            }
        }
    }

    fn apply(&mut self, m: Metrics, seconds: f64, now: f64) {
        let prompt_delta = positive_delta(
            m.prompt_tokens + m.cached_tokens,
            self.metrics.prompt_tokens + self.metrics.cached_tokens,
        );
        let gen_delta = positive_delta(m.gen_tokens, self.metrics.gen_tokens);
        let completed = prompt_delta > 0.0 || gen_delta > 0.0;
        self.prompt.push(m.prompt_tps, self.history.max(32));
        self.decode.push(m.decode_tps, self.history.max(32));
        self.activity = Activity {
            processing: m.processing.max(0.0) as i64,
            deferred: m.deferred.max(0.0) as i64,
            slots_total: self.activity.slots_total,
            slots_busy: self.activity.slots_busy,
            kv_ratio: m.kv_ratio,
            prompt_tokens: m.prompt_tokens,
            cached_tokens: m.cached_tokens,
            gen_tokens: m.gen_tokens,
            max_sequence_tokens: m.max_sequence_tokens,
            effective_prompt_tps: metrics::delta_rate(prompt_delta, 0.0, seconds),
            effective_decode_tps: metrics::delta_rate(gen_delta, 0.0, seconds),
            spec_accepted: m.accepted_tokens + m.lookup_accepted,
            spec_total: m.draft_tokens + m.lookup_tokens,
            device_lost: m.device_lost,
        };
        if completed {
            self.requests.push_front(Request {
                time: stamp(now),
                received: now,
                prefill_tps: (m.prompt_tps > 0.0).then_some(m.prompt_tps),
                decode_tps: (m.decode_tps > 0.0).then_some(m.decode_tps),
                prompt_tokens: (prompt_delta > 0.0).then_some(prompt_delta),
                gen_tokens: (gen_delta > 0.0).then_some(gen_delta),
                ttft_ms: None,
                queue_ms: None,
                cache: None,
            });
        }
        self.metrics = m;
    }
}

fn positive_delta(current: f64, previous: f64) -> f64 {
    if current > previous {
        current - previous
    } else {
        0.0
    }
}

fn truncate(value: &str, limit: usize) -> String {
    value.chars().take(limit).collect()
}

fn stamp(seconds: f64) -> String {
    let whole = seconds.max(0.0) as u64;
    format!("{:02}:{:02}", whole / 60, whole % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_command_line() {
        let cfg = Config::parse(
            [
                "--url",
                "http://host:9000",
                "--interval",
                "250",
                "--history",
                "4",
                "--once",
            ]
            .into_iter()
            .map(str::to_owned),
        )
        .unwrap();
        assert_eq!(cfg.endpoint.port, 9000);
        assert_eq!(cfg.interval_ms, 250);
        assert_eq!(cfg.history, 4);
        assert!(cfg.once);
        assert!(Config::parse(["--bogus"].into_iter().map(str::to_owned)).is_err());
    }

    #[test]
    fn stamps_are_monotonic() {
        assert_eq!(stamp(65.4), "01:05");
        assert_eq!(truncate("abcdef", 3), "abc");
        assert_eq!(positive_delta(3.0, 5.0), 0.0);
    }
}
