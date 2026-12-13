//! 文書の言語（<html lang="…">）を本文の文字から決める。
//!
//! lang があると、ブラウザは日本語・中国語・韓国語でそれぞれに合った字形のフォントを選び、
//! 読み上げソフトも正しい言語で読む。コード（ブロックとインライン）は見ず、本文の文字だけで決める。
//! 日本語・中国語・韓国語の文字が本文の英字の 1/3 以上あれば、その言語の文書とみなす
//! （日本語の技術文書は英字の識別子を多く含むが、それでも文の大半は日本語になる。
//! 英語の文書に日本語の単語が少し入っているだけなら英語のまま）。
//!
//! それ以外は、英語の機能語（the, and, of …）が本文の単語の 1 割以上あるときだけ英語とする。
//! フランス語・ドイツ語などの文書に en を付けると、読み上げソフトが英語の発音で読んでしまうので、
//! 英語と言い切れないときは lang を付けない（ブラウザ・読み上げソフトの既定の言語になる）。

use pulldown_cmark::{Event, Tag, TagEnd};

/// 英語の文に多く、ほかの言語（フランス語・ドイツ語・スペイン語など）の単語と重ならない機能語
const ENGLISH_WORDS: &[&str] = &[
    "the", "and", "of", "to", "is", "are", "for", "with", "this", "that", "it", "be", "by",
    "from", "you", "we", "or", "not", "at", "if", "can", "has", "have", "should", "when", "which",
];

/// 本文の文字から文書の言語を決める（ja / zh / ko / en）。決められなければ None
pub fn detect(events: &[Event<'_>]) -> Option<&'static str> {
    let (mut kana, mut han, mut hangul, mut latin) = (0usize, 0usize, 0usize, 0usize);
    let (mut words, mut english) = (0usize, 0usize);
    let mut in_code = false;
    for ev in events {
        let t = match ev {
            Event::Start(Tag::CodeBlock(_)) => {
                in_code = true;
                continue;
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code = false;
                continue;
            }
            Event::Text(t) if !in_code => t,
            _ => continue,
        };
        for c in t.chars() {
            match c {
                '\u{3040}'..='\u{30FF}' | '\u{31F0}'..='\u{31FF}' | '\u{FF66}'..='\u{FF9F}' => kana += 1,
                '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' | '\u{F900}'..='\u{FAFF}' => han += 1,
                '\u{AC00}'..='\u{D7AF}' | '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' => hangul += 1,
                c if c.is_ascii_alphabetic() => latin += 1,
                _ => {}
            }
        }
        for w in t.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| !w.is_empty()) {
            words += 1;
            if ENGLISH_WORDS.contains(&w.to_ascii_lowercase().as_str()) {
                english += 1;
            }
        }
    }
    let cjk = kana + han + hangul;
    if cjk > 0 && cjk * 3 >= latin {
        Some(if kana > 0 {
            "ja" // 漢字だけの短い文書もあるが、日本語の文には必ずかなが入る
        } else if hangul >= han {
            "ko"
        } else {
            "zh"
        })
    } else if english >= 2 && english * 10 >= words {
        Some("en")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lang(md: &str) -> Option<&'static str> {
        let events: Vec<Event> = pulldown_cmark::Parser::new(md).collect();
        detect(&events)
    }

    #[test]
    fn detects_document_language() {
        assert_eq!(lang("# 設計メモ\n\n`ConvertOptions` に `lang` を追加する。API は変えない。\n"), Some("ja"));
        assert_eq!(lang("# 设计说明\n\n这个工具把 Markdown 转换成 HTML。\n"), Some("zh"));
        assert_eq!(lang("# 설계 메모\n\n이 도구는 Markdown을 HTML로 변환한다.\n"), Some("ko"));
        assert_eq!(lang("# Design notes\n\nConvert the files and check the links.\n"), Some("en"));
    }

    #[test]
    fn leaves_other_languages_unlabeled() {
        // 英語と言い切れない文書には lang を付けない
        assert_eq!(lang("Ce fichier convertit le Markdown en HTML. Il est simple et rapide, et les liens sont conservés.\n"), None);
        assert_eq!(lang("Dieses Werkzeug wandelt Markdown in HTML um. Es ist einfach und schnell.\n"), None);
        assert_eq!(lang("Esta herramienta convierte Markdown en HTML. Es simple y rápida.\n"), None);
        assert_eq!(lang("# RevC_20240908\n\n```python\nimport pandas\n```\n"), None); // 本文がほぼ無い
        assert_eq!(lang(""), None);
    }

    #[test]
    fn ignores_code_and_a_few_foreign_words() {
        // コードの中の日本語は見ない
        assert_eq!(lang("Run it.\n\n```\n// 日本語のコメント\n```\n\nAnd `日本語` too.\n"), Some("en"));
        // 英語の文に日本語の単語が少し入っているだけなら英語
        assert_eq!(lang("The word 目次 means table of contents in Japanese, used in the header.\n"), Some("en"));
    }
}
