use crate::{Error, Result};
use std::path::{Path, PathBuf};

/// Resolve Git from owner-supplied absolute PATH entries, excluding every
/// untrusted project/source/cache tree. Never search the working directory or
/// execute Windows PATHEXT command scripts.
pub fn resolve_git_executable(excluded_roots: &[&Path]) -> Result<PathBuf> {
    let excluded = excluded_roots
        .iter()
        .map(|root| root.canonicalize())
        .collect::<std::io::Result<Vec<_>>>()?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let paths = std::env::split_paths(&path);
    #[cfg(unix)]
    let paths = paths.chain(std::iter::once(PathBuf::from("/usr/bin")));
    select_git(&excluded, paths).ok_or_else(|| {
        Error::Git("Git executable is unavailable outside untrusted directories".into())
    })
}

fn select_git(excluded: &[PathBuf], paths: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    for directory in paths {
        if !directory.is_absolute() {
            continue;
        }
        let candidate = directory.join(if cfg!(windows) { "git.exe" } else { "git" });
        let Ok(candidate) = candidate.canonicalize() else {
            continue;
        };
        if excluded.iter().any(|root| candidate.starts_with(root)) {
            continue;
        }
        let Ok(metadata) = candidate.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o111 == 0 {
                continue;
            }
        }
        return Some(candidate);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn candidate(directory: &Path) -> PathBuf {
        let file = directory.join(if cfg!(windows) { "git.exe" } else { "git" });
        fs::write(&file, "fixture executable name; never invoked").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
        }
        file.canonicalize().unwrap()
    }
    #[test]
    fn resolves_only_absolute_external_executables() {
        let project = tempfile::tempdir().unwrap();
        let trusted = tempfile::tempdir().unwrap();
        let _untrusted = candidate(project.path());
        let expected = candidate(trusted.path());
        let selected = select_git(
            &[project.path().canonicalize().unwrap()],
            [
                PathBuf::from("."),
                project.path().to_owned(),
                trusted.path().to_owned(),
            ],
        );
        assert_eq!(selected, Some(expected));
        assert!(
            select_git(
                &[project.path().canonicalize().unwrap()],
                [PathBuf::from("."), project.path().to_owned()]
            )
            .is_none()
        );
    }
    #[cfg(unix)]
    #[test]
    fn rejects_symlink_targets_inside_project_and_nonexecutables() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let project = tempfile::tempdir().unwrap();
        let path_directory = tempfile::tempdir().unwrap();
        let target = candidate(project.path());
        symlink(target, path_directory.path().join("git")).unwrap();
        assert!(
            select_git(
                &[project.path().canonicalize().unwrap()],
                [path_directory.path().to_owned()]
            )
            .is_none()
        );
        let nonexec = tempfile::tempdir().unwrap();
        fs::write(nonexec.path().join("git"), "not executable").unwrap();
        fs::set_permissions(
            nonexec.path().join("git"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        assert!(select_git(&[], [nonexec.path().to_owned()]).is_none());
    }
}
