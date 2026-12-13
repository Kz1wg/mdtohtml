//! Mermaid（フローチャート・シーケンス図など）を描画するタグを作る。
//! ```mermaid のコードブロックを含む文書にだけ書き出す。
//!
//! - 既定: jsDelivr（CDN）から読み込む。バージョンを固定し、SRI で改ざんを検知する
//! - --offline: Mermaid 本体を HTML に埋め込み、外部に通信しない（約 5.8MB 増える）
//! - securityLevel は "strict"。図のラベル中の HTML やクリック時の処理は動かない
//!   （文書側の設定 `---config---` からは securityLevel を変更できない）
//!
//! 読み込みに失敗した場合は、図のコードがそのまま表示される。
//! 同梱ファイルは npm の mermaid@12.4.1 の dist から無変更でコピーしたもの（assets/mermaid/README.md 参照）。

use std::sync::OnceLock;

const MERMAID_JS: &str = include_str!("../assets/mermaid/mermaid.min.js");

/// CDN から読み込むタグ。integrity は同梱ファイルの sha384（jsDelivr の配信物と一致を確認済み）
const CDN_HEAD: &str = r#"<script defer src="https://cdn.jsdelivr.net/npm/mermaid@12.4.1/dist/mermaid.min.js" integrity="sha384-z0cuOi4jvuyyFKlaE/uufTDT1IuX+FasUgwIYWcQpTQbzihEruzZs4waB7YMxREO" crossorigin="anonymous"></script>"#;

/// 図を描画するスクリプト。配色は本文の CSS に合わせ、矢印のラベルは
/// 「線を切って文字だけ」を乗せる見た目にする。
/// Mermaid を読み込めなかったときは何もせず、コードを残す
const RENDER_SCRIPT: &str = r##"document.addEventListener("DOMContentLoaded", function () {
  if (typeof mermaid === "undefined") return;
  mermaid.initialize({
    startOnLoad: false,
    securityLevel: "strict",
    theme: "base",
    themeVariables: {
      fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'Noto Sans', Helvetica, Arial, sans-serif",
      primaryColor: "#eaf3fb",
      primaryBorderColor: "#3498db",
      primaryTextColor: "#2c3e50",
      lineColor: "#5d6d7e",
      secondaryColor: "#fdf2e3",
      tertiaryColor: "#f5f5f5",
      edgeLabelBackground: "#ffffff"
    },
    themeCSS: ".labelBkg { background-color: #ffffff !important; } .edgeLabel p { color: #5d6d7e; font-size: 13px; }"
  });
  mermaid.run({ querySelector: "pre.mermaid" });
});"##;

/// <head> に入れる Mermaid 一式。offline なら埋め込み、そうでなければ CDN から読み込む
pub fn head(offline: bool) -> &'static str {
    static OFFLINE: OnceLock<String> = OnceLock::new();
    static CDN: OnceLock<String> = OnceLock::new();
    if offline {
        OFFLINE.get_or_init(|| {
            format!("<script>\n{MERMAID_JS}\n</script>\n<script>\n{RENDER_SCRIPT}\n</script>")
        })
    } else {
        CDN.get_or_init(|| format!("{CDN_HEAD}\n<script>\n{RENDER_SCRIPT}\n</script>"))
    }
}

/// コードブロックの言語指定が mermaid か（"mermaid" の後ろに属性が続いてもよい）
pub fn is_mermaid(lang: &str) -> bool {
    lang.split_whitespace().next() == Some("mermaid")
}

/// 図のコードを、Mermaid が描画する要素にする（コードはエスケープする）
pub fn block_html(code: &str) -> String {
    format!("<pre class=\"mermaid\">{}</pre>", crate::escape_html(code))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha384_b64(data: &[u8]) -> String {
        use sha2::{Digest, Sha384};
        crate::base64_encode(&Sha384::digest(data))
    }

    #[test]
    fn cdn_integrity_matches_bundled_file() {
        let h = head(false);
        assert!(h.contains(&format!("integrity=\"sha384-{}\"", sha384_b64(MERMAID_JS.as_bytes()))),
            "同梱ファイルが配布元と一致しません。改行コードが変換されていないか（.gitattributes）、CDN_HEAD の integrity を更新し忘れていないか確認してください"
        );
        assert!(h.contains("crossorigin=\"anonymous\""));
        assert!(h.contains("typeof mermaid === \"undefined\""));
        assert!(h.contains("securityLevel: \"strict\""));
    }

    #[test]
    fn offline_has_no_external_script() {
        let h = head(true);
        assert!(!h.contains("<script defer src="));
        assert!(!h.contains("cdn.jsdelivr"));
    }

    #[test]
    fn bundled_file_does_not_break_out_of_script() {
        assert!(!MERMAID_JS.to_ascii_lowercase().contains("</script"));
    }

    #[test]
    fn detects_language() {
        assert!(is_mermaid("mermaid"));
        assert!(is_mermaid("mermaid {.wide}"));
        assert!(!is_mermaid("mermaidx"));
        assert!(!is_mermaid("rust"));
        assert!(!is_mermaid(""));
    }

    #[test]
    fn code_is_escaped() {
        assert_eq!(
            block_html("A[\"<img src=x onerror=alert(1)>\"] --> B</pre><script>"),
            "<pre class=\"mermaid\">A[&quot;&lt;img src=x onerror=alert(1)&gt;&quot;] --&gt; B&lt;/pre&gt;&lt;script&gt;</pre>"
        );
    }
}
