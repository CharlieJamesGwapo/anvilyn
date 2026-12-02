use anvilyn_core::{Error, Result};
use anvilyn_policy::Policy;
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use serde_json::{Value, json};
use std::{fs, io::Read, path::Path, process::Stdio, thread, time::Duration};

const MAX_GIT_OUTPUT: u64 = 65_536;
const GIT_TIMEOUT: Duration = Duration::from_secs(3);

/// Inspect policy-visible Git status without hooks, fsmonitor, pagers, shell or diff helpers.
pub fn git_inspect(policy: &Policy) -> Result<Value> {
    policy.authorize("git_inspect")?;
    inspect_inner(policy)
}

pub(crate) fn inspect_inner(policy: &Policy) -> Result<Value> {
    let root = policy.root();
    match fs::symlink_metadata(root.join(".git")) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(json!({"available":false,"reason":"not_a_repository"}));
        }
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
        _ => {
            return Err(Error::Git(
                "external or linked Git metadata is unsupported".into(),
            ));
        }
    }
    validate_metadata(root, policy)?;
    let output = run_git(
        root,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=all",
        ],
    )?;
    let mut records = output.split(|byte| *byte == 0);
    let mut changes = Vec::new();
    let mut truncated = false;
    while let Some(record) = records.next() {
        if record.len() < 4 {
            continue;
        }
        let status = match std::str::from_utf8(&record[..2]) {
            Ok(status) => status,
            Err(_) => continue,
        };
        let path = match std::str::from_utf8(&record[3..]) {
            Ok(path) => path,
            Err(_) => continue,
        };
        // In -z porcelain the extra record is the old rename/copy path. Never expose it.
        if status.contains('R') || status.contains('C') {
            records.next();
        }
        if !policy.is_visible(path) {
            continue;
        }
        if changes.len() == policy.config().limits.max_results {
            truncated = true;
            break;
        }
        changes.push(json!({"status":status,"path":path}));
    }
    // Symbolic-ref fails for detached HEAD; no raw stderr or metadata is returned.
    let branch = run_git(root, &["symbolic-ref", "--quiet", "--short", "HEAD"])
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .map(|text| text.trim().to_string())
        .filter(|text| {
            !text.is_empty()
                && text.len() <= 128
                && !text.chars().any(char::is_control)
                && !super::traversal::sensitive_line(text)
        });
    Ok(
        json!({"available":true,"branch":branch,"clean":changes.is_empty() && !truncated,
        "changes":changes,"truncated":truncated,"scope":"policy-visible files"}),
    )
}

fn validate_metadata(root: &Path, policy: &Policy) -> Result<()> {
    let max_bytes = policy.config().limits.max_file_bytes;
    let root_dir = Dir::open_ambient_dir(root, ambient_authority())?;
    let git_dir = root_dir
        .open_dir_nofollow(".git")
        .map_err(|_| Error::Git("Git directory is not a real project directory".into()))?;
    validate_metadata_tree(&git_dir, policy)?;
    // These metadata entry points must never redirect Git to another repository or file.
    for path in [
        ".git/config",
        ".git/HEAD",
        ".git/index",
        ".git/packed-refs",
        ".git/refs",
        ".git/objects",
        ".git/objects/info",
        ".git/info",
        ".git/info/exclude",
    ] {
        match fs::symlink_metadata(root.join(path)) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(Error::Git("symbolic Git metadata is unsupported".into()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(Error::Git("Git metadata cannot be inspected".into())),
        }
    }
    for path in [
        ".git/commondir",
        ".git/config.worktree",
        ".git/objects/info/alternates",
    ] {
        if fs::symlink_metadata(root.join(path)).is_ok() {
            return Err(Error::Git("linked Git metadata is unsupported".into()));
        }
    }
    // A capability-relative open bounds config reads and prevents escaping through a swap.
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No).nonblock(true);
    match git_dir.open_with("config", &options) {
        Ok(file) => {
            if !file.metadata()?.is_file() {
                return Err(Error::Git("invalid Git configuration".into()));
            }
            let mut text = String::new();
            file.take(max_bytes + 1)
                .read_to_string(&mut text)
                .map_err(|_| Error::Git("invalid Git configuration".into()))?;
            if text.len() as u64 > max_bytes {
                return Err(Error::Git("Git configuration exceeds limit".into()));
            }
            if unsafe_configuration(&text) {
                return Err(Error::Git(
                    "Git configuration includes and filters are unsupported".into(),
                ));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(Error::Git("Git configuration cannot be inspected".into())),
    }
    Ok(())
}

// Git itself opens refs, attributes, object files and metadata by pathname.
// Reject static symbolic/special metadata anywhere in its bounded input tree
// before starting Git. Concurrent same-user modification still requires OS
// isolation; this preflight is not a sandbox for a malicious local process.
fn validate_metadata_tree(git_dir: &Dir, policy: &Policy) -> Result<()> {
    let mut pending = vec![(git_dir.try_clone()?, 0_usize)];
    let mut examined = 0;
    while let Some((directory, depth)) = pending.pop() {
        for entry in directory.entries()? {
            examined += 1;
            if examined > policy.config().limits.max_entries {
                return Err(Error::Git("Git metadata exceeds entry budget".into()));
            }
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() || (!kind.is_file() && !kind.is_dir()) {
                return Err(Error::Git(
                    "symbolic or special Git metadata is unsupported".into(),
                ));
            }
            if kind.is_dir() {
                if depth >= policy.config().limits.max_depth + 4 {
                    return Err(Error::Git("Git metadata exceeds depth budget".into()));
                }
                let child = directory
                    .open_dir_nofollow(entry.file_name())
                    .map_err(|_| Error::Git("Git metadata changed during inspection".into()))?;
                pending.push((child, depth + 1));
            }
        }
    }
    Ok(())
}

// Git accepts both [filter "driver"] and deprecated [filter.driver]
// headers, with case-insensitive section names. Reject the whole section family
// before invoking status, because status can execute configured clean filters.
fn unsafe_configuration(text: &str) -> bool {
    text.trim_start_matches('\u{feff}').lines().any(|line| {
        let line = line.trim_start();
        let Some(section) = line.strip_prefix('[') else {
            return false;
        };
        let section = section.trim_start().to_ascii_lowercase();
        section.starts_with("include") || section.starts_with("filter")
    })
}

fn run_git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let root = root.to_owned();
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    // Public context methods are synchronous and may be called from an async
    // host. A separate, joined thread avoids nested-runtime panics while async
    // pipe reads remain cancellable (there is no orphaned blocking reader).
    thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| Error::Git("Git worker unavailable".into()))?;
        runtime.block_on(run_git_async(&root, &args))
    })
    .join()
    .map_err(|_| Error::Git("Git worker failed".into()))?
}

