//! 実際のファイル名、生成した HTML、終了コードをまとめて確かめる。
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("mdtohtml-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_mdtohtml"))
            .current_dir(&self.0)
            .env("MDTOHTML_LANG", "en")
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn conflicting_outputs_keep_the_first_result() {
    let f = Fixture::new("collision");
    f.write("index.md", "[a](spec.md) [b](spec.markdown)");
    f.write("spec.md", "# First");
    f.write("spec.markdown", "# Second");
    for args in [&["spec.md", "./spec.markdown"], &["-r", "index.md"]] {
        f.write("spec.html", "old");
        let out = f.run(args);
        assert_eq!(out.status.code(), Some(1));
        let error = String::from_utf8(out.stderr).unwrap();
        for name in ["spec.md", "spec.markdown", "spec.html"] {
            assert!(error.contains(name), "{error}");
        }
        assert!(f.read("spec.html").contains("<title>First</title>"));
    }
    assert!(
        f.run(&["spec.markdown", "./spec.markdown"])
            .status
            .success()
    );
    assert!(f.read("spec.html").contains("<title>Second</title>"));
}

#[cfg(unix)]
#[test]
fn recursive_links_use_the_alias_and_stay_in_scope() {
    use std::os::unix::fs::symlink;

    let f = Fixture::new("alias");
    fs::create_dir(f.0.join("docs")).unwrap();
    f.write(
        "docs/index.md",
        "[alias](alias.md#test) [real](spec.md) [outside](external.md) [back](../back.md)",
    );
    f.write("docs/spec.md", "# Test\n\n[loop](alias.md)");
    f.write("other.md", "# External");
    symlink("spec.md", f.0.join("docs/alias.md")).unwrap();
    symlink("../other.md", f.0.join("docs/external.md")).unwrap();
    symlink("docs/spec.md", f.0.join("back.md")).unwrap();

    let out = f.run(&["-r", "docs/index.md"]);
    assert!(out.status.success());
    let index = f.read("docs/index.html");
    for link in ["alias.html#test", "spec.html", "external.md", "../back.md"] {
        assert!(index.contains(&format!("href=\"{link}\"")), "{link}");
    }
    for name in ["docs/spec.html", "docs/alias.html"] {
        assert!(f.read(name).contains("href=\"alias.html\""));
    }
    assert!(!f.0.join("docs/external.html").exists());
    assert!(!f.0.join("back.html").exists());
    assert_eq!(
        String::from_utf8(out.stdout)
            .unwrap()
            .matches("Generated:")
            .count(),
        3
    );
}

#[test]
fn image_queries_and_fragments() {
    let f = Fixture::new("images");
    f.write("a.png", "png");
    f.write("a#b.svg", "svg");
    f.write(
        "index.md",
        "![a](a.png?v=2) ![b](a%23b.svg?v=1#icon) ![c](https://example.org/a.png?v=1)",
    );
    let out = f.run(&["-e", "index.md"]);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let html = f.read("index.html");
    assert!(html.contains("src=\"data:image/png;base64,cG5n\""));
    assert!(html.contains("src=\"data:image/svg+xml;base64,c3Zn#icon\""));
    assert!(html.contains("src=\"https://example.org/a.png?v=1\""));
}

#[test]
fn width_requires_a_css_number() {
    let f = Fixture::new("width");
    f.write("index.md", "# Width");
    for value in ["1..2em", ".", ".px", "12.", "1.2.3", "em"] {
        let out = f.run(&["--width", value, "index.md"]);
        assert_eq!(out.status.code(), Some(2), "{value}");
    }
    assert!(!f.0.join("index.html").exists());
    for (value, expected) in [("800", "800px"), (".5rem", ".5rem"), ("90.5%", "90.5%")] {
        assert!(f.run(&["--width", value, "index.md"]).status.success());
        let html = f.read("index.html");
        assert!(
            html.lines()
                .any(|l| l.contains("--content-width:") && l.ends_with(&format!("{expected};")))
        );
    }
}

#[test]
fn check_follows_links_only_with_recursive_and_never_writes_html() {
    let f = Fixture::new("check-recursive");
    f.write("index.md", "# A\n\n[B](b.md#heading) [local](#a-1)\n\n# A\n\n![ok](a%20b.png?v=2) ![remote](https://example.org/x.png) [ext](//example.org/a.md)");
    f.write("a b.png", "png");
    f.write("b.md", "# Heading\n\n[back](index.md) [missing](gone.md)");
    f.write("index.html", "unchanged");
    let out = f.run(&["--check", "index.md"]);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let out = f.run(&["--check", "-r", "-e", "--toc", "index.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8(out.stderr).unwrap().contains("gone.md"));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("Files checked: 2. Problems: 1")
    );
    f.write("b.md", "# Heading\n\n[back](index.md)");
    assert!(f.run(&["--check", "-r", "index.md"]).status.success());
    assert_eq!(f.read("index.html"), "unchanged");
    assert!(!f.0.join("b.html").exists());
}

#[test]
fn check_reports_all_problems_and_conversion_still_allows_warnings() {
    let f = Fixture::new("check-issues");
    f.write("index.md", "# A {#dup}\n\n## B {#dup}\n\n[bad](#nope) [other](b.md#wrong) ![image](gone.png?v=2) [missing](lost.md)\n\n`[ignored](code.md)`");
    f.write("b.md", "# Heading");
    let out = f.run(&["--check", "index.md"]);
    assert_eq!(out.status.code(), Some(1));
    let errors = String::from_utf8(out.stderr).unwrap();
    for problem in ["#dup", "#nope", "b.md#wrong", "gone.png", "lost.md"] {
        assert!(errors.contains(problem), "{errors}");
    }
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("Problems: 5")
    );
    assert!(!f.0.join("index.html").exists());
    assert!(f.run(&["-l", "-e", "index.md"]).status.success());
    assert!(f.0.join("index.html").is_file());
}

