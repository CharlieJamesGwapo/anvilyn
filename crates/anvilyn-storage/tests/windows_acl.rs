#![cfg(windows)]

use anvilyn_storage::Store;
use serde_json::{Value, json};
use std::{path::Path, process::Command};

fn observe_acl(directory: &Path) -> Value {
    let shell = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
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
        .env("ANVILYN_TEST_AUDIT", directory);
    for name in ["PATH", "SystemRoot", "WINDIR", "TEMP", "TMP"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    let output = command.output().unwrap();
    assert!(output.status.success(), "synthetic ACL observation failed");
    serde_json::from_slice(&output.stdout).unwrap()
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
