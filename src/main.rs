mod highlight;
mod katex;
mod mermaid;
mod mycss;
mod toc;

use clap::Parser;
use maud::{html, PreEscaped, DOCTYPE};
use pulldown_cmark::{self, html::push_html, CodeBlockKind, CowStr, Event, Tag, TagEnd};
use std::collections::{HashSet, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

type MyResult<T> = Result<T, Box<dyn std::error::Error>>;

// ── コマンドライン ──────────────────────────────────────────────────────────
// --help は人だけでなく AI エージェントも読む。目的・使用例・出力先・注意点を
// --help だけで把握できるようにし、-h は要約にとどめる。
// （各オプションの doc comment は、1 段落目が -h 用、全体が --help 用）

/// ヘルプの並び（clap 既定の英語の見出しを日本語にする）
const HELP_TEMPLATE: &str = "\
{about-with-newline}
使い方: {usage}

{all-args}{after-help}";

const ABOUT: &str = "Markdown を、人が読みやすい単体の HTML に変換する";

const LONG_ABOUT: &str = "\
開発プロジェクトの Markdown（仕様書・設計メモ・決定事項・README など）を、
人が読みやすく、内容を的確に把握できる単体の HTML に変換する。
CSS は HTML に埋め込むので、生成したファイルはブラウザで開くだけで表示できる。";

const AFTER_HELP: &str = "使用例・出力先・注意点は --help で表示する";

const AFTER_LONG_HELP: &str = "\
使用例:
  mdtohtml spec.md                  spec.md と同じフォルダに spec.html を生成する
  mdtohtml --toc docs/*.md          複数のファイルを、目次付きでまとめて変換する
  mdtohtml -r --toc index.md        index.md と、そこからリンクしている Markdown をまとめて変換する
  mdtohtml -e --offline report.md   画像・数式・図を埋め込み、1 ファイルで完結する HTML にする

出力:
  - HTML は元の Markdown と同じフォルダに、拡張子を .html に変えた名前で書き出す
    （同名のファイルがあれば上書きする）
  - 生成したファイルは「生成しました: <パス>」の形で標準出力に表示する
  - 変換できる拡張子は .md / .markdown / .mdown

対応する記法:
  GFM の表・取り消し線・タスクリスト、コードのシンタックスハイライト、
  数式（$...$ / $$...$$）、図（```mermaid のコードブロック）、
  見出しの id の自動付与（GitHub と同じ規則。## 見出し {#id} で手動指定）

外部への通信:
  数式・図を含む文書だけ、表示用の KaTeX・Mermaid を CDN（jsDelivr）から読み込む
  （バージョン固定・SRI 付き）。ネットにつながらない環境で見るとき、社外に渡すとき、
  外部への通信を避けたいときは --offline を付ける。

終了コード:
  0  すべてのファイルを変換できた
  1  変換できなかったファイルがある（理由は標準エラー出力に表示する）
  2  引数の指定が正しくない

注意:
  Markdown に書いた HTML（<script> を含む）はそのまま出力する。
  他人から受け取った Markdown は、内容を確認してから変換する。";

#[derive(Parser)]
#[command(
    version,
    about = ABOUT,
    long_about = LONG_ABOUT,
    after_help = AFTER_HELP,
    after_long_help = AFTER_LONG_HELP,
    help_template = HELP_TEMPLATE,
    override_usage = "mdtohtml [オプション] <FILE>...",
    disable_help_flag = true,
    disable_version_flag = true,
)]
struct Cli {
    /// 変換する Markdown ファイル（複数指定可）
    #[arg(required = true, value_name = "FILE", help_heading = "引数")]
    filename: Vec<PathBuf>,

    // ── 出力の内容 ──
    /// ## と ### の見出しから目次を作る
    ///
    /// 最初の # 見出しの直後に入れる。画面の左に余白があれば左側に固定し、今読んでいる節を強調する。狭い画面と印刷では本文の上に表示する。
    #[arg(long, help_heading = "出力の内容")]
    toc: bool,

    /// ローカル画像を HTML に埋め込む
    ///
    /// base64 で埋め込み、HTML 1 ファイルで共有できるようにする。URL で指定した画像は埋め込まない。
    #[arg(short, long, help_heading = "出力の内容")]
    embed_images: bool,

    /// 数式・図の表示に使う KaTeX・Mermaid を埋め込み、外部に通信しない HTML にする
    ///
    /// 既定では CDN から読み込む。埋め込むのは数式・図を含む文書だけで、その HTML は大きくなる（数式は約 650KB、図は約 5.8MB 増える）。-e と一緒に使うと、完全に 1 ファイルで完結する。
    #[arg(long, help_heading = "出力の内容")]
    offline: bool,

    // ── リンク ──
    /// Markdown へのリンクを .html へのリンクに書き換える
    ///
    /// 対象は .md / .markdown / .mdown へのリンク。外部 URL・ページ内リンク（#...）は書き換えない。リンク先が無いときは警告し、.md のまま残す。
    #[arg(short = 'l', long, help_heading = "リンク")]
    md_links: bool,

    /// リンク先の Markdown もたどって一括変換する（-l を含む）
    ///
    /// たどるのは、最初に指定したファイルのフォルダ以下だけ。同じファイルは 1 回だけ変換し、一度に変換するのは最大 30 ファイルまで。
    #[arg(short, long, help_heading = "リンク")]
    recursive: bool,

    // ── 見た目 ──
    /// 本文の最大幅（既定: 800px。例: 1000, 90%, 60em）
    ///
    /// 数値だけなら px として扱う。使える単位: px, %, em, rem, vw, ch
    #[arg(long, default_value = "800px", hide_default_value = true, value_parser = parse_width, help_heading = "見た目")]
    width: String,

    /// 表が本文幅の何倍まで広がれるか（既定: 1.2。1.0〜3.0）
    ///
    /// 内容が多い表だけが広がる。上限を超える分は、表の中で横スクロールする。
    #[arg(long, default_value_t = 1.2, hide_default_value = true, value_parser = parse_table_scale, value_name = "RATIO", help_heading = "見た目")]
    table_scale: f64,

    /// 追加の CSS ファイルを読み込む（複数指定可）
    ///
    /// 既定の CSS の後に読み込むので、:root { --color-heading: #00395c; } のように色の変数だけを書いて上書きできる。後に指定したファイルが優先される。
    #[arg(long, value_name = "FILE", help_heading = "見た目")]
    css: Vec<PathBuf>,

    // ── その他 ──
    /// ヘルプの要約を表示する
    #[arg(short = 'h', action = clap::ArgAction::HelpShort, help_heading = "その他")]
    help_short: Option<bool>,

    /// 使用例・出力先・注意点を含む詳しいヘルプを表示する
    #[arg(long = "help", action = clap::ArgAction::HelpLong, help_heading = "その他")]
    help_long: Option<bool>,

    /// バージョンを表示する
    #[arg(short = 'V', long, action = clap::ArgAction::Version, help_heading = "その他")]
    version: Option<bool>,
}

/// 変換時のオプション
struct ConvertOptions {
    embed_images: bool,
    width: String,
    table_scale: f64,
    md_links: bool,
    /// --recursive で辿る範囲（最初に指定したファイルのフォルダ）。None なら範囲を問わない
    scope: Option<Vec<PathBuf>>,
    /// --css で指定した追加 CSS ファイル
    extra_css: Vec<PathBuf>,
    /// --toc: 目次を入れる
    toc: bool,
    /// --offline: 外部（CDN）から読み込まず、必要なものを HTML に埋め込む
    offline: bool,
}

/// --table-scale の値を検証する
fn parse_table_scale(s: &str) -> Result<f64, String> {
    match s.trim().parse::<f64>() {
        Ok(v) if (1.0..=3.0).contains(&v) => Ok(v),
        _ => Err(format!("1.0〜3.0 の数値を指定してください: {s}")),
    }
}

/// --width の値を検証し、CSS で使える長さに正規化する
fn parse_width(s: &str) -> Result<String, String> {
    let s = s.trim();
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Ok(format!("{s}px"));
    }
    let num_end = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(s.len());
    let unit = &s[num_end..];
    if num_end > 0 && matches!(unit, "px" | "%" | "em" | "rem" | "vw" | "ch") {
        Ok(s.to_string())
    } else {
        Err(format!(
            "不正な幅指定です: {s}（例: 1000, 1000px, 90%, 60em）"
        ))
    }
}

fn main() -> MyResult<()> {
    let cli = Cli::parse();
    let opts = ConvertOptions {
        embed_images: cli.embed_images,
        width: cli.width,
        table_scale: cli.table_scale,
        // リンク先を一括変換するならリンクの書き換えも必須
        md_links: cli.md_links || cli.recursive,
        scope: cli.recursive.then(|| scope_roots(&cli.filename)),
        extra_css: cli.css,
        toc: cli.toc,
        offline: cli.offline,
    };

    for css in &opts.extra_css {
        if !css.is_file() {
            eprintln!("CSS ファイルが見つかりません: {}", css.display());
            std::process::exit(1);
        }
    }

    let mut conv = Converter::new(&opts, cli.recursive);
    let (count, failed) = conv.process(&cli.filename);
    if cli.recursive {
        println!("{count} ファイル変換しました");
    }
    if failed > 0 {
        eprintln!("{failed} ファイルを変換できませんでした");
        std::process::exit(1);
    }
    Ok(())
}

/// 1ファイルを変換し、文書内のローカル Markdown リンク先（存在するもの）を返す。
/// 変換できなかったときは理由を標準エラー出力に表示して None を返す
fn convert_one(target: &Path, opts: &ConvertOptions) -> Option<Vec<PathBuf>> {
    if !target.is_file() {
        eprintln!("スキップ: {} はファイルではありません", target.display());
        return None;
    }
    match target.extension().and_then(|e| e.to_str()) {
        Some("md" | "markdown" | "mdown") => match convert_md(target, opts) {
            Ok(links) => Some(links),
            Err(e) => {
                eprintln!("変換エラー [{}]: {}", target.display(), e);
                None
            }
        },
        _ => {
            eprintln!(
                "{} は無効です。md / markdown / mdown の拡張子を持つファイルを指定してください",
                target.display()
            );
            None
        }
    }
}

// ── 変換キュー（--recursive） ───────────────────────────────────────────────────────────────────────────────

/// --recursive で辿るファイル数の上限（暴走防止の最終安全弁）
const MAX_RECURSIVE_FILES: usize = 30;

/// 変換対象の管理。暴走防止のため次の3つを守る:
/// 1. 同じファイル（正規化した絶対パスで判定）は1回の処理で1度しか変換しない
/// 2. 辿るのは最初に指定したファイルのフォルダ以下だけ
/// 3. 辿って追加するファイルは全体で MAX_RECURSIVE_FILES 個まで
struct Converter<'a> {
    opts: &'a ConvertOptions,
    recursive: bool,
    /// 辿ってよい範囲（最初に指定したファイルのフォルダ）
    roots: Vec<PathBuf>,
    /// 変換対象として登録済みのファイル（正規化済み）
    known: HashSet<PathBuf>,
    /// 範囲外・上限超過の通知を繰り返さないための記録
    notified: HashSet<PathBuf>,
}

impl<'a> Converter<'a> {
    fn new(opts: &'a ConvertOptions, recursive: bool) -> Self {
        Self {
            opts,
            recursive,
            roots: opts.scope.clone().unwrap_or_default(),
            known: HashSet::new(),
            notified: HashSet::new(),
        }
    }

    /// starts を変換し、--recursive ならリンク先の未変換ファイルも辿って変換する。
    /// (変換したファイル数, 変換できなかったファイル数) を返す
    fn process(&mut self, starts: &[PathBuf]) -> (usize, usize) {
        let mut queue: VecDeque<PathBuf> = VecDeque::new();
        let mut queued_now: HashSet<PathBuf> = HashSet::new();
        for s in starts {
            let key = canonical(s).unwrap_or_else(|_| s.clone());
            if !queued_now.insert(key.clone()) {
                continue; // 同じファイルの重複指定
            }
            self.known.insert(key);
            queue.push_back(s.clone());
        }

        let mut count = 0;
        let mut failed = 0;
        while let Some(path) = queue.pop_front() {
            let Some(links) = convert_one(&path, self.opts) else {
                failed += 1;
                continue;
            };
            count += 1;
            if !self.recursive {
                continue;
            }
            for link in links {
                let Ok(c) = canonical(&link) else { continue };
                if self.known.contains(&c) {
                    continue; // 変換済み・登録済み（循環リンクもここで止まる）
                }
                if !in_scope(&c, &self.roots) {
                    continue; // 範囲外（通知はリンク書き換え時に済んでいる）。安全弁として再確認
                }
                if self.known.len() >= MAX_RECURSIVE_FILES {
                    if self.notified.insert(c.clone()) {
                        eprintln!(
                            "上限 {MAX_RECURSIVE_FILES} ファイルに達したため変換しません（このファイルへのリンクは切れます）: {}",
                            c.display()
                        );
                    }
                    continue;
                }
                self.known.insert(c.clone());
                queue.push_back(c);
            }
        }
        (count, failed)
    }

}

/// パスを正規化した絶対パスにする。
/// Windows では先頭に付く "\\?\" を外し、メッセージで見慣れた "C:\..." の形にする
fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    let c = fs::canonicalize(path)?;
    #[cfg(windows)]
    if let Some(rest) = c.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        if !rest.starts_with("UNC\\") {
            return Ok(PathBuf::from(rest));
        }
    }
    Ok(c)
}

/// 最初に指定したファイルのフォルダ（正規化済み）を、辿ってよい範囲として返す
fn scope_roots(initial: &[PathBuf]) -> Vec<PathBuf> {
    initial
        .iter()
        .filter_map(|p| canonical(p).ok())
        .filter_map(|p| p.parent().map(Path::to_path_buf))
        .collect()
}

/// 正規化済みのパスが範囲内か
fn in_scope(canonical: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|r| canonical.starts_with(r))
}

// ── Markdown レンダラー ──────────────────────────────────────────────────────

/// render_markdown の結果
struct Rendered {
    html: String,
    /// 数式を含むか（KaTeX を埋め込むか）
    has_math: bool,
    /// 目次を入れたか（目次用スクリプトを入れるか）
    has_toc: bool,
    /// Mermaid の図を含むか（Mermaid を読み込むか）
    has_mermaid: bool,
    /// 存在するローカル Markdown リンク先
    links: Vec<PathBuf>,
}

/// Markdown を HTML に変換する
fn render_markdown(md: &str, base_dir: &Path, opts: &ConvertOptions) -> Rendered {
    let mut popts = pulldown_cmark::Options::empty();
    popts.insert(pulldown_cmark::Options::ENABLE_TABLES);
    popts.insert(pulldown_cmark::Options::ENABLE_SMART_PUNCTUATION);
    popts.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
    popts.insert(pulldown_cmark::Options::ENABLE_TASKLISTS);
    popts.insert(pulldown_cmark::Options::ENABLE_MATH);
    popts.insert(pulldown_cmark::Options::ENABLE_GFM);
    popts.insert(pulldown_cmark::Options::ENABLE_HEADING_ATTRIBUTES); // ## 見出し {#custom-id}

    let raw_events: Vec<Event> = pulldown_cmark::Parser::new_ext(md, popts).collect();
    let has_math = raw_events
        .iter()
        .any(|e| matches!(e, Event::InlineMath(_) | Event::DisplayMath(_)));
    let has_mermaid = raw_events.iter().any(|e| {
        matches!(e, Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) if mermaid::is_mermaid(lang))
    });

    let mut events = transform_events(raw_events);
    let has_toc = opts.toc && toc::insert_toc(&mut events);
    if opts.embed_images {
        embed_images(&mut events, base_dir);
    }
    let links = if opts.md_links {
        rewrite_md_links(&mut events, base_dir, opts.scope.as_deref())
    } else {
        Vec::new()
    };

    let mut html_out = String::new();
    push_html(&mut html_out, events.into_iter());
    Rendered { html: html_out, has_math, has_toc, has_mermaid, links }
}

/// コードブロックをハイライト済み HTML に置き換え、テーブルをラッパーで囲み、見出しに id を付ける
fn transform_events(events: Vec<Event>) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::with_capacity(events.len());
    // 手動指定の id を先に登録し、自動生成の id と衝突しないようにする
    let mut used_ids: HashSet<String> = events
        .iter()
        .filter_map(|e| match e {
            Event::Start(Tag::Heading { id: Some(id), .. }) => Some(id.to_string()),
            _ => None,
        })
        .collect();
    let mut iter = events.into_iter();

    while let Some(ev) = iter.next() {
        match ev {
            // コードブロック: 中のテキストを集めて syntect でハイライト
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(lang) => lang.into_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                let mut code = String::new();
                for inner in iter.by_ref() {
                    match inner {
                        Event::Text(t) => code.push_str(&t),
                        Event::End(TagEnd::CodeBlock) => break,
                        _ => {}
                    }
                }
                let html = if mermaid::is_mermaid(&lang) {
                    mermaid::block_html(&code) // 図はハイライトせず、Mermaid に描画させる
                } else {
                    highlight::highlight_code(&code, &lang)
                };
                out.push(Event::Html(html.into()));
            }
            // テーブル: ラッパーで囲み、短い列は折り返し禁止にする
            Event::Start(Tag::Table(aligns)) => {
                let mut body = Vec::new();
                for inner in iter.by_ref() {
                    if matches!(inner, Event::End(TagEnd::Table)) {
                        break;
                    }
                    body.push(inner);
                }
                out.push(Event::Html("<div class=\"table-wrap\">".into()));
                out.push(Event::Start(Tag::Table(aligns.clone())));
                out.extend(rewrite_table_cells(body, &aligns));
                out.push(Event::End(TagEnd::Table));
                out.push(Event::Html("</div>".into()));
            }
            // 見出し: id が無ければ GitHub と同じ規則で自動生成する
            Event::Start(Tag::Heading { level, id: None, classes, attrs }) => {
                let mut inner_events = Vec::new();
                let mut text = String::new();
                for inner in iter.by_ref() {
                    if matches!(inner, Event::End(TagEnd::Heading(_))) {
                        inner_events.push(inner);
                        break;
                    }
                    if let Event::Text(t) | Event::Code(t) = &inner {
                        text.push_str(t);
                    }
                    inner_events.push(inner);
                }
                let id = unique_id(&slugify(&text), &mut used_ids);
                out.push(Event::Start(Tag::Heading { level, id: Some(id.into()), classes, attrs }));
                out.extend(inner_events);
            }
            _ => out.push(ev),
        }
    }
    out
}

/// 見出しテキストを GitHub と同じ規則で id にする
/// （英字は小文字化、文字・数字・"-"・"_" 以外は削除、空白は "-"）
fn slugify(text: &str) -> String {
    let mut slug = String::new();
    for c in text.trim().chars() {
        if c.is_alphanumeric() || c == '-' || c == '_' {
            slug.extend(c.to_lowercase());
        } else if c.is_whitespace() {
            slug.push('-');
        }
    }
    slug
}

/// 文書内で重複しないよう、必要なら "-1", "-2" … を付けて登録する
fn unique_id(base: &str, used: &mut HashSet<String>) -> String {
    let base = if base.is_empty() { "section" } else { base };
    let mut id = base.to_string();
    let mut n = 1;
    while used.contains(&id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    used.insert(id.clone());
    id
}

/// 全セルがこの幅（半角換算）以下の列は折り返さない
const NOWRAP_MAX_WIDTH: usize = 20;

/// 表示幅の概算（ASCII は 1、それ以外は 2）
fn display_width(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

/// テーブル内のセルを自前の <th>/<td> に置き換え、短い列に class="nowrap" を付ける
fn rewrite_table_cells<'a>(
    body: Vec<Event<'a>>,
    aligns: &[pulldown_cmark::Alignment],
) -> Vec<Event<'a>> {
    // 1パス目: 列ごとの最大表示幅を求める
    let mut widths = vec![0usize; aligns.len()];
    let (mut col, mut cur) = (0usize, 0usize);
    for ev in &body {
        match ev {
            Event::Start(Tag::TableHead | Tag::TableRow) => col = 0,
            Event::Start(Tag::TableCell) => cur = 0,
            Event::Text(t) | Event::Code(t) => cur += display_width(t),
            Event::End(TagEnd::TableCell) => {
                if let Some(w) = widths.get_mut(col) {
                    *w = (*w).max(cur);
                }
                col += 1;
            }
            _ => {}
        }
    }

    // 2パス目: セルの開始・終了タグを差し替える
    let mut out = Vec::with_capacity(body.len());
    let (mut col, mut in_head) = (0usize, false);
    for ev in body {
        match ev {
            Event::Start(Tag::TableHead) => {
                in_head = true;
                col = 0;
                out.push(ev);
            }
            Event::End(TagEnd::TableHead) => {
                in_head = false;
                out.push(ev);
            }
            Event::Start(Tag::TableRow) => {
                col = 0;
                out.push(ev);
            }
            Event::Start(Tag::TableCell) => {
                let tag = if in_head { "th" } else { "td" };
                let align = match aligns.get(col) {
                    Some(pulldown_cmark::Alignment::Left) => " style=\"text-align: left\"",
                    Some(pulldown_cmark::Alignment::Center) => " style=\"text-align: center\"",
                    Some(pulldown_cmark::Alignment::Right) => " style=\"text-align: right\"",
                    _ => "",
                };
                let nowrap = match widths.get(col) {
                    Some(&w) if w <= NOWRAP_MAX_WIDTH => " class=\"nowrap\"",
                    _ => "",
                };
                out.push(Event::Html(format!("<{tag}{nowrap}{align}>").into()));
            }
            Event::End(TagEnd::TableCell) => {
                let tag = if in_head { "th" } else { "td" };
                out.push(Event::Html(format!("</{tag}>").into()));
                col += 1;
            }
            _ => out.push(ev),
        }
    }
    out
}

// ── Markdown リンクの書き換え ────────────────────────────────────────────────

/// Markdown ファイルへのリンクを .html へのリンクに書き換え、辿ってよいリンク先のパスを返す。
/// リンク切れを作らないよう、次の場合はリンクを .md のまま残す:
/// - リンク先の Markdown が存在しない
/// - scope（--recursive の範囲）外で、対応する .html もまだ無い
fn rewrite_md_links(
    events: &mut [Event],
    base_dir: &Path,
    scope: Option<&[PathBuf]>,
) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for ev in events.iter_mut() {
        let Event::Start(Tag::Link { dest_url, .. }) = ev else { continue };
        let Some((new_url, md_path)) = md_link_to_html(dest_url) else { continue };
        let local = base_dir.join(md_path.replace("%20", " "));

        if !local.is_file() {
            eprintln!(
                "警告: リンク先の Markdown が見つかりません（リンクは .md のまま）: {}",
                local.display()
            );
            continue;
        }

        if let Some(roots) = scope {
            let inside = canonical(&local).is_ok_and(|c| in_scope(&c, roots));
            if !inside {
                if local.with_extension("html").is_file() {
                    eprintln!(
                        "範囲外のため変換しません（既存の .html にリンク）: {}",
                        local.display()
                    );
                    *dest_url = CowStr::from(new_url);
                } else {
                    eprintln!(
                        "範囲外のため変換しません（リンクは .md のまま）: {}",
                        local.display()
                    );
                }
                continue;
            }
        }

        *dest_url = CowStr::from(new_url);
        found.push(local);
    }
    found
}

/// リンク先が Markdown ファイルなら (書き換え後の URL, パス部分) を返す。
/// 外部 URL・mailto・ページ内アンカー・他の拡張子は None
fn md_link_to_html(url: &str) -> Option<(String, String)> {
    if url.is_empty() || url.starts_with('#') || has_url_scheme(url) {
        return None;
    }
    // パス部分と、? や # 以降（クエリ・アンカー）を分ける
    let split_at = url.find(['?', '#']).unwrap_or(url.len());
    let (path, suffix) = url.split_at(split_at);

    let dot = path.rfind('.')?;
    if path[dot..].contains('/') {
        return None; // ディレクトリ名中のドットは拡張子ではない
    }
    let ext = path[dot + 1..].to_ascii_lowercase();
    if !matches!(ext.as_str(), "md" | "markdown" | "mdown") {
        return None;
    }
    Some((format!("{}.html{}", &path[..dot], suffix), path.to_string()))
}

/// "https:" や "mailto:" のような URL スキームで始まるか
fn has_url_scheme(url: &str) -> bool {
    match url.find(':') {
        Some(i) if i > 0 => url[..i]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')),
        _ => false,
    }
}

// ── 画像埋め込み ─────────────────────────────────────────────────────────────

/// ローカル画像のパスを data URI に書き換える（読めない画像はそのまま残す）
fn embed_images(events: &mut [Event], base_dir: &Path) {
    for ev in events.iter_mut() {
        if let Event::Start(Tag::Image { dest_url, .. }) = ev {
            if let Some(data_uri) = image_to_data_uri(dest_url, base_dir) {
                *dest_url = CowStr::from(data_uri);
            }
        }
    }
}

fn image_to_data_uri(url: &str, base_dir: &Path) -> Option<String> {
    if url.contains("://") || url.starts_with("data:") {
        return None; // リモート画像・埋め込み済みは対象外
    }
    let mime = match Path::new(url)
        .extension()?
        .to_str()?
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "avif" => "image/avif",
        _ => return None,
    };
    let path = base_dir.join(url.replace("%20", " "));
    match fs::read(&path) {
        Ok(bytes) => Some(format!("data:{mime};base64,{}", base64_encode(&bytes))),
        Err(e) => {
            eprintln!("画像を埋め込めませんでした [{}]: {}", path.display(), e);
            None
        }
    }
}

fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[n as usize & 63] as char } else { '=' });
    }
    out
}

/// HTML のテキスト・属性値として安全な形にする
fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

// ── ファイル変換 ─────────────────────────────────────────────────────────────

fn convert_md(target: &Path, opts: &ConvertOptions) -> MyResult<Vec<PathBuf>> {
    let mut mdcss = mycss::gen_mdcss(&opts.width, opts.table_scale);
    for css in &opts.extra_css {
        let user_css = fs::read_to_string(css)
            .map_err(|e| format!("CSS ファイルを読めません [{}]: {e}", css.display()))?;
        mdcss.push_str(&format!("\n/* ---- 追加 CSS: {} ---- */\n", css.display()));
        mdcss.push_str(&user_css);
    }
    let markdownstr = fs::read_to_string(target)?;

    // 出力先パスを組み立て
    let mut out_path = env::current_dir()?;
    out_path.push(target);
    out_path.set_extension("html");

    let filetitle = out_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "document".to_owned());

    let base_dir = target.parent().unwrap_or_else(|| Path::new("."));
    let rendered = render_markdown(&markdownstr, base_dir, opts);

    let markup = html! {
        (DOCTYPE)
        html {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (filetitle) }
                style { (PreEscaped(mdcss)) }
                @if rendered.has_math { (PreEscaped(katex::head(opts.offline))) }
                @if rendered.has_mermaid { (PreEscaped(mermaid::head(opts.offline))) }
            }
            body {
                (PreEscaped(rendered.html))
                @if rendered.has_toc { (PreEscaped(toc::TOC_SCRIPT)) }
            }
        }
    };

    fs::write(&out_path, markup.into_string())?;
    println!("生成しました: {}", out_path.display());
    Ok(rendered.links)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc4648() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn width_parsing() {
        assert_eq!(parse_width("1000").unwrap(), "1000px");
        assert_eq!(parse_width("90%").unwrap(), "90%");
        assert_eq!(parse_width("60em").unwrap(), "60em");
        assert!(parse_width("abc").is_err());
        assert!(parse_width("10px;}").is_err());
    }

    #[test]
    fn md_link_rewriting() {
        let conv = |u: &str| md_link_to_html(u).map(|(url, _)| url);
        assert_eq!(conv("design.md").as_deref(), Some("design.html"));
        assert_eq!(conv("docs/setup.markdown#install").as_deref(), Some("docs/setup.html#install"));
        assert_eq!(conv("README.MD?v=1").as_deref(), Some("README.html?v=1"));
        assert_eq!(conv("../a.mdown").as_deref(), Some("../a.html"));
        assert_eq!(conv("https://example.com/a.md"), None);
        assert_eq!(conv("mailto:a@example.com"), None);
        assert_eq!(conv("#top"), None);
        assert_eq!(conv("pic.png"), None);
        assert_eq!(conv("v1.md/index"), None);
        assert_eq!(md_link_to_html("a.md#x").unwrap().1, "a.md");
    }

    #[test]
    fn heading_slugs() {
        assert_eq!(slugify("Getting Started"), "getting-started");
        assert_eq!(slugify("設定ファイルの書き方"), "設定ファイルの書き方");
        assert_eq!(slugify("API (v2) の使い方!"), "api-v2-の使い方");
        assert_eq!(slugify("config.toml の設定"), "configtoml-の設定");
        assert_eq!(slugify("「注意」事項。"), "注意事項");

        let mut used = HashSet::from(["custom".to_string()]);
        assert_eq!(unique_id("概要", &mut used), "概要");
        assert_eq!(unique_id("概要", &mut used), "概要-1");
        assert_eq!(unique_id("概要", &mut used), "概要-2");
        assert_eq!(unique_id("custom", &mut used), "custom-1");
        assert_eq!(unique_id("", &mut used), "section");
    }

    #[test]
    fn table_scale_parsing() {
        assert_eq!(parse_table_scale("1.4").unwrap(), 1.4);
        assert!(parse_table_scale("0.5").is_err());
        assert!(parse_table_scale("4").is_err());
        assert!(parse_table_scale("abc").is_err());
    }
}
