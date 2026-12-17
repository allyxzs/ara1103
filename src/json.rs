//! Minimal JSON helpers (no external crates): parse one sleep profile.
use crate::nucleo::Profile;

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
    rest[..end].parse().ok()
}

fn field_str_array(obj: &str, key: &str) -> Vec<String> {
    let pat = format!("\"{}\"", key);
    let Some(i) = obj.find(&pat) else { return Vec::new() };
    let rest = &obj[i + pat.len()..];
    let Some(open) = rest.find('[') else { return Vec::new() };
    let Some(close) = rest.find(']') else { return Vec::new() };
    if close < open {
        return Vec::new();
    }
    rest[open..close]
        .split('"')
        .skip(1)
        .step_by(2)
        .map(|s| s.to_string())
        .collect()
}

/// Parse {"bedtime":"23:00","minutes":75,"tension":7,"needs":[...]}.
pub fn parse_profile(input: &str) -> Result<Profile, String> {
    Ok(Profile {
        bedtime: field_str(input, "bedtime").ok_or("missing bedtime")?,
        minutes: field_num(input, "minutes").ok_or("missing minutes")? as u32,
        tension: field_num(input, "tension").ok_or("missing tension")? as u32,
        needs: field_str_array(input, "needs"),
    })
}
