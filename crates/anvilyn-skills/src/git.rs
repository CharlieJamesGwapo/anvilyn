use crate::install::{install_snapshot, safe_relative};
use anvilyn_core::{Error, Result, resolve_git_executable};
use anvilyn_policy::Policy;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const MAX_FETCH_BYTES: u64 = 64 * 1024 * 1024;
const MAX_SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;

fn safe_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if url.len() > 2048
        || url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "@%?#\\".contains(c))
    {
        return false;
    }
    let Some((authority, path)) = rest.split_once('/') else {
        return false;
    };
    let host = authority.split(':').next().unwrap_or("");
    if host.is_empty()
        || host.starts_with('.')
        || host.ends_with('.')
        || path.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return false;
    }
    if let Some((_, port)) = authority.split_once(':')
        && port.parse::<u16>().ok().is_none_or(|p| p == 0)
    {
        return false;
    }
    !path
        .split('/')
        .any(|p| p.is_empty() || p == "." || p == "..")
}

fn revision_valid(revision: &str) -> bool {
    revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit())
}

// Inspect only bounded metadata while a fetch is running. This is a disk budget,
// not an exact network byte limit: the subprocess can write between polls.
fn disk_budget(root: &Path) -> bool {
    let mut queue = vec![root.to_path_buf()];
    let mut count = 0;
    let mut bytes = 0_u64;
    while let Some(dir) = queue.pop() {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return false;
        };
        for entry in entries {
            count += 1;
            if count > 10_000 {
                return false;
            }
            let Ok(entry) = entry else {
                return false;
            };
            let Ok(metadata) = entry.path().symlink_metadata() else {
                return false;
            };
            if metadata.file_type().is_symlink() {
                return false;
            }
            if metadata.is_dir() {
                queue.push(entry.path());
            } else {
                bytes = bytes.saturating_add(metadata.len());
            }
            if bytes > MAX_FETCH_BYTES {
                return false;
            }
        }
    }
    true
}

