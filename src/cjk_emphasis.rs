//! 日本語・中国語の文で太字・斜体（`**` / `*`）が効かない問題への対処。
//!
//! CommonMark では、`**「重要」**です` のように、閉じる `**` の直前が約物（」など）で
//! 直後が文字のとき、その `**` は太字の終わりにならない（GitHub でも同じ）。
//! 開く側の `は**「` も同じ理由で太字の始まりにならない。
//! 英語は単語を空白で区切るので困らないが、日本語・中国語では約物のすぐ後に文字が続く。
//!
//! そこで、片側が約物、もう片側が文字（空白でも約物でもない）で、どちらかが日本語・中国語の
//! 文字である `*` の並びについて、約物との間に目に見えない文字（U+2060）を一時的に挟んでから
//! 解釈し直す。挟んだ文字は約物ではないので、その `*` の並びは開く・閉じるのどちらにも
//! 使えるようになる（日本語向けに提案されている CommonMark の拡張と同じ考え方）。
//! 挟んだ文字は、解釈したあとのテキストから取り除く。
//!
//! 英語だけの文書や、こうした `*` がない文書は、これまでと同じ解釈のままになる。

use crate::linebreak::is_cjk;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::collections::BTreeSet;
use std::ops::Range;

/// 一時的に挟む文字（WORD JOINER。幅がなく、約物でも空白でもない）
const MARK: char = '\u{2060}';

/// Markdown を解釈する。日本語・中国語の約物に接する `*` が太字・斜体になるようにする
pub fn parse(md: &str, options: Options) -> Vec<Event<'_>> {
    parse_with_offsets(md, options).into_iter().map(|(ev, _)| ev).collect()
}

/// parse と同じく解釈し、各イベントの元の文字列での位置（バイト）も返す（警告の行番号に使う）
pub fn parse_with_offsets(md: &str, options: Options) -> Vec<(Event<'_>, Range<usize>)> {
    let inserts = mark_positions(md, options);
    if inserts.is_empty() {
        return Parser::new_ext(md, options).into_offset_iter().collect();
    }

    // 挟んだ文字の、書き換えたあとの文字列での位置
    let mut fixed = String::with_capacity(md.len() + inserts.len() * MARK.len_utf8());
    let mut marks = Vec::with_capacity(inserts.len());
    let mut last = 0;
    for &pos in &inserts {
        fixed.push_str(&md[last..pos]);
        marks.push(fixed.len());
        fixed.push(MARK);
        last = pos;
    }
    fixed.push_str(&md[last..]);

    Parser::new_ext(&fixed, options)
        .into_offset_iter()
        .filter_map(|(ev, range)| {
            let ev = match ev {
                Event::Text(t) if contains_mark(&marks, &range) => {
                    let t = t.replace(MARK, "");
                    if t.is_empty() {
                        return None;
                    }
                    Event::Text(t.into())
                }
                ev => ev,
            };
            // 挟んだ文字の分だけ、元の文字列での位置に戻す
            let original = |pos: usize| pos - marks.partition_point(|&m| m < pos) * MARK.len_utf8();
            Some((ev.into_static(), original(range.start)..original(range.end)))
        })
        .collect()
}

/// 範囲の中に挟んだ文字があるか（marks は昇順）
fn contains_mark(marks: &[usize], range: &Range<usize>) -> bool {
    let i = marks.partition_point(|&m| m < range.start);
    marks.get(i).is_some_and(|&m| m < range.end)
}

/// 目に見えない文字を挟む位置（元の文字列のバイト位置、昇順）
fn mark_positions(md: &str, options: Options) -> Vec<usize> {
    let bytes = md.as_bytes();
    // 強調の記号として使われた（または使われなかった）`*` の並び。開始位置と終了位置
    let mut runs = BTreeSet::new();
    let mut code_depth = 0usize;
    for (ev, range) in Parser::new_ext(md, options).into_offset_iter() {
        let pos = match ev {
            Event::Start(Tag::CodeBlock(_)) => {
                code_depth += 1;
                continue;
            }
            Event::End(TagEnd::CodeBlock) => {
                code_depth = code_depth.saturating_sub(1);
                continue;
            }
            // 強調にならなかった `*` は 1 文字ずつのテキストになる（\* で書いた文字は除く）
            Event::Text(t)
                if code_depth == 0 && &*t == "*" && &md[range.clone()] == "*" && !escaped(bytes, range.start) =>
            {
                range.start
            }
            Event::Start(Tag::Emphasis | Tag::Strong) if bytes.get(range.start) == Some(&b'*') => range.start,
            Event::End(TagEnd::Emphasis | TagEnd::Strong) if range.end > 0 && bytes[range.end - 1] == b'*' => {
                range.end - 1
            }
            _ => continue,
        };
        runs.insert(star_run(bytes, pos));
    }

    let mut positions = BTreeSet::new();
    for (start, end) in runs {
        let (Some(prev), Some(next)) = (md[..start].chars().next_back(), md[end..].chars().next()) else {
            continue;
        };
        if !(is_cjk(prev) || is_cjk(next)) {
            continue;
        }
        if is_punct(prev) && is_word(next) {
            positions.insert(start); // 約物と `*` の間（例：」|**です）
        } else if is_word(prev) && is_punct(next) {
            positions.insert(end); // `*` と約物の間（例：は**|「）
        }
    }
    positions.into_iter().collect()
}

