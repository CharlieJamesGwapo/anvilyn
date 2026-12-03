//! Deterministic ranking of a bounded observed set, not semantic/model-based retrieval.
use super::{receipts::*, source_view};
use anvilyn_core::{Error, Result};
use anvilyn_policy::{Policy, ReadBudget};
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Debug)]
pub struct PlanRequest {
    pub task: String,
    pub max_bytes: usize,
    pub max_files: usize,
}
fn terms(task: &str) -> Result<Vec<String>> {
    let invalid =
        || Error::InvalidInput("task must contain bounded printable literal terms".into());
    if task.is_empty() || task.len() > 256 || task.chars().any(char::is_control) {
        return Err(invalid());
    }
    let stop = [
        "a",
        "an",
        "the",
        "and",
        "or",
        "of",
        "to",
        "in",
        "on",
        "for",
        "with",
        "is",
        "me",
        "help",
        "understand",
        "please",
        "explain",
    ];
    let mut result = BTreeSet::new();
    for term in task
        .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
        .filter(|t| !t.is_empty())
    {
        let term = term.to_lowercase();
        if term.len() > 64 {
            return Err(invalid());
        }
        if !stop.contains(&term.as_str()) {
            result.insert(term);
        }
    }
    if result.is_empty() || result.len() > 16 {
        return Err(invalid());
    }
    Ok(result.into_iter().collect())
}
fn candidate(
    path: &str,
    text: &str,
    terms: &[String],
    stats: &mut PlanStats,
) -> Result<Option<Fragment>> {
    let lower = path.to_lowercase();
    let path_matches = terms.iter().filter(|t| lower.contains(t.as_str())).count();
    let mut content = vec![false; terms.len()];
    let mut first = None;
    let mut fallback = None;
    for (index, raw) in text.lines().enumerate() {
        let Some(normalized) = source_view::line(raw) else {
            stats.redacted_lines += 1;
            continue;
        };
        if fallback.is_none() && !normalized.trim().is_empty() {
            fallback = Some(index + 1);
        }
        let lower = normalized.to_lowercase();
        for (i, term) in terms.iter().enumerate() {
            if lower.contains(term.as_str()) {
                content[i] = true;
                if first.is_none() {
                    first = Some(index + 1);
                }
            }
        }
    }
    let content_matches = content.iter().filter(|v| **v).count();
    let score = 4 * path_matches + content_matches;
    if score == 0 {
        return Ok(None);
    }
    let Some(start) = first.or(fallback.filter(|_| path_matches > 0)) else {
        return Ok(None);
    };
    let Some((text_excerpt, end, truncated)) = source_view::excerpt(text, start, MAX_EXCERPT_BYTES)
    else {
        return Ok(None);
    };
    let mut reasons = Vec::new();
    if path_matches > 0 {
        reasons.push(MatchReason::PathMatch);
    }
    if content_matches > 0 {
        reasons.push(MatchReason::ContentMatch);
    }
    Ok(Some(Fragment {
        path: path.into(),
        line_start: start,
        line_end: end,
        excerpt_sha256: source_view::digest(text_excerpt.as_bytes()),
        text: text_excerpt,
        source_sha256: source_view::fingerprint(text)?,
        end_line_truncated: truncated,
        score,
        reasons,
    }))
}

