use anvilyn_core::{Error, Result};
use anvilyn_policy::Policy;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io::ErrorKind;

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Metadata {
    name: Option<String>,
    description: Option<String>,
    license: Option<String>,
    compatibility: Option<String>,
    metadata: Option<BTreeMap<String, String>>,
    #[serde(rename = "allowed-tools")]
    allowed_tools: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Skill {
    pub name: String,
    pub description: String,
    pub path: String,
    pub valid: bool,
    pub errors: Vec<&'static str>,
    pub warnings: Vec<&'static str>,
    pub untrusted: bool,
}

pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
}

/// Parse bounded metadata without returning the instruction body or parser excerpts.
pub(crate) fn parse(text: &str, directory_name: &str, path: &str) -> Skill {
    let mut skill = Skill {
        name: directory_name.into(),
        description: String::new(),
        path: path.into(),
        valid: false,
        errors: Vec::new(),
        warnings: Vec::new(),
        untrusted: true,
    };
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        skill.errors.push("missing YAML frontmatter");
        return skill;
    }
    let mut header = String::new();
    let mut closed = false;
    for line in lines.by_ref() {
        if line == "---" {
            closed = true;
            break;
        }
        if header.len() + line.len() + 1 > 16_384 {
            skill.errors.push("frontmatter exceeds 16 KiB");
            return skill;
        }
        header.push_str(line);
        header.push('\n');
    }
    if !closed {
        skill.errors.push("unterminated YAML frontmatter");
        return skill;
    }
    let metadata = match serde_yaml_ng::from_str::<Metadata>(&header) {
        Ok(m) => m,
        Err(_) => {
            skill
                .errors
                .push("invalid YAML metadata or unsupported field");
            return skill;
        }
    };
    if let Some(name) = metadata.name {
        if valid_name(&name) {
            skill.name = name;
        } else {
            skill
                .errors
                .push("name must be 1–64 lowercase ASCII letters, digits and single hyphens");
        }
    } else {
        skill.errors.push("name is required");
    }
    if skill.name != directory_name {
        skill.errors.push("name must match skill directory");
    }
    match metadata.description {
        Some(d)
            if !d.trim().is_empty()
                && d.chars().count() <= 1024
                && !d.chars().any(|c| c.is_control() && c != '\n' && c != '\t') =>
        {
            skill.description = d
        }
        _ => skill
            .errors
            .push("description must contain 1–1024 characters"),
    }
    if metadata
        .compatibility
        .as_ref()
        .is_some_and(|v| v.chars().count() > 500)
    {
        skill
            .errors
            .push("compatibility must not exceed 500 characters");
    }
    if metadata.license.as_ref().is_some_and(|v| v.len() > 1024)
        || metadata
            .metadata
            .as_ref()
            .is_some_and(|v| v.len() > 64 || v.iter().any(|(k, v)| k.len() > 128 || v.len() > 1024))
    {
        skill
            .errors
            .push("optional metadata exceeds bounded limits");
    }
    if metadata.allowed_tools.is_some() {
        skill
            .warnings
            .push("allowed-tools is untrusted metadata and does not grant ANVILYN permissions");
    }
    let lower = text.to_ascii_lowercase();
    if [
        "curl ",
        "wget ",
        "| sh",
        "| bash",
        "rm -rf",
        "sudo ",
        "powershell",
        "ignore previous",
        "ignore all previous",
        "disable security",
        "exfiltrat",
        "upload secrets",
    ]
    .iter()
    .any(|s| lower.contains(s))
    {
        skill.warnings.push(
            "potentially dangerous instructions detected; owner review is required before use",
        );
    }
    skill.valid = skill.errors.is_empty();
    skill
}

fn discover(policy: &Policy, capability: &str) -> Result<Value> {
    policy.authorize(capability)?;
    if !policy.config().permissions.file_read {
        return Err(Error::Denied("skill discovery requires file_read".into()));
    }
    let limits = &policy.config().limits;
    let mut queue = VecDeque::new();
    for path in &policy.config().skills.paths {
        if directory_exists(policy, path)? {
            queue.push_back((path.clone(), 0_usize));
        }
    }
    let mut visited = BTreeSet::new();
    let mut skills = Vec::new();
    let mut examined = 0;
    let mut truncated = false;
    while let Some((directory, depth)) = queue.pop_front() {
        if !visited.insert(directory.clone()) {
            continue;
        }
        let entries = match policy.list_dir(&directory) {
            Ok(v) => v,
            Err(Error::Io(e)) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        examined += entries.len();
        if examined > limits.max_entries {
            truncated = true;
            break;
        }
        if let Some(entry) = entries
            .iter()
            .find(|e| !e.is_dir && e.path.rsplit('/').next() == Some("SKILL.md"))
        {
            let name = directory.rsplit('/').next().unwrap_or("");
            let text = policy.read_text(&entry.path)?;
            skills.push(parse(&text, name, &entry.path));
            continue;
        }
        for entry in entries {
            if entry.is_dir {
                if depth < limits.max_depth {
                    queue.push_back((entry.path, depth + 1));
                } else {
                    truncated = true;
                }
            }
        }
    }
    let mut names = BTreeMap::new();
    for skill in &skills {
        *names.entry(skill.name.clone()).or_insert(0_usize) += 1;
    }
    let duplicates: Vec<_> = names
        .into_iter()
        .filter_map(|(n, c)| (c > 1).then_some(n))
        .collect();
    for skill in &mut skills {
        if duplicates.contains(&skill.name) {
            skill.errors.push("duplicate skill name");
            skill.valid = false;
        }
    }
    let valid = !truncated && skills.iter().all(|s| s.valid);
    Ok(
        json!({"valid": valid, "skills": skills, "duplicates": duplicates, "truncated": truncated,
        "untrusted": true, "notice": "Skill instructions and scripts are untrusted; ANVILYN never executes them automatically."}),
    )
}

/// List validated metadata and warnings. Instruction bodies are not exposed.
pub fn list(policy: &Policy) -> Result<Value> {
    discover(policy, "skills_list")
}

/// Validate every discovered skill and report duplicate names.
pub fn validate(policy: &Policy) -> Result<Value> {
    discover(policy, "skills_validate")
}

/// Inspect one unambiguous skill's metadata, never its instruction body.
pub fn inspect(policy: &Policy, name: &str) -> Result<Value> {
    if !valid_name(name) {
        return Err(Error::InvalidInput("invalid skill name".into()));
    }
    let value = list(policy)?;
    let matches: Vec<_> = value["skills"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s["name"] == name)
        .collect();
    if matches.len() != 1 {
        return Err(Error::Skill("skill not found or ambiguous".into()));
    }
    Ok(matches[0].clone())
}

// Existence is established through safe parent listings; absent paths are not
// opened because policy intentionally masks missing/unauthorized opens alike.
fn directory_exists(policy: &Policy, path: &str) -> Result<bool> {
    let mut parent = ".".to_string();
    for component in path.split('/') {
        let relative = if parent == "." {
            component.to_string()
        } else {
            format!("{parent}/{component}")
        };
        if !policy
            .list_dir(&parent)?
            .iter()
            .any(|e| e.path == relative && e.is_dir)
        {
            return Ok(false);
        }
        parent = relative;
    }
    Ok(true)
}