/// pos を含む `*` の並び（\* で書いた文字は含めない）
fn star_run(bytes: &[u8], pos: usize) -> (usize, usize) {
    let mut start = pos;
    while start > 0 && bytes[start - 1] == b'*' && !escaped(bytes, start - 1) {
        start -= 1;
    }
    let mut end = pos + 1;
    while end < bytes.len() && bytes[end] == b'*' {
        end += 1;
    }
    (start, end)
}

/// pos の文字がバックスラッシュで打ち消されているか（直前の \ が奇数個）
fn escaped(bytes: &[u8], pos: usize) -> bool {
    bytes[..pos].iter().rev().take_while(|&&b| b == b'\\').count() % 2 == 1
}

/// 約物・記号か（CommonMark の Unicode punctuation に近いもの。広めに取っても害はない）
fn is_punct(c: char) -> bool {
    c.is_ascii_punctuation() || (!c.is_ascii() && !c.is_alphanumeric() && !c.is_whitespace())
}

/// 空白でも約物でもない文字か
fn is_word(c: char) -> bool {
    !c.is_whitespace() && !is_punct(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_point_into_the_original_text() {
        // 挟んだ文字（U+2060）があっても、位置は元の文字列のもの
        let md = "**「重要」**です。\n\n[リンク](a.md)\n";
        let events = parse_with_offsets(md, Options::empty());
        let (_, range) = events
            .iter()
            .find(|(ev, _)| matches!(ev, Event::Start(Tag::Link { .. })))
            .expect("リンク");
        assert_eq!(&md[range.clone()], "[リンク](a.md)");
    }

    fn render(md: &str) -> String {
        let mut options = Options::empty();
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TABLES);
        let mut out = String::new();
        pulldown_cmark::html::push_html(&mut out, parse(md, options).into_iter());
        out
    }

    #[test]
    fn closes_after_cjk_punctuation() {
        // 実際の文書で効かなかった形
        assert_eq!(
            render("初期設定では、**「実際の値の 80% がこの範囲に入る」**という意味。\n"),
            "<p>初期設定では、<strong>「実際の値の 80% がこの範囲に入る」</strong>という意味。</p>\n"
        );
        assert_eq!(
            render("比べ方：**同じ日に売買した場合（(2')）**と、実際の損益を比べる。\n"),
            "<p>比べ方：<strong>同じ日に売買した場合（(2')）</strong>と、実際の損益を比べる。</p>\n"
        );
        assert_eq!(
            render("- **広い区間は「正直」**で、と言っている。\n"),
            "<ul>\n<li><strong>広い区間は「正直」</strong>で、と言っている。</li>\n</ul>\n"
        );
        assert_eq!(render("*「注」*を読む\n"), "<p><em>「注」</em>を読む</p>\n");
    }

    #[test]
    fn opens_before_cjk_punctuation() {
        assert_eq!(render("これは**「重要」**です\n"), "<p>これは<strong>「重要」</strong>です</p>\n");
        assert_eq!(render("これは**`code`**です\n"), "<p>これは<strong><code>code</code></strong>です</p>\n");
        assert_eq!(
            render("詳しくは**[設計](d.md)**を見る\n"),
            "<p>詳しくは<strong><a href=\"d.md\">設計</a></strong>を見る</p>\n"
        );
    }

    #[test]
    fn pairs_correctly_with_later_emphasis() {
        // 標準の規則では「**と`x`と**」が組になってしまう形
        assert_eq!(
            render("**「A」**と`x`と**B**\n"),
            "<p><strong>「A」</strong>と<code>x</code>と<strong>B</strong></p>\n"
        );
    }

    #[test]
    fn keeps_standard_cases() {
        assert_eq!(render("**重要**：説明\n"), "<p><strong>重要</strong>：説明</p>\n");
        assert_eq!(render("、**「A」**、\n"), "<p>、<strong>「A」</strong>、</p>\n");
        assert_eq!(render("a **b** c\n"), "<p>a <strong>b</strong> c</p>\n");
        // 英語だけなら標準の規則のまま（閉じない）
        assert_eq!(render("**\"a\"**b\n"), "<p>**\"a\"**b</p>\n");
        // \* で書いた文字、コードの中の * は変えない
        assert_eq!(render("\\*\\*「A」\\*\\*です\n"), "<p>**「A」**です</p>\n");
        assert_eq!(render("`**「A」**です`\n"), "<p><code>**「A」**です</code></p>\n");
        assert_eq!(render("```\n**「A」**です\n```\n"), "<pre><code>**「A」**です\n</code></pre>\n");
        // 組にならない * はそのまま残る（挟んだ文字は出力に残らない）
        assert_eq!(render("「A」**です\n"), "<p>「A」**です</p>\n");
    }

    #[test]
    fn works_in_tables() {
        assert_eq!(
            render("| a |\n|---|\n| **「A」**です |\n"),
            "<table><thead><tr><th>a</th></tr></thead><tbody>\n<tr><td><strong>「A」</strong>です</td></tr>\n</tbody></table>\n"
        );
    }
}
