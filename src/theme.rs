//! ライト／ダークの切り替えボタン（ページの右上、目次を左に出しているときは目次の上にある「自動・ライト・ダーク」）。
//!
//! スクリプトは使わない。ボタンの中身はラジオボタンで、選ばれたものを CSS の :has() が見て
//! 色を切り替える（mycss.rs・highlight.rs）。スクリプトを含まないので、メールのフィルターや
//! 古い環境でセキュリティの警告が出る心配がない。代わりに、選んだものは覚えず、
//! 開き直すと最初の色（--theme。既定は自動＝OS の設定に合わせる）に戻る。
//!
//! - 開いたときに選ばれているものは --theme で決める（既定は自動）
//! - 印刷では、どれを選んでいても明るい色にし、ボタンも出さない
//! - :has() を使えない古いブラウザでは、ボタンを出さない（OS の設定に合わせる動きは同じ）

/// 開いたときの表示の色（--theme）
#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Theme {
    /// 見る人の OS の設定に合わせる
    Auto,
    /// OS の設定に関係なく明るい色
    Light,
    /// OS の設定に関係なく暗い色
    Dark,
}

/// ラジオボタンの name と id の頭。本文の見出しの id と重ならないよう、mdtohtml- を付ける
const NAME: &str = "mdtohtml-theme";

/// <body> の先頭に入れるボタン。initial が最初に選ばれている。説明は表示言語に合わせる
pub fn toggle_html(initial: Theme) -> String {
    let choices = [
        ("auto", "◐", crate::tr!("自動（OS の設定に合わせる）", "Auto (follow the OS)"), Theme::Auto),
        ("light", "☀\u{FE0E}", crate::tr!("ライト", "Light"), Theme::Light),
        ("dark", "☾", crate::tr!("ダーク", "Dark"), Theme::Dark),
    ];
    let group = crate::tr!("表示の色", "Color theme");
    let mut html = format!(r#"<div class="theme-toggle" role="radiogroup" aria-label="{group}">"#);
    for (value, icon, label, theme) in choices {
        let checked = if theme == initial { " checked" } else { "" };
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
        let html = toggle_html(Theme::Auto);
        for id in ["mdtohtml-theme-auto", "mdtohtml-theme-light", "mdtohtml-theme-dark"] {
            assert!(html.contains(&format!(r#"id="{id}""#)), "{html}");
            assert!(html.contains(&format!(r#"for="{id}""#)), "{html}");
        }
        assert_eq!(html.matches(" checked").count(), 1, "{html}"); // 最初は「自動」
        assert!(!html.contains("<script"), "{html}");
    }

    #[test]
    fn initial_choice_follows_the_option() {
        for (theme, id) in [(Theme::Light, "mdtohtml-theme-light"), (Theme::Dark, "mdtohtml-theme-dark")] {
            let html = toggle_html(theme);
            assert!(html.contains(&format!(r#"id="{id}" checked>"#)), "{html}");
            assert_eq!(html.matches(" checked").count(), 1, "{html}");
        }
    }
}
