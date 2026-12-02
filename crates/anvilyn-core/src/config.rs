use crate::{Error, Result, TOOLS};
use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    path::{Component, Path, PathBuf},
};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub project: ProjectConfig,
    pub filesystem: FilesystemConfig,
    pub permissions: PermissionsConfig,
    pub approval: ApprovalConfig,
    pub limits: LimitsConfig,
    pub skills: SkillsConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProjectConfig {
    pub name: String,
    pub profile: String,
}
impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: "project".into(),
            profile: "development".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FilesystemConfig {
    pub root: PathBuf,
    pub read_only: bool,
    pub excluded: Vec<String>,
}
impl Default for FilesystemConfig {
    fn default() -> Self {
        Self {
            root: PathBuf::from("."),
            read_only: true,
            excluded: vec![],
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PermissionsConfig {
    pub file_read: bool,
    pub file_write: bool,
    pub git_inspect: bool,
    pub git_commit: bool,
    pub shell_execution: bool,
    pub network_access: bool,
    pub capabilities: Vec<String>,
}
impl Default for PermissionsConfig {
    fn default() -> Self {
        Self {
            file_read: true,
            file_write: false,
            git_inspect: true,
            git_commit: false,
            shell_execution: false,
            network_access: false,
            capabilities: TOOLS.into_iter().map(String::from).collect(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ApprovalConfig {
    pub require_before_write: bool,
    pub require_before_execute: bool,
}
impl Default for ApprovalConfig {
    fn default() -> Self {
        Self {
            require_before_write: true,
            require_before_execute: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LimitsConfig {
    pub max_depth: usize,
    pub max_entries: usize,
    pub max_file_bytes: u64,
    pub max_results: usize,
}
impl Default for LimitsConfig {
    fn default() -> Self {
        Self {
            max_depth: 6,
            max_entries: 1000,
            max_file_bytes: 262_144,
            max_results: 100,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SkillsConfig {
    pub paths: Vec<String>,
}
impl Default for SkillsConfig {
    fn default() -> Self {
        Self {
            paths: vec![
                "skills".into(),
                ".agents/skills".into(),
                ".claude/skills".into(),
            ],
        }
    }
}

impl Config {
    /// The owner supplies the ambient root. All later project access is capability-relative.
    pub fn default_at(root: &Path) -> Result<Self> {
        let mut config = Self::default();
        config.filesystem.root = root.canonicalize()?;
        config.project.name = root
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("project")
            .to_owned();
        config.validate()?;
        Ok(config)
    }

    /// Root authority is the configuration's directory; configuration may only narrow it.
    pub fn load(path: &Path) -> Result<Self> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let base = parent
            .canonicalize()
            .map_err(|_| Error::Config("configuration directory is unavailable".into()))?;
        let mut input = String::new();
        let directory = Dir::open_ambient_dir(&base, ambient_authority())
            .map_err(|_| Error::Config("cannot open configuration directory".into()))?;
        let filename = path
            .file_name()
            .ok_or_else(|| Error::Config("configuration filename is required".into()))?;
        let mut options = OpenOptions::new();
        options.read(true).follow(FollowSymlinks::No).nonblock(true);
        let file = directory.open_with(filename, &options).map_err(|_| {
            Error::Config(
                "configuration must be a readable regular file without symbolic links".into(),
            )
        })?;
        if !file.metadata()?.is_file() || file.metadata()?.len() > 65_536 {
            return Err(Error::Config(
                "configuration must be a regular file of at most 64 KiB".into(),
            ));
        }
        file.take(65_537)
            .read_to_string(&mut input)
            .map_err(|_| Error::Config("cannot read configuration text".into()))?;
        if input.len() > 65_536 {
            return Err(Error::Config("configuration is too large".into()));
        }
        let mut config: Self = toml::from_str(&input).map_err(|_| {
            Error::Config("malformed TOML or unsupported configuration field/type".into())
        })?;
        if config
            .filesystem
            .root
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(Error::Config(
                "project root cannot contain parent traversal".into(),
            ));
        }
        let root = if config.filesystem.root.is_absolute() {
            config.filesystem.root.clone()
        } else {
            base.join(&config.filesystem.root)
        };
        config.filesystem.root = root
            .canonicalize()
            .map_err(|_| Error::Config("project root is unavailable".into()))?;
        if !config.filesystem.root.starts_with(&base) {
            return Err(Error::Config(
                "project root must remain inside configuration directory".into(),
            ));
        }
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        let p = &self.permissions;
        if !self.filesystem.read_only
            || p.file_write
            || p.git_commit
            || p.shell_execution
            || p.network_access
        {
            return Err(Error::Config(
                "v0.1 only permits read-only local capabilities".into(),
            ));
        }
        if !self.approval.require_before_write || !self.approval.require_before_execute {
            return Err(Error::Config(
                "approval requirements cannot be disabled".into(),
            ));
        }
        if !self.filesystem.root.is_absolute() || !self.filesystem.root.is_dir() {
            return Err(Error::Config(
                "project root must be an existing absolute directory".into(),
            ));
        }
        for value in [&self.project.name, &self.project.profile] {
            if value.is_empty() || value.len() > 128 || value.chars().any(char::is_control) {
                return Err(Error::Config(
                    "project name/profile must contain 1–128 printable bytes".into(),
                ));
            }
        }
        if p.capabilities.len() > TOOLS.len()
            || p.capabilities.iter().any(|v| !TOOLS.contains(&v.as_str()))
        {
            return Err(Error::Config(
                "unknown or excessive capability allowlist".into(),
            ));
        }
        let mut seen = std::collections::HashSet::new();
        if p.capabilities.iter().any(|v| !seen.insert(v)) {
            return Err(Error::Config("duplicate capability in allowlist".into()));
        }
        let l = &self.limits;
        if !(1..=12).contains(&l.max_depth)
            || !(1..=10_000).contains(&l.max_entries)
            || !(1..=1_048_576).contains(&l.max_file_bytes)
            || !(1..=200).contains(&l.max_results)
        {
            return Err(Error::Config(
                "traversal/read/result limits exceed supported bounds".into(),
            ));
        }
        if self.filesystem.excluded.len() > 256
            || self
                .filesystem
                .excluded
                .iter()
                .any(|v| v.is_empty() || v.len() > 256 || v.chars().any(char::is_control))
        {
            return Err(Error::Config("invalid exclusion list".into()));
        }
        if self.skills.paths.len() > 16
            || self.skills.paths.iter().any(|v| {
                v.is_empty()
                    || v.len() > 1024
                    || v.contains('\\')
                    || v.chars().any(char::is_control)
                    || Path::new(v)
                        .components()
                        .any(|c| !matches!(c, Component::Normal(_)))
            })
        {
            return Err(Error::Config(
                "skill discovery paths must be bounded relative directories".into(),
            ));
        }
        Ok(())
    }
}
