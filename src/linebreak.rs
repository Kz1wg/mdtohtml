//! 段落の途中の改行（ソフト改行）の扱い。
//!
//! Markdown の段落の途中の改行は HTML でも改行になり、ブラウザは空白として表示する。
//! 英語では単語の区切りとして必要だが、日本語・中国語では「です。 次の文」のように
//! 余計な空白になる。そこで、改行の前後が両方とも日本語・中国語の文字なら改行を取り除く
//! （pandoc の east_asian_line_breaks と同じ考え方）。
//! 韓国語は単語を空白で区切るので対象外。英語と日本語の間の改行はそのまま残す。

use pulldown_cmark::{Event, Tag, TagEnd};
use std::collections::HashSet;

/// 前後が日本語・中国語の文字であるソフト改行を取り除く
pub fn join_cjk_line_breaks(events: &mut Vec<Event<'_>>) {
    let remove: HashSet<usize> = (0..events.len())
        .filter(|&i| matches!(events[i], Event::SoftBreak))
        .filter(|&i| {
            let before = neighbor_char(events[..i].iter().rev(), true);
            let after = neighbor_char(events[i + 1..].iter(), false);
            before.is_some_and(is_cjk) && after.is_some_and(is_cjk)
        })
        .collect();
    if remove.is_empty() {
        return;
    }
    let kept = std::mem::take(events)
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !remove.contains(i))
        .map(|(_, e)| e);
    events.extend(kept);
}

/// 改行に隣り合う文字。強調・リンクなどの境目は飛ばして、その内側の文字を見る。
/// last = true なら直前のテキストの最後の文字、false なら直後のテキストの最初の文字
fn neighbor_char<'e, 'a: 'e>(events: impl Iterator<Item = &'e Event<'a>>, last: bool) -> Option<char> {
    for ev in events {
        match ev {
            Event::Text(t) => return if last { t.chars().last() } else { t.chars().next() },
            Event::Start(Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. })
            | Event::End(TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link) => {}
            // インラインコード・数式・HTML などに接する改行は、そのまま残す
            _ => return None,
        }
    }
    None
}

/// 日本語・中国語の文字（文字の間に空白を入れない文字）か
pub(crate) fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x3000..=0x303F       // 和文の記号・句読点（、。「」など）
        | 0x3040..=0x309F     // ひらがな
        | 0x30A0..=0x30FF     // カタカナ
        | 0x31F0..=0x31FF     // カタカナ拡張
        | 0x3400..=0x4DBF     // 漢字（拡張 A）
        | 0x4E00..=0x9FFF     // 漢字
        | 0xF900..=0xFAFF     // 互換漢字
        | 0xFF01..=0xFF60     // 全角の英数字・記号（！？（）など）
        | 0xFF61..=0xFF9F     // 半角カタカナ・句読点
        | 0x20000..=0x3FFFF   // 漢字（拡張 B 以降）
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(md: &str) -> String {
        let mut popts = pulldown_cmark::Options::empty();
        popts.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
        let mut events: Vec<Event> = pulldown_cmark::Parser::new_ext(md, popts).collect();
        join_cjk_line_breaks(&mut events);
        let mut out = String::new();
        pulldown_cmark::html::push_html(&mut out, events.into_iter());
        out
    }

    #[test]
    fn joins_japanese_lines() {
        assert_eq!(render("一文目です。\n二文目です。\n"), "<p>一文目です。二文目です。</p>\n");
        assert_eq!(render("カタカナ\nひらがな\n漢字\n"), "<p>カタカナひらがな漢字</p>\n");
        assert_eq!(render("（注）\n本文\n"), "<p>（注）本文</p>\n");
    }

    #[test]
    fn joins_across_inline_markup() {
        assert_eq!(render("**大事。**\n次の文\n"), "<p><strong>大事。</strong>次の文</p>\n");
        assert_eq!(render("[設計](d.md)を\n見る\n"), "<p><a href=\"d.md\">設計</a>を見る</p>\n");
        assert_eq!(render("前の文。\n~~取り消し~~\n"), "<p>前の文。<del>取り消し</del></p>\n");
    }

    #[test]
    fn keeps_other_line_breaks() {
        // 英語どうし、英語と日本語の間、韓国語は改行（ブラウザでは空白）を残す
        assert_eq!(render("first line\nsecond line\n"), "<p>first line\nsecond line</p>\n");
        assert_eq!(render("日本語\nEnglish\n"), "<p>日本語\nEnglish</p>\n");
        assert_eq!(render("English\n日本語\n"), "<p>English\n日本語</p>\n");
        assert_eq!(render("한국어\n문장\n"), "<p>한국어\n문장</p>\n");
        // インラインコードに接する改行も残す
        assert_eq!(render("漢字`code`\n漢字\n"), "<p>漢字<code>code</code>\n漢字</p>\n");
        // 強制改行（行末の空白 2 つ）はそのまま
        assert_eq!(render("一行目  \n二行目\n"), "<p>一行目<br />\n二行目</p>\n");
    }
}
