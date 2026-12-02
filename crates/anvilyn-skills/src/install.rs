use crate::discovery::{parse, valid_name};
use anvilyn_core::{Error, Result};
use anvilyn_policy::Policy;
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use cap_std::fs::{Dir, OpenOptions};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path};

pub(crate) const RECEIPT: &str = ".anvilyn-install.json";
const TOTAL_BYTES: usize = 8 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u8,
    source_kind: String,
    revision: Option<String>,
    hashes: BTreeMap<String, String>,
}

pub(crate) fn safe_component(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !name.is_empty()
        && name.len() <= 255
        && name != "."
        && name != ".."
        && !name.chars().any(|c| c.is_control() || "/\\:".contains(c))
        && !name.ends_with(['.', ' '])
        && ![
            ".git",
            ".anvilyn",
            RECEIPT,
            "secrets",
            "credentials",
            "node_modules",
            "target",
            ".ssh",
            ".aws",
            ".gnupg",
        ]
        .contains(&lower.as_str())
        && !lower.starts_with(".env")
        && !lower.contains("credential")
        && ![".pem", ".key", ".p12", ".pfx", ".jks"]
            .iter()
            .any(|suffix| lower.ends_with(suffix))
        && !["id_rsa", "id_ed25519", "id_dsa", "id_ecdsa"].contains(&lower.as_str())
        && ![
            "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "lpt1", "lpt2",
        ]
        .contains(&lower.trim_end_matches('.'))
}

pub(crate) fn safe_relative(path: &str, max_depth: usize) -> bool {
    path.split('/').count() <= max_depth + 1
        && path.split('/').all(safe_component)
        && Path::new(path)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn open_source(source: &Path) -> Result<Dir> {
    let metadata = std::fs::symlink_metadata(source)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(Error::Skill("source must be a real directory".into()));
    }
    let parent = source
        .parent()
        .ok_or_else(|| Error::InvalidInput("source requires a parent directory".into()))?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    }
    .canonicalize()?;
    let name = source
        .file_name()
        .ok_or_else(|| Error::InvalidInput("source requires a directory name".into()))?;
    let parent = open_canonical_dir(&parent)?;
    Ok(parent.open_dir_nofollow(name)?)
}

struct SnapshotBudget {
    entries: usize,
    bytes: usize,
    destination_name: String,
}

fn collect(
    dir: &Dir,
    prefix: &str,
    depth: usize,
    policy: &Policy,
    files: &mut BTreeMap<String, Vec<u8>>,
    budget: &mut SnapshotBudget,
) -> Result<()> {
    let limits = &policy.config().limits;
    if depth > limits.max_depth {
        return Err(Error::Skill("skill exceeds depth limit".into()));
    }
    for entry in dir.entries()? {
        budget.entries += 1;
        if budget.entries > limits.max_entries {
            return Err(Error::Skill("skill exceeds entry limit".into()));
        }
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| Error::Skill("non-UTF-8 skill path".into()))?;
        if !safe_component(&name) {
            return Err(Error::Skill("excluded or nonportable skill path".into()));
        }
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if !policy.is_visible(&format!("skills/{}/{}", budget.destination_name, path)) {
            return Err(Error::Denied(
                "skill file is excluded by project policy".into(),
            ));
        }
        let meta = dir.symlink_metadata(&name)?;
        if meta.file_type().is_symlink() {
            return Err(Error::Skill("skill symlinks are not allowed".into()));
        }
        if meta.is_dir() {
            let child = dir.open_dir_nofollow(&name)?;
            collect(&child, &path, depth + 1, policy, files, budget)?;
        } else if meta.is_file() {
            let mut options = OpenOptions::new();
            options.read(true).follow(FollowSymlinks::No).nonblock(true);
            let file = dir.open_with(&name, &options)?;
            let current = file.metadata()?;
            if !current.is_file() || current.len() > limits.max_file_bytes {
                return Err(Error::Skill("nonregular or oversized skill file".into()));
            }
            let mut bytes = Vec::new();
            file.take(limits.max_file_bytes + 1)
                .read_to_end(&mut bytes)?;
            if bytes.len() as u64 > limits.max_file_bytes {
                return Err(Error::Skill("skill file grew beyond limit".into()));
            }
            budget.bytes += bytes.len();
            if budget.bytes > TOTAL_BYTES {
                return Err(Error::Skill("skill exceeds total byte limit".into()));
            }
            files.insert(path, bytes);
        } else {
            return Err(Error::Skill(
                "special files are not allowed in skills".into(),
            ));
        }
    }
    Ok(())
}

pub(crate) fn snapshot(source: &Path, policy: &Policy) -> Result<BTreeMap<String, Vec<u8>>> {
    let dir = open_source(source)?;
    let mut files = BTreeMap::new();
    let name = source
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| Error::Skill("invalid source directory name".into()))?;
    if !valid_name(name) {
        return Err(Error::Skill("invalid source directory name".into()));
    }
    let mut budget = SnapshotBudget {
        entries: 0,
        bytes: 0,
        destination_name: name.into(),
    };
    collect(&dir, "", 0, policy, &mut files, &mut budget)?;
    Ok(files)
}

