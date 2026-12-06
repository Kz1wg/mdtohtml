//! 表示言語（日本語 / 英語）の切り替え。
//!
//! 次の順に見て、最初に見つかった設定が "ja" で始まれば日本語、それ以外は英語にする。
//! 1. MDTOHTML_LANG（明示的な指定。AI エージェントやテスト用）
//! 2. LC_ALL → LC_MESSAGES → LANG（macOS / Linux の一般的な設定）
//! 3. OS の言語設定（Windows のように LANG が無い環境向け）

use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Ja,
    En,
}

/// 表示言語（初回だけ判定して使い回す）
pub fn lang() -> Lang {
    static LANG: OnceLock<Lang> = OnceLock::new();
    *LANG.get_or_init(detect)
}

fn detect() -> Lang {
    let env = |key: &str| std::env::var(key).ok().filter(|v| !v.trim().is_empty());
    let tag = env("MDTOHTML_LANG")
        .or_else(|| env("LC_ALL"))
        .or_else(|| env("LC_MESSAGES"))
        .or_else(|| env("LANG"))
        .or_else(sys_locale::get_locale);
    from_tag(tag.as_deref())
}

/// "ja_JP.UTF-8"・"ja-JP"・"ja" などを日本語、それ以外（"en_US.UTF-8"・"C" など）を英語とみなす
pub fn from_tag(tag: Option<&str>) -> Lang {
    match tag {
        Some(t) if t.trim().to_ascii_lowercase().starts_with("ja") => Lang::Ja,
        _ => Lang::En,
    }
}

/// 表示言語に合わせて、日本語と英語のどちらかを選ぶ（選ばれた方だけを評価する）
#[macro_export]
macro_rules! tr {
    ($ja:expr, $en:expr $(,)?) => {
        match $crate::i18n::lang() {
            $crate::i18n::Lang::Ja => $ja,
            $crate::i18n::Lang::En => $en,
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags() {
        assert_eq!(from_tag(Some("ja_JP.UTF-8")), Lang::Ja);
        assert_eq!(from_tag(Some("ja-JP")), Lang::Ja);
        assert_eq!(from_tag(Some("JA")), Lang::Ja);
        assert_eq!(from_tag(Some("en_US.UTF-8")), Lang::En);
        assert_eq!(from_tag(Some("C")), Lang::En);
        assert_eq!(from_tag(Some("C.UTF-8")), Lang::En);
        assert_eq!(from_tag(None), Lang::En);
    }
}
