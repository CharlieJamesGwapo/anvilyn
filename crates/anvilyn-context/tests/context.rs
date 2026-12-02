use anvilyn_context::{context, git_inspect, inspect, search, tree};
use anvilyn_core::Config;
use anvilyn_policy::Policy;
use std::{fs, path::Path, process::Command};

fn policy(root: &Path) -> Policy {
    Policy::new(&Config::default_at(root).unwrap()).unwrap()
}
fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .output()
        .unwrap();
    assert!(out.status.success(), "fixture git failed: {:?}", args);
}

#[test]
fn recognizes_manifests_without_exposing_values() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname='fixture-rust'\nversion='0.1.0'\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("package.json"),
        r#"{"name":"fixture-node","dependencies":{"react":"19"},"token":"SUPERSECRET"}"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("pyproject.toml"),
        "[project]\nname='fixture-python'\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("go.mod"),
        "module example.test/fixture\n\ngo 1.24\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("pom.xml"),
        "<project><artifactId>fixture-java</artifactId></project>",
    )
    .unwrap();
    fs::write(
        dir.path().join("Package.swift"),
        "// swift-tools-version: 6.0\n",
    )
    .unwrap();
    let result = inspect(&policy(dir.path())).unwrap();
    let tech = result["technologies"].as_array().unwrap();
    for expected in ["Rust", "Node.js", "Python", "Go", "Java", "Swift"] {
        assert!(
            tech.iter().any(|v| v == expected),
            "missing {expected}: {result}"
        );
    }
    assert!(!result.to_string().contains("SUPERSECRET"));
    assert_eq!(result["manifests"].as_array().unwrap().len(), 6);
}

#[test]
fn bounded_tree_omits_sensitive_files() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("src/nested")).unwrap();
    fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(dir.path().join("src/nested/lib.rs"), "// deeper\n").unwrap();
    fs::write(dir.path().join(".env"), "TOKEN=secret").unwrap();
    fs::create_dir_all(dir.path().join("secrets")).unwrap();
    fs::write(dir.path().join("secrets/private.txt"), "secret").unwrap();
    let p = policy(dir.path());
    let result = tree(&p, ".", 2).unwrap();
    let s = result.to_string();
    assert!(s.contains("src/main.rs"));
    assert!(!s.contains("src/nested/lib.rs"));
    assert!(!s.contains(".env"));
    assert!(!s.contains("private.txt"));
    assert!(tree(&p, "../", 1).is_err());
    assert!(tree(&p, ".", 99).is_err());
}

#[test]
fn tree_marks_budget_exhaustion() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("a")).unwrap();
    for i in 0..5 {
        fs::write(dir.path().join(format!("a/f{i}.txt")), "x").unwrap();
    }
    let mut cfg = Config::default_at(dir.path()).unwrap();
    cfg.limits.max_entries = 3;
    let p = Policy::new(&cfg).unwrap();
    let result = tree(&p, ".", 3).unwrap();
    assert!(result["entries"].as_array().unwrap().len() <= 3);
    assert_eq!(result["truncated"], true);
}

#[test]
fn literal_search_is_bounded_and_redacts_secret_lines() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("notes.txt"),
        "literal [a-z]+ here\npassword=SUPERSECRET\nliteral again\n",
    )
    .unwrap();
    fs::write(dir.path().join(".env"), "literal confidential").unwrap();
    let p = policy(dir.path());
    let result = search(&p, ".", "[a-z]+", 1).unwrap();
    assert_eq!(result["matches"].as_array().unwrap().len(), 1);
    assert_eq!(result["matches"][0]["line"], 1);
    assert_eq!(
        search(&p, ".", "SUPERSECRET", 10).unwrap()["matches"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert!(search(&p, ".", "", 1).is_err());
    assert!(search(&p, ".", "x", 0).is_err());
    assert!(search(&p, "../", "x", 1).is_err());
}

#[test]
fn context_has_manifest_and_tree_information() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("go.mod"), "module fixture\n").unwrap();
    let result = context(&policy(dir.path())).unwrap();
    assert_eq!(result["project"]["technologies"][0], "Go");
    assert!(result["tree"]["entries"].is_array());
    assert_eq!(result["git"]["available"], false);
}