pub(crate) fn install_snapshot(
    policy: &Policy,
    files: BTreeMap<String, Vec<u8>>,
    expected_name: Option<&str>,
    source_kind: &str,
    revision: Option<&str>,
) -> Result<Value> {
    let bytes = files
        .get("SKILL.md")
        .ok_or_else(|| Error::Skill("source must have a root SKILL.md".into()))?;
    let text =
        std::str::from_utf8(bytes).map_err(|_| Error::Skill("SKILL.md must be UTF-8".into()))?;
    // First parse to obtain the name; require a second parse against the owner-selected source directory.
    let mut skill = parse(text, "", "SKILL.md");
    let name = skill.name.clone();
    if !valid_name(&name) {
        return Err(Error::Skill("invalid skill name".into()));
    }
    skill = parse(text, expected_name.unwrap_or(&name), "SKILL.md");
    if !skill.valid {
        return Err(Error::Skill("skill metadata is invalid".into()));
    }
    // Validate every path and receipt size before creating any destination.
    let mut hashes = BTreeMap::new();
    for (path, bytes) in &files {
        if !safe_relative(path, policy.config().limits.max_depth)
            || !policy.is_visible(&format!("skills/{name}/{path}"))
        {
            return Err(Error::Denied(
                "skill path is excluded by project policy".into(),
            ));
        }
        hashes.insert(path.clone(), digest(bytes));
    }
    let receipt = Receipt {
        version: 1,
        source_kind: source_kind.into(),
        revision: revision.map(str::to_owned),
        hashes,
    };
    let receipt_bytes = serde_json::to_vec(&receipt)
        .map_err(|_| Error::Skill("could not encode installation receipt".into()))?;
    if receipt_bytes.len() as u64 > policy.config().limits.max_file_bytes {
        return Err(Error::Skill(
            "installation receipt exceeds file size limit".into(),
        ));
    }
    let root = open_canonical_dir(policy.root())?;
    match root.create_dir("skills") {
        Ok(()) => (),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.into()),
    }
    let destination_parent = root.open_dir_nofollow("skills")?;
    // Exclusive directory creation refuses every existing destination, including empty directories.
    destination_parent
        .create_dir(&name)
        .map_err(|_| Error::Skill("destination exists or cannot be created".into()))?;
    let destination = destination_parent.open_dir_nofollow(&name)?;
    for (path, bytes) in &files {
        let mut parent = destination.try_clone()?;
        let components: Vec<_> = path.split('/').collect();
        for component in &components[..components.len() - 1] {
            match parent.create_dir(component) {
                Ok(()) => (),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e.into()),
            }
            parent = parent.open_dir_nofollow(component)?;
        }
        let mut options = OpenOptions::new();
        options
            .write(true)
            .create_new(true)
            .follow(FollowSymlinks::No);
        let mut file = parent.open_with(components[components.len() - 1], &options)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create_new(true)
        .follow(FollowSymlinks::No);
    let mut file = destination.open_with(RECEIPT, &options)?;
    file.write_all(&receipt_bytes)?;
    file.sync_all()?;
    Ok(
        json!({"installed": name, "source_kind": source_kind, "revision": revision, "warnings": skill.warnings,
        "untrusted": true, "scripts_executed": false}),
    )
}

/// Install a bounded local snapshot after explicit owner consent. This is never exposed through MCP.
pub fn install_local(policy: &Policy, source: &Path, allow_write: bool) -> Result<Value> {
    if !allow_write {
        return Err(Error::Denied(
            "owner --allow-write is required for installation".into(),
        ));
    }
    let files = snapshot(source, policy)?;
    let name = source
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| Error::Skill("source name must be UTF-8".into()))?;
    install_snapshot(policy, files, Some(name), "local", None)
}

