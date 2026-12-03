//! Central policy and project filesystem boundary.
//!
//! Every file read uses handles opened relative to the owner-approved root.
//! Symbolic links are never followed, including inside the root. This is a
//! capability boundary, not an operating-system sandbox: other code in the
//! process and same-user processes retain their ambient OS permissions.
mod simulation;
use anvilyn_core::{Config, Error, Result, TOOLS};
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Serialize;
pub use simulation::*;
use std::{
    io::Read,
    path::{Component, Path, PathBuf},
    sync::Arc,
};

#[derive(Clone)]
pub struct Policy {
    config: Config,
    dir: Arc<Dir>,
    exclusions: Arc<GlobSet>,
}

/// Capability-gate result only; resource validation and audit still run at invocation.
/// All explanation fields are fixed text and never contain caller input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CapabilityDecision {
    pub allowed: bool,
    pub code: &'static str,
    pub explanation: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub path: String,
    pub is_dir: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct DirectoryListing {
    pub entries: Vec<Entry>,
    pub truncated: bool,
}

impl Policy {
    pub fn new(config: &Config) -> Result<Self> {
        config.validate()?;
        let mut builder = GlobSetBuilder::new();
        for pattern in &config.filesystem.excluded {
            builder.add(
                GlobBuilder::new(pattern)
                    .case_insensitive(true)
                    .build()
                    .map_err(|_| Error::Config("invalid exclusion glob".into()))?,
            );
        }
        let exclusions = builder
            .build()
            .map_err(|_| Error::Config("invalid exclusion set".into()))?;
        let root = config.filesystem.root.canonicalize()?;
        if root != config.filesystem.root {
            return Err(denied());
        }
        // Open each canonical root component without following symbolic links;
        // this also protects initialization from a swapped root/ancestor link.
        let mut volume = PathBuf::new();
        let mut names = Vec::new();
        for component in root.components() {
            match component {
                Component::Prefix(_) | Component::RootDir => volume.push(component.as_os_str()),
                Component::Normal(name) => names.push(name.to_owned()),
                _ => return Err(denied()),
            }
        }
        let mut dir = Dir::open_ambient_dir(volume, ambient_authority())?;
        for name in names {
            dir = dir.open_dir_nofollow(name).map_err(|_| denied())?;
        }
        Ok(Self {
            config: config.clone(),
            dir: Arc::new(dir),
            exclusions: Arc::new(exclusions),
        })
    }

    pub fn root(&self) -> &Path {
        &self.config.filesystem.root
    }
    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn authorize(&self, capability: &str) -> Result<()> {
        if self.explain_capability(capability).allowed {
            Ok(())
        } else {
            Err(denied())
        }
    }

    /// Evaluate the same capability gate used by real invocation, without I/O,
    /// permission changes, approval grants or an implication of resource access.
    pub fn explain_capability(&self, capability: &str) -> CapabilityDecision {
        let (code, explanation) = if !TOOLS.contains(&capability) {
            (
                "unknown_capability",
                "This operation is outside the fixed read-only capability ceiling.",
            )
        } else if !self
            .config
            .permissions
            .capabilities
            .iter()
            .any(|v| v == capability)
        {
            (
                "capability_not_granted",
                "The owner configuration does not grant this capability.",
            )
        } else if (capability.starts_with("project_") || capability.starts_with("skills_"))
            && !self.config.permissions.file_read
        {
            (
                "file_read_disabled",
                "The owner configuration disables project file reads.",
            )
        } else if capability == "git_inspect" && !self.config.permissions.git_inspect {
            (
                "git_inspection_disabled",
                "The owner configuration disables Git inspection.",
            )
        } else {
            (
                "allowed",
                "The capability gate permits this read-only operation; resource validation and audit must still succeed.",
            )
        };
        CapabilityDecision {
            allowed: code == "allowed",
            code,
            explanation,
        }
    }

