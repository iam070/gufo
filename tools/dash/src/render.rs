use std::collections::VecDeque;
use std::fmt::Write as _;
use std::time::Duration;

use crate::win::{self, Fonts, Handle, Point, Rect};

const WHITE: u32 = 0xEAF0F7;
const CYAN: u32 = 0x50D0E8;
const GREEN: u32 = 0x74DE96;
const AMBER: u32 = 0xE6B046;
const DIM: u32 = 0x8494A8;
const SPARK: &[u8; 10] = b" .:-=+*#%@";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Right,
    Bottom,
    Left,
}

impl Edge {
    pub fn next(self) -> Self {
        match self {
            Self::Top => Self::Right,
            Self::Right => Self::Bottom,
            Self::Bottom => Self::Left,
            Self::Left => Self::Top,
        }
    }

    pub fn vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Series {
    pub samples: VecDeque<f64>,
    pub peak: f64,
}

impl Series {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, value: f64, limit: usize) {
        self.samples.push_back(value.max(0.0));
        while self.samples.len() > limit {
            self.samples.pop_front();
        }
        self.peak = self.peak.max(value.max(0.0));
    }

    pub fn last(&self) -> f64 {
        self.samples.back().copied().unwrap_or(0.0)
    }

    pub fn avg(&self) -> f64 {
        if self.samples.is_empty() {
            0.0
        } else {
            self.samples.iter().sum::<f64>() / self.samples.len() as f64
        }
    }

