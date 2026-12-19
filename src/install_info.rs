//! 入っている mdtohtml の一覧（--install-info）と、`-V` での重なりの注意。
//!
//! インストールスクリプト（install.sh / install.ps1）と `cargo install` の両方で入れると、
//! mdtohtml が 2 か所に入り、PATH で先にあるほうが使われる。片方だけ更新すると古い版が
//! 動き続けるうえ、たまにしか更新しないので、どちらで入れたかは忘れやすい。
//! そこで、PATH 上の mdtohtml を使われる順にすべて並べ、入れ方と更新・削除のコマンドを示す。
//!
//! 入れ方は場所から決める（Homebrew の Cellar、cargo の bin、インストールスクリプトの既定の置き場所）。
//! cargo で入れたものは、cargo の記録（.crates.toml）でどのパッケージかを確かめる。
//! crates.io の `mdtohtml` は別の人のパッケージで、`cargo install mdtohtml` と打つと
//! 同じ名前の別のツールが入るため。

use crate::tr;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// このツールの crates.io のパッケージ名
const PACKAGE: &str = "mdtohtml-cli";
const INSTALL_SH: &str = "curl -fsSL https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.sh | sh";
const INSTALL_PS1: &str = "irm https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.ps1 | iex";
/// Homebrew の formula の名前と、入れるコマンド（tap は github.com/Kz1wg/homebrew-tap）
const FORMULA: &str = "mdtohtml";
const BREW_INSTALL: &str = "brew install kz1wg/tap/mdtohtml";
/// ほかの mdtohtml に -V を聞くときに待つ時間（正体の分からないプログラムで止まらないように）
const VERSION_TIMEOUT: Duration = Duration::from_secs(3);

/// 実行ファイルの名前
fn exe_name() -> &'static str {
    if cfg!(windows) { "mdtohtml.exe" } else { "mdtohtml" }
}

