#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metrics {
    pub prompt_tps: f64,
    pub decode_tps: f64,
    pub prompt_tokens: f64,
    pub cached_tokens: f64,
    pub prompt_seconds: f64,
    pub gen_tokens: f64,
    pub gen_seconds: f64,
    pub processing: f64,
    pub deferred: f64,
    pub kv_ratio: f64,
    pub draft_rounds: f64,
    pub draft_tokens: f64,
    pub accepted_tokens: f64,
    pub lookup_tokens: f64,
    pub lookup_accepted: f64,
    pub max_sequence_tokens: f64,
    pub device_lost: f64,
}

pub fn parse(text: &str) -> Metrics {
    let mut m = Metrics::default();
    for line in text.lines() {
        if line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(name) = parts.next() else { continue };
        let Some(value) = parts.next().and_then(|v| v.parse::<f64>().ok()) else {
            continue;
        };
        match name {
            "llamacpp:prompt_tokens_seconds" => m.prompt_tps = value,
            "llamacpp:predicted_tokens_seconds" => m.decode_tps = value,
            "llamacpp:prompt_tokens_total" => m.prompt_tokens = value,
            "llamacpp:prompt_tokens_cached_total" => m.cached_tokens = value,
            "llamacpp:prompt_seconds_total" => m.prompt_seconds = value,
            "llamacpp:tokens_predicted_total" => m.gen_tokens = value,
            "llamacpp:tokens_predicted_seconds_total" => m.gen_seconds = value,
            "llamacpp:requests_processing" => m.processing = value,
            "llamacpp:requests_deferred" => m.deferred = value,
            "llamacpp:kv_cache_usage_ratio" => m.kv_ratio = value,
            "llamacpp:spec_decode_num_drafts_total" => m.draft_rounds = value,
            "llamacpp:spec_decode_num_draft_tokens_total" => m.draft_tokens = value,
            "llamacpp:spec_decode_num_accepted_tokens_total" => m.accepted_tokens = value,
            "gufo_spec_lookup_tokens_total" => m.lookup_tokens = value,
            "gufo_spec_lookup_accepted_tokens_total" => m.lookup_accepted = value,
            "llamacpp:n_tokens_max" => m.max_sequence_tokens = value,
            "gufo_device_lost_total" => m.device_lost = value,
            _ => {}
        }
    }
    m
}

pub fn delta_rate(current: f64, previous: f64, seconds: f64) -> f64 {
    if seconds <= 0.0 || current < previous {
        0.0
    } else {
        (current - previous) / seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# HELP llamacpp:prompt_tokens_seconds Prompt processing speed in tokens per second
# TYPE llamacpp:prompt_tokens_seconds gauge
llamacpp:prompt_tokens_seconds 6000
llamacpp:predicted_tokens_seconds 25
llamacpp:prompt_tokens_total 600
llamacpp:prompt_tokens_cached_total 400
llamacpp:prompt_seconds_total 0.10000000000000001
llamacpp:tokens_predicted_total 50
llamacpp:tokens_predicted_seconds_total 2
llamacpp:requests_processing 3
llamacpp:requests_deferred 2
llamacpp:kv_cache_usage_ratio 0.25
llamacpp:spec_decode_num_drafts_total 3
llamacpp:spec_decode_num_draft_tokens_total 12
llamacpp:spec_decode_num_accepted_tokens_total 9
gufo_device_lost_total 7
";

    #[test]
    fn parses_prometheus_text() {
        let m = parse(SAMPLE);
        assert_eq!(m.prompt_tps, 6000.0);
        assert_eq!(m.decode_tps, 25.0);
        assert_eq!(m.prompt_tokens, 600.0);
        assert_eq!(m.cached_tokens, 400.0);
        assert_eq!(m.gen_tokens, 50.0);
        assert_eq!(m.processing, 3.0);
        assert_eq!(m.deferred, 2.0);
        assert_eq!(m.kv_ratio, 0.25);
        assert_eq!(m.accepted_tokens, 9.0);
        assert_eq!(m.device_lost, 7.0);
    }

    #[test]
    fn parses_scientific_notation() {
        let m = parse("llamacpp:prompt_tokens_seconds 1.234e+03\ngarbage\n");
        assert_eq!(m.prompt_tps, 1234.0);
        assert_eq!(m.decode_tps, 0.0);
    }

    #[test]
    fn rate_handles_resets() {
        assert_eq!(delta_rate(100.0, 0.0, 2.0), 50.0);
        assert_eq!(delta_rate(5.0, 10.0, 1.0), 0.0);
        assert_eq!(delta_rate(1.0, 1.0, 0.0), 0.0);
    }
}
