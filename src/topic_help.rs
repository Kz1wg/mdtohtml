//! 書き方の説明（--help-mermaid / --help-math / --help-css）。
//!
//! 文書を書く AI と人が、図・数式・CSS の書き方をこのコマンドだけで調べられるようにする。
//! --help と同じく、1 行を 1 つの段落・項目として書き、表示するときに折り返す（wrap.rs）。
//! 行頭から始まり「:」で終わる行は見出しになる（main.rs の styled_sections）。
//! 書いてあることは、実際に変換して確かめたことだけにする。

use crate::tr;

const MERMAID_JA: &str = "\
Mermaid の図の書き方（mdtohtml --help-mermaid）

Markdown に ```mermaid のコードブロックを書くと、HTML では図として表示される（Mermaid 12.4.1）。処理の流れ・構成・状態の移り変わり・予定など、文章だけでは伝わりにくいものは図にすると読みやすい。

例:
  ```mermaid
  flowchart LR
      A[\"要件\"] --> B[\"設計\"] --> C{\"レビュー\"}
      C -->|OK| D[\"実装\"]
      C -->|やり直し| B
  ```

よく使う図（コードブロックの 1 行目に書く）:
  flowchart LR / TD  処理の流れ・構成（LR は左から右、TD は上から下）
  sequenceDiagram    やり取りの順序（画面・API・データベースなど）
  stateDiagram-v2    状態の移り変わり
  erDiagram          データベースの表と関係
  classDiagram       クラスの構成
  gantt              工程表（日付と期間）
  timeline           年表・出来事の並び
  pie                円グラフ
  mindmap            考えの整理
  gitGraph           ブランチとマージの流れ
  ほかの図と、それぞれの書き方は https://mermaid.js.org/intro/ にある。

工程表の例（gantt）:
  ```mermaid
  gantt
      title リリースまでの予定
      dateFormat YYYY-MM-DD
      section 設計
      仕様の確定 :done, spec, 2026-12-01, 5d
      設計 :active, design, after spec, 7d
      section 実装
      実装 :impl, after design, 14d
      テスト :after impl, 5d
  ```

書くときの注意:
  - ( ) [ ] { } \" などの記号を含むラベルは、A[\"保存（自動）\"] のように二重引用符で囲む。flowchart で end という語をラベルにするときは、End のように大文字を含める。
  - 矢印に文字を付けるときは A -->|文字| B と書く。
  - 書き方を誤っても、変換や --check ではエラーにならない。ブラウザで開くと、図の代わりに「Syntax error in text」と表示されるので、図を書いたら HTML を開いて確かめる。
  - 安全のため、Mermaid の securityLevel を strict にしている。ラベルに書いた HTML のタグはエンコードされて働かず、クリックしたときの動作（click）も使えない。
  - 図は、ダークモードでも明るい配色のまま白い枠の中に描く。
  - Mermaid は CDN（jsDelivr）から読み込む。--offline を付けると HTML に埋め込み（約 5.8MB 増える）、ネットにつながらない環境でも表示できる。読み込めないときは、図のコードがそのまま表示される。";

const MERMAID_EN: &str = "\
Writing Mermaid diagrams (mdtohtml --help-mermaid)

A ```mermaid code block in the Markdown is shown as a diagram in the HTML (Mermaid 12.4.1). Flows, structures, state changes, and schedules that are hard to follow in prose are easier to read as diagrams.

Example:
  ```mermaid
  flowchart LR
      A[\"Requirements\"] --> B[\"Design\"] --> C{\"Review\"}
      C -->|OK| D[\"Build\"]
      C -->|Rework| B
  ```

Common diagram types (write one on the first line of the code block):
  flowchart LR / TD  Flows and structures (LR: left to right, TD: top down)
  sequenceDiagram    Order of interactions (screens, APIs, databases, ...)
  stateDiagram-v2    State changes
  erDiagram          Database tables and relationships
  classDiagram       Class structure
  gantt              Schedules (dates and durations)
  timeline           Timelines of events
  pie                Pie charts
  mindmap            Organizing ideas
  gitGraph           Branches and merges
  Other diagram types and their syntax: https://mermaid.js.org/intro/

Schedule example (gantt):
  ```mermaid
  gantt
      title Plan to release
      dateFormat YYYY-MM-DD
      section Design
      Spec :done, spec, 2026-12-01, 5d
      Design :active, design, after spec, 7d
      section Build
      Build :impl, after design, 14d
      Test :after impl, 5d
  ```

Things to watch:
  - Put labels that contain symbols such as ( ) [ ] { } \" in double quotes, as in A[\"Save (auto)\"]. In a flowchart, write the word end in a label with a capital letter, such as End.
  - To label an arrow, write A -->|text| B.
  - Syntax errors are not reported by the conversion or by --check. In the browser, the diagram is replaced by \"Syntax error in text\", so open the HTML and check each diagram you write.
  - For safety, Mermaid runs with securityLevel strict. HTML tags in labels are encoded and do not work, and click actions are disabled.
  - Diagrams keep their light colors inside a white frame, even in dark mode.
  - Mermaid is loaded from a CDN (jsDelivr). With --offline, it is embedded in the HTML (about 5.8 MB larger) and works without a network connection. If it cannot be loaded, the diagram code is shown as is.";

const MATH_JA: &str = "\
数式の書き方（mdtohtml --help-math）

数式は KaTeX 0.16.11 で表示する。LaTeX の数式の記法のうち、KaTeX が対応するものが使える（一覧は https://katex.org/docs/supported.html）。式・指標・計算の手順は、数式にすると正確に伝わる。

書き方:
  文中の数式    $...$ で囲む。例: 平均は $\\bar{x}$、分散は $\\sigma^2$
  別の行の数式  $$...$$ で囲む。$$ だけの行で挟むと、複数の行に書ける

例:
  $$
  \\bar{x} = \\frac{1}{n} \\sum_{i=1}^{n} x_i
  $$

  $$
  \\begin{aligned}
  y &= (a + b)^2 \\\\
    &= a^2 + 2ab + b^2
  \\end{aligned}
  $$

書くときの注意:
  - 開く $ の直後と、閉じる $ の直前が空白のときは、数式にならない。$100 と $200 のように空白をはさんで書いた金額は、そのまま表示される。
  - 日本語の文で、空白を入れずに 価格は$100と$200 と書くと、間の「100と」が数式になる。金額の $ は \\$ と書く（価格は\\$100と\\$200）。
  - コード（`$x$`）の中は数式にならない。
  - 表の中の数式で | を使うときは \\| と書く（$a \\| b$）。絶対値は \\lvert x \\rvert とも書ける。
  - TeX の書き方を誤っても、変換や --check ではエラーにならない。ブラウザで開くと、その式が赤い文字で表示される。
  - KaTeX は CDN（jsDelivr）から読み込む。--offline を付けると HTML に埋め込み（約 650KB 増える）、ネットにつながらない環境でも表示できる。読み込めないときは、数式が TeX の文字のまま表示される。";

const MATH_EN: &str = "\
Writing math (mdtohtml --help-math)

Math is rendered with KaTeX 0.16.11. You can use the LaTeX math syntax that KaTeX supports (list: https://katex.org/docs/supported.html). Formulas, metrics, and calculation steps are conveyed precisely as math.

Syntax:
  Inline math   Wrap in $...$. Example: the mean is $\\bar{x}$, the variance $\\sigma^2$
  Display math  Wrap in $$...$$. Put $$ on lines of their own to write several lines

Examples:
  $$
  \\bar{x} = \\frac{1}{n} \\sum_{i=1}^{n} x_i
  $$

  $$
  \\begin{aligned}
  y &= (a + b)^2 \\\\
    &= a^2 + 2ab + b^2
  \\end{aligned}
  $$

Things to watch:
  - A $ followed by a space, or a closing $ preceded by a space, does not start or end math. Amounts written with spaces, such as $100 and $200, are shown as is.
  - Without spaces, as in costs$100or$200, the text between the two $ becomes math. Write a dollar sign as \\$ (costs\\$100or\\$200). This happens easily in Japanese and Chinese text, which has no spaces between words.
  - Code (`$x$`) is never treated as math.
  - In a table, write | inside math as \\| ($a \\| b$). For absolute values, \\lvert x \\rvert also works.
  - TeX errors are not reported by the conversion or by --check. In the browser, the formula is shown in red.
  - KaTeX is loaded from a CDN (jsDelivr). With --offline, it is embedded in the HTML (about 650 KB larger) and works without a network connection. If it cannot be loaded, the math is shown as TeX source.";

const CSS_JA: &str = "\
CSS の変え方（mdtohtml --help-css）

--css で指定した CSS ファイルは、既定の CSS の後に読み込む。後に書いたものが優先されるので、変えたいところだけを書けばよい。--css は何度でも指定でき、後に指定したファイルほど優先される。

例:
  :root {
      --color-heading: #00395c;       /* 見出し（ライト） */
      --dark-color-heading: #9cc7e8;  /* 見出し（ダークモード） */
      --color-th-bg: #00395c;         /* 表の見出し行 */
  }
  mdtohtml --css brand.css spec.md

色の変数:
  :root の --color-… はライトの色。ダークモードの色は、同じ名前の頭に dark- を付けた --dark-color-… で変える（--color-diagram-bg にはダークモードの色はない）。
  --color-bg / --color-text               ページの背景 / 文字
  --color-text-muted                      目立たせない文字（目次・脚注・戻るリンクなど）
  --color-heading                         見出し
  --color-link                            リンク
  --color-border                          区切り線・枠
  --color-panel-bg                        目次の枠・チェックボックスの地
  --color-th-bg / --color-th-text         表の見出し行の背景 / 文字
  --color-tr-even                         表の偶数行の背景
  --color-blockquote                      引用の左の線
  --color-code-bg / --color-code-text     コードブロックの背景 / 色の付かない文字
  --color-inline-code-bg                  文中のコード（`code`）の背景
  --color-inline-code-text                文中のコードの文字
  --color-inline-code-border              文中のコードの枠
  --color-diagram-bg                      Mermaid の図の背景
  --color-checkbox                        タスクリストのチェック済みの塗り
  --color-checkbox-border                 タスクリストの未チェックの枠
  --color-target-flash                    リンクで飛んだ先の見出しを一瞬ハイライトする色
  --color-alert-note / --color-alert-tip  注記 > [!NOTE] / > [!TIP] の色
  --color-alert-important                 注記 > [!IMPORTANT] の色
  --color-alert-warning                   注記 > [!WARNING] の色
  --color-alert-caution                   注記 > [!CAUTION] の色

主なクラス（ねらって書くとき）:
  nav.toc            目次（--toc）
  nav.doc-nav        -r でたどったページの、入り口へ戻るリンク
  .theme-toggle      ページ右上の、表示の色の切り替えボタン
  .table-wrap        表を囲む枠（入りきらないときは横にスクロールする）
  .markdown-alert    注記（> [!NOTE] など）
  pre.mermaid        Mermaid の図
  section.footnotes  脚注

注意:
  - 本文の幅は --css ではなく --width で、広い表に合わせて本文を広げる上限は --table-scale で変える。
  - 印刷は常にライトの色になる。印刷のときだけ変えるところは @media print { … } の中に書く。
  - コードの色（シンタックスハイライト）は Solarized の明るい・暗いテーマで、色の変数では変わらない。";

const CSS_EN: &str = "\
Customizing the CSS (mdtohtml --help-css)

A CSS file given with --css is loaded after the built-in CSS. Later rules take precedence, so write only what you want to change. --css can be repeated; later files take precedence.

Example:
  :root {
      --color-heading: #00395c;       /* headings (light) */
      --dark-color-heading: #9cc7e8;  /* headings (dark mode) */
      --color-th-bg: #00395c;         /* table header row */
  }
  mdtohtml --css brand.css spec.md

Color variables:
  --color-... in :root are the light colors. Change the dark mode colors with the same names prefixed with dark-, such as --dark-color-heading (--color-diagram-bg has no dark mode color).
  --color-bg / --color-text               Page background / text
  --color-text-muted                      Subdued text (contents, footnotes, back link, ...)
  --color-heading                         Headings
  --color-link                            Links
  --color-border                          Rules and borders
  --color-panel-bg                        Contents box and checkbox background
  --color-th-bg / --color-th-text         Table header background / text
  --color-tr-even                         Background of even table rows
  --color-blockquote                      Left bar of quotes
  --color-code-bg / --color-code-text     Code block background / uncolored text
  --color-inline-code-bg                  Inline code (`code`) background
  --color-inline-code-text                Inline code text
  --color-inline-code-border              Inline code border
  --color-diagram-bg                      Background of Mermaid diagrams
  --color-checkbox                        Fill of checked task list items
  --color-checkbox-border                 Border of unchecked task list items
  --color-target-flash                    Flash on a heading reached by a link
  --color-alert-note / --color-alert-tip  Alerts > [!NOTE] / > [!TIP]
  --color-alert-important                 Alert > [!IMPORTANT]
  --color-alert-warning                   Alert > [!WARNING]
  --color-alert-caution                   Alert > [!CAUTION]

Main classes (to target specific parts):
  nav.toc            Table of contents (--toc)
  nav.doc-nav        Link back to the entry document on pages reached with -r
  .theme-toggle      Color buttons at the top right of the page
  .table-wrap        Box around each table (scrolls horizontally when it does not fit)
  .markdown-alert    Alerts (> [!NOTE] and others)
  pre.mermaid        Mermaid diagrams
  section.footnotes  Footnotes

Notes:
  - Set the width of the body text with --width, not --css, and how far it may widen for a wide table with --table-scale.
  - Printing always uses the light colors. Put print-only changes inside @media print { ... }.
  - Code colors (syntax highlighting) use the Solarized light and dark themes and do not follow the color variables.";

/// 説明の種類
#[derive(Clone, Copy)]
pub enum Topic {
    Mermaid,
    Math,
    Css,
}

/// 表示言語に合わせた説明の文章（折り返す前のもの）
pub fn text(topic: Topic) -> &'static str {
    match topic {
        Topic::Mermaid => tr!(MERMAID_JA, MERMAID_EN),
        Topic::Math => tr!(MATH_JA, MATH_EN),
        Topic::Css => tr!(CSS_JA, CSS_EN),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 説明に書いた変数・クラスが、既定の CSS に本当にある（CSS を変えたときに説明がずれない）
    #[test]
    fn css_help_matches_the_builtin_css() {
        let css = crate::mycss::gen_mdcss("800px", 1.2, 0.0);
        for text in [CSS_JA, CSS_EN] {
            let mut names = 0;
            for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
                // 「--color-…」のような名前の頭だけのものは除く
                if (word.starts_with("--color-") || word.starts_with("--dark-color-")) && !word.ends_with('-') {
                    assert!(css.contains(&format!("{word}:")), "{word}");
                    names += 1;
                }
            }
            assert!(names >= 25, "{names}");
        }
        for selector in [
            "nav.toc", "nav.doc-nav", ".theme-toggle", ".table-wrap", ".markdown-alert", "pre.mermaid",
            "section.footnotes",
        ] {
            assert!(css.contains(selector), "{selector}");
        }
        // 説明のとおり、--color-diagram-bg にはダークモードの色がない
        assert!(!css.contains("--dark-color-diagram-bg"));
    }
}