#[test]
fn check_detects_conflicts_before_output_exists() {
    let f = Fixture::new("check-conflict");
    f.write("index.md", "[a](spec.md) [b](spec.markdown)");
    f.write("spec.md", "# First");
    f.write("spec.markdown", "# Second\n\n[bad](#missing)");
    let out = f.run(&["--check", "-r", "index.md"]);
    assert_eq!(out.status.code(), Some(1));
    let errors = String::from_utf8(out.stderr).unwrap();
    assert!(errors.contains("spec.html") && errors.contains("#missing"));
    assert!(!f.0.join("spec.html").exists());
    assert!(!f.0.join("index.html").exists());
}

#[test]
fn incomplete_recursive_check_fails() {
    let f = Fixture::new("check-limit");
    for i in 0..31 {
        f.write(&format!("{i}.md"), &format!("[next]({}.md)", (i + 1) % 31));
    }
    let out = f.run(&["--check", "-r", "0.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8(out.stderr).unwrap().contains("30.md"));
    assert!(!f.0.join("0.html").exists());
}

#[test]
fn numbered_headings_can_be_linked_by_number() {
    let f = Fixture::new("heading-alias");
    f.write("index.md", "# Index\n\n[ch. 4](plan.md#4) [D-01](plan.md#D-01) [here](#1)\n\n## 1. Intro\n");
    f.write("plan.md", "# Plan\n\n## 4. Review\n\n### D-01 Decision\n");
    let out = f.run(&["--check", "index.md"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    f.write("index.md", "# Index\n\n[missing](plan.md#9)\n");
    let out = f.run(&["--check", "index.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("plan.md#9"));

    assert!(f.run(&["plan.md"]).status.success());
    let html = f.read("plan.html");
    assert!(html.contains("<span id=\"4\" class=\"heading-alias\"></span>"), "{html}");
    assert!(html.contains("<span id=\"D-01\" class=\"heading-alias\"></span>"), "{html}");
}

#[test]
fn recursive_pages_link_back_to_the_entry() {
    let f = Fixture::new("doc-nav");
    fs::create_dir_all(f.0.join("00_状態 と予定")).unwrap();
    f.write("index.md", "# doc の入り口\n\n[plan](00_状態%20と予定/plan.md) [top](top.md)\n");
    f.write("00_状態 と予定/plan.md", "# Plan\n\n[top](../top.md)\n");
    f.write("top.md", "no heading\n");
    assert!(f.run(&["-r", "index.md"]).status.success());

    assert!(!f.read("index.html").contains("doc-nav\""), "起点には付けない");
    let plan = f.read("00_状態 と予定/plan.html");
    assert!(
        plan.contains("<nav class=\"doc-nav\"><a href=\"../index.html\">← doc の入り口</a></nav>"),
        "{plan}"
    );
    assert!(f.read("top.html").contains("<a href=\"index.html\">← doc の入り口</a>"));

    // 起点に題名がなければファイル名。-r なしでは付けない
    f.write("start.md", "[top](top.md)\n");
    assert!(f.run(&["-r", "start.md"]).status.success());
    // top.md は index.md と start.md のどちらからもたどれるが、この実行の起点は start.md
    assert!(f.read("top.html").contains("<a href=\"start.html\">← start</a>"));
    assert!(f.run(&["top.md"]).status.success());
    assert!(!f.read("top.html").contains("doc-nav\""));
}

#[test]
fn check_reports_html_older_than_markdown() {
    let f = Fixture::new("stale");
    f.write("index.md", "# Index\n\n[spec](spec.md)\n");
    f.write("spec.md", "# Spec\n");
    // まだ HTML が無い文書は問題にしない
    assert!(f.run(&["--check", "-r", "index.md"]).status.success());

    assert!(f.run(&["-r", "index.md"]).status.success());
    assert!(f.run(&["--check", "-r", "index.md"]).status.success());

    // HTML を作った後で Markdown を直した
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    fs::File::options().write(true).open(f.0.join("spec.html")).unwrap().set_modified(old).unwrap();
    let out = f.run(&["--check", "-r", "index.md"]);
    assert_eq!(out.status.code(), Some(1));
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(error.contains("out of date") && error.contains("spec.html"), "{error}");
    assert!(!error.contains("index.html"), "{error}");
    assert!(String::from_utf8(out.stdout).unwrap().contains("Problems: 1"));
}

#[test]
fn problems_show_the_line_number() {
    let f = Fixture::new("lines");
    f.write(
        "index.md",
        "---\ntitle: T\n---\n# Index\n\n**「重要」**です。[a](missing.md)\n\n## Same {#x}\n\n## Again {#x}\n\nText\n[b](missing.md) ![i](nope.png)\n[c](#nowhere)\n",
    );
    let out = f.run(&["--check", "index.md"]);
    let error = String::from_utf8(out.stderr).unwrap();
    for expected in [
        "missing.md (linked from index.md:6)",
        "missing.md (linked from index.md:13)",
        "Duplicate heading ID: #x (in index.md:10)",
        "nope.png (in index.md:13)",
        "#nowhere (in index.md:14)",
    ] {
        assert!(error.contains(expected), "{expected}\n{error}");
    }

    // 変換時の警告にも行番号が付く（.md へのリンクを調べるのは -l のとき）
    let out = f.run(&["-l", "index.md"]);
    assert!(out.status.success());
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(error.contains("(linked from index.md:6)") && error.contains("(linked from index.md:13)"), "{error}");
}
