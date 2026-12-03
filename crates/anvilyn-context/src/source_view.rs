//! Canonical shareable views. Hidden raw lines never enter a digest or excerpt.
use anvilyn_core::{Error, Result};
use anvilyn_policy::Policy;
use sha2::{Digest, Sha256};

pub(crate) const VIEW: &str = "sanitized_lines_v1";
pub(crate) fn digest(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn root_binding(policy: &Policy) -> Result<String> {
    let root = policy
        .root()
        .to_str()
        .ok_or_else(|| Error::Config("context root must be UTF-8".into()))?;
    if root.len() > 32768 || root.chars().any(char::is_control) {
        return Err(Error::Config(
            "unsupported context root representation".into(),
        ));
    }
    let mut hash = Sha256::new();
    hash.update(b"anvilyn:root:v1\0");
    hash.update(root.as_bytes());
    Ok(hex(&hash.finalize()))
}
pub(crate) fn line(raw: &str) -> Option<String> {
    let normalized: String = raw
        .chars()
        .filter(|c| !c.is_control() || *c == '\t')
        .collect();
    if super::traversal::sensitive_line(&normalized) {
        None
    } else {
        Some(normalized)
    }
}
pub(crate) fn fingerprint(text: &str) -> Result<String> {
    let mut hash = Sha256::new();
    hash.update(b"anvilyn:sanitized-lines:v1\0");
    for raw in text.lines() {
        let normalized = line(raw);
        let encoded = serde_json::to_vec(&normalized)
            .map_err(|_| Error::InvalidInput("cannot encode source view".into()))?;
        hash.update(encoded);
        hash.update(b"\n");
    }
    Ok(hex(&hash.finalize()))
}
pub(crate) fn clip(text: &str, maximum: usize) -> &str {
    let mut end = text.len().min(maximum);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].trim_end_matches('\n')
}
pub(crate) fn range(text: &str, start: usize, end: usize) -> Option<String> {
    if start == 0 || end < start || end - start >= 4 {
        return None;
    }
    let mut result = Vec::new();
    let mut lines = text.lines().skip(start - 1);
    for _ in start..=end {
        result.push(line(lines.next()?)?);
    }
    Some(result.join("\n"))
}
pub(crate) fn excerpt(text: &str, start: usize, maximum: usize) -> Option<(String, usize, bool)> {
    let mut lines = Vec::new();
    for raw in text.lines().skip(start.checked_sub(1)?).take(4) {
        let Some(normalized) = line(raw) else { break };
        lines.push(normalized);
    }
    let joined = lines.join("\n");
    let clipped = clip(&joined, maximum);
    if clipped.is_empty() {
        return None;
    }
    let end = start + clipped.bytes().filter(|b| *b == b'\n').count();
    let whole = range(text, start, end)?;
    Some((clipped.to_owned(), end, clipped.len() < whole.len()))
}