/// PATH 上の mdtohtml を、使われる順に返す（同じファイルは 1 回だけ）
pub fn find_on_path() -> Vec<PathBuf> {
    let Some(path) = env::var_os("PATH") else { return Vec::new() };
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    for dir in env::split_paths(&path) {
        let file = dir.join(exe_name());
        if is_executable(&file) && seen.insert(fs::canonicalize(&file).unwrap_or_else(|_| file.clone())) {
            found.push(file);
        }
    }
    found
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else { return false };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

/// `-V` のときに、PATH 上に 2 か所以上あれば標準エラー出力に一言出す（版の行は変えない）
pub fn warn_if_duplicated() {
    let found = find_on_path();
    if found.len() < 2 {
        return;
    }
    let list = found.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ");
    eprintln!("{}", tr!(
        format!("注意: mdtohtml が PATH 上に {} か所あります（{list}）。使われるのは最初のものです。入れ方と更新のしかたは mdtohtml --install-info で確かめられます", found.len()),
        format!("Note: mdtohtml is on your PATH in {} places ({list}). The first one is used. Run mdtohtml --install-info to see how each was installed and how to update it", found.len())
    ));
}

/// 入れ方
#[derive(Debug, PartialEq)]
enum Method {
    /// cargo install。パッケージ名と、--path で入れたときはそのフォルダ
    Cargo { package: Option<String>, path: Option<String> },
    /// インストールスクリプト（install.sh / install.ps1）の既定の置き場所
    Script,
    /// Homebrew（brew install kz1wg/tap/mdtohtml）
    Homebrew,
    Unknown,
}

/// 版の調べた結果
#[derive(Debug, PartialEq)]
enum Version {
    Ours(String),
    /// -V の答えが「mdtohtml x.y.z」の形ではない（同じ名前の別のツールの可能性）
    Other,
    /// 起動できない、または時間内に答えない
    Unknown,
}

fn home() -> Option<PathBuf> {
    env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

fn cargo_home() -> Option<PathBuf> {
    env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| home().map(|h| h.join(".cargo")))
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Homebrew で入れたものか。brew の bin（/opt/homebrew/bin など）にあるのは、
/// Cellar/mdtohtml/<版>/bin/mdtohtml へのシンボリックリンク。real はリンクをたどった実体のパス
fn in_homebrew_cellar(real: &Path) -> bool {
    let tail: Vec<_> = real.components().rev().take(5).map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    tail.len() == 5 && tail[0] == exe_name() && tail[1] == "bin" && tail[3] == FORMULA && tail[4] == "Cellar"
}

fn method_of(file: &Path) -> Method {
    let Some(dir) = file.parent() else { return Method::Unknown };
    if fs::canonicalize(file).is_ok_and(|real| in_homebrew_cellar(&real)) {
        return Method::Homebrew;
    }
    if let Some(cargo) = cargo_home()
        && same_dir(dir, &cargo.join("bin"))
    {
        let record = fs::read_to_string(cargo.join(".crates.toml")).unwrap_or_default();
        let (package, path) = cargo_package(&record, exe_name()).unzip();
        return Method::Cargo { package, path: path.flatten() };
    }
    let script_dir = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Programs").join("mdtohtml"))
    } else {
        home().map(|h| h.join(".local").join("bin"))
    };
    if script_dir.is_some_and(|d| same_dir(dir, &d)) {
        return Method::Script;
    }
    Method::Unknown
}

/// cargo の記録（.crates.toml）から、実行ファイル bin を入れたパッケージの名前と、
/// --path で入れたときのフォルダを返す。記録の行の形:
/// "mdtohtml-cli 0.8.0 (path+file:///Users/you/mdtohtml)" = ["mdtohtml"]
fn cargo_package(record: &str, bin: &str) -> Option<(String, Option<String>)> {
    let quoted = format!("\"{bin}\"");
    for line in record.lines() {
        let Some((key, bins)) = line.split_once(" = ") else { continue };
        if !bins.contains(&quoted) {
            continue;
        }
        let key = key.trim().trim_matches('"');
        let package = key.split(' ').next()?.to_string();
        let path = key
            .split_once("(path+file://")
            .map(|(_, rest)| rest.trim_end_matches(')').to_string());
        return Some((package, path));
    }
    None
}

/// ファイルの -V の答え。いま実行しているものは聞かずに分かる
fn version_of(file: &Path) -> Version {
    let current = env::current_exe().ok().and_then(|p| fs::canonicalize(p).ok());
    if current.is_some_and(|c| fs::canonicalize(file).is_ok_and(|f| f == c)) {
        return Version::Ours(env!("CARGO_PKG_VERSION").to_string());
    }
    let Ok(mut child) = Command::new(file)
        .arg("-V")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return Version::Unknown;
    };
    let deadline = Instant::now() + VERSION_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Version::Unknown;
            }
        }
    }
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        use std::io::Read;
        let _ = stdout.read_to_string(&mut out);
    }
    parse_version(&out)
}

fn parse_version(out: &str) -> Version {
    let line = out.lines().next().unwrap_or("").trim();
    match line.strip_prefix("mdtohtml ") {
        Some(v) if !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+')) => {
            Version::Ours(v.to_string())
        }
        _ => Version::Other,
    }
}