async fn run_git_async(root: &Path, args: &[String]) -> Result<Vec<u8>> {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let executable = anvilyn_core::resolve_git_executable(&[root])?;
    let metadata = root.join(".git");
    // Git for Windows rejects canonical \\?\ paths in GIT_DIR. Resolve
    // these fixed paths from the pinned working directory instead; discovery,
    // configuration worktree redirection and inherited GIT_* remain disabled.
    // The policy root and metadata preflight still use canonical paths.
    let (git_dir, work_tree) = if cfg!(windows) {
        (Path::new(".git"), Path::new("."))
    } else {
        (metadata.as_path(), root)
    };
    let mut command = tokio::process::Command::new(executable);
    command
        .arg("--no-pager")
        .arg("--no-optional-locks")
        .arg("--literal-pathspecs")
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.untrackedCache=false",
            "-c",
            "core.quotePath=true",
            "-c",
            "status.submoduleSummary=false",
            "-c",
            "core.sparseCheckout=false",
            "-c",
            "index.sparse=false",
        ])
        .arg("-c")
        .arg(format!("core.hooksPath={null}"))
        .arg("-c")
        .arg(format!("core.excludesFile={null}"))
        .arg("-c")
        .arg(format!("core.attributesFile={null}"))
        .args(args)
        .current_dir(root)
        .env_clear()
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", null)
        .env("GIT_CONFIG_SYSTEM", null)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_DIR", git_dir)
        .env("GIT_COMMON_DIR", git_dir)
        .env("GIT_WORK_TREE", work_tree)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    for name in ["SystemRoot", "WINDIR"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    let child = command
        .spawn()
        .map_err(|_| Error::Git("Git is unavailable".into()))?;
    collect_output(child, GIT_TIMEOUT).await
}

async fn collect_output(mut child: tokio::process::Child, timeout: Duration) -> Result<Vec<u8>> {
    use tokio::io::AsyncReadExt;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| Error::Git("Git output unavailable".into()))?;
    let operation = async {
        let mut output = Vec::new();
        stdout
            .take(MAX_GIT_OUTPUT + 1)
            .read_to_end(&mut output)
            .await
            .map_err(|_| Error::Git("Git output could not be read".into()))?;
        if output.len() as u64 > MAX_GIT_OUTPUT {
            return Err(Error::Git("Git output exceeds limit".into()));
        }
        let status = child
            .wait()
            .await
            .map_err(|_| Error::Git("Git could not be reaped".into()))?;
        if !status.success() {
            return Err(Error::Git("Git inspection failed".into()));
        }
        Ok(output)
    };
    let result = match tokio::time::timeout(timeout, operation).await {
        Ok(result) => result,
        Err(_) => Err(Error::Git("Git inspection exceeded its time limit".into())),
    };
    if result.is_err() {
        let _ = child.start_kill();
        // Bound cleanup as well; dropping child also requests termination.
        let _ = tokio::time::timeout(Duration::from_secs(1), child.wait()).await;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_dangerous_section_variants_without_echoing_values() {
        for text in [
            "[filter.x]",
            "\t[FILTER \"x\"]",
            "[filter\t\"x\"]",
            "\u{feff}[filter \"x\"]",
            "[ include ]",
            "[IncludeIf \"gitdir:x\"]",
        ] {
            assert!(unsafe_configuration(text), "missed {text:?}");
        }
        assert!(!unsafe_configuration("[core]\nrepositoryformatversion=0\n"));
    }
    #[cfg(unix)]
    #[tokio::test]
    async fn inherited_stdout_cannot_hold_reader_past_timeout() {
        let child = tokio::process::Command::new("sh")
            .args(["-c", "sleep 1 & exit 0"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let started = std::time::Instant::now();
        assert!(
            collect_output(child, Duration::from_millis(75))
                .await
                .is_err()
        );
        assert!(started.elapsed() < Duration::from_millis(750));
    }
}
