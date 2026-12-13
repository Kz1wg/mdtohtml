//! ヘルプの文章を、端末の幅に収まるよう折り返す。
//!
//! clap にも折り返す機能（wrap_help）はあるが、空白で区切って折り返すので、
//! 空白の少ない日本語の文は折り返されない。ここでは日本語の文字の間でも折り返し、
//! 行頭に句読点や閉じ括弧が来ないようにする（簡単な禁則処理）。
//!
//! 続きの行の字下げは、元の行に合わせる:
//! - 「- 」で始まる箇条書きは、「- 」の後の文字にそろえる
//! - 「コマンド  説明」のように 2 つ以上の空白で区切った行は、説明の始まりにそろえる
//! - それ以外は、元の行の先頭の空白と同じだけ下げる
//!
//! 途中で切りたくない記法の例（`> [!NOTE]`、`## Heading {#id}`）は、空白の代わりに
//! NBSP（U+00A0）でつないでおく。NBSP は英数字の続きの一部として扱って切らず、
//! 折り返した後に普通の空白に戻す。

/// 切らない空白
const NBSP: char = '\u{A0}';

/// 英数字の続き（単語）の一部とみなす文字
fn word_char(c: char) -> bool {
    (c.is_ascii() && c != ' ') || c == NBSP
}

/// 表示幅の概算（ASCII と NBSP は 1、それ以外は 2）
fn width(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() || c == NBSP { 1 } else { 2 }).sum()
}

/// 行頭に置かない文字（句読点・閉じ括弧など）
fn no_line_start(c: char) -> bool {
    "、。，．・：；）」』】〕！？…ーっゃゅょ".contains(c)
}

/// 行末に置かない文字（開き括弧）
fn no_line_end(c: char) -> bool {
    "（「『【〔".contains(c)
}

/// 各行を width 桁に収まるよう折り返す（行の区切り \n はそのまま残す）
pub fn wrap(text: &str, max: usize) -> String {
    text.split('\n').map(|line| wrap_line(line, max)).collect::<Vec<_>>().join("\n").replace(NBSP, " ")
}

/// 続きの行の字下げ（桁数）
fn hanging_indent(line: &str) -> usize {
    let lead = line.len() - line.trim_start_matches(' ').len();
    let body = &line[lead..];
    if body.starts_with("- ") {
        return lead + 2;
    }
    // 中身の後にある「2 つ以上の空白」のうち最後のものの直後（表のような 2 列の行）
    if let Some(i) = body.trim_end().rfind("  ") {
        let after = body[i..].len() - body[i..].trim_start_matches(' ').len();
        return lead + width(&body[..i]) + after;
    }
    lead
}

/// 次の行に送ってよい幅。行の終わりからこの幅の中に切りやすい位置があれば、そこで切る
const LOOKBACK: usize = 20;

/// tokens[k - 1] と tokens[k] の間で切りやすさ。
/// 2: 句読点・閉じ括弧・中黒の後、開き括弧の前
/// 1: 空白の前後、英数字と日本語の境目、ひらがなの後に漢字・カタカナが続く所（「設定を｜固定」）
/// 0: それ以外（言葉の途中など）
fn break_rank(prev: &str, next: &str) -> u8 {
    let p = prev.chars().last().unwrap_or(' ');
    let n = next.chars().next().unwrap_or(' ');
    let hiragana = |c: char| ('\u{3041}'..='\u{309F}').contains(&c);
    let kanji_or_katakana =
        |c: char| ('\u{4E00}'..='\u{9FFF}').contains(&c) || ('\u{30A1}'..='\u{30FA}').contains(&c);
    if "、。）」』・".contains(p) || no_line_end(n) {
        2
    } else if p == ' ' || n == ' ' || p.is_ascii() != n.is_ascii() || (hiragana(p) && kanji_or_katakana(n)) {
        1
    } else {
        0
    }
}

