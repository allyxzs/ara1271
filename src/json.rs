//! Minimal JSON helpers (no external crates): parse stage objects, escape strings.
use crate::nucleo::Stage;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 { return None; }
    rest[..end].parse().ok()
}

/// Parse {"stages":[{...}, ...]} (also accepts a bare array).
/// Each stage: name (or stage), entered, passed, avg_days, waiting.
pub fn parse_stages(input: &str) -> Result<Vec<Stage>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 { start = Some(i); }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name")
                            .or_else(|| field_str(obj, "stage"))
                        {
                            let entered = field_num(obj, "entered").ok_or("missing entered")?;
                            let passed = field_num(obj, "passed").ok_or("missing passed")?;
                            if entered < 0.0 || passed < 0.0 {
                                return Err("negative counts".into());
                            }
                            out.push(Stage {
                                name,
                                entered: entered as u32,
                                passed: passed as u32,
                                avg_days: field_num(obj, "avg_days").unwrap_or(0.0),
                                waiting: field_num(obj, "waiting").unwrap_or(0.0).max(0.0) as u32,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no stages found".into()); }
    Ok(out)
}
