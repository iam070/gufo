pub fn count_key(text: &str, key: &str) -> usize {
    let needle = format!("\"{key}\"");
    text.match_indices(&needle).count()
}

pub fn count_true(text: &str, key: &str) -> usize {
    let needle = format!("\"{key}\"");
    let mut count = 0;
    for (at, _) in text.match_indices(&needle) {
        let rest = &text[at + needle.len()..];
        let Some(colon) = rest.find(':') else {
            continue;
        };
        if rest[colon + 1..]
            .trim_start()
            .strip_prefix("true")
            .is_some()
        {
            count += 1;
        }
    }
    count
}

pub fn number_field(text: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{key}\"");
    let (at, _) = text.match_indices(&needle).next()?;
    let rest = &text[at + needle.len()..];
    let colon = rest.find(':')?;
    let value = rest[colon + 1..].trim_start();
    let end = value
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(value.len());
    value[..end].parse::<f64>().ok()
}

pub fn string_field(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let (at, _) = text.match_indices(&needle).next()?;
    let rest = &text[at + needle.len()..];
    let colon = rest.find(':')?;
    let value = rest[colon + 1..].trim_start();
    let bytes = value.as_bytes();
    if bytes.first() != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some(out),
            b'\\' if i + 1 < bytes.len() => {
                i += 1;
                match bytes[i] {
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' if i + 4 < bytes.len() => {
                        let hex = &value[i + 1..i + 5];
                        if let Ok(code) = u32::from_str_radix(hex, 16) {
                            if let Some(c) = char::from_u32(code) {
                                out.push(c);
                            }
                        }
                        i += 4;
                    }
                    other => out.push(other as char),
                }
            }
            other => out.push(other as char),
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOTS: &str = r#"[{"id":0,"n_ctx":65536,"is_processing":true,"model":"a"},{"id":1,"n_ctx":65536,"is_processing":false,"model":"a"}]"#;

    #[test]
    fn counts_slots() {
        assert_eq!(count_key(SLOTS, "id"), 2);
        assert_eq!(count_true(SLOTS, "is_processing"), 1);
        assert_eq!(string_field(SLOTS, "model").unwrap(), "a");
    }

    #[test]
    fn reads_fields() {
        let props = r#"{"model_alias":"my model \"v2\"","total_slots":4,"default_generation_settings":{"n_predict":512}}"#;
        assert_eq!(
            string_field(props, "model_alias").unwrap(),
            "my model \"v2\""
        );
        assert_eq!(number_field(props, "total_slots").unwrap(), 4.0);
        assert_eq!(number_field(props, "missing"), None);
    }
}
