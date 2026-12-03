#![cfg(windows)]

use anvilyn_storage::Store;
use serde_json::{Value, json};
use std::{
    io::{Read, Seek, SeekFrom},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn powershell(script: &str, target: &Path) -> Value {
    let shell = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let mut stdout = tempfile::tempfile().unwrap();
    let stderr = tempfile::tempfile().unwrap();
    let mut command = Command::new(shell);
    command
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            script,
        ])
        .env_clear()
        .env("ANVILYN_TEST_AUDIT", target)
        .stdin(Stdio::null())
        .stdout(stdout.try_clone().unwrap())
        .stderr(stderr.try_clone().unwrap());
    for name in ["PATH", "SystemRoot", "WINDIR", "TEMP", "TMP"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    let mut child = command.spawn().unwrap();
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > Duration::from_secs(90)
            || stdout.metadata().unwrap().len() > 65_536
            || stderr.metadata().unwrap().len() > 65_536
        {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("synthetic ACL command exceeded execution/output budget");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let mut output = Vec::new();
    stdout.seek(SeekFrom::Start(0)).unwrap();
    stdout.take(65_537).read_to_end(&mut output).unwrap();
    assert!(
        status.success(),
        "synthetic ACL observation/mutation failed"
    );
    assert!(output.len() <= 65_536);
    serde_json::from_slice(&output).unwrap()
}

fn observe_acl(directory: &Path) -> Value {
    let script = r#"
[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)
$ErrorActionPreference='Stop'
$sid=[System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$entries=@(foreach($p in @($env:ANVILYN_TEST_AUDIT,(Join-Path $env:ANVILYN_TEST_AUDIT 'audit.jsonl'))) {
 $acl=Get-Acl -LiteralPath $p
 [pscustomobject]@{owner=$acl.GetOwner([System.Security.Principal.SecurityIdentifier]).Value;protected=$acl.AreAccessRulesProtected;rules=@($acl.GetAccessRules($true,$true,[System.Security.Principal.SecurityIdentifier]) | ForEach-Object { [pscustomobject]@{sid=$_.IdentityReference.Value;mask=[int]$_.FileSystemRights;inherited=$_.IsInherited;type=$_.AccessControlType.ToString();inheritance=[int]$_.InheritanceFlags;propagation=[int]$_.PropagationFlags} })}
})
[pscustomobject]@{current_user_sid=$sid;entries=$entries} | ConvertTo-Json -Depth 6 -Compress
"#;
    powershell(script, directory)
}

#[test]
fn new_store_has_protected_current_user_only_directory_and_file_acls() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("project with spaces Ω");
    std::fs::create_dir(&root).unwrap();
    let store = Store::open(&root).unwrap();
    store.append(&json!({"synthetic":true})).unwrap();
    let observed = observe_acl(&root.join(".anvilyn"));
    let sid = observed["current_user_sid"].as_str().unwrap();
    for entry in observed["entries"].as_array().unwrap() {
        assert_eq!(
            entry["protected"], true,
            "audit DACL must disable inheritance"
        );
        assert_eq!(
            entry["owner"], sid,
            "audit owner must be the current user SID"
        );
        let rules = entry["rules"].as_array().unwrap();
        assert_eq!(rules.len(), 1, "only the current user may receive an ACE");
        assert_eq!(rules[0]["sid"], sid);
        assert_eq!(rules[0]["mask"], 0x001f01ff);
        assert_eq!(rules[0]["type"], "Allow");
        assert_eq!(rules[0]["inherited"], false);
        assert_eq!(rules[0]["inheritance"], 0);
        assert_eq!(rules[0]["propagation"], 0);
    }
    assert_eq!(Store::open(&root).unwrap().recent(1).unwrap().len(), 1);
}

#[test]
fn changing_directory_or_file_acl_blocks_reads_and_writes_without_repair() {
    for directory in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let store = Store::open(root.path()).unwrap();
        store.append(&json!({"unchanged":"synthetic"})).unwrap();
        let audit = root.path().join(".anvilyn/audit.jsonl");
        let target = if directory {
            root.path().join(".anvilyn")
        } else {
            audit.clone()
        };
        let bytes = std::fs::read(&audit).unwrap();
        let script = r#"
[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)
$ErrorActionPreference='Stop'
$a=Get-Acl -LiteralPath $env:ANVILYN_TEST_AUDIT
$sid=[System.Security.Principal.SecurityIdentifier]::new('S-1-1-0')
$r=[System.Security.AccessControl.FileSystemAccessRule]::new($sid,[System.Security.AccessControl.FileSystemRights]::ReadData,[System.Security.AccessControl.AccessControlType]::Allow)
$a.AddAccessRule($r)
Set-Acl -LiteralPath $env:ANVILYN_TEST_AUDIT -AclObject $a
'{}'
"#;
        powershell(script, &target);
        let before = observe_acl(&root.path().join(".anvilyn"));
        assert!(
            store.recent(1).is_err(),
            "read must revalidate retained ACLs"
        );
        assert!(
            store.append(&json!({"must_not":"append"})).is_err(),
            "write must revalidate retained ACLs"
        );
        assert!(
            Store::open(root.path()).is_err(),
            "reopen must not repair insecure ACLs"
        );
        assert_eq!(std::fs::read(&audit).unwrap(), bytes);
        assert_eq!(observe_acl(&root.path().join(".anvilyn")), before);
    }
}

