//! 目次（--toc）。## と ### の見出しから目次を作り、本文の先頭（最初の # 見出しの直後）に入れる。
//!
//! - 目次は変換時に静的な HTML として作る。JavaScript が動かない環境でもふつうのリンクとして使える
//! - 画面の左に余白が十分あるときだけ、JavaScript で左側に固定表示し、今読んでいる節を強調する
//! - 見出しの文字はテキストとインラインコード・数式だけを使い、すべてエスケープする
//!   （見出し中の生 HTML は目次に入れない）

use pulldown_cmark::{CowStr, Event, HeadingLevel, Tag, TagEnd};

/// 目次の 1 項目
struct Entry {
    /// 2 = ##, 3 = ###
    level: usize,
    id: String,
    /// エスケープ済みの HTML
    label: String,
}

/// 目次を events に挿入する。title は目次の見出し（表示言語に合わせる）。
/// 目次に入れる見出しが無ければ何もしない。挿入したら true
pub fn insert_toc(events: &mut Vec<Event<'_>>, title: &str) -> bool {
    let entries = collect_entries(events);
    if entries.is_empty() {
        return false;
    }
    let pos = insert_position(events);
    events.insert(pos, Event::Html(CowStr::from(render(&entries, title))));
    true
}

/// ## / ### の見出しを集める（id は transform_events で付与済み）
fn collect_entries(events: &[Event<'_>]) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut current: Option<Entry> = None;
    for ev in events {
        match ev {
            Event::Start(Tag::Heading { level, id: Some(id), .. }) => {
                let level = match level {
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    _ => continue,
                };
                current = Some(Entry { level, id: id.to_string(), label: String::new() });
            }
            Event::Text(t) | Event::Code(t) => {
                if let Some(e) = current.as_mut() {
                    e.label.push_str(&crate::escape_html(t));
                }
            }
            Event::InlineMath(t) => {
                if let Some(e) = current.as_mut() {
                    // KaTeX の描画スクリプトが .math を描画する
                    e.label.push_str(&format!(
                        "<span class=\"math math-inline\">{}</span>",
                        crate::escape_html(t)
                    ));
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(e) = current.take()
                    && !e.label.trim().is_empty()
                {
                    entries.push(e);
                }
            }
            _ => {}
        }
    }
    entries
}

/// 最初の # 見出しが目次の対象より前にあればその直後、無ければ文書の先頭
fn insert_position(events: &[Event<'_>]) -> usize {
    let mut in_h1 = false;
    for (i, ev) in events.iter().enumerate() {
        match ev {
            Event::Start(Tag::Heading { level: HeadingLevel::H1, .. }) => in_h1 = true,
            Event::End(TagEnd::Heading(HeadingLevel::H1)) if in_h1 => return i + 1,
            Event::Start(Tag::Heading { level: HeadingLevel::H2 | HeadingLevel::H3, .. }) => {
                return 0
            }
            _ => {}
        }
    }
    0
}

/// 入れ子のリストにする（### の前に ## が無くても崩れないようにする）
fn render(entries: &[Entry], title: &str) -> String {
    let title = crate::escape_html(title);
    let mut html = format!(
        "<nav class=\"toc\" aria-label=\"{title}\"><div class=\"toc-title\">{title}</div><ul>"
    );
    let mut depth = 0; // 0 = 一番外側の <ul>
    let mut li_open = false;
    for e in entries {
        let d = e.level - 2;
        while depth < d {
            if !li_open {
                html.push_str("<li>");
            }
            html.push_str("<ul>");
            depth += 1;
            li_open = false;
        }
        while depth > d {
            if li_open {
                html.push_str("</li>");
            }
            html.push_str("</ul>");
            depth -= 1;
            li_open = true;
        }
        if li_open {
            html.push_str("</li>");
        }
        html.push_str(&format!("<li><a href=\"#{}\">{}</a>", crate::escape_html(&e.id), e.label.trim()));
        li_open = true;
    }
    while depth > 0 {
        if li_open {
            html.push_str("</li>");
        }
        html.push_str("</ul>");
        depth -= 1;
        li_open = true;
    }
    if li_open {
        html.push_str("</li>");
    }
    html.push_str("</ul></nav>");
    html
}

/// 目次の表示を切り替えるスクリプト（目次を入れた文書にだけ挿入する）。
/// 外部の読み込み・innerHTML・eval は使わず、クラスと位置の付け外しだけを行う
pub const TOC_SCRIPT: &str = r#"<script>
document.addEventListener("DOMContentLoaded", function () {
  var nav = document.querySelector("nav.toc");
  if (!nav) return;
  var links = Array.prototype.slice.call(nav.querySelectorAll("a"));
  var heads = links.map(function (a) {
    return document.getElementById(a.getAttribute("href").slice(1));
  });
  var tables = Array.prototype.slice.call(document.querySelectorAll(".table-wrap"));
  var toggle = document.querySelector(".theme-toggle");
  var WIDTH = 230, MIN_WIDTH = 180, GAP = 24, MIN_LEFT = 16;
  // 本文の左に目次が入る余白があるときだけ、左側に固定する。
  // 表は本文より左にはみ出すことがあるので、いちばん左まで出る表の左端を本文の端とみなす。
  // 余白が少し足りないときは、目次の幅を MIN_WIDTH まで縮めて収める
  function layout() {
    var free = document.body.getBoundingClientRect().left;
    tables.forEach(function (t) { free = Math.min(free, t.getBoundingClientRect().left); });
    var width = Math.min(WIDTH, free - GAP - MIN_LEFT);
    var side = width >= MIN_WIDTH;
    nav.classList.toggle("toc-side", side);
    nav.style.left = side ? (free - width - GAP) + "px" : "";
    nav.style.width = side ? width + "px" : "";
    // 表示の色の切り替えボタンは、目次が左にあるときは目次の上に置く（目次はその分下げる。CSS の .beside-toc）
    if (toggle) {
      toggle.classList.toggle("beside-toc", side);
      toggle.style.left = nav.style.left;
    }
  }
  // 画面上部を過ぎた最後の見出しを「今読んでいる節」とする
  function highlight() {
    var cur = -1;
    heads.forEach(function (h, i) {
      if (h && h.getBoundingClientRect().top < 120) cur = i;
    });
    links.forEach(function (a, i) { a.classList.toggle("active", i === cur); });
  }
  window.addEventListener("resize", function () { layout(); highlight(); });
  window.addEventListener("scroll", highlight, { passive: true });
  // 画像やフォントを読み込むと表の幅が変わることがあるので、読み込み後にも配置し直す
  window.addEventListener("load", layout);
  layout();
  highlight();
});
</script>"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// main.rs と同じ手順で events を作り、目次を入れて HTML にする
    fn render_md(md: &str) -> String {
        let mut popts = pulldown_cmark::Options::empty();
        popts.insert(pulldown_cmark::Options::ENABLE_HEADING_ATTRIBUTES);
        popts.insert(pulldown_cmark::Options::ENABLE_MATH);
        let events: Vec<Event> = pulldown_cmark::Parser::new_ext(md, popts).collect();
        let mut events = crate::transform_events(events);
        insert_toc(&mut events, "目次");
        let mut out = String::new();
        pulldown_cmark::html::push_html(&mut out, events.into_iter());
        out
    }

    fn toc_of(html: &str) -> &str {
        let start = html.find("<nav class=\"toc\"").expect("目次が無い");
        let end = html[start..].find("</nav>").unwrap() + start + 6;
        &html[start..end]
    }

    #[test]
    fn nested_list_after_title() {
        let html = render_md("# 仕様\n\n導入\n\n## 概要\n\n### 目的\n\n### 対象外\n\n## 設計\n\n#### 細目\n");
        // 目次はタイトルの直後、導入文より前
        assert!(html.find("</h1>").unwrap() < html.find("<nav").unwrap());
        assert!(html.find("<nav").unwrap() < html.find("導入").unwrap());
        assert_eq!(
            toc_of(&html),
            "<nav class=\"toc\" aria-label=\"目次\"><div class=\"toc-title\">目次</div><ul>\
             <li><a href=\"#概要\">概要</a><ul>\
             <li><a href=\"#目的\">目的</a></li><li><a href=\"#対象外\">対象外</a></li></ul></li>\
             <li><a href=\"#設計\">設計</a></li></ul></nav>"
        );
    }

    #[test]
    fn h3_before_any_h2() {
        let html = render_md("### 先頭\n\n## 次\n");
        assert_eq!(
            toc_of(&html),
            "<nav class=\"toc\" aria-label=\"目次\"><div class=\"toc-title\">目次</div><ul>\
             <li><ul><li><a href=\"#先頭\">先頭</a></li></ul></li>\
             <li><a href=\"#次\">次</a></li></ul></nav>"
        );
        assert!(html.starts_with("<nav"));
    }

    #[test]
    fn no_headings_no_toc() {
        assert!(!render_md("# タイトルだけ\n\n本文\n").contains("<nav"));
    }

    #[test]
    fn malicious_headings_are_escaped() {
        let html = render_md(
            "## A {#x\"onmouseover=alert(1)}\n\n\
             ## <img src=x onerror=alert(2)> B\n\n\
             ## `<script>alert(3)</script>`\n\n\
             ## Tom & \"Jerry\" 'x'\n",
        );
        let toc = toc_of(&html);
        // 属性から抜け出せない
        assert!(toc.contains("href=\"#x&quot;onmouseover=alert(1)\""));
        // 見出し中の生 HTML は目次に入らない
        assert!(!toc.contains("<img"));
        assert!(!toc.contains("onerror"));
        // コードの中身はエスケープされる
        assert!(toc.contains("&lt;script&gt;alert(3)&lt;/script&gt;"));
        assert!(!toc.contains("<script"));
        assert!(toc.contains("Tom &amp; &quot;Jerry&quot; &#39;x&#39;"));
    }

    #[test]
    fn math_in_heading() {
        let html = render_md("## 式 $a<b$\n");
        assert!(toc_of(&html).contains("式 <span class=\"math math-inline\">a&lt;b</span>"));
    }
}