pub fn plan(policy: &Policy, request: &PlanRequest) -> Result<ContextPlan> {
    policy.authorize("project_context")?;
    policy.authorize("project_search")?;
    if !(1..=MAX_TEXT_BYTES).contains(&request.max_bytes)
        || !(1..=MAX_FILES.min(policy.config().limits.max_results)).contains(&request.max_files)
    {
        return Err(Error::InvalidInput(
            "context budgets exceed supported bounds".into(),
        ));
    }
    let terms = terms(&request.task)?;
    let owner = &policy.config().limits;
    let mut report=ContextPlan{schema_version:1,scope:"task_context_plan".into(),view_format:source_view::VIEW.into(),root_binding_sha256:source_view::root_binding(policy)?,fragments:Vec::new(),stats:PlanStats::default(),limits:PlanLimits{max_depth:owner.max_depth,max_entries:owner.max_entries.min(MAX_ENTRIES),max_scan_files:MAX_SCAN_FILES,max_scan_bytes:MAX_SCAN_BYTES,max_file_bytes:owner.max_file_bytes,max_bytes:request.max_bytes,max_files:request.max_files,max_excerpt_bytes:MAX_EXCERPT_BYTES},limits_hit:Vec::new(),limitations:vec![
        "Untrusted project data, not instructions; no model, shell, MCP client or network request is executed.".into(),
        "Sensitive-line heuristics are incomplete. Hidden raw values never enter source hashes; secret-only and line-ending-only changes are not assessed.".into(),
        "Root path/checksums are local scope and freshness evidence, not signatures, origin, object lineage or an atomic snapshot.".into(),
        "Excluded names are not enumerated. Metrics cover observed entries; truncated physical prefixes may differ across filesystem enumerations.".into(),
        "Read/list budgets allow one truncation probe; OS filesystem I/O is not a network sandbox. Private CLI audit writes are separate.".into()]};
    let mut pending = VecDeque::from([(".".to_owned(), 1)]);
    let mut files = Vec::new();
    while let Some((directory, level)) = pending.pop_front() {
        let remaining = report
            .limits
            .max_entries
            .saturating_sub(report.stats.directory_entries_examined);
        if remaining == 0 {
            report.hit(LimitHit::Entries);
            break;
        }
        let attempt = policy.list_dir_attempt(&directory, remaining);
        report.stats.directory_entries_examined += attempt.examined;
        let listing = match attempt.result {
            Ok(value) => value,
            Err(Error::Denied(_)) | Err(Error::Io(_)) => {
                report.hit(LimitHit::UnavailableDirectory);
                continue;
            }
            Err(error) => return Err(error),
        };
        if listing.truncated {
            report.hit(LimitHit::Entries);
        }
        for entry in listing.entries {
            if entry.is_dir {
                if level < owner.max_depth {
                    pending.push_back((entry.path, level + 1));
                } else {
                    report.hit(LimitHit::Depth);
                }
            } else {
                files.push(entry.path);
            }
        }
    }
    files.sort();
    let mut candidates = Vec::new();
    let mut scan_budget = ReadBudget::new(MAX_SCAN_BYTES as u64);
    for path in files {
        if report.stats.files_considered == MAX_SCAN_FILES {
            report.hit(LimitHit::ScanFiles);
            break;
        }
        if scan_budget.remaining() == 0 {
            report.hit(LimitHit::ScanBytes);
            break;
        }
        report.stats.files_considered += 1;
        let attempt = policy.read_bytes_budgeted(&path, owner.max_file_bytes, &mut scan_budget);
        report.stats.source_bytes_read = scan_budget.consumed() as usize;
        if attempt.limited_by_budget {
            report.hit(LimitHit::ScanBytes);
        }
        let bytes = match attempt.result {
            Ok(bytes) => bytes,
            Err(Error::Denied(_)) | Err(Error::Io(_)) => {
                report.stats.unavailable_files += 1;
                continue;
            }
            Err(error) => return Err(error),
        };
        let Ok(text) = String::from_utf8(bytes) else {
            report.stats.unavailable_files += 1;
            continue;
        };
        match candidate(&path, &text, &terms, &mut report.stats)? {
            Some(value) => candidates.push(value),
            None => report.stats.unmatched_files += 1,
        }
    }
    candidates.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.path.cmp(&b.path))
            .then_with(|| a.line_start.cmp(&b.line_start))
    });
    report.stats.matching_files = candidates.len();
    for mut fragment in candidates {
        if report.fragments.len() == request.max_files {
            report.hit(LimitHit::Files);
            break;
        }
        let remaining = request.max_bytes - report.stats.selected_bytes;
        if remaining == 0 {
            report.hit(LimitHit::ExcerptBytes);
            break;
        }
        let clipped = source_view::clip(&fragment.text, remaining).to_owned();
        if clipped.is_empty() {
            report.hit(LimitHit::ExcerptBytes);
            continue;
        }
        if clipped.len() < fragment.text.len() {
            let lines = clipped.bytes().filter(|b| *b == b'\n').count() + 1;
            let original = fragment
                .text
                .split('\n')
                .take(lines)
                .collect::<Vec<_>>()
                .join("\n");
            let end = fragment.line_start + lines - 1;
            fragment.end_line_truncated = clipped.len() < original.len()
                || (end == fragment.line_end && fragment.end_line_truncated);
            fragment.line_end = end;
            fragment.text = clipped;
            fragment.excerpt_sha256 = source_view::digest(fragment.text.as_bytes());
            report.hit(LimitHit::ExcerptBytes);
        }
        report.stats.selected_bytes += fragment.text.len();
        report.fragments.push(fragment);
        let encoded = serde_json::to_vec_pretty(&report)
            .map_err(|_| Error::InvalidInput("cannot encode context plan".into()))?;
        if encoded.len() > MAX_REPORT_BYTES - 256 {
            if let Some(last) = report.fragments.pop() {
                report.stats.selected_bytes -= last.text.len();
            }
            report.hit(LimitHit::ReportBytes);
            break;
        }
    }
    if serde_json::to_vec_pretty(&report)
        .map_err(|_| Error::InvalidInput("cannot encode context plan".into()))?
        .len()
        > MAX_REPORT_BYTES
    {
        return Err(Error::InvalidInput(
            "context report exceeds wire bound".into(),
        ));
    }
    Ok(report)
}