#[test]
fn hardlink_introduced_after_open_blocks_reads_and_writes() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    store.append(&json!({"unchanged":true})).unwrap();
    let audit = root.path().join(".anvilyn/audit.jsonl");
    let bytes = std::fs::read(&audit).unwrap();
    std::fs::hard_link(&audit, root.path().join("extra-link")).unwrap();
    assert!(store.recent(1).is_err());
    assert!(store.append(&json!({"must_not":"append"})).is_err());
    assert!(Store::open(root.path()).is_err());
    assert_eq!(std::fs::read(&audit).unwrap(), bytes);
}

#[test]
fn selected_snapshot_and_intent_acl_changes_are_rejected_without_repair() {
    use anvilyn_storage::OwnerStore;
    for name in ["recovery-selected.jsonl", "recovery-selected.receipt.json"] {
        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path().canonicalize().unwrap();
        Store::open(&root).unwrap();
        let mut owner = OwnerStore::open(&root, true).unwrap();
        let digest = owner.snapshot().unwrap().sha256;
        owner.recover("selected", &digest, b"{}\n").unwrap();
        let mut reader = OwnerStore::open(&root, false).unwrap();
        assert!(reader.selected(false, &["selected".into()]).is_ok());
        let target = root.join(".anvilyn").join(name);
        let original = std::fs::read(&target).unwrap();
        let script = r#"
[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)
$ErrorActionPreference='Stop'
$a=Get-Acl -LiteralPath $env:ANVILYN_TEST_AUDIT
$sid=[System.Security.Principal.SecurityIdentifier]::new('S-1-1-0')
$r=[System.Security.AccessControl.FileSystemAccessRule]::new($sid,[System.Security.AccessControl.FileSystemRights]::ReadData,[System.Security.AccessControl.AccessControlType]::Allow)
$a.AddAccessRule($r)
Set-Acl -LiteralPath $env:ANVILYN_TEST_AUDIT -AclObject $a
(Get-Acl -LiteralPath $env:ANVILYN_TEST_AUDIT).Sddl | ConvertTo-Json -Compress
"#;
        let changed = powershell(script, &target);
        assert!(reader.selected(false, &["selected".into()]).is_err());
        assert!(reader.selected(true, &["selected".into()]).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), original);
        assert_eq!(
            powershell(
                "$ErrorActionPreference='Stop'; (Get-Acl -LiteralPath $env:ANVILYN_TEST_AUDIT).Sddl | ConvertTo-Json -Compress",
                &target
            ),
            changed
        );
    }
}
