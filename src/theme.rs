//! ライト／ダークの切り替えボタン（ページ右上の「自動・ライト・ダーク」）。
//!
//! スクリプトは使わない。ボタンの中身はラジオボタンで、選ばれたものを CSS の :has() が見て
//! 色を切り替える（mycss.rs・highlight.rs）。スクリプトを含まないので、メールのフィルターや
//! 古い環境でセキュリティの警告が出る心配がない。代わりに、選んだものは覚えず、
//! 開き直すと「自動」（OS の設定に合わせる）に戻る。
//!
//! - 印刷では、どれを選んでいても明るい色にし、ボタンも出さない
//! - :has() を使えない古いブラウザでは、ボタンを出さない（OS の設定に合わせる動きは同じ）

/// ラジオボタンの name と id の頭。本文の見出しの id と重ならないよう、mdtohtml- を付ける
const NAME: &str = "mdtohtml-theme";

/// <body> の先頭に入れるボタン。説明は表示言語に合わせる
pub fn toggle_html() -> String {
    let choices = [
        ("auto", "◐", crate::tr!("自動（OS の設定に合わせる）", "Auto (follow the OS)"), true),
        ("light", "☀\u{FE0E}", crate::tr!("ライト", "Light"), false),
        ("dark", "☾", crate::tr!("ダーク", "Dark"), false),
    ];
    let group = crate::tr!("表示の色", "Color theme");
    let mut html = format!(r#"<div class="theme-toggle" role="radiogroup" aria-label="{group}">"#);
    for (value, icon, label, checked) in choices {
        let checked = if checked { " checked" } else { "" };
        html.push_str(&format!(
            r#"<input type="radio" name="{NAME}" id="{NAME}-{value}"{checked}><label for="{NAME}-{value}" title="{label}" aria-label="{label}">{icon}</label>"#
        ));
    }
    html.push_str("</div>\n");
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_has_three_choices_and_no_script() {
        let html = toggle_html();
        for id in ["mdtohtml-theme-auto", "mdtohtml-theme-light", "mdtohtml-theme-dark"] {
            assert!(html.contains(&format!(r#"id="{id}""#)), "{html}");
            assert!(html.contains(&format!(r#"for="{id}""#)), "{html}");
        }
        assert_eq!(html.matches(" checked").count(), 1, "{html}"); // 最初は「自動」
        assert!(!html.contains("<script"), "{html}");
    }
}
