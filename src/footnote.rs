//! 脚注（本文の `[^1]` と、文書のどこかに書いた `[^1]: 補足`）。
//!
//! pulldown-cmark は脚注を書いた場所にそのまま出力するので、GitHub と同じ表示に並べ替える。
//! - 本文で最初に参照された順に 1, 2, … と番号を付ける（ラベルの文字は表示しない）
//! - 脚注は文書の最後にまとめる
//! - 本文の番号から脚注へ、脚注の「↩」から本文の元の場所へ移動できる
//! - どこからも参照されていない脚注は、GitHub と同じく表示しない
//!
//! 定義の無い `[^x]` は、pulldown-cmark が文字のまま残す（GitHub と同じ）。

use pulldown_cmark::{Event, Tag, TagEnd};
use std::collections::{HashMap, HashSet};

/// 脚注を文書の最後にまとめ、本文の参照を番号付きのリンクにする。
/// title は脚注の一覧の名前（読み上げ用）、back は「本文の n に戻る」の文言を作る関数
pub fn move_footnotes_to_end(events: &mut Vec<Event<'_>>, title: &str, back: impl Fn(usize) -> String) {
    let has_footnotes = events
        .iter()
        .any(|e| matches!(e, Event::FootnoteReference(_) | Event::Start(Tag::FootnoteDefinition(_))));
    if !has_footnotes {
        return;
    }

    // 1. 脚注の中身を本文から取り出す（同じラベルが複数あれば最初のものを使う）
    let mut body = Vec::with_capacity(events.len());
    let mut defs: HashMap<String, Vec<Event>> = HashMap::new();
    let mut iter = std::mem::take(events).into_iter();
    while let Some(ev) = iter.next() {
        let Event::Start(Tag::FootnoteDefinition(label)) = ev else {
            body.push(ev);
            continue;
        };
        let mut inner = Vec::new();
        let mut depth = 0usize;
        for e in iter.by_ref() {
            match &e {
                Event::Start(Tag::FootnoteDefinition(_)) => depth += 1,
                Event::End(TagEnd::FootnoteDefinition) if depth == 0 => break,
                Event::End(TagEnd::FootnoteDefinition) => depth -= 1,
                _ => {}
            }
            inner.push(e);
        }
        defs.entry(key(&label)).or_insert(inner);
    }

    // 2. 番号を決める。本文を先に、次に脚注の中（脚注から別の脚注を参照する場合）を番号順に見る
    let mut order: Vec<String> = Vec::new();
    let mut ref_counts: HashMap<String, usize> = HashMap::new();
    let mut count_refs = |evs: &[Event], order: &mut Vec<String>| {
        for e in evs {
            if let Event::FootnoteReference(label) = e {
                let k = key(label);
                if !defs.contains_key(&k) {
                    continue;
                }
                let c = ref_counts.entry(k.clone()).or_insert(0);
                if *c == 0 {
                    order.push(k);
                }
                *c += 1;
            }
        }
    };
    count_refs(&body, &mut order);
    let mut i = 0;
    while i < order.len() {
        let inner = defs[&order[i]].clone();
        count_refs(&inner, &mut order);
        i += 1;
    }
    let number: HashMap<&str, usize> = order.iter().enumerate().map(|(i, k)| (k.as_str(), i + 1)).collect();

    // 見出しの id と重ならない接頭辞を選ぶ（通常は fn-1 / fnref-1）
    let used_ids: HashSet<String> = body
        .iter()
        .filter_map(|e| match e {
            Event::Start(Tag::Heading { id: Some(id), .. }) => Some(id.to_string()),
            _ => None,
        })
        .collect();
    let mut prefix = String::from("fn");
    while used_ids.iter().any(|id| id.starts_with(&format!("{prefix}-")) || id.starts_with(&format!("{prefix}ref-"))) {
        prefix.push('_');
    }
    let ref_id = |n: usize, k: usize| {
        if k == 1 {
            format!("{prefix}ref-{n}")
        } else {
            format!("{prefix}ref-{n}-{k}")
        }
    };

    // 3. 本文と脚注の中の参照を、番号付きのリンクにする（2 と同じ順に見て、k 回目の参照に id を振る）
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut replace_refs = |evs: Vec<Event<'static>>| -> Vec<Event<'static>> {
        evs.into_iter()
            .map(|e| match e {
                Event::FootnoteReference(label) => match number.get(key(&label).as_str()) {
                    Some(&n) => {
                        let k = seen.entry(key(&label)).or_insert(0);
                        *k += 1;
                        Event::Html(
                            format!(
                                "<sup class=\"footnote-ref\"><a href=\"#{prefix}-{n}\" id=\"{}\">{n}</a></sup>",
                                ref_id(n, *k)
                            )
                            .into(),
                        )
                    }
                    None => Event::Text(format!("[^{label}]").into()),
                },
                e => e,
            })
            .collect()
    };
    let mut out: Vec<Event<'static>> = replace_refs(body.into_iter().map(Event::into_static).collect());

    // 4. 脚注の一覧を文書の最後に置く
    if !order.is_empty() {
        out.push(Event::Html(format!("<section class=\"footnotes\" aria-label=\"{title}\">\n<ol>\n").into()));
        for (i, k) in order.iter().enumerate() {
            let n = i + 1;
            let inner = defs.remove(k).unwrap_or_default();
            let mut inner = replace_refs(inner.into_iter().map(Event::into_static).collect());
            let backs: String = (1..=ref_counts[k])
                .map(|r| {
                    let mark = if r == 1 { String::new() } else { format!("<sup>{r}</sup>") };
                    format!(
                        " <a href=\"#{}\" class=\"footnote-back\" aria-label=\"{}\">\u{21A9}\u{FE0E}{mark}</a>",
                        ref_id(n, r),
                        back(n)
                    )
                })
                .collect();
            // 「↩」は最後の段落の末尾に付ける。段落で終わらない脚注（コードや表など）は、段落を足す
            if matches!(inner.last(), Some(Event::End(TagEnd::Paragraph))) {
                let end = inner.pop().unwrap();
                inner.push(Event::Html(backs.into()));
                inner.push(end);
            } else {
                inner.push(Event::Html(format!("<p>{}</p>", backs.trim_start()).into()));
            }
            out.push(Event::Html(format!("<li id=\"{prefix}-{n}\">\n").into()));
            out.extend(inner);
            out.push(Event::Html("</li>\n".into()));
        }
        out.push(Event::Html("</ol>\n</section>\n".into()));
    }
    *events = out;
}

