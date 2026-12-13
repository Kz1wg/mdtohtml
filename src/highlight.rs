//! コードブロックのシンタックスハイライト。
//!
//! 色は HTML に直接書かず、CSS のクラス（hl-…）で付ける。CSS は css() が返す
//! Solarized の明るいテーマと、ダークモードのとき（本文の CSS と同じ条件）だけ使う暗いテーマの差分。
//! ページの切り替えボタン（theme.rs）でライト・ダークを選んだときも、それに合わせる。
//! Solarized は強調の色が明暗で共通なので、暗いテーマで違うのは地の文字やコメントの色だけ。

use std::sync::OnceLock;
use syntect::highlighting::ThemeSet;
use syntect::html::{css_for_theme_with_class_style, ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::SyntaxSet;

const CLASS_STYLE: ClassStyle = ClassStyle::SpacedPrefixed { prefix: "hl-" };

/// Markdown のコードブロック言語名を syntect が認識できる名前に正規化する
fn normalize_lang(lang: &str) -> String {
    // 言語名の先頭にオプション（例: "rust,no_run")が付く場合があるので最初のトークンだけ使う
    let base = lang.split([',', ' ']).next().unwrap_or("").trim();
    let key = base.to_ascii_lowercase();
    match key.as_str() {
        "rs" | "rust" => "Rust".to_string(),
        "js" | "javascript" => "JavaScript".to_string(),
        "ts" | "typescript" => "TypeScript".to_string(),
        "py" | "python" => "Python".to_string(),
        "sh" | "bash" | "shell" => "Bash".to_string(),
        "toml" => "TOML".to_string(),
        "json" => "JSON".to_string(),
        "yaml" | "yml" => "YAML".to_string(),
        "html" | "htm" => "HTML".to_string(),
        "css" => "CSS".to_string(),
        "c" => "C".to_string(),
        "cpp" | "c++" => "C++".to_string(),
        "java" => "Java".to_string(),
        "go" => "Go".to_string(),
        "rb" | "ruby" => "Ruby".to_string(),
        "sql" => "SQL".to_string(),
        "xml" => "XML".to_string(),
        "md" | "markdown" => "Markdown".to_string(),
        other => other.to_string(), // そのまま渡して syntect に判断させる
    }
}

/// 構文定義の読み込みは重いので、プロセス内で1回だけ行う
fn syntax_set() -> &'static SyntaxSet {
    static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();
    SYNTAX_SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

/// コードとその言語名を受け取り、ハイライト済みの HTML 文字列を返す。
/// 認識できない言語の場合は、色を付けずにそのまま出す。
pub fn highlight_code(code: &str, lang: &str) -> String {
    let ss = syntax_set();
    let norm = normalize_lang(lang);
    let syntax = ss
        .find_syntax_by_name(&norm)
        .or_else(|| ss.find_syntax_by_extension(&norm))
        .unwrap_or_else(|| ss.find_syntax_plain_text());
    if syntax.name == ss.find_syntax_plain_text().name {
        // 色を付けない（ハイライトの CSS も要らない）
        return format!("<pre><code>{}</code></pre>", crate::escape_html(code));
    }

    let mut generator = ClassedHTMLGenerator::new_with_class_style(syntax, ss, CLASS_STYLE);
    for line in syntect::util::LinesWithEndings::from(code) {
        if generator.parse_html_for_line_which_includes_newline(line).is_err() {
            // 解釈できなかったときは、色を付けずにそのまま出す
            return format!("<pre><code>{}</code></pre>", crate::escape_html(code));
        }
    }
    format!("<pre><code>{}</code></pre>", generator.finalize())
}

/// ハイライトの色の CSS（コードを含む文書にだけ入れる）。
/// 明るいテーマ全体と、ダークモードのときだけ使う暗いテーマの差分。
/// 地の色と背景は本文の CSS（--color-code-text / --color-code-bg）で決めるので、.hl-code は除く
pub fn css() -> &'static str {
    static CSS: OnceLock<String> = OnceLock::new();
    CSS.get_or_init(|| {
        let themes = ThemeSet::load_defaults();
        let rules = |name: &str| {
            let css = css_for_theme_with_class_style(&themes.themes[name], CLASS_STYLE)
                .expect("組み込みテーマを CSS にできません");
            css_rules(&css)
        };
        let light = rules("Solarized (light)");
        let dark = rules("Solarized (dark)");
        let mut out = String::new();
        for (sel, body) in &light {
            out.push_str(&format!("{sel} {{ {body} }}\n"));
        }
        // 暗いテーマ：OS がダークモードのとき（ボタンで何も選んでいないとき）と、
        // ページの切り替えボタンでダークを選んだとき。ライトを選んだときは明るいテーマに戻す
        // （本文の CSS と同じ条件。印刷は @media screen の外なので明るいテーマのまま）
        let dark: Vec<_> = dark.iter().filter(|r| !light.contains(r)).collect();
        let light_of = |sel: &str| {
            light.iter().find(|(s, _)| s == sel).map_or("color: inherit;", |(_, b)| b.as_str())
        };
        let scoped = |root: &str, sel: &str| {
            sel.split(',').map(|s| format!("{root} {}", s.trim())).collect::<Vec<_>>().join(", ")
        };
        out.push_str("@media screen and (prefers-color-scheme: dark) {\n");
        for (sel, body) in &dark {
            out.push_str(&format!("    {sel} {{ {body} }}\n"));
        }
        out.push_str("}\n@media screen {\n");
        for (sel, _) in &dark {
            let sel_light = scoped(":root:has(#mdtohtml-theme-light:checked)", sel);
            out.push_str(&format!("    {sel_light} {{ {} }}\n", light_of(sel)));
        }
        for (sel, body) in &dark {
            let sel_dark = scoped(":root:has(#mdtohtml-theme-dark:checked)", sel);
            out.push_str(&format!("    {sel_dark} {{ {body} }}\n"));
        }
        out.push_str("}\n");
        out
    })
}

