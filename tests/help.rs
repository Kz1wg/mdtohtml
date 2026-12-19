//! ヘルプが 80 桁の端末に収まるか（日本語・英語、-h と --help）。
//! 表示言語はプロセスごとに決まるので、実行ファイルを MDTOHTML_LANG を変えて起動して確かめる。

use std::process::Command;

/// 表示幅の概算（ASCII は 1、それ以外は 2）
fn width(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

fn help(lang: &str, flag: &str) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_mdtohtml"))
        .arg(flag)
        .env("MDTOHTML_LANG", lang)
        .output()
        .expect("mdtohtml を起動できません");
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn help_fits_in_80_columns() {
    for lang in ["ja", "en"] {
        for flag in ["-h", "--help", "--help-mermaid", "--help-math", "--help-css"] {
            let text = help(lang, flag);
            for line in text.lines() {
                assert!(width(line) <= 80, "{lang} {flag}: {} 桁\n{line}", width(line));
            }
        }
    }
}

#[test]
fn wrapped_lines_keep_the_indent() {
    // 折り返した続きの行も、説明の始まりの桁にそろう（左端から始まらない）
    let text = help("ja", "--help");
    let start = text.find("      --offline").unwrap();
    let block: Vec<&str> = text[start..].lines().take_while(|l| !l.is_empty()).skip(1).collect();
    assert!(block.len() >= 2, "{block:?}");
    assert!(block.iter().all(|l| l.trim().is_empty() || l.starts_with("          ")), "{block:?}");
}

#[test]
fn topic_helps_need_no_file_and_are_listed_in_help() {
    for lang in ["ja", "en"] {
        assert!(help(lang, "--help-mermaid").contains("```mermaid"));
        assert!(help(lang, "--help-math").contains("katex.org"));
        assert!(help(lang, "--help-css").contains("--dark-color-heading"));
        let full = help(lang, "--help");
        for flag in ["--help-mermaid", "--help-math", "--help-css"] {
            assert!(full.contains(flag), "{lang} {flag}");
        }
    }
}
