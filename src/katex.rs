//! KaTeX（数式描画）を読み込むタグを作る。数式を含む文書にだけ書き出す。
//!
//! - 既定: jsDelivr（CDN）から読み込む。バージョンを固定し、SRI で改ざんを検知する
//! - --offline: JS・CSS・フォントを HTML に埋め込み、外部に通信しない
//!
//! どちらでも読み込みに失敗した場合は、数式が TeX の文字のまま表示される。
//! 同梱ファイルは npm の katex@0.16.11 の dist から無変更でコピーしたもの（assets/katex/README.md 参照）。

use std::sync::OnceLock;

/// CDN から読み込むタグ。integrity は同梱ファイルの sha384（jsDelivr の配信物と一致を確認済み）。
/// バージョンを上げるときは同梱ファイルと一緒に更新する（テストで一致を確認する）
const CDN_HEAD: &str = r#"<link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css" integrity="sha384-nB0miv6/jRmo5UMMR1wu3Gz6NLsoTkbqJghGIsx//Rlm+ZU03BU6SQNC66uf4l5+" crossorigin="anonymous">
<script defer src="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js" integrity="sha384-7zkQWkzuo3B5mTepMUcHkMB5jZaolc2xDwL6VFqjFALcbeS9Ggm/Yr2r3Dy4lfFg" crossorigin="anonymous"></script>"#;

const KATEX_JS: &str = include_str!("../assets/katex/katex.min.js");
const KATEX_CSS: &str = include_str!("../assets/katex/katex.min.css");

macro_rules! fonts {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../assets/katex/fonts/", $name, ".woff2")) as &[u8])),*]
    };
}

/// KaTeX が使うフォント（woff2 のみ同梱。woff2 は主要ブラウザすべてが対応）
const FONTS: &[(&str, &[u8])] = fonts!(
    "KaTeX_AMS-Regular",
    "KaTeX_Caligraphic-Bold",
    "KaTeX_Caligraphic-Regular",
    "KaTeX_Fraktur-Bold",
    "KaTeX_Fraktur-Regular",
    "KaTeX_Main-Bold",
    "KaTeX_Main-BoldItalic",
    "KaTeX_Main-Italic",
    "KaTeX_Main-Regular",
    "KaTeX_Math-BoldItalic",
    "KaTeX_Math-Italic",
    "KaTeX_SansSerif-Bold",
    "KaTeX_SansSerif-Italic",
    "KaTeX_SansSerif-Regular",
    "KaTeX_Script-Regular",
    "KaTeX_Size1-Regular",
    "KaTeX_Size2-Regular",
    "KaTeX_Size3-Regular",
    "KaTeX_Size4-Regular",
    "KaTeX_Typewriter-Regular",
);

/// 文書内の .math 要素を描画するスクリプト。
/// KaTeX を読み込めなかったとき（オフラインで CDN に届かない等）は何もせず、TeX の文字を残す
const RENDER_SCRIPT: &str = r#"document.addEventListener("DOMContentLoaded", function () {
  if (typeof katex === "undefined") return;
  document.querySelectorAll(".math").forEach(function (el) {
    katex.render(el.textContent, el, {
      displayMode: el.classList.contains("math-display"),
      throwOnError: false
    });
  });
});"#;

/// フォントの参照を data URI に置き換えた CSS
fn embedded_css() -> String {
    let mut css = KATEX_CSS.to_owned();
    for (name, data) in FONTS {
        let original = format!(
            r#"url(fonts/{name}.woff2) format("woff2"),url(fonts/{name}.woff) format("woff"),url(fonts/{name}.ttf) format("truetype")"#
        );
        let embedded = format!(
            r#"url(data:font/woff2;base64,{}) format("woff2")"#,
            crate::base64_encode(data)
        );
        css = css.replace(&original, &embedded);
    }
    css
}

/// <head> に入れる KaTeX 一式。offline なら埋め込み、そうでなければ CDN から読み込む
/// （初回だけ組み立てて使い回す）
pub fn head(offline: bool) -> &'static str {
    static OFFLINE: OnceLock<String> = OnceLock::new();
    static CDN: OnceLock<String> = OnceLock::new();
    if offline {
        OFFLINE.get_or_init(|| {
            format!(
                "<style>\n{}\n</style>\n<script>\n{}\n</script>\n<script>\n{}\n</script>",
                embedded_css(),
                KATEX_JS,
                RENDER_SCRIPT
            )
        })
    } else {
        CDN.get_or_init(|| format!("{CDN_HEAD}\n<script>\n{RENDER_SCRIPT}\n</script>"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SRI 用の sha384（base64）
    fn sha384_b64(data: &[u8]) -> String {
        use sha2::{Digest, Sha384};
        crate::base64_encode(&Sha384::digest(data))
    }

    #[test]
    fn cdn_integrity_matches_bundled_files() {
        // CDN の integrity と同梱ファイルがずれていないこと（バージョン更新時の更新漏れ防止）
        let h = head(false);
        assert!(h.contains(&format!("integrity=\"sha384-{}\"", sha384_b64(KATEX_JS.as_bytes()))),
            "同梱ファイルが配布元と一致しません。改行コードが変換されていないか（.gitattributes）、CDN_HEAD の integrity を更新し忘れていないか確認してください"
        );
        assert!(h.contains(&format!("integrity=\"sha384-{}\"", sha384_b64(KATEX_CSS.as_bytes()))),
            "同梱ファイルが配布元と一致しません。改行コードが変換されていないか（.gitattributes）、CDN_HEAD の integrity を更新し忘れていないか確認してください"
        );
        assert_eq!(h.matches("crossorigin=\"anonymous\"").count(), 2);
        assert!(h.contains("typeof katex === \"undefined\""));
    }

    #[test]
    fn offline_has_no_external_references() {
        let h = head(true);
        // フォントがすべて埋め込まれ、外部ファイルや CDN への参照が残っていない
        assert!(!h.contains("url(fonts/"), "未置換のフォント参照が残っている");
        assert!(!h.contains("cdn.jsdelivr"));
        assert_eq!(h.matches("data:font/woff2;base64,").count(), FONTS.len());
    }

    #[test]
    fn assets_do_not_break_out_of_tags() {
        // 同梱ファイルに閉じタグが含まれていると <script>/<style> が途中で終わってしまう
        assert!(!KATEX_JS.to_ascii_lowercase().contains("</script"));
        assert!(!KATEX_CSS.to_ascii_lowercase().contains("</style"));
    }
}