    pub fn sparkline(&self, width: usize) -> String {
        let shown: Vec<f64> = self.samples.iter().rev().take(width).copied().collect();
        let ceiling = shown.iter().copied().fold(1.0, f64::max);
        let mut out = String::new();
        for _ in 0..width.saturating_sub(shown.len()) {
            out.push(' ');
        }
        for value in shown.iter().rev() {
            let index = if *value <= 0.0 {
                0
            } else {
                ((*value / ceiling) * 9.0).round().clamp(1.0, 9.0) as usize
            };
            out.push(SPARK[index] as char);
        }
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct Activity {
    pub processing: i64,
    pub deferred: i64,
    pub slots_total: usize,
    pub slots_busy: usize,
    pub kv_ratio: f64,
    pub prompt_tokens: f64,
    pub cached_tokens: f64,
    pub gen_tokens: f64,
    pub max_sequence_tokens: f64,
    pub effective_prompt_tps: f64,
    pub effective_decode_tps: f64,
    pub spec_accepted: f64,
    pub spec_total: f64,
    pub device_lost: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Request {
    pub time: String,
    pub received: f64,
    pub prefill_tps: Option<f64>,
    pub decode_tps: Option<f64>,
    pub prompt_tokens: Option<f64>,
    pub gen_tokens: Option<f64>,
    pub ttft_ms: Option<f64>,
    pub queue_ms: Option<f64>,
    pub cache: Option<String>,
}

#[derive(Clone, Debug)]
pub struct View {
    pub endpoint: String,
    pub model: String,
    pub interval_ms: u64,
    pub elapsed: Duration,
    pub prompt: Series,
    pub decode: Series,
    pub activity: Activity,
    pub requests: Vec<Request>,
    pub status: String,
    pub poll_ms: u128,
    pub errors: u32,
    pub log_enabled: bool,
}

pub fn tps(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        "--".to_owned()
    } else if value >= 1000.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

fn compact(value: f64) -> String {
    if value >= 1_000_000.0 {
        format!("{:.1}M", value / 1_000_000.0)
    } else if value >= 10_000.0 {
        format!("{:.1}k", value / 1000.0)
    } else {
        format!("{value:.0}")
    }
}

fn clock(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn spark(hdc: Handle, x: i32, y: i32, w: i32, h: i32, series: &Series, rgb: u32) {
    let samples: Vec<f64> = series
        .samples
        .iter()
        .rev()
        .take(w.max(1) as usize)
        .copied()
        .collect();
    if samples.is_empty() {
        return;
    }
    let ceiling = samples.iter().copied().fold(1.0, f64::max);
    let points: Vec<Point> = samples
        .iter()
        .enumerate()
        .map(|(i, value)| Point {
            x: x + (i as i32 * w) / samples.len().max(2) as i32,
            y: y + h - ((*value / ceiling) * h as f64).round().clamp(0.0, h as f64) as i32,
        })
        .collect();
    win::polyline(hdc, &points, rgb, 2);
}

fn kv_bar(hdc: Handle, x: i32, y: i32, w: i32, h: i32, ratio: f64, fonts: &Fonts) {
    win::rectangle(hdc, x, y, w, h, fonts.dim);
    let filled = (ratio.clamp(0.0, 1.0) * w as f64).round() as i32;
    if filled > 0 {
        win::rectangle(hdc, x, y, filled, h, fonts.cyan);
    }
}

fn buttons(hdc: Handle, x: i32, y: i32, pinned: bool, fonts: &Fonts) {
    win::text(hdc, x, y, if pinned { "#" } else { "=" }, fonts.small, DIM);
    win::text(hdc, x + 24, y, "x", fonts.small, DIM);
}

fn speed_card(hdc: Handle, area: Rect, title: &str, series: &Series, rgb: u32, fonts: &Fonts) {
    let (x, y) = (area.left, area.top);
    let (w, h) = (area.width(), area.height());
    win::rectangle(hdc, x, y, w, h, fonts.card);
    win::rectangle(hdc, x, y, w, 3, fonts.cyan);
    win::text(hdc, x + 12, y + 10, title, fonts.normal, DIM);
    win::text(hdc, x + 12, y + 30, &tps(series.last()), fonts.huge, rgb);
    win::text(hdc, x + 116, y + 50, "tok/s", fonts.normal, DIM);
    let detail = format!("window {}   peak {}", tps(series.avg()), tps(series.peak));
    let compact_layout = h < 140;
    win::text(
        hdc,
        x + 12,
        y + if compact_layout { 58 } else { 78 },
        &detail,
        fonts.small,
        WHITE,
    );
    spark(
        hdc,
        x + 12,
        y + if compact_layout { 70 } else { 98 },
        w - 24,
        if compact_layout {
            (h - 78).max(8)
        } else {
            h - 106
        },
        series,
        rgb,
    );
}

fn activity_lines(hdc: Handle, x: i32, y: i32, view: &View, fonts: &Fonts, spacing: i32) {
    let a = &view.activity;
    let hit = if a.prompt_tokens > 0.0 {
        a.cached_tokens / a.prompt_tokens * 100.0
    } else {
        0.0
    };
    let accept = if a.spec_total > 0.0 {
        a.spec_accepted / a.spec_total * 100.0
    } else {
        0.0
    };
    win::text(
        hdc,
        x,
        y,
        &format!(
            "proc {}   deferred {}   slots {}/{}   lost {}",
            a.processing, a.deferred, a.slots_busy, a.slots_total, a.device_lost as i64
        ),
        fonts.small,
        WHITE,
    );
    win::text(
        hdc,
        x,
        y + spacing,
        &format!("kv {:5.1}%", a.kv_ratio * 100.0),
        fonts.small,
        AMBER,
    );
    kv_bar(hdc, x + 66, y + spacing + 2, 140, 10, a.kv_ratio, fonts);
    win::text(
        hdc,
        x,
        y + spacing * 2,
        &format!(
            "prompt {}  cached {} ({:.0}%)  gen {}  seq {}",
            compact(a.prompt_tokens),
            compact(a.cached_tokens),
            hit,
            compact(a.gen_tokens),
            compact(a.max_sequence_tokens)
        ),
        fonts.small,
        WHITE,
    );
    win::text(
        hdc,
        x,
        y + spacing * 3,
        &format!(
            "eff prefill {}  decode {}  spec {:.0}%",
            tps(a.effective_prompt_tps),
            tps(a.effective_decode_tps),
            accept
        ),
        fonts.small,
        GREEN,
    );
}

fn request_lines(
    hdc: Handle,
    x: i32,
    y: i32,
    view: &View,
    fonts: &Fonts,
    spacing: i32,
    limit: usize,
) {
    win::text(hdc, x, y, "RECENT COMPLETIONS", fonts.small, CYAN);
    for (i, request) in view.requests.iter().take(limit).enumerate() {
        let row = format!(
            "{}  P {}  D {}  in {}  out {}  ttft {}  {}",
            request.time,
            opt_tps(request.prefill_tps),
            opt_tps(request.decode_tps),
            opt_num(request.prompt_tokens),
            opt_num(request.gen_tokens),
            opt_num(request.ttft_ms),
            request.cache.as_deref().unwrap_or("-")
        );
        win::text(
            hdc,
            x,
            y + spacing * (i as i32 + 1),
            &row,
            fonts.small,
            WHITE,
        );
    }
    if view.requests.is_empty() {
        win::text(
            hdc,
            x,
            y + spacing,
            "waiting for requests...",
            fonts.small,
            DIM,
        );
    }
}

fn opt_tps(value: Option<f64>) -> String {
    value.map(tps).unwrap_or_else(|| "--".to_owned())
}

fn opt_num(value: Option<f64>) -> String {
    match value {
        Some(v) if v >= 1.0 => format!("{v:.0}"),
        Some(v) => format!("{v:.1}"),
        None => "--".to_owned(),
    }
}

pub fn draw(hdc: Handle, rect: Rect, view: &View, dock: Edge, pinned: bool, fonts: &Fonts) {
    win::rectangle(
        hdc,
        rect.left,
        rect.top,
        rect.width(),
        rect.height(),
        fonts.background,
    );
    let w = rect.width();
    let h = rect.height();
    let endpoint = &view.endpoint;
    let status_color = if view.status == "ok" { GREEN } else { AMBER };
    win::text(hdc, 12, 8, "GUFO", fonts.normal, CYAN);
    if dock.vertical() {
        win::text(hdc, 56, 9, endpoint, fonts.small, DIM);
        buttons(hdc, w - 46, 7, pinned, fonts);
        let card_h = ((h - 290) / 2).clamp(80, 180);
        speed_card(
            hdc,
            Rect {
                left: 10,
                top: 34,
                right: w - 10,
                bottom: 34 + card_h,
            },
            "PREFILL / PROMPT",
            &view.prompt,
            CYAN,
            fonts,
        );
        speed_card(
            hdc,
            Rect {
                left: 10,
                top: 40 + card_h,
                right: w - 10,
                bottom: 40 + card_h * 2,
            },
            "DECODE / GENERATION",
            &view.decode,
            GREEN,
            fonts,
        );
        let base = 46 + card_h * 2;
        activity_lines(hdc, 14, base, view, fonts, 18);
        if h > 480 {
            request_lines(hdc, 14, base + 84, view, fonts, 18, 6);
        }
        win::text(
            hdc,
            14,
            h - 24,
            &format!(
                "{}  poll {}ms  err {}  {}",
                clock(view.elapsed),
                view.poll_ms,
                view.errors,
                view.status
            ),
            fonts.small,
            status_color,
        );
    } else {
        win::text(hdc, 60, 9, endpoint, fonts.small, DIM);
        win::text(
            hdc,
            w / 2 - 60,
            9,
            &format!(
                "{}  {:.1}s  {}",
                clock(view.elapsed),
                view.interval_ms as f64 / 1000.0,
                view.model
            ),
            fonts.small,
            DIM,
        );
        buttons(hdc, w - 46, 7, pinned, fonts);
        let card_w = (w - 36) / 2;
        speed_card(
            hdc,
            Rect {
                left: 12,
                top: 34,
                right: 12 + card_w,
                bottom: 182,
            },
            "PREFILL / PROMPT",
            &view.prompt,
            CYAN,
            fonts,
        );
        speed_card(
            hdc,
            Rect {
                left: 24 + card_w,
                top: 34,
                right: 24 + card_w * 2,
                bottom: 182,
            },
            "DECODE / GENERATION",
            &view.decode,
            GREEN,
            fonts,
        );
        activity_lines(hdc, 18, 192, view, fonts, 21);
        request_lines(hdc, w / 2 + 10, 192, view, fonts, 21, 5);
        win::text(
            hdc,
            18,
            h - 22,
            &format!(
                "{}  poll {}ms  err {}  {}  ctrl+alt+g/e/p",
                clock(view.elapsed),
                view.poll_ms,
                view.errors,
                view.status
            ),
            fonts.small,
            status_color,
        );
    }
}

pub fn plain(view: &View) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "GUFO DASH  {}  interval {} ms  up {}",
        view.endpoint,
        view.interval_ms,
        clock(view.elapsed)
    );
    let _ = writeln!(
        out,
        "model: {}  status: {} ({} errors)  log: {}",
        view.model,
        view.status,
        view.errors,
        if view.log_enabled { "on" } else { "off" }
    );
    out.push('\n');
    let _ = writeln!(
        out,
        "PREFILL  last {} tok/s | window {} | peak {} | {}",
        tps(view.prompt.last()),
        tps(view.prompt.avg()),
        tps(view.prompt.peak),
        view.prompt.sparkline(40)
    );
    let _ = writeln!(
        out,
        "DECODE   last {} tok/s | window {} | peak {} | {}",
        tps(view.decode.last()),
        tps(view.decode.avg()),
        tps(view.decode.peak),
        view.decode.sparkline(40)
    );
    let a = &view.activity;
    out.push('\n');
    let _ = writeln!(
        out,
        "processing {}  deferred {}  slots {}/{}  kv {:.1}%  lost {}",
        a.processing,
        a.deferred,
        a.slots_busy,
        a.slots_total,
        a.kv_ratio * 100.0,
        a.device_lost as i64
    );
    let _ = writeln!(
        out,
        "prompt {}  cached {}  generated {}  eff prefill {}  eff decode {}",
        compact(a.prompt_tokens),
        compact(a.cached_tokens),
        compact(a.gen_tokens),
        tps(a.effective_prompt_tps),
        tps(a.effective_decode_tps)
    );
    out.push('\n');
    let _ = writeln!(out, "RECENT COMPLETIONS");
    for r in &view.requests {
        let _ = writeln!(
            out,
            "  {}  prefill {}  decode {}  in {}  out {}  ttft {}  cache {}",
            r.time,
            opt_tps(r.prefill_tps),
            opt_tps(r.decode_tps),
            opt_num(r.prompt_tokens),
            opt_num(r.gen_tokens),
            opt_num(r.ttft_ms),
            r.cache.as_deref().unwrap_or("-")
        );
    }
    if view.requests.is_empty() {
        let _ = writeln!(out, "  waiting for requests...");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_cycles() {
        assert_eq!(Edge::Top.next(), Edge::Right);
        assert_eq!(Edge::Right.next(), Edge::Bottom);
        assert_eq!(Edge::Bottom.next(), Edge::Left);
        assert_eq!(Edge::Left.next(), Edge::Top);
        assert!(Edge::Left.vertical());
        assert!(!Edge::Top.vertical());
    }

    #[test]
    fn series_stats() {
        let mut s = Series::new();
        for value in [1.0, 5.0, 10.0] {
            s.push(value, 32);
        }
        assert_eq!(s.last(), 10.0);
        assert_eq!(s.peak, 10.0);
        assert!((s.avg() - 16.0 / 3.0).abs() < 1e-9);
        let spark = s.sparkline(8);
        assert_eq!(spark.len(), 8);
        assert!(spark.chars().all(|c| SPARK.contains(&(c as u8))));
    }
}
