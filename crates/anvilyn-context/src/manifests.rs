use anvilyn_core::Result;
use anvilyn_policy::Policy;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const MANIFESTS: &[(&str, &str)] = &[
    ("Cargo.toml", "Rust"),
    ("package.json", "Node.js"),
    ("pyproject.toml", "Python"),
    ("requirements.txt", "Python"),
    ("setup.py", "Python"),
    ("go.mod", "Go"),
    ("pom.xml", "Java"),
    ("build.gradle", "Java"),
    ("build.gradle.kts", "Java"),
    ("Package.swift", "Swift"),
    ("Gemfile", "Ruby"),
    ("composer.json", "PHP"),
    ("CMakeLists.txt", "C/C++"),
    ("Dockerfile", "Docker"),
    ("deno.json", "Deno"),
];

pub(crate) fn inspect_inner(policy: &Policy) -> Result<Value> {
    let listing = policy.list_dir_bounded(".")?;
    let entries = listing.entries;
    let mut technologies = BTreeSet::new();
    let mut manifests = Vec::new();
    for &(file, technology) in MANIFESTS {
        if !entries
            .iter()
            .any(|entry| !entry.is_dir && entry.path == file)
        {
            continue;
        }
        let text = match policy.read_text(file) {
            Ok(text) => text,
            Err(_) => continue,
        };
        technologies.insert(technology.to_string());
        let package_name = manifest_name(file, &text).and_then(safe_name);
        // Only the existence, technology and a bounded display name cross the boundary.
        manifests.push(json!({"path":file,"technology":technology,"package_name":package_name}));
    }
    Ok(json!({
        "name":safe_name(policy.config().project.name.clone()).unwrap_or_else(|| "project".into()),
        "root":policy.root().to_string_lossy(),
        "technologies":technologies,
        "manifests":manifests,
        "configured_exclusions":policy.config().filesystem.excluded,
        "hard_exclusions_enforced":true,
        "discovery_truncated":listing.truncated,
        "read_only":true,
    }))
}

fn safe_name(name: String) -> Option<String> {
    if name.is_empty()
        || name.len() > 128
        || name.chars().any(char::is_control)
        || super::traversal::sensitive_line(&name)
    {
        None
    } else {
        Some(name)
    }
}

fn manifest_name(file: &str, text: &str) -> Option<String> {
    match file {
        "Cargo.toml" => {
            let value: toml::Value = toml::from_str(text).ok()?;
            value
                .get("package")?
                .get("name")?
                .as_str()
                .map(str::to_string)
        }
        "pyproject.toml" => {
            let value: toml::Value = toml::from_str(text).ok()?;
            value
                .get("project")
                .and_then(|v| v.get("name"))
                .and_then(toml::Value::as_str)
                .or_else(|| value.get("tool")?.get("poetry")?.get("name")?.as_str())
                .map(str::to_string)
        }
        "package.json" | "composer.json" | "deno.json" => {
            let value: Value = serde_json::from_str(text).ok()?;
            value.get("name")?.as_str().map(str::to_string)
        }
        "go.mod" => text.lines().find_map(|line| {
            line.trim()
                .strip_prefix("module ")
                .map(|name| name.trim().to_string())
        }),
        "pom.xml" => text
            .split_once("<artifactId>")?
            .1
            .split_once("</artifactId>")
            .map(|(name, _)| name.trim().to_string()),
        _ => None,
    }
}