/// Check receipts against current local bytes. Never fetches or contacts remote services.
pub fn updates(policy: &Policy) -> Result<Value> {
    let catalog = crate::list(policy)?;
    let mut results = Vec::new();
    for skill in catalog["skills"].as_array().into_iter().flatten() {
        let Some(path) = skill["path"]
            .as_str()
            .and_then(|p| p.strip_suffix("/SKILL.md"))
        else {
            continue;
        };
        let receipt_path = format!("{path}/{RECEIPT}");
        if !policy
            .list_dir(path)?
            .iter()
            .any(|e| e.path == receipt_path && !e.is_dir)
        {
            continue;
        }
        let text = match policy.read_text(&receipt_path) {
            Ok(text) => text,
            Err(Error::Io(e)) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        let receipt = decode_receipt(policy, path, &text)?;
        let mut changed = false;
        for (relative, expected) in &receipt.hashes {
            match policy.read_bytes(&format!("{path}/{relative}")) {
                Ok(content) => {
                    if digest(&content) != *expected {
                        changed = true;
                    }
                }
                Err(_) => changed = true,
            }
        }
        let mut pending = vec![(path.to_string(), 0_usize)];
        let mut examined = 0;
        while let Some((directory, depth)) = pending.pop() {
            for entry in policy.list_dir(&directory)? {
                examined += 1;
                if examined > policy.config().limits.max_entries {
                    return Err(Error::Skill("installed skill exceeds entry limit".into()));
                }
                if entry.is_dir {
                    if depth >= policy.config().limits.max_depth {
                        return Err(Error::Skill("installed skill exceeds depth limit".into()));
                    }
                    pending.push((entry.path, depth + 1));
                } else if entry.path != receipt_path {
                    let relative = entry
                        .path
                        .strip_prefix(&format!("{path}/"))
                        .ok_or_else(|| Error::Skill("invalid installed skill path".into()))?;
                    if !receipt.hashes.contains_key(relative) {
                        changed = true;
                    }
                }
            }
        }
        results.push(
            json!({"name": skill["name"], "changed": changed, "source_kind": receipt.source_kind,
            "revision": receipt.revision, "remote_checked": false}),
        );
    }
    Ok(
        json!({"skills": results, "remote_checked": false, "notice": "Only local installed content is checked; immutable Git pins are never advanced automatically."}),
    )
}

fn decode_receipt(policy: &Policy, installation: &str, text: &str) -> Result<Receipt> {
    let receipt: Receipt = serde_json::from_str(text)
        .map_err(|_| Error::Skill("invalid installation receipt".into()))?;
    if receipt.version != 1
        || receipt.hashes.len() > policy.config().limits.max_entries
        || !receipt.hashes.contains_key("SKILL.md")
        || !["local", "git"].contains(&receipt.source_kind.as_str())
        || receipt
            .revision
            .as_ref()
            .is_some_and(|r| r.len() != 40 || !r.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(Error::Skill("invalid installation receipt limits".into()));
    }
    for (relative, expected) in &receipt.hashes {
        if !safe_relative(relative, policy.config().limits.max_depth)
            || expected.len() != 64
            || !expected.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(Error::Skill("invalid receipt path or hash".into()));
        }
        if !policy.is_visible(&format!("{installation}/{relative}")) {
            return Err(Error::Denied(
                "receipt contains a path excluded by project policy".into(),
            ));
        }
    }
    Ok(receipt)
}

/// Compare an explicitly owner-selected local source with the installation baseline.
/// This read-only owner API is never exposed through MCP and never fetches updates.
pub fn updates_from_local(policy: &Policy, source: &Path) -> Result<Value> {
    policy.authorize("skills_list")?;
    let files = snapshot(source, policy)?;
    let name = source
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| Error::Skill("source directory name must be UTF-8".into()))?;
    let body = files
        .get("SKILL.md")
        .ok_or_else(|| Error::Skill("source must have a root SKILL.md".into()))?;
    let body =
        std::str::from_utf8(body).map_err(|_| Error::Skill("SKILL.md must be UTF-8".into()))?;
    let metadata = parse(body, name, "SKILL.md");
    if !metadata.valid {
        return Err(Error::Skill(
            "offered source skill metadata is invalid".into(),
        ));
    }
    let installation = format!("skills/{name}");
    let text = policy.read_text(&format!("{installation}/{RECEIPT}"))?;
    let receipt = decode_receipt(policy, &installation, &text)?;
    let offered: BTreeMap<_, _> = files
        .into_iter()
        .map(|(path, bytes)| (path, digest(&bytes)))
        .collect();
    let mut changed = Vec::new();
    let mut added = Vec::new();
    let mut removed = Vec::new();
    for (path, hash) in &offered {
        match receipt.hashes.get(path) {
            Some(baseline) if baseline != hash => changed.push(path.clone()),
            None => added.push(path.clone()),
            _ => (),
        }
    }
    for path in receipt.hashes.keys() {
        if !offered.contains_key(path) {
            removed.push(path.clone());
        }
    }
    let counts = json!({"changed": changed.len(), "added": added.len(), "removed": removed.len()});
    let update_available = !changed.is_empty() || !added.is_empty() || !removed.is_empty();
    let limit = policy.config().limits.max_results;
    let truncated = changed.len() > limit || added.len() > limit || removed.len() > limit;
    changed.truncate(limit);
    added.truncate(limit);
    removed.truncate(limit);
    Ok(
        json!({"name":name,"update_available":update_available,"changed":changed,"added":added,"removed":removed,
        "counts":counts,"truncated":truncated,"baseline":"installed_receipt","remote_checked":false,"untrusted":true,
        "notice":"Comparison only; installed files are unchanged and no source scripts are executed."}),
    )
}

// Open each canonical component without following a potentially swapped symlink.
fn open_canonical_dir(path: &Path) -> Result<Dir> {
    let mut volume = std::path::PathBuf::new();
    let mut names = Vec::new();
    for component in path.components() {
        match component {
            Component::RootDir | Component::Prefix(_) => volume.push(component.as_os_str()),
            Component::Normal(name) => names.push(name.to_owned()),
            _ => return Err(Error::Skill("noncanonical installation directory".into())),
        }
    }
    let mut dir = Dir::open_ambient_dir(volume, cap_std::ambient_authority())?;
    for name in names {
        dir = dir.open_dir_nofollow(name)?;
    }
    Ok(dir)
}