    /// Check visibility for Git's missing/deleted paths without exposing a read.
    /// Existing components must not be symbolic links; missing components pass.
    pub fn is_visible(&self, path: &str) -> bool {
        if self.allow_read().is_err() {
            return false;
        }
        let Ok(parts) = self.parts(path, false) else {
            return false;
        };
        let Ok(mut dir) = self.dir.try_clone() else {
            return false;
        };
        for (index, part) in parts.iter().enumerate() {
            match dir.symlink_metadata(part) {
                Ok(metadata) if metadata.file_type().is_symlink() => return false,
                Ok(metadata) => {
                    if index + 1 < parts.len() {
                        if !metadata.is_dir() {
                            return false;
                        }
                        let Ok(next) = dir.open_dir_nofollow(part) else {
                            return false;
                        };
                        dir = next;
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return true,
                Err(_) => return false,
            }
        }
        true
    }

    pub fn read_text(&self, path: &str) -> Result<String> {
        String::from_utf8(self.read_bytes(path)?)
            .map_err(|_| Error::InvalidInput("file is not readable UTF-8 text".into()))
    }

    /// Bounded binary access for inspecting untrusted skill assets without executing them.
    pub fn read_bytes(&self, path: &str) -> Result<Vec<u8>> {
        self.allow_read()?;
        let parts = self.parts(path, false)?;
        let (parent, leaf) = self.parent(&parts)?;
        let metadata = parent.symlink_metadata(leaf).map_err(|_| denied())?;
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || metadata.len() > self.config.limits.max_file_bytes
        {
            return Err(denied());
        }
        // Nonblocking mode prevents a concurrently swapped FIFO from hanging.
        let mut options = OpenOptions::new();
        options.read(true).follow(FollowSymlinks::No).nonblock(true);
        let file = parent.open_with(leaf, &options).map_err(|_| denied())?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.len() > self.config.limits.max_file_bytes {
            return Err(denied());
        }
        let mut bytes = Vec::new();
        file.take(self.config.limits.max_file_bytes + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > self.config.limits.max_file_bytes {
            return Err(denied());
        }
        Ok(bytes)
    }

    /// Strict listing refuses to return an incomplete snapshot.
    pub fn list_dir(&self, path: &str) -> Result<Vec<Entry>> {
        let listing = self.list_dir_bounded(path)?;
        if listing.truncated {
            return Err(Error::InvalidInput("directory entry limit exceeded".into()));
        }
        Ok(listing.entries)
    }

    /// Returns a bounded prefix, sorted by path, with explicit truncation.
    /// At most max_entries+1 physical entries are examined, including exclusions.
    pub fn list_dir_bounded(&self, path: &str) -> Result<DirectoryListing> {
        self.allow_read()?;
        let parts = self.parts(path, true)?;
        let mut dir = self.dir.try_clone()?;
        for part in &parts {
            dir = dir.open_dir_nofollow(part).map_err(|_| denied())?;
        }
        let mut entries = Vec::new();
        let mut truncated = false;
        for (examined, entry) in dir.entries()?.enumerate() {
            if examined >= self.config.limits.max_entries {
                truncated = true;
                break;
            }
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let relative = if parts.is_empty() {
                name.to_owned()
            } else {
                format!("{}/{}", parts.join("/"), name)
            };
            if self.parts(&relative, false).is_err() {
                continue;
            }
            let file_type = entry.file_type()?;
            if file_type.is_symlink() || (!file_type.is_file() && !file_type.is_dir()) {
                continue;
            }
            entries.push(Entry {
                path: relative,
                is_dir: file_type.is_dir(),
            });
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(DirectoryListing { entries, truncated })
    }

    fn allow_read(&self) -> Result<()> {
        if self.config.permissions.file_read {
            Ok(())
        } else {
            Err(denied())
        }
    }

    fn parent<'a>(&self, parts: &[&'a str]) -> Result<(Dir, &'a str)> {
        let (leaf, parents) = parts.split_last().ok_or_else(denied)?;
        let mut dir = self.dir.try_clone()?;
        for parent in parents {
            dir = dir.open_dir_nofollow(parent).map_err(|_| denied())?;
        }
        Ok((dir, leaf))
    }

    fn parts<'a>(&self, path: &'a str, allow_root: bool) -> Result<Vec<&'a str>> {
        if path == "." && allow_root {
            return Ok(Vec::new());
        }
        if path.is_empty()
            || path.len() > 4096
            || path.contains(['\\', ':'])
            || path.chars().any(char::is_control)
        {
            return Err(denied());
        }
        let parts: Vec<_> = path.split('/').collect();
        let mut prefix = String::new();
        for part in &parts {
            if part.is_empty()
                || *part == "."
                || *part == ".."
                || part.ends_with([' ', '.'])
                || sensitive(part)
            {
                return Err(denied());
            }
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(part);
            if self.exclusions.is_match(part) || self.exclusions.is_match(&prefix) {
                return Err(denied());
            }
        }
        Ok(parts)
    }
}

fn denied() -> Error {
    Error::Denied("path or capability is outside the read-only policy".into())
}

fn sensitive(component: &str) -> bool {
    let name = component.to_ascii_lowercase();
    if name.starts_with(".env")
        || name.starts_with("credentials")
        || name.starts_with("id_rsa")
        || name.starts_with("id_ed25519")
        || name.starts_with("id_ecdsa")
    {
        return true;
    }
    if [
        ".git",
        ".anvilyn",
        ".ssh",
        ".aws",
        ".azure",
        ".gnupg",
        ".kube",
        ".config",
        ".codex",
        "secrets",
        "secret",
        "credentials",
        "node_modules",
        "target",
        "work",
        "outputs",
        ".venv",
        "venv",
        "__pycache__",
        ".cache",
        ".ds_store",
        ".netrc",
        ".npmrc",
        ".pypirc",
        ".git-credentials",
        "auth.json",
        "token.json",
        "tokens.json",
        "shadow",
        "passwd",
    ]
    .contains(&name.as_str())
    {
        return true;
    }
    if [
        ".pem",
        ".key",
        ".p12",
        ".pfx",
        ".keystore",
        ".sqlite",
        ".sqlite3",
        ".db",
    ]
    .iter()
    .any(|suffix| name.ends_with(suffix))
    {
        return true;
    }
    let stem = name.split('.').next().unwrap_or("");
    [
        "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
        "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
    ]
    .contains(&stem)
}
