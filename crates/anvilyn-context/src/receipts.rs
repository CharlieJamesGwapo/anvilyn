//! Typed, bounded receipt input and current-policy freshness. No caller text is echoed.
use super::source_view;
use anvilyn_core::{Error, Result};
use anvilyn_policy::{Policy, ReadBudget};
use serde::{
    Deserialize, Serialize,
    de::{MapAccess, Visitor, value::MapAccessDeserializer},
};
use std::{collections::BTreeSet, fmt, marker::PhantomData};

pub const MAX_REPORT_BYTES: usize = 65_536;
pub(crate) const MAX_SCAN_BYTES: usize = 4 * 1024 * 1024;
pub(crate) const MAX_SCAN_FILES: usize = 256;
pub(crate) const MAX_ENTRIES: usize = 1024;
pub(crate) const MAX_FILES: usize = 32;
pub(crate) const MAX_TEXT_BYTES: usize = 32768;
pub(crate) const MAX_EXCERPT_BYTES: usize = 1024;

fn object<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> std::result::Result<T, D::Error> {
    struct ObjectVisitor<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
        type Value = T;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an object")
        }
        fn visit_map<A: MapAccess<'de>>(self, map: A) -> std::result::Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }
    deserializer.deserialize_map(ObjectVisitor(PhantomData))
}
struct ObjectOnly<T>(T);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for ObjectOnly<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        object(d).map(Self)
    }
}
fn fragments<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Vec<Fragment>, D::Error> {
    Ok(Vec::<ObjectOnly<Fragment>>::deserialize(d)?
        .into_iter()
        .map(|v| v.0)
        .collect())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextPlan {
    pub schema_version: u32,
    pub scope: String,
    pub view_format: String,
    pub root_binding_sha256: String,
    #[serde(deserialize_with = "fragments")]
    pub fragments: Vec<Fragment>,
    #[serde(deserialize_with = "object")]
    pub stats: PlanStats,
    #[serde(deserialize_with = "object")]
    pub limits: PlanLimits,
    pub limits_hit: Vec<LimitHit>,
    pub limitations: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fragment {
    pub path: String,
    pub line_start: usize,
    pub line_end: usize,
    pub text: String,
    pub source_sha256: String,
    pub excerpt_sha256: String,
    pub end_line_truncated: bool,
    pub score: usize,
    pub reasons: Vec<MatchReason>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanStats {
    pub directory_entries_examined: usize,
    pub files_considered: usize,
    pub source_bytes_read: usize,
    pub unavailable_files: usize,
    pub unmatched_files: usize,
    pub redacted_lines: usize,
    pub matching_files: usize,
    pub selected_bytes: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanLimits {
    pub max_depth: usize,
    pub max_entries: usize,
    pub max_scan_files: usize,
    pub max_scan_bytes: usize,
    pub max_file_bytes: u64,
    pub max_bytes: usize,
    pub max_files: usize,
    pub max_excerpt_bytes: usize,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum LimitHit {
    Entries,
    Depth,
    ScanFiles,
    ScanBytes,
    ExcerptBytes,
    Files,
    ReportBytes,
    UnavailableDirectory,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MatchReason {
    PathMatch,
    ContentMatch,
}
impl ContextPlan {
    pub(crate) fn hit(&mut self, hit: LimitHit) {
        if !self.limits_hit.contains(&hit) {
            self.limits_hit.push(hit);
            self.limits_hit.sort();
        }
    }
}
#[derive(Debug, Serialize)]
pub struct VerificationReport {
    pub schema_version: u32,
    pub scope: &'static str,
    pub view_format: &'static str,
    pub all_fresh: bool,
    pub entries: Vec<VerificationEntry>,
    pub not_assessed: Vec<&'static str>,
}
#[derive(Debug, Serialize)]
pub struct VerificationEntry {
    pub index: usize,
    pub status: &'static str,
    pub code: &'static str,
}
fn invalid() -> Error {
    Error::InvalidInput("invalid or excessive context receipt".into())
}
fn valid_hash(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Decode only bounded object-shaped versioned reports; duplicate/unknown fields are errors.
pub fn decode_plan(bytes: &[u8]) -> Result<ContextPlan> {
    if bytes.len() > MAX_REPORT_BYTES {
        return Err(invalid());
    }
    let mut de = serde_json::Deserializer::from_slice(bytes);
    let plan = object(&mut de).map_err(|_| invalid())?;
    de.end().map_err(|_| invalid())?;
    Ok(plan)
}
fn validate(policy: &Policy, plan: &ContextPlan) -> Result<()> {
    policy.authorize("project_context")?;
    policy.authorize("project_search")?;
    let limits = &plan.limits;
    if plan.schema_version != 1
        || plan.scope != "task_context_plan"
        || plan.view_format != source_view::VIEW
        || plan.fragments.is_empty()
        || plan.fragments.len() > MAX_FILES
        || plan.fragments.len() > policy.config().limits.max_results
        || !(1..=MAX_TEXT_BYTES).contains(&limits.max_bytes)
        || !(1..=MAX_FILES).contains(&limits.max_files)
        || plan.fragments.len() > limits.max_files
        || !(1..=12).contains(&limits.max_depth)
        || !(1..=MAX_ENTRIES).contains(&limits.max_entries)
        || limits.max_scan_files != MAX_SCAN_FILES
        || limits.max_scan_bytes != MAX_SCAN_BYTES
        || limits.max_excerpt_bytes != MAX_EXCERPT_BYTES
        || !(1..=1_048_576).contains(&limits.max_file_bytes)
        || !valid_hash(&plan.root_binding_sha256)
        || plan.limits_hit.len() > 8
        || plan.limitations.len() > 8
    {
        return Err(invalid());
    }
    if source_view::root_binding(policy)? != plan.root_binding_sha256 {
        return Err(Error::Denied("context receipt root differs".into()));
    }
    let mut seen = BTreeSet::new();
    let mut total = 0usize;
    for fragment in &plan.fragments {
        if fragment.path.is_empty()
            || fragment.path.len() > 4096
            || !seen.insert(&fragment.path)
            || fragment.line_start == 0
            || fragment.line_end < fragment.line_start
            || fragment.line_end > 1_048_577
            || fragment.line_end - fragment.line_start >= 4
            || fragment.text.is_empty()
            || fragment.text.len() > MAX_EXCERPT_BYTES
            || fragment.text.ends_with('\n')
            || fragment
                .text
                .chars()
                .any(|c| c.is_control() && c != '\n' && c != '\t')
            || fragment.line_end - fragment.line_start
                != fragment.text.bytes().filter(|b| *b == b'\n').count()
            || !valid_hash(&fragment.source_sha256)
            || !valid_hash(&fragment.excerpt_sha256)
            || source_view::digest(fragment.text.as_bytes()) != fragment.excerpt_sha256
            || !(1..=80).contains(&fragment.score)
            || fragment.reasons.is_empty()
            || fragment.reasons.len() > 2
        {
            return Err(invalid());
        }
        total = total.checked_add(fragment.text.len()).ok_or_else(invalid)?;
    }
    let classified = plan
        .stats
        .unavailable_files
        .checked_add(plan.stats.unmatched_files)
        .and_then(|n| n.checked_add(plan.stats.matching_files))
        .ok_or_else(invalid)?;
    if classified != plan.stats.files_considered
        || plan.fragments.len() > plan.stats.matching_files
        || plan.stats.files_considered > plan.stats.directory_entries_examined
        || plan.stats.directory_entries_examined > limits.max_entries + 1
        || total > plan.stats.source_bytes_read
        || plan.stats.redacted_lines > plan.stats.source_bytes_read
        || plan
            .limitations
            .iter()
            .any(|v| v.len() > 512 || v.chars().any(char::is_control))
    {
        return Err(invalid());
    }
    if total > limits.max_bytes
        || total != plan.stats.selected_bytes
        || plan.stats.source_bytes_read > MAX_SCAN_BYTES + 1
        || plan.stats.files_considered > MAX_SCAN_FILES
        || plan.stats.directory_entries_examined > MAX_ENTRIES + 1
        || serde_json::to_vec_pretty(plan)
            .map_err(|_| invalid())?
            .len()
            > MAX_REPORT_BYTES
    {
        return Err(invalid());
    }
    Ok(())
}

/// Re-read the current authorized view. Matching checksums are not origin/signature evidence.
pub fn verify(policy: &Policy, plan: &ContextPlan) -> Result<VerificationReport> {
    validate(policy, plan)?;
    let mut budget = ReadBudget::new(MAX_SCAN_BYTES as u64);
    let mut entries = Vec::new();
    for (index, fragment) in plan.fragments.iter().enumerate() {
        let mut entry = VerificationEntry {
            index,
            status: "unavailable",
            code: "not_available_under_current_policy",
        };
        if budget.remaining() > 0
            && fragment.path.split('/').count() <= policy.config().limits.max_depth
        {
            let attempt =
                policy.read_bytes_budgeted(&fragment.path, plan.limits.max_file_bytes, &mut budget);
            if attempt.limited_by_budget {
                entry.code = "scan_budget";
            }
            if let Ok(bytes) = attempt.result
                && let Ok(text) = String::from_utf8(bytes)
            {
                let hash = source_view::fingerprint(&text)?;
                entry.status = "changed";
                entry.code = "sanitized_view_changed";
                if hash == fragment.source_sha256 {
                    entry.code = "excerpt_does_not_match";
                    if let Some(full) =
                        source_view::range(&text, fragment.line_start, fragment.line_end)
                        && source_view::clip(&full, fragment.text.len()) == fragment.text
                        && fragment.end_line_truncated == (fragment.text.len() < full.len())
                    {
                        entry.status = "fresh";
                        entry.code = "snapshot_matches";
                    }
                }
            }
        } else if budget.remaining() == 0 {
            entry.code = "scan_budget";
        }
        entries.push(entry);
    }
    let all_fresh = entries.iter().all(|entry| entry.status == "fresh");
    Ok(VerificationReport {
        schema_version: 1,
        scope: "context_receipt_verification",
        view_format: source_view::VIEW,
        all_fresh,
        entries,
        not_assessed: vec![
            "report_origin",
            "selection_scores_and_reasons",
            "atomic_snapshot",
            "hidden_raw_values",
        ],
    })
}
