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
