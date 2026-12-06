//! 文書の先頭のメタデータ（front matter）。
//!
//! ```text
//! ---
//! title: 認証の方針
//! status: draft
//! ---
//! ```
//!
//! そのままだと区切り線と大きな見出しに化けるので、取り出して小さな表にする。
//! GitHub と同じく、文書の先頭にあるときだけ扱う（文書の途中の --- は区切り線のまま）。
//! YAML を完全には解釈せず、「キー: 値」の行と、その下の字下げした行・リストだけを読む。

use crate::escape_html;

/// 先頭のメタデータ（--- と --- の間）と、残りの本文に分ける
pub fn split(md: &str) -> (Option<&str>, &str) {
    let text = md.strip_prefix('\u{FEFF}').unwrap_or(md);
    let Some(first_end) = text.find('\n') else { return (None, md) };
    if text[..first_end].trim_end() != "---" {
        return (None, md);
    }
    let body_start = first_end + 1;
    // 1 行目が空行なら、メタデータではなく区切り線（pulldown-cmark・GitHub と同じ）
    if text[body_start..].lines().next().is_none_or(|l| l.trim().is_empty()) {
        return (None, md);
    }
    let mut pos = body_start;
    for line in text[body_start..].split_inclusive('\n') {
        let t = line.trim_end();
        if t == "---" || t == "..." {
            return (Some(&text[body_start..pos]), &text[pos + line.len()..]);
        }
        pos += line.len();
    }
    (None, md) // 閉じる行が無ければメタデータではない
}

/// 「キー: 値」の組にする。字下げした行やリスト（- 項目）は直前のキーの値につなげる
pub fn parse(yaml: &str) -> Vec<(String, String)> {
    let mut entries: Vec<(String, String)> = Vec::new();
    for line in yaml.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indented = line.starts_with([' ', '\t']) || trimmed.starts_with("- ") || trimmed == "-";
        if !indented {
            if let Some((key, value)) = trimmed.split_once(':') {
                entries.push((key.trim().to_string(), unquote(value.trim()).to_string()));
                continue;
            }
        }
        if let Some((_, value)) = entries.last_mut() {
            let (item, sep) = match trimmed.strip_prefix("- ") {
                Some(item) => (item, ", "),
                None => (trimmed, " "),
            };
            if !value.is_empty() && !matches!(value.as_str(), "|" | ">" | "|-" | ">-") {
                value.push_str(sep);
            } else {
                value.clear();
            }
            value.push_str(unquote(item.trim()));
        }
    }
    entries
}

/// "..." や '...' で囲まれた値から引用符を外す
fn unquote(s: &str) -> &str {
    for q in ['"', '\''] {
        if s.len() >= 2 && s.starts_with(q) && s.ends_with(q) {
            return &s[1..s.len() - 1];
        }
    }
    s
}

/// メタデータの表の HTML。「キー: 値」として読めなければ、書かれたまま表示する
pub fn html(yaml: &str) -> String {
    let entries = parse(yaml);
    if entries.is_empty() {
        return format!("<pre class=\"front-matter\"><code>{}</code></pre>\n", escape_html(yaml));
    }
    let rows: String = entries
        .iter()
        .map(|(k, v)| format!("<tr><th>{}</th><td>{}</td></tr>\n", escape_html(k), escape_html(v)))
        .collect();
    format!("<table class=\"front-matter\">\n<tbody>\n{rows}</tbody>\n</table>\n")
}

/// メタデータの title（あれば）
pub fn title(yaml: &str) -> Option<String> {
    parse(yaml)
        .into_iter()
        .find(|(k, v)| k.eq_ignore_ascii_case("title") && !v.is_empty())
        .map(|(_, v)| v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_only_at_the_start() {
        let (meta, rest) = split("---\ntitle: A\n---\n# Body\n");
        assert_eq!(meta, Some("title: A\n"));
        assert_eq!(rest, "# Body\n");
        assert_eq!(split("---\r\ntitle: A\r\n...\r\nbody").0, Some("title: A\r\n"));
        // 先頭でない、閉じていない、1 行目が空行（区切り線）のものはメタデータではない
        assert_eq!(split("# A\n---\nb: c\n---\n").0, None);
        assert_eq!(split("---\ntitle: A\n").0, None);
        assert_eq!(split("---\n\ntext\n---\n").0, None);
    }

    #[test]
    fn parses_keys_lists_and_quotes() {
        let yaml = "title: \"認証の方針\"\n# comment\nstatus: draft\ntags:\n  - auth\n  - jwt\ndescription: >\n  long\n  text\n";
        assert_eq!(
            parse(yaml),
            vec![
                ("title".into(), "認証の方針".into()),
                ("status".into(), "draft".into()),
                ("tags".into(), "auth, jwt".into()),
                ("description".into(), "long text".into()),
            ]
        );
        assert_eq!(title(yaml).as_deref(), Some("認証の方針"));
    }

    #[test]
    fn escapes_html() {
        let out = html("title: <script>alert(1)</script>\n");
        assert!(out.contains("&lt;script&gt;"), "{out}");
        assert!(!out.contains("<script>"));
        assert!(html("just text <b>\n").starts_with("<pre class=\"front-matter\"><code>just text &lt;b&gt;"));
    }
}
