//! --install-info と -V の注意。偽の mdtohtml を PATH に並べて確かめる（Unix だけ）。
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

fn fake(dir: &Path, body: &str) {
    fs::create_dir_all(dir).unwrap();
    let file = dir.join("mdtohtml");
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run(root: &Path, dirs: &[&str], arg: &str) -> Output {
    let path = std::env::join_paths(dirs.iter().map(|d| root.join(d)).chain([PathBuf::from("/usr/bin"), PathBuf::from("/bin")])).unwrap();
    Command::new(env!("CARGO_BIN_EXE_mdtohtml"))
        .arg(arg)
        .env("PATH", path)
        .env("HOME", root.join("home"))
        .env("CARGO_HOME", root.join("cargo"))
        .env("MDTOHTML_LANG", "en")
        .output()
        .unwrap()
}

#[test]
fn lists_every_install_and_flags_duplicates() {
    let root = std::env::temp_dir().join(format!("mdtohtml-install-info-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fake(&root.join("home/.local/bin"), "echo 'mdtohtml 0.7.0'");
    // crates.io の別のパッケージ mdtohtml を cargo で入れた場合
    fake(&root.join("cargo/bin"), "echo 'mdtohtml-other 1.0'");
    fs::write(
        root.join("cargo/.crates.toml"),
        "[v1]\n\"mdtohtml 0.1.0 (registry+https://github.com/rust-lang/crates.io-index)\" = [\"mdtohtml\"]\n",
    )
    .unwrap();
    // 答えが返らないもの
    fake(&root.join("hang"), "sleep 30");

    // 1 か所だけなら問題なし
    let out = run(&root, &["home/.local/bin"], "--install-info");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));

    let start = Instant::now();
    let out = run(&root, &["home/.local/bin", "cargo/bin", "hang"], "--install-info");
    assert!(start.elapsed() < Duration::from_secs(10), "答えないものを待ち続けない");
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    for expected in [
        "in 3 places",
        "Version: 0.7.0",
        "Installed with: install script",
        "install.sh | sh",
        "a different package from this tool",
        "Remove: cargo uninstall mdtohtml",
        "did not start or did not answer",
        "Running now (not on your PATH)",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }

    // -V は版の行を変えず、重なりは標準エラー出力に一言だけ
    let out = run(&root, &["home/.local/bin", "cargo/bin"], "-V");
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("mdtohtml {}\n", env!("CARGO_PKG_VERSION")));
    let note = String::from_utf8(out.stderr).unwrap();
    assert!(note.contains("2 places") && note.contains("--install-info"), "{note}");
    let out = run(&root, &["home/.local/bin"], "-V");
    assert!(out.stderr.is_empty());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn recognizes_homebrew() {
    let root = std::env::temp_dir().join(format!("mdtohtml-install-info-brew-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    // brew の bin には、Cellar/mdtohtml/<版>/bin/mdtohtml へのシンボリックリンクが置かれる
    fake(&root.join("brew/Cellar/mdtohtml/0.8.2/bin"), "echo 'mdtohtml 0.8.2'");
    fs::create_dir_all(root.join("brew/bin")).unwrap();
    std::os::unix::fs::symlink("../Cellar/mdtohtml/0.8.2/bin/mdtohtml", root.join("brew/bin/mdtohtml")).unwrap();

    let out = run(&root, &["brew/bin"], "--install-info");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{text}");
    for expected in ["Version: 0.8.2", "Installed with: Homebrew", "Update: brew upgrade mdtohtml", "Remove: brew uninstall mdtohtml"] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }

    let _ = fs::remove_dir_all(&root);
}