/// コマンドに入れるパス（空白などがあれば引用符で囲む）
fn quote(path: &Path) -> String {
    let s = path.display().to_string();
    if s.chars().all(|c| c.is_ascii_alphanumeric() || "/\\._-:~".contains(c)) {
        s
    } else if cfg!(windows) {
        format!("\"{s}\"")
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

/// 1 つの mdtohtml について表示する内容。別のツールの可能性があれば false
fn describe(file: &Path, out: &mut Vec<String>) -> bool {
    let version = version_of(file);
    let method = method_of(file);
    let mut ours = !matches!(version, Version::Other);
    out.push(format!("   {} {}", tr!("版:", "Version:"), match &version {
        Version::Ours(v) => v.clone(),
        Version::Other => tr!("不明（-V の答えがこのツールの形ではない。同じ名前の別のツールの可能性）",
            "unknown (its -V output is not this tool's; it may be a different tool with the same name)").to_string(),
        Version::Unknown => tr!("不明（起動できないか、答えが返らない）", "unknown (it did not start or did not answer)").to_string(),
    }));
    let remove_file = if cfg!(windows) {
        format!("Remove-Item {}", quote(file))
    } else {
        format!("rm {}", quote(file))
    };
    let (how, update, remove) = match &method {
        Method::Cargo { package: Some(p), path } if p == PACKAGE => (
            match path {
                Some(_) => tr!("cargo install --path（手元のソースから）", "cargo install --path (from local source)").to_string(),
                None => format!("cargo install（{PACKAGE}）"),
            },
            match path {
                Some(dir) => format!("cargo install --path {}", quote(Path::new(dir))),
                None => format!("cargo install {PACKAGE}"),
            },
            format!("cargo uninstall {PACKAGE}"),
        ),
        Method::Cargo { package: Some(p), .. } => {
            ours = false;
            (
                tr!(format!("cargo install（{p}。このツールとは別のパッケージ）"),
                    format!("cargo install ({p}, a different package from this tool)")),
                tr!(format!("このツールは cargo install {PACKAGE} で入れる"), format!("this tool is installed with cargo install {PACKAGE}")),
                format!("cargo uninstall {p}"),
            )
        }
        Method::Cargo { package: None, .. } => (
            tr!("cargo install（cargo の記録にない）", "cargo install (not in cargo's records)").to_string(),
            format!("cargo install {PACKAGE}"),
            remove_file,
        ),
        Method::Script => (
            tr!("インストールスクリプト", "install script").to_string(),
            (if cfg!(windows) { INSTALL_PS1 } else { INSTALL_SH }).to_string(),
            if cfg!(windows) {
                tr!(format!("{remove_file}（ユーザーの PATH からも外す）"), format!("{remove_file} (and remove its folder from your user PATH)"))
            } else {
                remove_file
            },
        ),
        Method::Homebrew => (
            "Homebrew".to_string(),
            format!("brew upgrade {FORMULA}"),
            format!("brew uninstall {FORMULA}"),
        ),
        Method::Unknown => (
            tr!("不明（Homebrew でも、cargo の bin でも、インストールスクリプトの既定の場所でもない）",
                "unknown (not Homebrew, cargo's bin, or the install script's default folder)").to_string(),
            tr!(format!("入れたときの方法で入れ直す。分からなければ削除して、インストールスクリプト・{BREW_INSTALL}・cargo install {PACKAGE} のどれかで入れ直す"),
                format!("reinstall the way you installed it. If unsure, delete it and reinstall with the install script, {BREW_INSTALL}, or cargo install {PACKAGE}")),
            remove_file,
        ),
    };
    out.push(format!("   {} {how}", tr!("入れ方:", "Installed with:")));
    out.push(format!("   {} {update}", tr!("更新:", "Update:")));
    out.push(format!("   {} {remove}", tr!("削除:", "Remove:")));
    ours
}

/// --install-info の本体。問題（2 か所以上、または別のツール）があれば false
pub fn report() -> bool {
    let found = find_on_path();
    let current = env::current_exe().ok();
    let current_canon = current.as_ref().and_then(|p| fs::canonicalize(p).ok());
    let is_current = |p: &Path| current_canon.as_ref().is_some_and(|c| fs::canonicalize(p).is_ok_and(|f| &f == c));

    let mut lines = Vec::new();
    match found.len() {
        0 => lines.push(tr!("PATH 上に mdtohtml はありません。", "mdtohtml is not on your PATH.").to_string()),
        1 => lines.push(tr!("PATH 上の mdtohtml は 1 か所です。", "mdtohtml is on your PATH in one place.").to_string()),
        n => lines.push(tr!(
            format!("mdtohtml が PATH 上に {n} か所あります。使われるのは 1 つ目です。"),
            format!("mdtohtml is on your PATH in {n} places. The first one is used.")
        )),
    }
    let mut all_ours = true;
    for (i, file) in found.iter().enumerate() {
        lines.push(String::new());
        let mut marks = Vec::new();
        if i == 0 {
            marks.push(tr!("使われる", "used"));
        }
        if is_current(file) {
            marks.push(tr!("いま実行しているもの", "running now"));
        }
        let marks = if marks.is_empty() { String::new() } else { format!(" ({})", marks.join(", ")) };
        lines.push(format!("{}. {}{marks}", i + 1, file.display()));
        all_ours &= describe(file, &mut lines);
    }
    if let Some(current) = current.filter(|c| !found.iter().any(|f| is_current(f)) && !c.as_os_str().is_empty()) {
        lines.push(String::new());
        lines.push(tr!(
            format!("いま実行しているもの（PATH 上にはない）: {}（版 {}）", current.display(), env!("CARGO_PKG_VERSION")),
            format!("Running now (not on your PATH): {} (version {})", current.display(), env!("CARGO_PKG_VERSION"))
        ));
    }
    if found.len() >= 2 {
        lines.push(String::new());
        lines.push(tr!(
            "同じコマンドが 2 か所以上にあると、片方だけ更新しても、PATH で先にあるほうが使われ続けます。使わないほうを削除してください。",
            "With the same command in more than one place, updating one of them does not change which one runs: the one earlier on your PATH is used. Remove the ones you do not use."
        ).to_string());
    }
    if !all_ours {
        lines.push(String::new());
        lines.push(tr!(
            format!("このツールではない mdtohtml があります。このツールはインストールスクリプト・{BREW_INSTALL}・cargo install {PACKAGE} のどれかで入れます。"),
            format!("Some mdtohtml above is not this tool. This tool is installed with the install script, {BREW_INSTALL}, or cargo install {PACKAGE}.")
        ));
    }
    println!("{}", lines.join("\n"));
    found.len() < 2 && all_ours
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_cargo_records() {
        let record = "[v1]\n\
            \"calrpn 0.1.1 (path+file:///Users/you/calrpn)\" = [\"calrpn\"]\n\
            \"mdtohtml-cli 0.8.0 (path+file:///Users/you/my tools/mdtohtml)\" = [\"mdtohtml\"]\n";
        assert_eq!(
            cargo_package(record, "mdtohtml"),
            Some(("mdtohtml-cli".into(), Some("/Users/you/my tools/mdtohtml".into())))
        );
        let record = "\"mdtohtml 0.1.0 (registry+https://github.com/rust-lang/crates.io-index)\" = [\"mdtohtml\"]";
        assert_eq!(cargo_package(record, "mdtohtml"), Some(("mdtohtml".into(), None)));
        assert_eq!(cargo_package(record, "other"), None);
    }

    #[test]
    fn version_lines() {
        assert_eq!(parse_version("mdtohtml 0.8.0\n"), Version::Ours("0.8.0".into()));
        assert_eq!(parse_version("mdtohtml 1.0.0-beta.1"), Version::Ours("1.0.0-beta.1".into()));
        assert_eq!(parse_version("other 1.0"), Version::Other);
        assert_eq!(parse_version("mdtohtml version 3 (by someone)"), Version::Other);
        assert_eq!(parse_version(""), Version::Other);
    }

    #[test]
    fn homebrew_cellar() {
        let bin = exe_name();
        assert!(in_homebrew_cellar(&Path::new("/opt/homebrew/Cellar/mdtohtml/0.8.2/bin").join(bin)));
        assert!(in_homebrew_cellar(&Path::new("/home/linuxbrew/.linuxbrew/Cellar/mdtohtml/0.8.2_1/bin").join(bin)));
        assert!(!in_homebrew_cellar(&Path::new("/opt/homebrew/Cellar/other/1.0/bin").join(bin)));
        assert!(!in_homebrew_cellar(&Path::new("/opt/homebrew/bin").join(bin)));
        assert!(!in_homebrew_cellar(&Path::new("/Users/you/.cargo/bin").join(bin)));
    }

    #[test]
    fn quoting() {
        assert_eq!(quote(Path::new("/usr/local/bin/mdtohtml")), "/usr/local/bin/mdtohtml");
        if !cfg!(windows) {
            assert_eq!(quote(Path::new("/my tools/mdtohtml")), "'/my tools/mdtohtml'");
        }
    }
}