/// 1 行を折り返す。英数字の続き（単語）は途中で切らず、日本語の文字の間では切ってよい。
/// できるだけ言葉の切れ目で切り、行頭に句読点・閉じ括弧、行末に開き括弧を置かない
fn wrap_line(line: &str, max: usize) -> String {
    if width(line) <= max {
        return line.to_string();
    }
    let indent = " ".repeat(hanging_indent(line));
    // 区切り: 英数字・記号の続き / 空白 1 つ / それ以外の 1 文字
    let mut tokens: Vec<&str> = Vec::new();
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        let end = if c == ' ' {
            1
        } else if word_char(c) {
            rest.find(|ch: char| !word_char(ch)).unwrap_or(rest.len())
        } else {
            c.len_utf8()
        };
        tokens.push(&rest[..end]);
        rest = &rest[end..];
    }

    let mut lines: Vec<String> = Vec::new();
    let mut cur: Vec<&str> = Vec::new(); // 今の行の中身（字下げは含まない）
    let mut cur_indent = ""; // 1 行目は元の行の字下げをそのまま含む
    for tok in tokens {
        if tok == " " && cur.is_empty() && !lines.is_empty() {
            continue; // 続きの行の先頭の空白は捨てる
        }
        let limit = max - width(cur_indent).min(max);
        let first = tok.chars().next().unwrap_or(' ');
        let has_text = cur.iter().any(|t| !t.trim().is_empty());
        if has_text && tok != " " && width(&cur.concat()) + width(tok) > limit && !no_line_start(first) {
            // 切る位置 k（cur[..k] を今の行、cur[k..] と tok を次の行にする）
            let allowed = |k: usize| {
                k > 0
                    && cur[..k].iter().any(|t| !t.trim().is_empty())
                    && !no_line_start(cur.get(k).map_or(first, |t| t.chars().next().unwrap_or(' ')))
                    && !cur[k - 1].chars().last().is_some_and(no_line_end)
            };
            let tail = |k: usize| width(&cur[k..].concat());
            // 行の終わりから LOOKBACK 桁の中で、切りやすさが高い位置を優先し、同じなら後ろの位置
            let rank = |k: usize| break_rank(cur[k - 1], cur.get(k).copied().unwrap_or(tok));
            let k = (1..=cur.len())
                .rev()
                .take_while(|&k| tail(k) + width(tok) <= LOOKBACK)
                .filter(|&k| allowed(k) && rank(k) > 0)
                .max_by_key(|&k| (rank(k), k))
                .or_else(|| (1..=cur.len()).rev().find(|&k| allowed(k)))
                .unwrap_or(cur.len());
            let next: Vec<&str> = cur.split_off(k);
            lines.push(format!("{cur_indent}{}", cur.concat().trim_end()));
            cur_indent = &indent;
            cur = next.into_iter().skip_while(|t| *t == " ").collect();
        }
        cur.push(tok);
    }
    lines.push(format!("{cur_indent}{}", cur.concat().trim_end()));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_japanese_between_characters() {
        let out = wrap("最初の見出しの直後に入れる。画面の左に余白があれば左側に固定する。", 20);
        for line in out.lines() {
            assert!(width(line) <= 20 + 2, "{out}"); // 句読点の分だけはみ出してよい
        }
        assert_eq!(out.replace('\n', ""), "最初の見出しの直後に入れる。画面の左に余白があれば左側に固定する。");
        // 行頭に句読点を置かない
        assert!(out.lines().all(|l| !l.starts_with(no_line_start)), "{out}");
    }

    #[test]
    fn keeps_english_words_whole() {
        let out = wrap("Embed KaTeX and Mermaid so the HTML makes no external requests", 20);
        assert_eq!(out, "Embed KaTeX and\nMermaid so the HTML\nmakes no external\nrequests");
    }

    #[test]
    fn hanging_indent_follows_the_line() {
        // 箇条書きは「- 」の後にそろえる
        assert_eq!(wrap("  - aaa bbb ccc", 10), "  - aaa\n    bbb\n    ccc");
        // 2 列の行は、説明の始まりにそろえる
        assert_eq!(wrap("  cmd   aaa bbb ccc", 14), "  cmd   aaa\n        bbb\n        ccc");
        // 開き括弧は行末に残さない
        assert_eq!(wrap("あいうえお（かきく）", 12), "あいうえお\n（かきく）");
        // 言葉の切れ目（句読点の後、英字との境目）があれば、そこで切る
        assert_eq!(wrap("一度に変換するのは、最大 30 ファイルまで", 24), "一度に変換するのは、\n最大 30 ファイルまで");
        // 開き括弧の前、ひらがなの後に漢字が続く所でも切る（言葉の途中では切らない）
        assert_eq!(wrap("名前で書き出す（同名のファイル）", 16), "名前で書き出す\n（同名のファイル）");
        assert_eq!(wrap("ブラウザで表示の設定を固定していれば", 24), "ブラウザで表示の設定を\n固定していれば");
    }

    #[test]
    fn nbsp_keeps_syntax_examples_together() {
        // NBSP でつないだ部分は切らず、出力では普通の空白に戻す
        let out = wrap("aaaa bbbb alerts (>\u{A0}[!NOTE] and others)", 20);
        assert_eq!(out, "aaaa bbbb alerts\n(> [!NOTE] and\nothers)");
        assert!(!out.contains(NBSP));
    }
}