/// CSS を (セレクタ, 中身) の並びにする。コメントと .hl-code（地の色・背景）は除く
fn css_rules(css: &str) -> Vec<(String, String)> {
    let mut text = String::new();
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        text.push_str(&rest[..i]);
        rest = rest[i..].find("*/").map_or("", |j| &rest[i + j + 2..]);
    }
    text.push_str(rest);
    text.split('}')
        .filter_map(|r| {
            let (sel, body) = r.split_once('{')?;
            let sel = sel.split_whitespace().collect::<Vec<_>>().join(" ");
            let body = body.split_whitespace().collect::<Vec<_>>().join(" ");
            (!sel.is_empty() && sel != ".hl-code").then_some((sel, body))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_with_classes() {
        let html = highlight_code("fn main() {}\n", "rust");
        assert!(html.starts_with("<pre><code><span class=\"hl-source hl-rust\">"), "{html}");
        assert!(!html.contains("style="), "{html}");
        // 知らない言語・言語の指定なしは、エスケープしたテキストを色を付けずに出す
        assert_eq!(highlight_code("<b>&</b>\n", "unknown-lang"), "<pre><code>&lt;b&gt;&amp;&lt;/b&gt;\n</code></pre>");
        assert_eq!(highlight_code("a\n", ""), "<pre><code>a\n</code></pre>");
    }

    #[test]
    fn css_has_light_rules_and_dark_differences() {
        let css = css();
        assert!(css.contains(".hl-comment"), "{css}");
        assert!(!css.contains(".hl-code {"), "{css}");
        let (light, dark) = css.split_once("@media").unwrap();
        // 暗いテーマはコメントの色などが違う。強調の色（キーワードの緑など）は共通なので入れない
        assert!(dark.contains(".hl-comment"), "{dark}");
        assert!(dark.matches('{').count() < 60, "{dark}"); // 3 つの条件 × 違う所だけ
        assert!(dark.contains(":root:has(#mdtohtml-theme-dark:checked) .hl-comment"), "{dark}");
        assert!(dark.contains(":root:has(#mdtohtml-theme-light:checked) .hl-comment"), "{dark}");
        assert!(light.matches('{').count() > 80, "{light}");
    }
}