fn read_bounded(reader: impl Read, max: usize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(max as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn run_git(
    project_root: &Path,
    directory: &Path,
    args: &[&str],
    max_output: usize,
    monitor_disk: bool,
) -> Result<Vec<u8>> {
    let executable = resolve_git_executable(&[project_root, directory])?;
    let project_root = project_root.canonicalize()?;
    let directory_root = directory.canonicalize()?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<PathBuf> = std::env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .filter_map(|p| p.canonicalize().ok())
        .filter(|p| !p.starts_with(&project_root) && !p.starts_with(&directory_root))
        .collect();
    if let Some(parent) = executable.parent() {
        paths.insert(0, parent.to_path_buf());
    }
    #[cfg(unix)]
    for standard in ["/usr/bin", "/bin"] {
        paths.push(PathBuf::from(standard));
    }
    let path = std::env::join_paths(paths)
        .map_err(|_| Error::Git("unusable Git executable path".into()))?;
    let mut command = Command::new(executable);
    command
        .env_clear()
        .env("PATH", path)
        .env("HOME", directory)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ALLOW_PROTOCOL", "https")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("LC_ALL", "C")
        .arg("--no-pager")
        .arg("-C")
        .arg(directory)
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.untrackedCache=false",
            "-c",
            "credential.helper=",
            "-c",
            "credential.interactive=false",
            "-c",
            "http.followRedirects=false",
            "-c",
            "http.lowSpeedLimit=1",
            "-c",
            "http.lowSpeedTime=10",
            "-c",
            "maintenance.auto=false",
            "-c",
            "gc.auto=0",
            "-c",
            "init.templateDir=",
        ])
        .arg("-c")
        .arg(format!(
            "core.hooksPath={}",
            directory.join(".anvilyn-no-hooks").display()
        ))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    for key in ["SystemRoot", "WINDIR"] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command
        .spawn()
        .map_err(|_| Error::Git("Git executable is unavailable".into()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| Error::Git("Git output unavailable".into()))?;
    let reader = thread::spawn(move || read_bounded(stdout, max_output));
    let start = Instant::now();
    let mut terminated = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => (),
            Err(_) => {
                terminated = true;
                break None;
            }
        }
        if start.elapsed() > Duration::from_secs(30) || (monitor_disk && !disk_budget(directory)) {
            terminated = true;
            break None;
        }
        thread::sleep(Duration::from_millis(20));
    };
    if terminated {
        #[cfg(unix)]
        {
            // Git can spawn HTTPS helpers. Kill its private process group, then reap.
            let _ = Command::new("/bin/kill")
                .arg("-KILL")
                .arg(format!("-{}", child.id()))
                .status();
        }
        #[cfg(windows)]
        {
            // Resolve the native cleanup utility absolutely as well; Windows
            // must never search the project working directory for taskkill.exe.
            if let Some(utility) = std::env::var_os("SystemRoot")
                .map(|root| PathBuf::from(root).join("System32").join("taskkill.exe"))
                .and_then(|path| path.canonicalize().ok())
                .filter(|path| {
                    !path.starts_with(&project_root) && !path.starts_with(&directory_root)
                })
            {
                let _ = Command::new(utility)
                    .args(["/F", "/T", "/PID", &child.id().to_string()])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    let bytes = reader
        .join()
        .map_err(|_| Error::Git("Git output reader failed".into()))?
        .map_err(|_| Error::Git("Git output read failed".into()))?;
    if terminated || bytes.len() > max_output || status.is_none_or(|s| !s.success()) {
        return Err(Error::Git(
            "Git command failed or exceeded limits; generated fetch cache retained".into(),
        ));
    }
    Ok(bytes)
}

fn snapshot_git(
    policy: &Policy,
    repository: &Path,
    revision: &str,
) -> Result<BTreeMap<String, Vec<u8>>> {
    if !revision_valid(revision) {
        return Err(Error::InvalidInput(
            "a full 40-character commit pin is required".into(),
        ));
    }
    let object_type = run_git(
        policy.root(),
        repository,
        &["cat-file", "-t", revision],
        32,
        false,
    )?;
    if object_type != b"commit\n" {
        return Err(Error::Skill("revision must identify a commit".into()));
    }
    let output = run_git(
        policy.root(),
        repository,
        &["ls-tree", "-r", "--full-tree", "-z", revision],
        policy.config().limits.max_entries.saturating_mul(4352),
        false,
    )?;
    let mut files = BTreeMap::new();
    let mut bytes_total = 0;
    for row in output.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        if files.len() >= policy.config().limits.max_entries {
            return Err(Error::Skill("Git skill exceeds entry limit".into()));
        }
        let tab = row
            .iter()
            .position(|b| *b == b'\t')
            .ok_or_else(|| Error::Git("invalid Git tree output".into()))?;
        let (metadata, path) = (&row[..tab], &row[tab + 1..]);
        let metadata =
            std::str::from_utf8(metadata).map_err(|_| Error::Git("invalid Git metadata".into()))?;
        let path = std::str::from_utf8(path)
            .map_err(|_| Error::Skill("skill paths must be UTF-8".into()))?;
        let fields: Vec<_> = metadata.split(' ').collect();
        if fields.len() != 3
            || !["100644", "100755"].contains(&fields[0])
            || fields[1] != "blob"
            || !revision_valid(fields[2])
            || !safe_relative(path, policy.config().limits.max_depth)
        {
            return Err(Error::Skill(
                "Git skill contains unsafe paths, symlinks or submodules".into(),
            ));
        }
        if !policy.is_visible(&format!("skills/remote-skill/{path}")) {
            return Err(Error::Denied(
                "Git skill file is excluded by project policy".into(),
            ));
        }
        let size = run_git(
            policy.root(),
            repository,
            &["cat-file", "-s", fields[2]],
            32,
            false,
        )?;
        let size = std::str::from_utf8(&size)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .ok_or_else(|| Error::Git("invalid Git blob size".into()))?;
        if size > policy.config().limits.max_file_bytes {
            return Err(Error::Skill("Git blob exceeds file limit".into()));
        }
        let bytes = run_git(
            policy.root(),
            repository,
            &["cat-file", "blob", fields[2]],
            policy.config().limits.max_file_bytes as usize,
            false,
        )?;
        bytes_total += bytes.len();
        if bytes_total > MAX_SNAPSHOT_BYTES {
            return Err(Error::Skill("Git skill exceeds total byte limit".into()));
        }
        if files.insert(path.into(), bytes).is_some() {
            return Err(Error::Skill("duplicate Git tree path".into()));
        }
    }
    Ok(files)
}

/// Fetch only a caller-selected immutable commit from credential-free HTTPS.
/// No checkout, hooks, filters, submodules or skill scripts are executed.
/// Generated fetch caches are retained to honor the repository deletion policy.
pub fn install_git(
    policy: &Policy,
    url: &str,
    revision: &str,
    allow_write: bool,
    allow_network: bool,
) -> Result<Value> {
    if !allow_write || !allow_network {
        return Err(Error::Denied(
            "owner --allow-write and --allow-network are required".into(),
        ));
    }
    if !safe_url(url) || !revision_valid(revision) {
        return Err(Error::InvalidInput(
            "a credential-free HTTPS URL and full 40-character commit pin are required".into(),
        ));
    }
    let cache = tempfile::Builder::new()
        .prefix("anvilyn-fetch-")
        .tempdir()?
        .keep();
    run_git(policy.root(), &cache, &["init", "--bare", "."], 4096, true)?;
    run_git(
        policy.root(),
        &cache,
        &[
            "fetch",
            "--depth=1",
            "--no-tags",
            "--no-recurse-submodules",
            "--no-write-fetch-head",
            url,
            revision,
        ],
        4096,
        true,
    )?;
    let files = snapshot_git(policy, &cache, revision)?;
    let mut result = install_snapshot(policy, files, None, "git", Some(revision))?;
    result["fetch_cache_retained"] = Value::Bool(true);
    result["fetch_cache"] = Value::String(cache.to_string_lossy().into_owned());
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvilyn_core::Config;
    use std::{fs, process::Command};
    use tempfile::TempDir;

    fn repo() -> (TempDir, String) {
        let dir = TempDir::new().unwrap();
        assert!(
            Command::new("git")
                .args(["init", "--quiet"])
                .arg(dir.path())
                .status()
                .unwrap()
                .success()
        );
        fs::write(
            dir.path().join("SKILL.md"),
            "---\nname: review\ndescription: Review code\n---\nbody",
        )
        .unwrap();
        let output = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["add", "SKILL.md"])
            .output()
            .unwrap();
        assert!(output.status.success());
        let output = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "-qm",
                "fixture",
            ])
            .output()
            .unwrap();
        assert!(output.status.success());
        let output = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        (
            dir,
            String::from_utf8(output.stdout).unwrap().trim().to_string(),
        )
    }
    #[test]
    fn reads_pinned_git_objects_without_checkout_or_filters() {
        let (source, revision) = repo();
        let project = TempDir::new().unwrap();
        let p = Policy::new(&Config::default_at(project.path()).unwrap()).unwrap();
        let files = snapshot_git(&p, source.path(), &revision).unwrap();
        assert_eq!(files.len(), 1);
        assert!(files["SKILL.md"].starts_with(b"---\nname: review"));
        assert!(
            snapshot_git(
                &p,
                source.path(),
                "0000000000000000000000000000000000000000"
            )
            .is_err()
        );
    }
    #[cfg(unix)]
    #[test]
    fn rejects_git_symlinks_before_installing() {
        use std::os::unix::fs::symlink;
        let (source, _) = repo();
        symlink("/etc/passwd", source.path().join("leak.txt")).unwrap();
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(source.path())
                .args(["add", "leak.txt"])
                .status()
                .unwrap()
                .success()
        );
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(source.path())
                .args([
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "commit",
                    "-qm",
                    "link"
                ])
                .status()
                .unwrap()
                .success()
        );
        let output = Command::new("git")
            .arg("-C")
            .arg(source.path())
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        let revision = String::from_utf8(output.stdout).unwrap();
        let project = TempDir::new().unwrap();
        let p = Policy::new(&Config::default_at(project.path()).unwrap()).unwrap();
        assert!(snapshot_git(&p, source.path(), revision.trim()).is_err());
    }
}