#[test]
fn explicit_tool_denial_is_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = Config::default_at(dir.path()).unwrap();
    cfg.permissions.capabilities.clear();
    let p = Policy::new(&cfg).unwrap();
    assert!(inspect(&p).is_err());
    assert!(tree(&p, ".", 1).is_err());
    assert!(search(&p, ".", "x", 1).is_err());
    assert!(context(&p).is_err());
    assert!(git_inspect(&p).is_err());
}

#[test]
fn git_reports_clean_and_dirty_without_secret_paths() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init"]);
    fs::write(dir.path().join("main.txt"), "hello\n").unwrap();
    git(dir.path(), &["add", "main.txt"]);
    git(
        dir.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.test",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-m",
            "fixture",
        ],
    );
    let p = policy(dir.path());
    let clean = git_inspect(&p).unwrap();
    assert_eq!(clean["available"], true);
    assert_eq!(clean["clean"], true);
    fs::write(dir.path().join("main.txt"), "changed\n").unwrap();
    fs::write(dir.path().join(".env"), "TOKEN=secret\n").unwrap();
    let dirty = git_inspect(&p).unwrap();
    assert_eq!(dirty["clean"], false);
    assert!(dirty.to_string().contains("main.txt"));
    assert!(!dirty.to_string().contains(".env"));
    assert!(!dirty.to_string().contains("TOKEN"));
}

#[test]
fn git_cannot_redirect_to_other_worktree() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    git(dir.path(), &["init"]);
    fs::write(outside.path().join("outside.txt"), "private\n").unwrap();
    git(
        dir.path(),
        &["config", "core.worktree", outside.path().to_str().unwrap()],
    );
    let result = git_inspect(&policy(dir.path())).unwrap();
    assert!(!result.to_string().contains("outside.txt"));
}

#[cfg(unix)]
#[test]
fn git_disables_project_fsmonitor_commands() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init"]);
    let marker = dir.path().join("hook-ran");
    let command = format!("touch '{}'", marker.display());
    git(dir.path(), &["config", "core.fsmonitor", &command]);
    git_inspect(&policy(dir.path())).unwrap();
    assert!(!marker.exists());
}

#[cfg(unix)]
#[test]
fn git_rejects_external_metadata_symlinks() {
    let dir = tempfile::tempdir().unwrap();
    let external = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(external.path(), dir.path().join(".git")).unwrap();
    assert!(git_inspect(&policy(dir.path())).is_err());
}

#[test]
fn git_rejects_configuration_includes() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init"]);
    fs::write(
        dir.path().join(".git/config"),
        "[core]\nrepositoryformatversion = 0\n[include]\npath = /outside/private-config\n",
    )
    .unwrap();
    assert!(git_inspect(&policy(dir.path())).is_err());
}

#[cfg(unix)]
#[test]
fn tree_and_search_never_follow_symlinks() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("private.txt"), "outside needle\n").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).unwrap();
    let p = policy(dir.path());
    assert!(!tree(&p, ".", 3).unwrap().to_string().contains("linked"));
    assert!(
        search(&p, ".", "needle", 10).unwrap()["matches"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn git_reports_visible_untracked_files_in_directories() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init"]);
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
    let result = git_inspect(&policy(dir.path())).unwrap();
    assert_eq!(result["clean"], false);
    assert_eq!(result["changes"][0]["path"], "src/main.rs");
}

#[cfg(unix)]
#[test]
fn git_rejects_clean_filters_before_they_can_execute() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "--quiet"]);
    fs::write(
        dir.path().join(".gitattributes"),
        "tracked.txt filter=surprise\n",
    )
    .unwrap();
    fs::write(dir.path().join("tracked.txt"), "safe fixture\n").unwrap();
    git(dir.path(), &["add", ".gitattributes", "tracked.txt"]);
    git(
        dir.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    let marker = dir.path().join("helper-executed");
    let command = format!("touch '{}'; cat", marker.display());
    git(dir.path(), &["config", "filter.surprise.clean", &command]);
    git(dir.path(), &["config", "filter.surprise.required", "true"]);
    std::fs::File::open(dir.path().join("tracked.txt"))
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1))
        .unwrap();
    assert!(git_inspect(&policy(dir.path())).is_err());
    assert!(!marker.exists(), "Git invoked an untrusted clean helper");
}

