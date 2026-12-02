use anvilyn_core::{Error, Result};
use anvilyn_policy::{Entry, Policy};
use serde_json::{Value, json};
use std::collections::VecDeque;

pub fn tree(policy: &Policy, path: &str, depth: usize) -> Result<Value> {
    policy.authorize("project_tree")?;
    tree_inner(policy, path, depth)
}

pub(crate) fn tree_inner(policy: &Policy, path: &str, depth: usize) -> Result<Value> {
    if depth == 0 || depth > policy.config().limits.max_depth {
        return Err(Error::InvalidInput(
            "depth exceeds configured bounds".into(),
        ));
    }
    let walked = walk(policy, path, depth)?;
    let entries: Vec<Value> = walked
        .entries
        .iter()
        .map(|entry| json!({"path":entry.path,"kind":if entry.is_dir {"directory"} else {"file"}}))
        .collect();
    Ok(json!({"root":path,"entries":entries,"truncated":walked.truncated,"max_depth":depth}))
}

struct Walk {
    entries: Vec<Entry>,
    truncated: bool,
}

fn walk(policy: &Policy, path: &str, depth: usize) -> Result<Walk> {
    let first = policy.list_dir_bounded(path)?;
    let mut pending = VecDeque::from([(path.to_string(), 1)]);
    let mut first_entries = Some(first);
    let mut output = Walk {
        entries: Vec::new(),
        truncated: false,
    };
    let budget = policy.config().limits.max_entries;
    while let Some((directory, level)) = pending.pop_front() {
        if output.entries.len() == budget {
            output.truncated = true;
            break;
        }
        let entries = match first_entries
            .take()
            .map(Ok)
            .unwrap_or_else(|| policy.list_dir_bounded(&directory))
        {
            Ok(entries) => entries,
            Err(Error::Denied(_)) | Err(Error::Io(_)) => {
                output.truncated = true;
                continue;
            }
            Err(error) => return Err(error),
        };
        output.truncated |= entries.truncated;
        for entry in entries.entries {
            if output.entries.len() == budget {
                output.truncated = true;
                return Ok(output);
            }
            if entry.is_dir && level < depth {
                pending.push_back((entry.path.clone(), level + 1));
            } else if entry.is_dir && level == depth {
                output.truncated = true;
            }
            output.entries.push(entry);
        }
    }
    Ok(output)
}

/// Search literal text after secret-line redaction. Files and matches have fixed budgets.
pub fn search(policy: &Policy, path: &str, query: &str, limit: usize) -> Result<Value> {
    policy.authorize("project_search")?;
    if query.trim().is_empty() || query.len() > 256 || query.chars().any(char::is_control) {
        return Err(Error::InvalidInput(
            "query must be 1..256 bytes without control characters".into(),
        ));
    }
    if limit == 0 || limit > policy.config().limits.max_results {
        return Err(Error::InvalidInput(
            "result limit exceeds configured bounds".into(),
        ));
    }
    let walked = walk(policy, path, policy.config().limits.max_depth)?;
    let mut matches = Vec::new();
    let mut skipped_files = 0;
    let mut scanned_files = 0;
    let mut truncated = walked.truncated;
    'files: for entry in walked.entries {
        if entry.is_dir {
            continue;
        }
        let text = match policy.read_text(&entry.path) {
            Ok(text) => text,
            Err(Error::Denied(_)) | Err(Error::InvalidInput(_)) | Err(Error::Io(_)) => {
                skipped_files += 1;
                continue;
            }
            Err(error) => return Err(error),
        };
        scanned_files += 1;
        for (line, content) in text.lines().enumerate() {
            if sensitive_line(content) {
                continue;
            }
            if content.contains(query) {
                if matches.len() == limit {
                    truncated = true;
                    break 'files;
                }
                let excerpt: String = content
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(240)
                    .collect();
                matches.push(json!({"path":entry.path,"line":line+1,"text":excerpt}));
            }
        }
    }
    Ok(
        json!({"matches":matches,"truncated":truncated,"scanned_files":scanned_files,"skipped_files":skipped_files,"secret_lines_omitted":true}),
    )
}

pub(crate) fn sensitive_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    [
        "password",
        "passwd",
        "secret",
        "token",
        "api_key",
        "apikey",
        "api-key",
        "private key",
        "authorization:",
        "bearer ",
    ]
    .iter()
    .any(|word| lower.contains(word))
}
