/// CSS を文字列として返す。
/// 色のカスタマイズは、ファイルの最後にある LIGHT_VARS / DARK_VARS を編集する。
/// 明るい色は LIGHT_VARS、ダークモードの色は DARK_VARS（印刷は常に明るい色）。
/// table_width_em は文書でいちばん広い表の幅の見積もり（em。表が無ければ 0）。
/// 本文幅より広ければ、本文をその幅まで（本文幅 × table_scale まで）広げる。
pub fn gen_mdcss(content_width: &str, table_scale: f64, table_width_em: f64) -> String {
    r#"
/* =====================================================================
   色の変数。明るい色とダークモードの色は、
   mycss.rs の最後の LIGHT_VARS / DARK_VARS にある
   ===================================================================== */
:root {
    /* 本文の最大幅（--width オプションで変更） */
    --content-width:      __CONTENT_WIDTH__;
    /* 広い表に合わせて、本文を本文幅の何倍まで広げてよいか（--table-scale オプションで変更） */
    --table-scale:        __TABLE_SCALE__;
    /* この文書でいちばん広い表の幅（変換するときに見積もる）。本文幅より広ければ、本文をこの幅まで広げる */
    --table-width:        __TABLE_WIDTH__;

    /* ブラウザが描く部分（スクロールバーなど）も、ダークモードに合わせる */
    color-scheme: light dark;

__LIGHT_VARS__
    /* ダークモードの色。--color-… の頭に dark- を付けた名前（ダークモードのとき、本文で
       --color-… の代わりに使う）。--css で :root { --dark-color-heading: …; } のように変えられる */
__DARK_DEFAULTS__}

/* =====================================================================
   ダークモード。OS の設定に合わせるか、ページの切り替えボタン（theme.rs）で選ぶ。
   ボタンはラジオボタンで、スクリプトは使わない。選ばれたものを :has() で見る。
   ダークモードのときは body で --color-… を --dark-color-… に置き換える（:root ではなく
   body で置き換えるので、--css で :root に書いた --color-… はライトの色だけを変える）。
   印刷はどれを選んでいても明るい色（色は @media screen の中だけで変える）
   ===================================================================== */
/* 自動（何も選ばないとき）：OS の設定に合わせる */
@media screen and (prefers-color-scheme: dark) {
    body {
__DARK_REFS__    }
}
/* ボタンで選んだとき。OS の設定より優先する */
@media screen {
    :root:has(#mdtohtml-theme-light:checked) { color-scheme: light; }
    :root:has(#mdtohtml-theme-light:checked) body {
__INHERIT_REFS__    }
    :root:has(#mdtohtml-theme-dark:checked) { color-scheme: dark; }
    :root:has(#mdtohtml-theme-dark:checked) body {
__DARK_REFS__    }
}
@media print {
    :root { color-scheme: light; }
}

/* ライト／ダークの切り替えボタン（theme.rs）。右上に小さく固定し（目次が左にあるときは目次の上。.beside-toc）、印刷には出さない */
.theme-toggle {
    position: fixed;
    top: 12px;
    right: 12px;
    z-index: 10;
    display: flex;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-panel-bg);
    opacity: 0.75;
}
.theme-toggle:hover, .theme-toggle:focus-within { opacity: 1; }
/* 目次が左に固定されているときは、目次の上に置く（左の位置は目次のスクリプトが設定） */
.theme-toggle.beside-toc {
    top: 16px;
    right: auto;
}
/* ラジオボタンそのものは見えなくし（キーボードでは選べる）、ラベルをボタンに見せる */
.theme-toggle input {
    position: absolute;
    opacity: 0;
    width: 1px;
    height: 1px;
    margin: 0;
}
.theme-toggle label {
    width: 28px;
    height: 26px;
    font: 15px/26px sans-serif;
    text-align: center;
    color: var(--color-text-muted);
    cursor: pointer;
    border-radius: 5px;
}
.theme-toggle label:hover { color: var(--color-link); }
.theme-toggle input:checked + label {
    color: var(--color-link);
    background: var(--color-tr-even);
}
.theme-toggle input:focus-visible + label { outline: 2px solid var(--color-link); }
@media print {
    .theme-toggle { display: none; }
}
/* :has() を使えない古いブラウザでは、ボタンを出さない（OS の設定に合わせる動きは同じ） */
@supports not selector(:has(a)) {
    .theme-toggle { display: none; }
}

/* -r でたどって作ったページの先頭の、入り口の文書へ戻るリンク。
   右上に固定した表示の色の切り替えボタンと重ならないよう、右を空け、印刷には出さない */
nav.doc-nav {
    margin-right: 100px;
    font-size: 0.9em;
}
nav.doc-nav a { color: var(--color-text-muted); }
nav.doc-nav a:hover { color: var(--color-link); }
@media print {
    nav.doc-nav { display: none; }
}

/* =====================================================================
   ベーススタイル
   ===================================================================== */
/* 横にはみ出すものがあっても、ページ全体は横にスクロールさせない */
html { overflow-x: hidden; }

body {
    /* 各 OS の標準のフォント（GitHub と同じ）。日本語などの字形は、html 要素の lang 属性に合わせてブラウザが選ぶ */
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Noto Sans', Helvetica, Arial, sans-serif;
    line-height: 1.6;
    color: var(--color-text);
    /* 本文の幅。広い表がある文書は、表がはみ出さないよう本文のほうを表の幅まで広げる
       （上限は本文幅 × --table-scale）。min() / max() を使えない古いブラウザは 1 行目だけが効く */
    max-width: var(--content-width);
    max-width: min(calc(var(--content-width) * var(--table-scale)), max(var(--content-width), var(--table-width)));
    margin: 0 auto;
    padding: 20px;
    background-color: var(--color-bg);
}

h1, h2, h3, h4, h5, h6 {
    color: var(--color-heading);
    margin-top: 24px;
    margin-bottom: 16px;
    font-weight: 600;
}

h1 {
    font-size: 2.5em;
    border-bottom: 1px solid var(--color-border);
    padding-bottom: 10px;
}

h2 { font-size: 2em; }
h3 { font-size: 1.5em; }

/* リンク（#見出し）で飛んだとき、見出しを上端から少し離し、一瞬ハイライトする */
h1, h2, h3, h4, h5, h6, .heading-alias {
    scroll-margin-top: 16px;
}

/* 番号で始まる見出しの短い id（#4、#D-01）で飛んだときも、見出しをハイライトする */
h1:target, h2:target, h3:target, h4:target, h5:target, h6:target,
:is(h1, h2, h3, h4, h5, h6):has(> .heading-alias:target) {
    animation: target-flash 2s ease-out;
    border-radius: 4px;
}

@keyframes target-flash {
    from { background-color: var(--color-target-flash); }
    to   { background-color: transparent; }
}

a {
    color: var(--color-link);
    text-decoration: none;
}
a:hover { text-decoration: underline; }

hr {
    border: 0;
    border-top: 1px solid var(--color-border);
    margin: 20px 0;
}

img {
    max-width: 100%;
    height: auto;
}

/* =====================================================================
   タスクリスト — disabled なチェックボックスはブラウザ標準だと
   薄い水色になるため、自前で描画する
   ===================================================================== */
input[type="checkbox"] {
    appearance: none;
    -webkit-appearance: none;
    width: 1.1em;
    height: 1.1em;
    margin: 0 0.4em 0 0;
    vertical-align: -0.15em;
    border: 2px solid var(--color-checkbox-border);
    border-radius: 3px;
    background: var(--color-panel-bg) center / 85% no-repeat;
    print-color-adjust: exact;          /* 印刷時も色を残す */
    -webkit-print-color-adjust: exact;
}

input[type="checkbox"]:checked {
    border-color: var(--color-checkbox);
    background-color: var(--color-checkbox);
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath d='M3 8.5l3.2 3.2L13 5' fill='none' stroke='white' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
}

/* =====================================================================
   引用
   ===================================================================== */
blockquote {
    border-left: 4px solid var(--color-blockquote);
    margin: 0;
    padding-left: 20px;
    color: var(--color-text-muted);
}

/* =====================================================================
   注記（GitHub 形式の > [!NOTE] / [!TIP] / [!IMPORTANT] / [!WARNING] / [!CAUTION]）
   pulldown-cmark は見出しの文字を出力しないので、::before で付ける
   ===================================================================== */
blockquote[class^="markdown-alert-"] {
    --alert-color: var(--color-alert-note);
    color: var(--color-text);
    border-left-color: var(--alert-color);
    padding: 8px 16px;
    margin: 16px 0;
}
blockquote[class^="markdown-alert-"]::before {
    display: block;
    margin-bottom: 4px;
    font-weight: 600;
    color: var(--alert-color);
}
blockquote[class^="markdown-alert-"] > :first-child { margin-top: 0; }
blockquote[class^="markdown-alert-"] > :last-child  { margin-bottom: 0; }
blockquote.markdown-alert-note::before      { content: "Note"; }
blockquote.markdown-alert-tip               { --alert-color: var(--color-alert-tip); }
blockquote.markdown-alert-tip::before       { content: "Tip"; }
blockquote.markdown-alert-important         { --alert-color: var(--color-alert-important); }
blockquote.markdown-alert-important::before { content: "Important"; }
blockquote.markdown-alert-warning           { --alert-color: var(--color-alert-warning); }
blockquote.markdown-alert-warning::before   { content: "Warning"; }
blockquote.markdown-alert-caution           { --alert-color: var(--color-alert-caution); }
blockquote.markdown-alert-caution::before   { content: "Caution"; }

/* =====================================================================
   テーブル
   ===================================================================== */
/* テーブルのラッパー。表は本文の幅いっぱいに置き、本文からはみ出させない（左右の端が本文とそろう）。
   広い表は本文のほうを広げて収め（body の max-width）、それでも収まらない分は横スクロール */
.table-wrap {
    overflow-x: auto;
    margin-bottom: 16px;
}

table {
    border-collapse: collapse;
    width: 100%;
}

/* 短い値しかない列（ID・状態など）は縦書き状に潰れないよう折り返さない */
th.nowrap, td.nowrap {
    white-space: nowrap;
}

th, td {
    text-align: left;
    padding: 12px;
    border-bottom: 1px solid var(--color-border);
}

th {
    background-color: var(--color-th-bg);
    color: var(--color-th-text);
}

tr:nth-child(even) {
    background-color: var(--color-tr-even);
}

/* =====================================================================
   コード — syntect が <pre><code> に inline style を付与するため、
   ここではレイアウトと余白だけを制御する
   ===================================================================== */

/* コードブロック全体のラッパー */
pre {
    background-color: var(--color-code-bg);
    border-radius: 6px;
    color: var(--color-code-text);
    padding: 0;          /* syntect の <pre> に余白を付けない（二重余白防止） */
    overflow: auto;
    margin-bottom: 16px;
}

pre code {
    display: block;
    padding: 16px;
    overflow-x: auto;
    font-family: ui-monospace, SFMono-Regular, 'SF Mono', Menlo, Consolas, 'Liberation Mono', monospace;
    font-size: 0.9em;
    line-height: 1.5;
    /* キーワードなどの色はハイライトの CSS（hl-…）で付ける */
}

/* インラインコード（コードブロック外） */
code {
    background-color: var(--color-inline-code-bg);
    color: var(--color-inline-code-text);
    border: 1px solid var(--color-inline-code-border);
    border-radius: 4px;
    font-family: ui-monospace, SFMono-Regular, 'SF Mono', Menlo, Consolas, 'Liberation Mono', monospace;
    font-size: 0.9em;
    padding: 2px 5px;
}

/* <pre> 内の <code> には上記インラインコード色を適用しない */
pre code {
    background-color: transparent;
    color: inherit;
    border: none;
    padding: 16px;   /* 上の pre code の余白を打ち消さないよう 16px を維持 */
    border-radius: 0;
}

/* =====================================================================
   Mermaid の図
   描画前（または Mermaid を読み込めなかったとき）はコードとして見せ、
   描画後（data-processed が付く）は図を中央に置く
   ===================================================================== */
pre.mermaid {
    background-color: var(--color-diagram-bg);
    color: #333333;      /* 描画前のコードも、明るい背景で読める色にする */
    border: 1px solid var(--color-border);
    border-radius: 6px;
    padding: 16px;
    font-family: ui-monospace, SFMono-Regular, 'SF Mono', Menlo, Consolas, 'Liberation Mono', monospace;
    font-size: 0.9em;
    line-height: 1.5;
    white-space: pre;
}
pre.mermaid[data-processed] {
    text-align: center;
    font-family: inherit;
    font-size: inherit;
    line-height: normal;
    white-space: normal;
}

/* =====================================================================
   脚注（本文の [^1] と、文書の最後にまとめた一覧）
   ===================================================================== */
sup.footnote-ref {
    font-size: 0.75em;
    line-height: 0;
}
sup.footnote-ref a { padding: 0 1px; }
section.footnotes {
    margin-top: 40px;
    padding-top: 8px;
    border-top: 1px solid var(--color-border);
    font-size: 0.875em;
    color: var(--color-text-muted);
}
section.footnotes ol { padding-left: 1.5em; }
section.footnotes li p { margin: 4px 0; }
a.footnote-back { margin-left: 2px; }
a.footnote-back:hover { text-decoration: none; }
/* 脚注や本文の参照へ飛んだとき、見出しと同じように一瞬ハイライトする */
section.footnotes li:target, sup.footnote-ref a:target {
    animation: target-flash 2s ease-out;
    border-radius: 4px;
}
section.footnotes li, sup.footnote-ref a { scroll-margin-top: 16px; }
@media print {
    a.footnote-back { display: none; }
}

/* =====================================================================
   文書の先頭のメタデータ（--- で囲んだ title: や status: など）
   本文の表より控えめに、小さな文字で枠なしの表にする
   ===================================================================== */
table.front-matter {
    width: auto;
    margin: 0 0 16px;
    border-collapse: collapse;
    font-size: 0.85em;
    color: var(--color-text-muted);
    background: transparent;
}
table.front-matter th,
table.front-matter td {
    padding: 2px 16px 2px 0;
    border: none;
    background: transparent;
    color: inherit;
    text-align: left;
    vertical-align: top;
}
table.front-matter th { font-weight: 600; white-space: nowrap; }
table.front-matter tr:nth-child(even) { background: transparent; }
pre.front-matter { font-size: 0.85em; }

/* =====================================================================
   目次（--toc）
   既定は本文の上に枠付きで表示。左に余白がある画面では、スクリプトが
   .toc-side を付けて左側に固定する（位置と幅もスクリプトが設定）
   ===================================================================== */
nav.toc {
    background: var(--color-panel-bg);
    border: 1px solid var(--color-border);
    border-radius: 6px;
    padding: 12px 16px;
    margin: 16px 0 24px;
    font-size: 0.9em;
    line-height: 1.5;
}
nav.toc .toc-title {
    font-weight: 600;
    color: var(--color-heading);
    margin-bottom: 6px;
}
nav.toc ul { list-style: none; margin: 0; padding-left: 0; }
/* 左の線は 1 本にそろえ、H3 は文字だけを下げる（リストごと下げると線が段々になる） */
nav.toc ul ul { padding-left: 0; }
nav.toc ul ul a { padding-left: calc(10px + 1em); }
nav.toc a {
    display: block;
    padding: 3px 10px;
    border-left: 2px solid var(--color-border);
    color: var(--color-text-muted);
}
nav.toc a:hover { text-decoration: none; color: var(--color-link); }
nav.toc a.active {
    border-left-color: var(--color-link);
    color: var(--color-link);
    font-weight: 600;
}
nav.toc.toc-side {
    position: fixed;
    top: 24px;
    max-height: calc(100vh - 48px);
    overflow-y: auto;
    margin: 0;
    padding: 0;
    background: transparent;
    border: none;
}
/* 表示の色の切り替えボタンを目次の上に置いたときは、その分だけ目次を下げる（印刷では目次を固定しないので画面だけ） */
@media screen {
    body:has(.theme-toggle.beside-toc) nav.toc.toc-side {
        top: 60px;
        max-height: calc(100vh - 84px);
    }
}
/* 印刷では左に固定せず、本文の上の目次として出す */
@media print {
    nav.toc.toc-side {
        position: static;
        width: auto !important;
        max-height: none;
        padding: 12px 16px;
        margin: 16px 0 24px;
        border: 1px solid var(--color-border);
    }
    nav.toc a.active { color: var(--color-text-muted); border-left-color: var(--color-border); font-weight: normal; }
}
"#
    .replace("__LIGHT_VARS__", LIGHT_VARS)
    .replace("__DARK_DEFAULTS__", &dark_vars(|name, value| format!("    --dark-{name}: {value};")))
    .replace("__DARK_REFS__", &dark_vars(|name, _| format!("        --{name}: var(--dark-{name});")))
    .replace("__INHERIT_REFS__", &dark_vars(|name, _| format!("        --{name}: inherit;")))
    .replace("__CONTENT_WIDTH__", content_width)
    .replace("__TABLE_SCALE__", &table_scale.to_string())
    .replace("__TABLE_WIDTH__", &format!("{table_width_em:.1}em"))
}

/// 明るい色（既定の :root と、ボタンでライトを選んだときの 2 か所で使う）
const LIGHT_VARS: &str = "    /* ページ */
    --color-bg:           #f5f5f5;
    --color-text:         #333333;
    --color-text-muted:   #555555;

    /* 見出し */
    --color-heading:      #2c3e50;

    /* リンク */
    --color-link:         #3498db;

    /* 区切り線・ボーダー */
    --color-border:       #dddddd;

    /* 目次の枠・チェックボックスの地の色 */
    --color-panel-bg:     #ffffff;

    /* テーブル */
    --color-th-bg:        #3498db;
    --color-th-text:      #ffffff;
    --color-tr-even:      #f2f2f2;

    /* 引用 */
    --color-blockquote:   #3498db;

    /* コードブロック（色の付かない文字と背景。キーワードなどの色はハイライトの CSS で付ける） */
    --color-code-bg:      #ede8db;
    --color-code-text:    #657b83;   /* Solarized (light) の地の文字の色 */

    /* Mermaid の図の背景（図の配色は明るい色なので、ダークモードでも明るいままにする） */
    --color-diagram-bg:   #ffffff;

    /* インラインコード */
    --color-inline-code-bg:     #eef3f8;   /* 淡いブルーグレー */
    --color-inline-code-text:   #1d4f7a;   /* 深い紺 */
    --color-inline-code-border: #d5e0eb;   /* 細い縁取り */

    /* タスクリストのチェックボックス */
    --color-checkbox:         #1f9d55;   /* チェック済みの塗り */
    --color-checkbox-border:  #888888;   /* 未チェックの枠線 */

    /* リンクで飛んだ先の見出しを一瞬ハイライトする色 */
    --color-target-flash:     rgba(52, 152, 219, 0.22);

    /* 注記（> [!NOTE] など）の色。GitHub と同じ配色 */
    --color-alert-note:       #0969da;
    --color-alert-tip:        #1a7f37;
    --color-alert-important:  #8250df;
    --color-alert-warning:    #9a6700;
    --color-alert-caution:    #cf222e;
";

/// ダークモードの色。:root に --dark-color-… として入れ、ダークモードのときに body で
/// --color-… を置き換える（gen_mdcss の __DARK_DEFAULTS__ / __DARK_REFS__ / __INHERIT_REFS__）
const DARK_VARS: &str = "
        --color-bg:           #1b1d21;
        --color-text:         #d4d7dc;
        --color-text-muted:   #a0a6ad;
        --color-heading:      #a9cdeb;
        --color-link:         #5dade2;
        --color-border:       #3a3f46;
        --color-panel-bg:     #23262b;
        --color-th-bg:        #1f5f8b;
        --color-th-text:      #ffffff;
        --color-tr-even:      #22252a;
        --color-blockquote:   #5dade2;
        --color-code-bg:      #002b36;   /* Solarized (dark) */
        --color-code-text:    #839496;
        --color-inline-code-bg:     #263445;
        --color-inline-code-text:   #a9cdeb;
        --color-inline-code-border: #34475c;
        --color-checkbox:         #2ea043;
        --color-checkbox-border:  #8b949e;
        --color-target-flash:     rgba(93, 173, 226, 0.25);
        --color-alert-note:       #4493f8;
        --color-alert-tip:        #3fb950;
        --color-alert-important:  #ab7df8;
        --color-alert-warning:    #d29922;
        --color-alert-caution:    #f85149;
";

/// DARK_VARS の変数ごとに、(名前から -- を除いたもの, 値) を f に渡して 1 行ずつ作る
fn dark_vars(f: impl Fn(&str, &str) -> String) -> String {
    let mut out = String::new();
    for line in DARK_VARS.lines() {
        let Some((name, value)) = line.trim().strip_prefix("--").and_then(|l| l.split_once(':')) else {
            continue;
        };
        let value = value.split(';').next().unwrap_or("").trim();
        out.push_str(&f(name.trim(), value));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_colors_are_variables_switched_in_body() {
        let css = gen_mdcss("800px", 1.2, 0.0);
        assert!(!css.contains("__"), "置き換え忘れ");
        assert!(css.contains("--dark-color-bg: #1b1d21;"), "{css}");
        assert!(css.contains("--color-bg: var(--dark-color-bg);"), "{css}");
        assert!(css.contains("--color-bg: inherit;"), "{css}");
        // DARK_VARS の変数はすべて、ライトの色にもある（同じ名前で置き換えるため）
        dark_vars(|name, _| {
            assert!(LIGHT_VARS.contains(&format!("--{name}:")), "{name}");
            String::new()
        });
    }
}