#[test]
fn git_rejects_valid_legacy_case_and_whitespace_filter_sections() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "--quiet"]);
    let config = dir.path().join(".git/config");
    let original = fs::read_to_string(&config).unwrap();
    for section in [
        "[filter.surprise]",
        "[FILTER \"surprise\"]",
        "\t[filter\t\"surprise\"]",
        "[filter    \"surprise\"]",
    ] {
        fs::write(&config, format!("{original}{section}\nclean = cat\n")).unwrap();
        // Git's own parser confirms each fixture is valid configuration.
        git(
            dir.path(),
            &["config", "--local", "--get", "filter.surprise.clean"],
        );
        assert!(
            git_inspect(&policy(dir.path())).is_err(),
            "accepted unsafe section {section}"
        );
    }
}

#[cfg(unix)]
#[test]
fn git_rejects_symlinked_reference_leaves() {
    let dir = tempfile::tempdir().unwrap();
    let external = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "--quiet"]);
    fs::write(dir.path().join("tracked.txt"), "fixture\n").unwrap();
    git(dir.path(), &["add", "tracked.txt"]);
    git(
        dir.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    let head = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert!(head.status.success());
    fs::write(external.path().join("ref"), &head.stdout).unwrap();
    std::os::unix::fs::symlink(
        external.path().join("ref"),
        dir.path().join(".git/refs/heads/linked"),
    )
    .unwrap();
    git(dir.path(), &["symbolic-ref", "HEAD", "refs/heads/linked"]);
    assert!(git_inspect(&policy(dir.path())).is_err());
}

#[test]
fn git_inspection_supports_spaces_and_unicode_in_project_root() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("project with spaces Ω");
    fs::create_dir(&root).unwrap();
    git(&root, &["init", "--quiet"]);
    fs::write(root.join("visible.txt"), "fixture\n").unwrap();
    let result = git_inspect(&policy(&root));
    #[cfg(windows)]
    if result.is_err() {
        // These diagnostics inspect this synthetic repository only. Production
        // errors continue to suppress Git stderr and private project contents.
        let canonical = root.canonicalize().unwrap();
        let executable = anvilyn_core::resolve_git_executable(&[&root]).unwrap();
        for (label, directory, relative, null) in [
            ("ordinary", &root, false, "NUL"),
            ("canonical", &canonical, false, "NUL"),
            ("relative", &canonical, true, "NUL"),
            ("posix-null", &canonical, false, "/dev/null"),
        ] {
            let mut command = Command::new(&executable);
            command
                .args(["--no-pager", "--no-optional-locks", "--literal-pathspecs"])
                .args([
                    "-c",
                    "core.fsmonitor=false",
                    "-c",
                    "core.untrackedCache=false",
                ])
                .args([
                    "-c",
                    "core.quotePath=true",
                    "-c",
                    "status.submoduleSummary=false",
                ])
                .args([
                    "-c",
                    "core.sparseCheckout=false",
                    "-c",
                    "index.sparse=false",
                ])
                .args(["-c", &format!("core.hooksPath={null}")])
                .args(["-c", &format!("core.excludesFile={null}")])
                .args(["-c", &format!("core.attributesFile={null}")])
                .args([
                    "status",
                    "--porcelain=v1",
                    "-z",
                    "--untracked-files=all",
                    "--ignore-submodules=all",
                ])
                .current_dir(directory)
                .env_clear()
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", null)
                .env("GIT_CONFIG_SYSTEM", null)
                .env("GIT_TERMINAL_PROMPT", "0")
                .env("GIT_NO_LAZY_FETCH", "1")
                .env(
                    "GIT_DIR",
                    if relative {
                        Path::new(".git").to_owned()
                    } else {
                        directory.join(".git")
                    },
                )
                .env(
                    "GIT_COMMON_DIR",
                    if relative {
                        Path::new(".git").to_owned()
                    } else {
                        directory.join(".git")
                    },
                )
                .env(
                    "GIT_WORK_TREE",
                    if relative { Path::new(".") } else { directory },
                )
                .env("LC_ALL", "C");
            for name in ["SystemRoot", "WINDIR"] {
                if let Some(value) = std::env::var_os(name) {
                    command.env(name, value);
                }
            }
            let output = command.output().unwrap();
            eprintln!(
                "synthetic Windows Git probe {label}: status={} stderr={:?}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
    let inspected = result.unwrap();
    assert_eq!(inspected["available"], true);
    assert_eq!(inspected["changes"][0]["path"], "visible.txt");
}
