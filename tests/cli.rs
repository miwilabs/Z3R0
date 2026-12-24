use std::fs;
use std::process::Command;
fn boot() -> Command {
    Command::new(env!("CARGO_BIN_EXE_z0boot"))
}

#[test]
fn discoverable_cli() {
    for (flag, text) in [
        ("--help", "--check"),
        ("-h", "Usage:"),
        ("--version", env!("CARGO_PKG_VERSION")),
    ] {
        let out = boot().arg(flag).output().unwrap();
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains(text));
    }
    assert!(!boot().output().unwrap().status.success());
}

#[test]
fn check_only_and_diagnostics() {
    let dir = std::env::temp_dir().join(format!("z3r0 cli check {}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("sample code.z0");
    fs::write(&path, "fn main() -> i64 { return 42; }").unwrap();
    let ok = boot()
        .current_dir(&dir)
        .arg("--check")
        .arg(&path)
        .output()
        .unwrap();
    assert!(ok.status.success());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::write(&path, "fn main() -> i64 { return ; }").unwrap();
    let bad = boot()
        .current_dir(&dir)
        .arg("--check")
        .arg(&path)
        .output()
        .unwrap();
    assert!(!bad.status.success());
    let msg = String::from_utf8_lossy(&bad.stderr);
    assert!(msg.contains("sample code.z0:1:"), "{msg}");
    assert!(!boot()
        .current_dir(&dir)
        .arg(&path)
        .arg("bad.exe")
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_file(&path).unwrap();
    fs::remove_dir(dir).unwrap();
}