#[cfg(all(test, unix))]
mod executable_tests {
    use super::*;
    use anvilyn_core::Config;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn project_local_git_on_absolute_path_never_executes() {
        if let Some(root) = std::env::var_os("ANVILYN_GIT_EXECUTABLE_PROBE") {
            let root = PathBuf::from(root);
            let source = PathBuf::from(std::env::var_os("ANVILYN_GIT_SOURCE_PROBE").unwrap());
            let policy = Policy::new(&Config::default_at(&root).unwrap()).unwrap();
            let output = run_git(policy.root(), &source, &["--version"], 4096, false).unwrap();
            assert!(
                String::from_utf8(output)
                    .unwrap()
                    .starts_with("git version ")
            );
            assert!(!root.join("fake-executed").exists());
            assert!(!source.join("fake-executed").exists());
            return;
        }
        let project = tempfile::tempdir().unwrap();
        let source = tempfile::tempdir().unwrap();
        // Exercise both forbidden trees independently: excluding just one must fail.
        for forbidden in [project.path(), source.path()] {
            let bin = forbidden.join("bin");
            fs::create_dir(&bin).unwrap();
            let fake = bin.join("git");
            fs::write(
                &fake,
                format!(
                    "#!/bin/sh\nprintf fake > '{}'\nprintf 'untrusted fake git\\n'\n",
                    forbidden.join("fake-executed").display()
                ),
            )
            .unwrap();
            fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
            let mut paths = vec![bin];
            paths.extend(
                std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                    .filter(|p| p.is_absolute()),
            );
            let output = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "git::executable_tests::project_local_git_on_absolute_path_never_executes",
                    "--nocapture",
                ])
                .env("ANVILYN_GIT_EXECUTABLE_PROBE", project.path())
                .env("ANVILYN_GIT_SOURCE_PROBE", source.path())
                .env("PATH", std::env::join_paths(paths).unwrap())
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(!forbidden.join("fake-executed").exists());
        }
    }
}