/// ラベルの比較用の形（pulldown-cmark と同じく大文字・小文字を区別しない）
fn key(label: &str) -> String {
    label.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(md: &str) -> String {
        let mut popts = pulldown_cmark::Options::empty();
        popts.insert(pulldown_cmark::Options::ENABLE_FOOTNOTES);
        popts.insert(pulldown_cmark::Options::ENABLE_HEADING_ATTRIBUTES);
        let mut events: Vec<Event> = pulldown_cmark::Parser::new_ext(md, popts).collect();
        move_footnotes_to_end(&mut events, "Footnotes", |n| format!("Back to reference {n}"));
        let mut out = String::new();
        pulldown_cmark::html::push_html(&mut out, events.into_iter());
        out
    }

    #[test]
    fn numbers_in_reference_order_and_moves_to_end() {
        let html = render("[^b]: Second.\n\nA[^a] and B[^b].\n\n[^a]: First.\n\nAfter.\n");
        assert_eq!(
            html,
            "<p>A<sup class=\"footnote-ref\"><a href=\"#fn-1\" id=\"fnref-1\">1</a></sup> and \
             B<sup class=\"footnote-ref\"><a href=\"#fn-2\" id=\"fnref-2\">2</a></sup>.</p>\n\
             <p>After.</p>\n\
             <section class=\"footnotes\" aria-label=\"Footnotes\">\n<ol>\n\
             <li id=\"fn-1\">\n<p>First. <a href=\"#fnref-1\" class=\"footnote-back\" aria-label=\"Back to reference 1\">\u{21A9}\u{FE0E}</a></p>\n</li>\n\
             <li id=\"fn-2\">\n<p>Second. <a href=\"#fnref-2\" class=\"footnote-back\" aria-label=\"Back to reference 2\">\u{21A9}\u{FE0E}</a></p>\n</li>\n\
             </ol>\n</section>\n"
        );
    }

    #[test]
    fn repeated_references_get_their_own_back_links() {
        let html = render("X[^n] Y[^N]\n\n[^n]: Note.\n");
        assert!(html.contains("<a href=\"#fn-1\" id=\"fnref-1\">1</a>"));
        assert!(html.contains("<a href=\"#fn-1\" id=\"fnref-1-2\">1</a>"));
        assert!(html.contains("<a href=\"#fnref-1-2\" class=\"footnote-back\""));
        assert!(html.contains("<sup>2</sup></a></p>"));
    }

    #[test]
    fn unreferenced_and_undefined() {
        // 参照されていない脚注は出さない。定義の無い参照は文字のまま
        let html = render("Text[^missing].\n\n[^unused]: Hidden.\n");
        assert_eq!(html, "<p>Text[^missing].</p>\n");
    }

    #[test]
    fn labels_are_not_output() {
        // ラベルは番号に置き換え、HTML には出さない（属性を壊す文字が入っていても安全）
        let html = render("A[^\"><script>]\n\n[^\"><script>]: Note.\n");
        assert!(!html.contains("<script>"), "{html}");
        assert!(html.contains("<li id=\"fn-1\">"));
    }

    #[test]
    fn non_paragraph_footnote_and_nested_reference() {
        let html = render("A[^code]\n\n[^code]:\n    ```\n    x\n    ```\n\n[^inner]: Inner.\n");
        assert!(html.contains("</code></pre>\n<p><a href=\"#fnref-1\""), "{html}");
        let html = render("A[^1]\n\n[^1]: See[^2].\n\n[^2]: Inner.\n");
        assert!(html.contains("<li id=\"fn-2\">"), "{html}");
        assert!(html.contains("See<sup class=\"footnote-ref\"><a href=\"#fn-2\" id=\"fnref-2\">2</a></sup>."));
    }

    #[test]
    fn avoids_heading_id_collisions() {
        let html = render("## Notes {#fn-1}\n\nA[^x]\n\n[^x]: Note.\n");
        assert!(html.contains("<li id=\"fn_-1\">"), "{html}");
        assert!(html.contains("href=\"#fn_-1\" id=\"fn_ref-1\""));
    }
}
