mod cjk_emphasis;
mod footnote;
mod frontmatter;
mod highlight;
mod i18n;
mod install_info;
mod katex;
mod lang;
mod linebreak;
mod mermaid;
mod mycss;
mod theme;
mod toc;
mod topic_help;
mod wrap;

use clap::{CommandFactory, FromArgMatches, Parser};
use maud::{html, Html, DOCTYPE};
use pulldown_cmark::{self, html::push_html, CodeBlockKind, CowStr, Event, Tag, TagEnd};
use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

type MyResult<T> = Result<T, Box<dyn std::error::Error>>;

// ── コマンドライン ──────────────────────────────────────────────────────────
// --help は人だけでなく AI エージェントも読む。目的・使用例・出力先・注意点を
// --help だけで把握できるようにし、-h は要約にとどめる。
// ヘルプの文言は表示言語（i18n）に合わせて起動時に設定する（command() を参照）。

const ABOUT_JA: &str = "Markdown を、人が読みやすい単体の HTML に変換する";
const ABOUT_EN: &str = "Convert Markdown into standalone HTML that is easy for people to read";

// 以下の文章は、1 行を 1 つの段落・項目として書く。端末の幅に収まるよう、表示するときに
// 折り返す（wrap.rs。続きの行は、箇条書きや「コマンド  説明」の説明の始まりにそろえる）
const LONG_ABOUT_JA: &str = "\
開発プロジェクトの Markdown（仕様書・設計メモ・決定事項・README など）を、人が読みやすく、内容を的確に把握できる単体の HTML に変換する。
AI と開発するときは、AI が書いたり直したりした Markdown を、このコマンドで HTML にして人に読んでもらう。Markdown を直したら、HTML も作り直す。
Markdown には数式（$...$）や Mermaid の図（```mermaid）も書け、HTML ではそのまま数式・図として表示される（書き方は --help-math・--help-mermaid）。
CSS は HTML に埋め込むので、生成したファイルはブラウザで開くだけで表示できる。";
const LONG_ABOUT_EN: &str = "\
Converts the Markdown in a development project (specs, design notes, decisions, READMEs, ...) into standalone HTML that people can read easily and understand accurately.
When working with an AI, convert the Markdown the AI writes or edits with this command, and have people read the HTML. Whenever the Markdown changes, regenerate the HTML.
The Markdown can also contain math ($...$) and Mermaid diagrams (```mermaid), which the HTML renders as math and diagrams (see --help-math and --help-mermaid for how to write them).
The CSS is embedded, so each generated file opens directly in a browser.";

const AFTER_HELP_JA: &str = "使用例・対応する記法（数式・Mermaid の図など）・出力先・注意点は --help で表示する";
const AFTER_HELP_EN: &str = "Run --help for examples, supported syntax (math, Mermaid diagrams, and more), output location, and caveats";

const AFTER_LONG_HELP_JA: &str = "\
使用例:
  mdtohtml spec.md
      spec.md と同じフォルダに spec.html を生成する
  mdtohtml --check -r index.md
      HTML を作らずに index.md とリンク先の文書を検査する
  mdtohtml --toc docs/*.md
      複数のファイルを、目次付きでまとめて変換する
  mdtohtml -r --toc index.md
      index.md と、そこからリンクしている Markdown をまとめて変換する。文書間のリンクも .html に書き換わるので、ブラウザでたどって読める
  mdtohtml -e --offline report.md
      画像・数式・図を埋め込み、1 ファイルで完結する HTML にする

出力:
  - HTML は元の Markdown と同じフォルダに、拡張子を .html に変えた名前で保存する（同名のファイルがあれば上書きする）。出力先を変えるオプションはないので、HTML を読みたい場所に Markdown を置く
  - 画像は文書のフォルダの中（docs/images/ など）に置き、相対パスで書く。HTML でもそのまま表示され、フォルダごと渡せる。HTML 1 ファイルだけを渡すときは -e で埋め込む
  - 1 回の実行で複数の入力が同じ HTML に出力される場合は、最初の結果を残し、後の入力をエラーにする
  - 生成したファイルは「生成しました: <パス>」の形で標準出力に表示する
  - 表示の色は、ページの右上（目次を左に出しているときは目次の上）のボタンで自動（OS の設定に合わせる）・ライト・ダークに切り替えられる。開いたときの色は --theme で決める（既定は自動）。選んだものは覚えず、開き直すと元に戻る。印刷は常にライト
  - 変換できる拡張子は .md / .markdown / .mdown

対応する記法:
  - GFM の表・取り消し線・タスクリスト、コードのシンタックスハイライト
  - 数式（$...$ / $$...$$）、図（```mermaid のコードブロック）、注記（>\u{A0}[!NOTE] など）。数式と図の書き方は --help-math・--help-mermaid で表示する
  - 脚注（本文[^1] と [^1]:\u{A0}補足。文書の最後にまとめる）
  - 文書の先頭の --- で囲んだメタデータ（title: など。小さな表にし、title はページの題名にする）
  - 見出しの id の自動付与（GitHub と同じ規則。##\u{A0}見出し\u{A0}{#id} で手動指定）
  - 番号や ID で始まる見出し（##\u{A0}4.\u{A0}評価、###\u{A0}D-01\u{A0}決定）には、#4・#D-01 でも飛べる。節への参照は [4章](plan.md#4) のように書ける

外部への通信:
  数式・図を含む文書だけ、表示用の KaTeX・Mermaid を CDN（jsDelivr）から読み込む（バージョン固定・SRI 付き）。ネットにつながらない環境で見るとき、社外に渡すとき、外部への通信を避けたいときは --offline を付ける。

終了コード:
  0  すべてのファイルを変換できた（--check では問題なし）
  1  --check で問題が見つかった、変換できなかったファイルがある（理由は標準エラー出力に表示する）、または --install-info で重なりや別のツールが見つかった
  2  引数の指定が正しくない
  通常の変換では、警告（リンク先が見つからない、画像を埋め込めないなど）は標準エラー出力に表示するが、そのファイルは変換するので終了コードは 0 のまま

更新:
  入れ方によって更新のしかたが違う。インストールスクリプトで入れたときはインストールと同じコマンドをもう一度、Homebrew で入れたときは brew\u{A0}upgrade\u{A0}mdtohtml、cargo で入れたときは cargo\u{A0}install\u{A0}mdtohtml-cli を実行する。どれで入れたか分からないときは、mdtohtml\u{A0}--install-info で確かめる（PATH 上の mdtohtml をすべて、更新・削除のコマンドと一緒に表示する）。
  インストールスクリプトと cargo のように 2 つの方法で入れると 2 か所に入り、PATH で先にあるほうが使われる。片方だけ更新すると古い版が動き続けるので、使わないほうは削除する。

表示言語:
  MDTOHTML_LANG（ja / en）、LC_ALL・LC_MESSAGES・LANG、OS の言語設定の順に見て、日本語か英語で表示する。目次の見出し（目次 / Contents）も同じ言語になる。

注意:
  Markdown に書いた HTML（<script> を含む）はそのまま出力する。他人から受け取った Markdown は、内容を確認してから変換する。";

const AFTER_LONG_HELP_EN: &str = "\
Examples:
  mdtohtml spec.md
      Write spec.html next to spec.md
  mdtohtml --check -r index.md
      Check index.md and linked documents without writing HTML
  mdtohtml --toc docs/*.md
      Convert several files, each with a table of contents
  mdtohtml -r --toc index.md
      Convert index.md and the Markdown files it links to. Links between them are rewritten to .html, so you can click through the documents in a browser
  mdtohtml -e --offline report.md
      Embed images, math, and diagrams into one self-contained file

Output:
  - Each HTML file is written next to its Markdown file, with the extension changed to .html (an existing file with the same name is overwritten). There is no option to write it elsewhere, so put the Markdown where you want to read the HTML
  - Put images inside the documents folder (such as docs/images/) and refer to them with relative paths. They then show in the HTML as well, and the whole folder can be handed over as is. To share a single HTML file, embed them with -e
  - If two inputs would write to the same HTML file in one run, the first result is kept and the second input is reported as an error
  - Each generated file is printed to standard output as \"Generated: <path>\"
  - The buttons at the top right of the page (above the table of contents when it is shown on the left) switch the colors between Auto (follow the OS), Light, and Dark. The colors when the page is opened are set with --theme (default: Auto). The choice is not remembered; reopening the page goes back to the initial colors. Printing is always light
  - Supported extensions: .md / .markdown / .mdown

Supported syntax:
  - GFM tables, strikethrough, and task lists; syntax highlighting in code blocks
  - Math ($...$ / $$...$$); diagrams (```mermaid code blocks); alerts (>\u{A0}[!NOTE] and others). Run --help-math and --help-mermaid for how to write math and diagrams
  - Footnotes (text[^1] and [^1]:\u{A0}Note, collected at the end of the document)
  - Front matter between --- lines at the top (shown as a small table; title: becomes the page title)
  - Automatic heading ids (same rules as GitHub; set one yourself with ##\u{A0}Heading\u{A0}{#id})
  - Headings that start with a number or an ID (##\u{A0}4.\u{A0}Results, ###\u{A0}D-01\u{A0}Decision) can also be linked as #4 or #D-01, so a reference to a section can be written as [section 4](plan.md#4)

External requests:
  Only documents that contain math or diagrams load KaTeX / Mermaid from a CDN (jsDelivr), with pinned versions and SRI. Use --offline to view files without a network connection, to share them outside your organization, or to avoid external requests.

Exit codes:
  0  every file was converted or --check found no problems
  1  --check found problems, some files could not be converted (reasons go to standard error), or --install-info found more than one mdtohtml or a different tool
  2  invalid arguments
  During conversion, warnings (a link target not found, an image that could not be embedded, and so on) go to standard error, but the file is still converted and the exit code stays 0

Updating:
  How to update depends on how mdtohtml was installed: run the same one-line install command again if you used the install script, brew\u{A0}upgrade\u{A0}mdtohtml if you used Homebrew, or cargo\u{A0}install\u{A0}mdtohtml-cli if you used cargo. If you do not remember, run mdtohtml\u{A0}--install-info (it lists every mdtohtml on your PATH with the commands to update or remove it).
  Installing in two ways, such as with the install script and cargo, puts mdtohtml in two places, and the one earlier on your PATH is used. Updating only one leaves the old version running, so remove the one you do not use.

Language:
  Messages are shown in Japanese or English, based on MDTOHTML_LANG (ja / en), LC_ALL / LC_MESSAGES / LANG, or the OS language, in that order. The table of contents title (目次 / Contents) follows the same language.

Caveat:
  HTML written in the Markdown (including <script>) is passed through unchanged. Check Markdown from other people before converting it.";

/// オプションの定義（ヘルプの文言は command() で表示言語に合わせて付ける）。
/// name を省くとパッケージ名（mdtohtml-cli）が --version などに出るので、コマンド名を指定する
#[derive(Parser)]
#[command(name = "mdtohtml", version, disable_help_flag = true, disable_version_flag = true)]
struct Cli {
    // 書き方の説明（--help-mermaid など）だけを見るときは、ファイルを指定しなくてよい
    #[arg(required_unless_present_any = ["help_mermaid", "help_math", "help_css", "install_info", "version"], value_name = "FILE")]
    filename: Vec<PathBuf>,

    // ── 出力の内容 ──
    #[arg(long)]
    toc: bool,

    #[arg(short, long)]
    embed_images: bool,

    #[arg(long)]
    offline: bool,

    // ── リンク ──
    #[arg(long)]
    check: bool,

    #[arg(short = 'l', long)]
    md_links: bool,

    #[arg(short, long)]
    recursive: bool,

    // ── 見た目 ──
    #[arg(long, default_value = "800px", hide_default_value = true, value_parser = parse_width)]
    width: String,

    #[arg(long, default_value_t = 1.2, hide_default_value = true, value_parser = parse_table_scale, value_name = "RATIO")]
    table_scale: f64,

    #[arg(long, value_name = "FILE")]
    css: Vec<PathBuf>,

    #[arg(long, value_enum, default_value_t = theme::Theme::Auto, value_name = "MODE",
          hide_default_value = true, hide_possible_values = true)]
    theme: theme::Theme,

    // ── その他 ──
    #[arg(short = 'h', action = clap::ArgAction::HelpShort)]
    help_short: Option<bool>,

    #[arg(long = "help", action = clap::ArgAction::HelpLong)]
    help_long: Option<bool>,

    #[arg(long)]
    help_mermaid: bool,

    #[arg(long)]
    help_math: bool,

    #[arg(long)]
    help_css: bool,

    #[arg(long)]
    install_info: bool,

    // 版の行は clap と同じ形（mdtohtml x.y.z）で出し、PATH 上の重なりがあれば標準エラー出力に一言足す
    #[arg(short = 'V', long)]
    version: bool,
}

/// オプションごとの (id, 見出し, -h 用の説明, --help 用の追加説明)
fn arg_helps() -> Vec<(&'static str, &'static str, &'static str, Option<&'static str>)> {
    let output = tr!("出力の内容", "Output content");
    let links = tr!("リンク", "Links");
    let look = tr!("見た目", "Appearance");
    let other = tr!("その他", "Other");
    vec![
        ("filename", tr!("引数", "Arguments"),
            tr!("変換する Markdown ファイル（複数指定可）", "Markdown files to convert (one or more)"),
            None),
        ("toc", output,
            tr!("## と ### の見出しから目次を作る", "Add a table of contents built from ## and ### headings"),
            Some(tr!(
                "最初の # 見出しの直後に入れる。画面の左に余白があれば左側に固定し、今読んでいる節を強調する。狭い画面と印刷では本文の上に表示する。",
                "Placed right after the first # heading. When there is room on the left, it stays fixed there and highlights the section you are reading. On narrow screens and when printing, it is shown above the body text."))),
        ("embed_images", output,
            tr!("ローカル画像を HTML に埋め込む", "Embed local images into the HTML"),
            Some(tr!(
                "base64 で埋め込み、HTML 1 ファイルで共有できるようにする。図.png?v=2 のようなクエリ付きの画像も埋め込む。外部 URL の画像は埋め込まない。",
                "Images are embedded as base64, so the HTML file can be shared on its own. Local images can include a query such as figure.png?v=2. Remote images are left unchanged."))),
        ("offline", output,
            tr!("数式・図の表示に使う KaTeX・Mermaid を埋め込み、外部に通信しない HTML にする",
                "Embed KaTeX and Mermaid (used for math and diagrams) so the HTML makes no external requests"),
            Some(tr!(
                "既定では CDN から読み込む。埋め込むのは数式・図を含む文書だけで、その HTML は大きくなる（数式は約 650KB、図は約 5.8MB 増える）。-e と一緒に使うと、完全に 1 ファイルで完結する。",
                "By default they are loaded from a CDN. Only documents with math or diagrams are affected, and those files get larger (about 650 KB for math and 5.8 MB for diagrams). Together with -e, the file is fully self-contained."))),
        ("check", links,
            tr!("HTML を作らずに文書を検査する", "Check documents without writing HTML"),
            Some(tr!(
                "Markdown のリンク先と見出し、ローカル画像、見出しの ID と出力先の重複、Markdown より古い HTML（直したあと作り直していない）を調べる。-l や -e は不要。-r でリンク先の文書内も検査する。外部 URL は調べない。問題のある場所は spec.md:12 のように行番号付きで示す。問題があれば終了コードは 1。",
                "Check Markdown links and anchors, local images, duplicate heading IDs, output conflicts, and HTML older than its Markdown (not regenerated after an edit). No need for -l or -e. Add -r to check inside linked documents too. External URLs are skipped. Each problem shows its location, such as spec.md:12. Exit code 1 indicates a problem."))),
        ("md_links", links,
            tr!("Markdown へのリンクを .html へのリンクに書き換える", "Rewrite links to Markdown files so they point to the .html files"),
            Some(tr!(
                "対象は .md / .markdown / .mdown へのリンク。外部 URL・ページ内リンク（#...）は書き換えない。リンク先が無いときは警告し、.md のまま残す。リンク先の見出し（#...）が無いときも警告する（変換は続ける）。",
                "Applies to links to .md / .markdown / .mdown files. External URLs and in-page links (#...) are left unchanged. If the linked file does not exist, a warning is shown and the link keeps its .md extension. A warning is also shown when the linked heading (#...) does not exist (the conversion continues)."))),
        ("recursive", links,
            tr!("リンク先の Markdown もたどって一括変換する（-l を含む）", "Also convert the Markdown files that are linked to (implies -l)"),
            Some(tr!(
                "互いにリンクした文書を、ブラウザでリンクをたどって読める HTML 一式にする。たどるのは、最初に指定したファイルのフォルダ以下だけ。同じパスは 1 回だけ変換する。ファイルへのシンボリックリンクはその名前で HTML を作る。一度に変換するのは最大 30 ファイルまで。たどって変換したページの先頭には、最初に指定した文書へ戻るリンクを置く。",
                "Turns a set of linked documents into HTML pages you can click through in a browser. Only files under the folder of the file you specified are followed. Each path is converted once, up to 30 files per run. For a symbolic link to a file, the HTML uses the name of the link. Each page reached by following links starts with a link back to the file you specified."))),
        ("width", look,
            tr!("本文の最大幅（既定: 800px。例: 1000, 90%, 60em）", "Maximum width of the body text (default: 800px; e.g. 1000, 90%, 60em)"),
            Some(tr!(
                "数値だけなら px として扱う。使える単位: px, %, em, rem, vw, ch。広い表がある文書では、--table-scale の倍率まで広がる。",
                "A plain number is treated as px. Units: px, %, em, rem, vw, ch. In a document with a wide table, the body text widens up to --table-scale times this width."))),
        ("table_scale", look,
            tr!("広い表に合わせて、本文を何倍まで広げるか（既定: 1.2。1.0〜3.0）", "How far the body text may widen to fit a wide table (default: 1.2; 1.0-3.0)"),
            Some(tr!(
                "表は本文と同じ幅にそろえる。列が多くて収まらない表がある文書だけ、本文をその表に合わせて広げる。上限を超える分は、表の中で横スクロールする。",
                "Tables are as wide as the body text. Only in a document with a table too wide to fit does the body text widen to fit it. Anything beyond the limit scrolls horizontally inside the table."))),
        ("css", look,
            tr!("追加の CSS ファイルを読み込む（複数指定可）", "Load an extra CSS file (can be repeated)"),
            Some(tr!(
                "既定の CSS の後に読み込むので、:root { --color-heading: #00395c; } のように色の変数だけを書いて上書きできる。--color-… はライトの色で、ダークモードの色は --dark-color-heading のように dark- を付けた変数で変える。後に指定したファイルが優先される。変えられる色の変数とクラスの一覧は --help-css で表示する。",
                "It is loaded after the built-in CSS, so you can override just the color variables, for example :root { --color-heading: #00395c; }. --color-... are the light colors; change the dark mode colors with the same names prefixed with dark-, such as --dark-color-heading. Later files take precedence. Run --help-css for the list of color variables and classes."))),
        ("theme", look,
            tr!("開いたときの表示の色（auto / light / dark。既定: auto）", "Colors when the page is opened (auto / light / dark; default: auto)"),
            Some(tr!(
                "auto は見る人の OS の設定に合わせる。light / dark にすると、OS の設定に関係なくその色で開く。どれでも、開いた後もページのボタンで色を変えられ、印刷は常にライト。",
                "auto follows the viewer's OS setting. With light or dark, the page opens in those colors regardless of the OS setting. In every case, the buttons on the page switch the colors after opening, and printing is always light."))),
        ("help_short", other, tr!("ヘルプの要約を表示する", "Show a short summary of the help"), None),
        ("help_long", other,
            tr!("使用例・対応する記法・出力先・注意点を含む詳しいヘルプを表示する", "Show the full help, including examples, supported syntax, output location, and caveats"),
            None),
        ("help_mermaid", other,
            tr!("Mermaid の図の書き方（図の種類・例・注意点）を表示する", "Show how to write Mermaid diagrams (types, examples, caveats)"),
            None),
        ("help_math", other,
            tr!("数式の書き方（例・注意点）を表示する", "Show how to write math (examples, caveats)"),
            None),
        ("help_css", other,
            tr!("--css で変えられる色の変数とクラスの一覧を、例と一緒に表示する", "Show the color variables and classes you can change with --css, with an example"),
            None),
        ("install_info", other,
            tr!("入っている場所・版・入れ方と、更新・削除のコマンドを表示する", "Show where mdtohtml is installed, its version, how it was installed, and how to update or remove it"),
            Some(tr!(
                "PATH 上の mdtohtml を、使われる順にすべて表示する。2 か所以上にあるとき、同じ名前の別のツールがあるときは終了コード 1。",
                "Lists every mdtohtml on your PATH in the order they are used. Exit code 1 if there is more than one, or if one is a different tool with the same name."))),
        ("version", other, tr!("バージョンを表示する", "Show version"), None),
    ]
}

/// ヘルプの 1 行の幅の上限（80 桁の端末に収める）
const HELP_WIDTH: usize = 78;
/// --help でオプションの説明を字下げする桁数（clap の既定）
const LONG_HELP_INDENT: usize = 10;

/// コマンドの定義に、表示言語に合わせたヘルプを付ける
fn command() -> clap::Command {
    // 見出し・オプション名に色を付ける（cargo のヘルプと同じ配色）。clap の既定は太字と下線だけで、
    // 端末によっては日本語の太字が太く見えず、灰色のように見えて区別しにくい
    use clap::builder::styling::{AnsiColor, Styles};
    let cmd = Cli::command().styles(
        Styles::styled()
            .header(AnsiColor::Green.on_default().bold())
            .usage(AnsiColor::Green.on_default().bold())
            .literal(AnsiColor::Cyan.on_default().bold())
            .placeholder(AnsiColor::Cyan.on_default()),
    );
    // こちらで書く見出し（使い方: / 使用例: など）も、clap が描く見出しと同じ書式にする。
    // 端末以外（パイプ・ファイル）に出すときは、clap が書式の指定を取り除く
    let header = *cmd.get_styles().get_header();
    let after_long_help = styled_sections(
        &wrap::wrap(tr!(AFTER_LONG_HELP_JA, AFTER_LONG_HELP_EN), HELP_WIDTH),
        cmd.get_styles(),
    );
    let mut cmd = cmd
        .about(tr!(ABOUT_JA, ABOUT_EN))
        .long_about(wrap::wrap(tr!(LONG_ABOUT_JA, LONG_ABOUT_EN), HELP_WIDTH))
        .after_help(wrap::wrap(tr!(AFTER_HELP_JA, AFTER_HELP_EN), HELP_WIDTH))
        .after_long_help(after_long_help)
        // clap 既定の英語の見出し（Usage: など）を表示言語に合わせる
        .help_template(format!(
            "{{about-with-newline}}\n{header}{}{header:#} {{usage}}\n\n{{all-args}}{{after-help}}",
            tr!("使い方:", "Usage:")
        ))
        .override_usage(tr!("mdtohtml [オプション] <FILE>...", "mdtohtml [OPTIONS] <FILE>..."));
    let helps = arg_helps();
    // -h では、見出しのグループごとに、最も長いオプションの表記の後から説明が始まる
    let spec_widths: HashMap<&str, usize> =
        cmd.get_arguments().map(|a| (a.get_id().as_str(), spec_width(a))).collect();
    let short_column = |heading: &str| {
        let widest = helps
            .iter()
            .filter(|(_, h, _, _)| *h == heading)
            .filter_map(|(id, _, _, _)| spec_widths.get(id))
            .max()
            .copied()
            .unwrap_or(0);
        2 + widest + 2 // 先頭の 2 桁と、説明との間の 2 桁
    };
    let columns: Vec<usize> = helps.iter().map(|(_, h, _, _)| short_column(h)).collect();
    for ((id, heading, help, long), column) in helps.into_iter().zip(columns) {
        let short = wrap::wrap(help, HELP_WIDTH - column);
        let long = match long {
            Some(extra) => format!("{help}\n\n{extra}"),
            None => help.to_string(),
        };
        let long = wrap::wrap(&long, HELP_WIDTH - LONG_HELP_INDENT);
        cmd = cmd.mut_arg(id, |a| a.help_heading(heading).help(short).long_help(long));
    }
    cmd
}

/// 書き方の説明（--help-mermaid など）を表示する。端末に出すときだけ、見出しに --help と同じ色を付ける
fn print_topics(topics: impl Iterator<Item = topic_help::Topic>) {
    use std::io::IsTerminal;
    let color = std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    let styles = command().get_styles().clone();
    let texts: Vec<String> = topics
        .map(|t| {
            let text = wrap::wrap(topic_help::text(t), HELP_WIDTH);
            if color { styled_sections(&text, &styles) } else { text }
        })
        .collect();
    println!("{}", texts.join("\n\n"));
}

/// --help の後半の文章に書式を付ける。行頭から始まり「:」で終わる行は見出し、
/// 使用例の「mdtohtml …」の行はコマンドとして、clap の見出し・オプション名と同じ書式にする
/// （折り返した後に付ける。書式の指定は幅を持たないが、折り返しの幅の計算には入れない）
fn styled_sections(text: &str, styles: &clap::builder::Styles) -> String {
    let header = styles.get_header();
    let literal = styles.get_literal();
    text.lines()
        .map(|line| {
            if !line.starts_with(' ') && line.ends_with(':') {
                format!("{header}{line}{header:#}")
            } else if let Some(args) = line.strip_prefix("  mdtohtml ") {
                format!("  {literal}mdtohtml {args}{literal:#}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// -h で表示するオプションの表記の幅（"-e, --embed-images"、"    --width <WIDTH>"、"<FILE>..." など）
fn spec_width(arg: &clap::Arg) -> usize {
    // 値を取るオプションだけ " <NAME>" が付く（clap は --toc のような真偽値にも値の名前を持たせている）
    let values: usize = if arg.get_action().takes_values() {
        arg.get_value_names().map_or(0, |names| names.iter().map(|n| n.len() + 3).sum())
    } else {
        0
    };
    if arg.is_positional() {
        let multiple = arg.get_num_args().is_some_and(|n| n.max_values() > 1);
        return values - 1 + if multiple { 3 } else { 0 }; // "<FILE>..."
    }
    match (arg.get_short(), arg.get_long()) {
        (_, Some(long)) => 4 + 2 + long.len() + values, // "-e, " か 4 桁の空白 + "--long"
        (Some(_), None) => 2 + values,                  // "-h"
        (None, None) => values,
    }
}

/// 変換時のオプション
struct ConvertOptions {
    check: bool,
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
    /// --theme: 開いたときの表示の色（自動・ライト・ダーク）
    theme: theme::Theme,
}

/// --table-scale の値を検証する
fn parse_table_scale(s: &str) -> Result<f64, String> {
    match s.trim().parse::<f64>() {
        Ok(v) if (1.0..=3.0).contains(&v) => Ok(v),
        _ => Err(tr!(
            format!("1.0〜3.0 の数値を指定してください: {s}"),
            format!("must be a number from 1.0 to 3.0: {s}")
        )),
    }
}

/// --width の値を検証し、CSS で使える長さに正規化する
fn parse_width(s: &str) -> Result<String, String> {
    let s = s.trim();
    let num_end = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(s.len());
    let (number, unit) = s.split_at(num_end);
    // CSS では .5 は数値だが、5. は数値と記号に分かれる。
    if !number.ends_with('.') && number.parse::<f64>().is_ok_and(f64::is_finite)
        && matches!(unit, "" | "px" | "%" | "em" | "rem" | "vw" | "ch")
    {
        Ok(if unit.is_empty() { format!("{s}px") } else { s.to_string() })
    } else {
        Err(tr!(
            format!("不正な幅指定です: {s}（例: 1000, 1000px, 90%, 60em）"),
            format!("invalid width: {s} (e.g. 1000, 1000px, 90%, 60em)")
        ))
    }
}

fn main() -> MyResult<()> {
    let cli = Cli::from_arg_matches(&command().get_matches()).unwrap_or_else(|e| e.exit());
    if cli.version {
        println!("mdtohtml {}", env!("CARGO_PKG_VERSION"));
        install_info::warn_if_duplicated();
        return Ok(());
    }
    if cli.install_info {
        std::process::exit(if install_info::report() { 0 } else { 1 });
    }
    let topics = [
        (cli.help_mermaid, topic_help::Topic::Mermaid),
        (cli.help_math, topic_help::Topic::Math),
        (cli.help_css, topic_help::Topic::Css),
    ];
    if topics.iter().any(|(on, _)| *on) {
        print_topics(topics.iter().filter(|(on, _)| *on).map(|(_, t)| *t));
        return Ok(());
    }
    let opts = ConvertOptions {
        check: cli.check,
        embed_images: cli.embed_images,
        width: cli.width,
        table_scale: cli.table_scale,
        // リンク先を一括変換するならリンクの書き換えも必須
        md_links: cli.md_links || cli.recursive,
        scope: cli.recursive.then(|| scope_roots(&cli.filename)),
        extra_css: cli.css,
        theme: cli.theme,
        toc: cli.toc,
        offline: cli.offline,
    };

    for css in &opts.extra_css {
        if !css.is_file() {
            eprintln!("{}", tr!(
                format!("CSS ファイルが見つかりません: {}", css.display()),
                format!("CSS file not found: {}", css.display())
            ));
            std::process::exit(1);
        }
    }

    let mut conv = Converter::new(&opts, cli.recursive);
    let (count, failed, issues) = conv.process(&cli.filename);
    if cli.check {
        let problems = issues + failed;
        println!("{}", tr!(
            format!("{count} ファイルを検査しました。問題は {problems} 件です"),
            format!("Files checked: {count}. Problems: {problems}")
        ));
        if problems > 0 {
            std::process::exit(1);
        }
    } else if cli.recursive {
        println!("{}", tr!(format!("{count} ファイル変換しました"), format!("Converted {count} {}", if count == 1 { "file" } else { "files" })));
    }
    if failed > 0 {
        eprintln!("{}", tr!(
            format!("{failed} ファイルを変換できませんでした"),
            format!("Failed to convert {failed} {}", if failed == 1 { "file" } else { "files" })
        ));
        std::process::exit(1);
    }
    Ok(())
}

#[derive(Default)]
struct Report {
    links: Vec<PathBuf>,
    issues: usize,
    /// ページの題名（-r でたどったページの、入り口へ戻るリンクの文字に使う）
    title: Option<String>,
}

/// -r でたどって作ったページの先頭に置く、入り口の文書へ戻るリンク
struct Nav {
    /// ページから入り口の HTML への相対パス（URL の形）
    href: String,
    /// 入り口の文書の題名
    label: String,
}

/// 1 ファイルを変換または検査し、再帰処理でたどるリンクと問題の件数を返す。
/// 変換できなかったときは理由を標準エラー出力に表示して None を返す
fn process_one(target: &Path, opts: &ConvertOptions, nav: Option<&Nav>) -> Option<Report> {
    if !target.is_file() {
        eprintln!("{}", tr!(
            format!("スキップ: {} はファイルではありません", target.display()),
            format!("Skipped: {} is not a file", target.display())
        ));
        return None;
    }
    match target.extension().and_then(|e| e.to_str()) {
        Some("md" | "markdown" | "mdown") => match process_md(target, opts, nav) {
            Ok(report) => Some(report),
            Err(e) if opts.check => {
                eprintln!("{}", tr!(
                    format!("検査エラー [{}]: {}", target.display(), e),
                    format!("Check failed [{}]: {}", target.display(), e)
                ));
                None
            }
            Err(e) => {
                eprintln!("{}", tr!(
                    format!("変換エラー [{}]: {}", target.display(), e),
                    format!("Conversion error [{}]: {}", target.display(), e)
                ));
                None
            }
        },
        _ => {
            eprintln!("{}", tr!(
                format!(
                    "{} は無効です。md / markdown / mdown の拡張子を持つファイルを指定してください",
                    target.display()
                ),
                format!(
                    "{} is not supported. Specify a file with the .md, .markdown, or .mdown extension",
                    target.display()
                )
            ));
            None
        }
    }
}

// ── 変換キュー（--recursive） ───────────────────────────────────────────────────────────────────────────────

/// --recursive で辿るファイル数の上限（暴走防止の最終安全弁）
const MAX_RECURSIVE_FILES: usize = 30;

/// 変換対象の管理。暴走防止のため次の3つを守る:
/// 1. 同じ入力パスは1度しか変換しない。別名のシンボリックリンクは出力名も異なる
/// 2. 辿るのは最初に指定したファイルのフォルダ以下だけ
/// 3. 辿って追加するファイルは全体で MAX_RECURSIVE_FILES 個まで
struct Converter<'a> {
    opts: &'a ConvertOptions,
    recursive: bool,
    /// 辿ってよい範囲（最初に指定したファイルのフォルダ）
    roots: Vec<PathBuf>,
    /// 変換対象として登録済みの入力パス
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
    /// (処理したファイル数, 処理できなかったファイル数, 検査で見つかった問題数) を返す
    fn process(&mut self, starts: &[PathBuf]) -> (usize, usize, usize) {
        // キューの各パスと、どの起点（コマンドで指定したファイル）からたどったか。
        // 起点自身は None。起点は先に変換されるので、たどったページを変換するときには
        // 起点の題名が分かっている
        let mut queue: VecDeque<(PathBuf, Option<usize>)> = VecDeque::new();
        // 起点ごとの (正規化したパス, 題名)。変換できなかった起点は題名が None で、戻るリンクを付けない
        let mut origins: Vec<(PathBuf, Option<String>)> = Vec::new();
        for s in starts {
            let key = input_path(s).unwrap_or_else(|_| s.clone());
            if self.known.insert(key.clone()) {
                queue.push_back((s.clone(), None));
                origins.push((key, None));
            }
        }
        let mut next_origin = 0;

        // 今回生成した HTML だけを保護する。前回の出力は通常どおり更新する。
        let mut written = HashMap::<PathBuf, PathBuf>::new();
        let mut count = 0;
        let mut failed = 0;
        let mut issues = 0;
        while let Some((path, from)) = queue.pop_front() {
            // 起点なら、自分の番号（origins の何番目か）
            let origin = from.unwrap_or_else(|| {
                next_origin += 1;
                next_origin - 1
            });
            let output = path.with_extension("html");
            // 検査時は HTML がまだ存在しなくても出力先を比較する。
            let key = canonical(&output).unwrap_or_else(|_| {
                input_path(&path).unwrap_or_else(|_| path.clone()).with_extension("html")
            });
            if let Some(first) = written.get(&key) {
                eprintln!("{}", tr!(
                    format!("出力先が重複しています: {}（{} と {}）", output.display(), first.display(), path.display()),
                    format!("Output conflict: {} ({} and {})", output.display(), first.display(), path.display())
                ));
                if !self.opts.check {
                    failed += 1;
                    continue;
                }
                issues += 1;
            }
            let nav = from.and_then(|i| {
                let (start, title) = &origins[i];
                let title = title.as_ref()?;
                let page = input_path(&path).ok()?;
                Some(Nav { href: relative_href(page.parent()?, &start.with_extension("html")), label: title.clone() })
            });
            let Some(report) = process_one(&path, self.opts, nav.as_ref()) else {
                failed += 1;
                continue;
            };
            if from.is_none() {
                let (start, title) = &mut origins[origin];
                *title = Some(report.title.clone().unwrap_or_else(|| {
                    start.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned())
                }));
            }
            let key = if self.opts.check { key } else { canonical(&output).unwrap_or(key) };
            written.entry(key).or_insert(path);
            issues += report.issues;
            count += 1;
            if !self.recursive {
                continue;
            }
            for link in report.links {
                let Ok(c) = input_path(&link) else { continue };
                if self.known.contains(&c) {
                    continue; // 変換済み・登録済み（循環リンクもここで止まる）
                }
                if !input_in_scope(&c, &self.roots) {
                    continue; // 範囲外（通知はリンク書き換え時に済んでいる）。安全弁として再確認
                }
                if self.known.len() >= MAX_RECURSIVE_FILES {
                    if self.notified.insert(c.clone()) {
                        if self.opts.check {
                            issues += 1;
                            eprintln!("{}", tr!(
                                format!("上限 {MAX_RECURSIVE_FILES} ファイルに達したため検査できません: {}", c.display()),
                                format!("Check limit of {MAX_RECURSIVE_FILES} files reached, skipped: {}", c.display())
                            ));
                            continue;
                        }
                        eprintln!("{}", tr!(
                            format!(
                                "上限 {MAX_RECURSIVE_FILES} ファイルに達したため変換しません（このファイルへのリンクは切れます）: {}",
                                c.display()
                            ),
                            format!(
                                "Not converted because the limit of {MAX_RECURSIVE_FILES} files was reached (links to this file will be broken): {}",
                                c.display()
                            )
                        ));
                    }
                    continue;
                }
                self.known.insert(c.clone());
                queue.push_back((c, Some(origin)));
            }
        }
        (count, failed, issues)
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

/// メッセージに出すパスから "." と ".." を取り除く（docs/a/../b.md → docs/b.md）。
/// ファイルシステムは見ず、文字の上だけで整える（表示にだけ使う）
fn tidy_path(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir if matches!(out.components().next_back(), Some(Component::Normal(_))) => {
                out.pop();
            }
            // ルートより上には戻れない（/.. は / と同じ）
            Component::ParentDir if out.has_root() && out.parent().is_none() => {}
            c => out.push(c),
        }
    }
    out
}

/// フォルダ from_dir からファイル to への相対 URL（どちらも正規化した絶対パス）。
/// 各部分の空白・%・#・? などは %XX にする
fn relative_href(from_dir: &Path, to: &Path) -> String {
    let from: Vec<_> = from_dir.components().collect();
    let target: Vec<_> = to.components().collect();
    let common = from.iter().zip(&target).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".to_string(); from.len() - common];
    parts.extend(target[common..].iter().map(|c| {
        let mut out = String::new();
        for ch in c.as_os_str().to_string_lossy().chars() {
            if matches!(ch, ' ' | '%' | '#' | '?' | '"' | '<' | '>' | '\\') {
                let mut buf = [0; 4];
                for b in ch.encode_utf8(&mut buf).bytes() {
                    out.push_str(&format!("%{b:02X}"));
                }
            } else {
                out.push(ch);
            }
        }
        out
    }));
    parts.join("/")
}

/// 出力名はリンクの名前で決まるので、ファイル自体がシンボリックリンクなら親だけ正規化する。
fn input_path(path: &Path) -> std::io::Result<PathBuf> {
    if path.is_symlink() {
        let absolute = env::current_dir()?.join(path);
        if let (Some(parent), Some(name)) = (absolute.parent(), absolute.file_name()) {
            return Ok(canonical(parent)?.join(name));
        }
    }
    canonical(path)
}

/// 最初に指定したファイルのフォルダ（正規化済み）を、辿ってよい範囲として返す
fn scope_roots(initial: &[PathBuf]) -> Vec<PathBuf> {
    initial
        .iter()
        .filter_map(|p| input_path(p).ok())
        .filter_map(|p| p.parent().map(Path::to_path_buf))
        .collect()
}

/// リンクの名前で HTML を書く場所と、読み取る Markdown の実体を両方確かめる。
/// path は input_path で正規化したもの。
fn input_in_scope(path: &Path, roots: &[PathBuf]) -> bool {
    let inside = |p: &Path| roots.iter().any(|root| p.starts_with(root));
    inside(path) && (!path.is_symlink() || canonical(path).is_ok_and(|real| inside(&real)))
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
    /// 色を付けたコードを含むか（ハイライトの色の CSS を入れるか）
    has_code: bool,
    /// いちばん広い表の幅の見積もり（em。表が無ければ 0）。本文より広ければ本文を広げる
    table_width_em: f64,
    /// 存在するローカル Markdown リンク先
    links: Vec<PathBuf>,
    /// ページの題名（メタデータの title、無ければ最初の # 見出し）
    title: Option<String>,
    /// 文書の言語（<html lang> に使う）。決められなければ None で、lang を付けない
    lang: Option<&'static str>,
}

/// Markdown の解釈の設定（変換と、リンク先の見出しの確認で同じものを使う）
fn parser_options() -> pulldown_cmark::Options {
    let mut popts = pulldown_cmark::Options::empty();
    popts.insert(pulldown_cmark::Options::ENABLE_TABLES);
    // ENABLE_SMART_PUNCTUATION は使わない（GitHub と同じく --、"…"、... を書いたとおりに表示する）
    popts.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
    popts.insert(pulldown_cmark::Options::ENABLE_TASKLISTS);
    popts.insert(pulldown_cmark::Options::ENABLE_MATH);
    popts.insert(pulldown_cmark::Options::ENABLE_GFM);
    popts.insert(pulldown_cmark::Options::ENABLE_HEADING_ATTRIBUTES); // ## 見出し {#custom-id}
    popts.insert(pulldown_cmark::Options::ENABLE_FOOTNOTES); // 本文[^1] と [^1]: 補足（GitHub と同じ形式）
    popts
}

/// Markdown を解釈する（変換と、リンク先の見出しの確認で同じものを使う）。
/// 日本語・中国語の約物に接する ** も太字になるようにする（cjk_emphasis）
fn parse_markdown(md: &str) -> Vec<Event<'_>> {
    cjk_emphasis::parse(md, parser_options())
}

/// 警告に出す行番号。リンク・画像は URL ごとに、見出しは文書の順に覚えておく
#[derive(Default)]
struct SourceLines {
    links: HashMap<String, VecDeque<usize>>,
    images: HashMap<String, VecDeque<usize>>,
    headings: Vec<usize>,
}

impl SourceLines {
    /// その URL のリンクの行番号（同じ URL のリンクは、出てきた順に取り出す）。
    /// 変換では脚注が文書の最後に移るので、同じ URL のリンクが本文と脚注の両方にあると、
    /// 行番号が入れ替わることがある
    fn link(&mut self, url: &str) -> Option<usize> {
        self.links.get_mut(url)?.pop_front()
    }

    fn image(&mut self, url: &str) -> Option<usize> {
        self.images.get_mut(url)?.pop_front()
    }
}

/// Markdown の本文 body（ファイル全体 md の末尾の部分）を解釈し、行番号も集める。
/// 行番号は、先頭のメタデータを含むファイル全体で数える
fn parse_with_lines<'a>(md: &str, body: &'a str) -> (Vec<Event<'a>>, SourceLines) {
    let offset = md.len() - body.len();
    let newlines: Vec<usize> = md.match_indices('\n').map(|(i, _)| i).collect();
    let line = |pos: usize| newlines.partition_point(|&n| n < offset + pos) + 1;
    let mut lines = SourceLines::default();
    let events = cjk_emphasis::parse_with_offsets(body, parser_options())
        .into_iter()
        .map(|(ev, range)| {
            match &ev {
                Event::Start(Tag::Link { dest_url, .. }) => {
                    lines.links.entry(dest_url.to_string()).or_default().push_back(line(range.start));
                }
                Event::Start(Tag::Image { dest_url, .. }) => {
                    lines.images.entry(dest_url.to_string()).or_default().push_back(line(range.start));
                }
                Event::Start(Tag::Heading { .. }) => lines.headings.push(line(range.start)),
                _ => {}
            }
            ev
        })
        .collect();
    (events, lines)
}

/// メッセージに出す場所（"docs/spec.md:12"。行が分からなければパスだけ）
fn location(src: &Path, line: Option<usize>) -> String {
    match line {
        Some(line) => format!("{}:{line}", src.display()),
        None => src.display().to_string(),
    }
}

/// Markdown を HTML に変換する。src は変換する Markdown のパス（警告の表示に使う）
fn render_markdown(md: &str, src: &Path, base_dir: &Path, opts: &ConvertOptions) -> Rendered {
    let (meta, body) = frontmatter::split(md);
    let (raw_events, mut lines) = parse_with_lines(md, body);
    let has_math = raw_events
        .iter()
        .any(|e| matches!(e, Event::InlineMath(_) | Event::DisplayMath(_)));
    let has_mermaid = raw_events.iter().any(|e| {
        matches!(e, Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) if mermaid::is_mermaid(lang))
    });

    let table_width_em = widest_table_em(&raw_events);
    let mut events = transform_events(raw_events);
    let lang = lang::detect(&events);
    let title = meta.and_then(frontmatter::title).or_else(|| first_h1_text(&events));
    if let Some(meta) = meta {
        events.insert(0, Event::Html(frontmatter::html(meta).into()));
    }
    linebreak::join_cjk_line_breaks(&mut events);
    footnote::move_footnotes_to_end(&mut events, tr!("脚注", "Footnotes"), |n| {
        tr!(format!("本文の {n} に戻る"), format!("Back to reference {n}"))
    });
    let has_toc = opts.toc && toc::insert_toc(&mut events, tr!("目次", "Contents"));
    if opts.embed_images {
        embed_images(&mut events, base_dir, src, &mut lines);
    }
    let links = if opts.md_links {
        let own_ids = anchor_ids(&events);
        rewrite_md_links(&mut events, src, base_dir, opts, &own_ids, &mut lines).links
    } else {
        Vec::new()
    };

    let mut html_out = String::new();
    push_html(&mut html_out, events.into_iter());
    // 色を付けたコードがあるときだけ、ハイライトの CSS を入れる
    let has_code = html_out.contains("<span class=\"hl-");
    Rendered { html: html_out, has_math, has_toc, has_mermaid, has_code, table_width_em, links, title, lang }
}

/// 最初の # 見出しの文字（ページの題名に使う）
fn first_h1_text(events: &[Event]) -> Option<String> {
    let start = events.iter().position(|e| {
        matches!(e, Event::Start(Tag::Heading { level: pulldown_cmark::HeadingLevel::H1, .. }))
    })?;
    let mut text = String::new();
    for e in &events[start + 1..] {
        match e {
            Event::End(TagEnd::Heading(_)) => break,
            Event::Text(t) | Event::Code(t) | Event::InlineMath(t) => text.push_str(t),
            Event::SoftBreak | Event::HardBreak => text.push(' '),
            _ => {}
        }
    }
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// 文書の中でリンク先にできる id（見出しの id と、HTML で書いた id / name）
fn anchor_ids(events: &[Event]) -> HashSet<String> {
    let mut ids = HashSet::new();
    for e in events {
        match e {
            Event::Start(Tag::Heading { id: Some(id), .. }) => {
                ids.insert(id.to_string());
            }
            Event::Html(html) | Event::InlineHtml(html) => ids.extend(html_ids(html)),
            _ => {}
        }
    }
    ids
}

/// HTML の中の id="…" / name="…" の値。属性の前は空白・改行・タブのどれでもよい
/// （data-id="…" のような別の属性は拾わない）
fn html_ids(html: &str) -> Vec<String> {
    let mut found = Vec::new();
    for attr in ["id=", "name="] {
        let mut from = 0;
        while let Some(i) = html[from..].find(attr) {
            let start = from + i;
            from = start + attr.len();
            if !html[..start].ends_with(|c: char| c.is_ascii_whitespace()) {
                continue;
            }
            let rest = &html[from..];
            let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
            if let Some(end) = rest[1..].find(q) {
                found.push(rest[1..1 + end].to_string());
            }
        }
    }
    found
}

/// Markdown ファイルの中でリンク先にできる id（変換と同じ規則で見出しの id を求める）
fn markdown_anchor_ids(md: &str) -> HashSet<String> {
    let (_, md) = frontmatter::split(md);
    let events = parse_markdown(md);
    let mut ids = HashSet::new();
    for h in heading_ids(&events) {
        ids.extend(h.alias);
        ids.insert(h.id);
    }
    for e in &events {
        if let Event::Html(html) | Event::InlineHtml(html) = e {
            ids.extend(html_ids(html));
        }
    }
    ids
}

/// 見出しの id と、番号・ID で始まる見出しに足す短い id
struct HeadingId {
    id: String,
    /// `## 4. 評価` の `4`、`### D-01 …` の `D-01`。文書の中で 1 つに決まるときだけ
    alias: Option<String>,
}

/// 見出しの id を文書の順に決める。手動で指定した id はそのまま、
/// それ以外は GitHub と同じ規則で作り、重なれば "-1", "-2" … を付ける
fn heading_ids(events: &[Event]) -> Vec<HeadingId> {
    // 手動指定の id を先に登録し、自動生成の id と衝突しないようにする
    let mut used: HashSet<String> = events
        .iter()
        .filter_map(|e| match e {
            Event::Start(Tag::Heading { id: Some(id), .. }) => Some(id.to_string()),
            _ => None,
        })
        .collect();
    let mut ids = Vec::new();
    let mut aliases = Vec::new();
    let mut iter = events.iter();
    while let Some(e) = iter.next() {
        let Event::Start(Tag::Heading { id, .. }) = e else { continue };
        let mut text = String::new();
        for inner in iter.by_ref() {
            match inner {
                Event::End(TagEnd::Heading(_)) => break,
                Event::Text(t) | Event::Code(t) => text.push_str(t),
                _ => {}
            }
        }
        ids.push(match id {
            Some(id) => id.to_string(),
            None => unique_id(&slugify(&text), &mut used),
        });
        aliases.push(heading_alias(&text));
    }
    // 短い id は、ほかの見出しと重ならず、どの見出しの id とも違うときだけ付ける
    let mut count: HashMap<&str, usize> = HashMap::new();
    for alias in aliases.iter().flatten() {
        *count.entry(alias).or_default() += 1;
    }
    let all_ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let keep: Vec<bool> = aliases
        .iter()
        .map(|a| a.as_deref().is_some_and(|a| count[a] == 1 && !all_ids.contains(a)))
        .collect();
    ids.into_iter()
        .zip(aliases)
        .zip(keep)
        .map(|((id, alias), keep)| HeadingId { id, alias: alias.filter(|_| keep) })
        .collect()
}

/// 見出しの先頭の番号・ID（`4.`、`5-1.`、`D-01`、`v0.7.0`）を、短い id にして返す。
/// 英数字と . _ - の続きで、数字を含み、最後の . は除く。直後が空白・日本語などのときだけ
/// （`10:00` のように ASCII の記号が続くものは番号とみなさない）
fn heading_alias(text: &str) -> Option<String> {
    let text = text.trim_start();
    let end = text
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
        .unwrap_or(text.len());
    if text[end..].chars().next().is_some_and(|c| c.is_ascii() && !c.is_ascii_whitespace()) {
        return None;
    }
    let token = text[..end].strip_suffix('.').unwrap_or(&text[..end]);
    let ok = token.len() <= 20
        && token.starts_with(|c: char| c.is_ascii_alphanumeric())
        && token.ends_with(|c: char| c.is_ascii_alphanumeric())
        && token.contains(|c: char| c.is_ascii_digit());
    ok.then(|| token.to_string())
}

/// コードブロックをハイライト済み HTML に置き換え、テーブルをラッパーで囲み、見出しに id を付ける
fn transform_events(events: Vec<Event>) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::with_capacity(events.len());
    // 見出しの id は、リンク先の確認（markdown_anchor_ids）と同じ関数で決める
    let mut heading_ids = heading_ids(&events).into_iter();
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
            // 見出し: id が無ければ GitHub と同じ規則で自動生成した id を付ける。
            // 番号・ID で始まる見出しには、短い id（#4、#D-01）で飛べる印も入れる
            Event::Start(Tag::Heading { level, id, classes, attrs }) => {
                let HeadingId { id: auto, alias } =
                    heading_ids.next().expect("見出しの数と id の数は同じ");
                let id = id.or(Some(CowStr::from(auto)));
                out.push(Event::Start(Tag::Heading { level, id, classes, attrs }));
                if let Some(alias) = alias {
                    // alias は英数字と . _ - だけなので、エスケープは要らない
                    out.push(Event::InlineHtml(
                        format!("<span id=\"{alias}\" class=\"heading-alias\"></span>").into(),
                    ));
                }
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

/// 本文の全セルがこの幅（半角換算）以下の列は折り返さない
const NOWRAP_MAX_WIDTH: usize = 20;

/// コード（`…`）だけのセル（「, 」「 / 」くらいの区切りは可）の列は、この幅まで折り返さない。
/// `--table-scale <RATIO>` のようなオプション名やパスが、途中で切れないように
const CODE_NOWRAP_MAX_WIDTH: usize = 32;
/// 「コードだけのセル」とみなす、コード以外の文字の幅の上限
const CODE_CELL_MAX_TEXT: usize = 4;

/// 見出しがこの幅（半角換算）以下なら、本文より長くても折り返さない
const HEADER_NOWRAP_MAX_WIDTH: usize = 10;

/// 長い文の列に付ける最小幅（em）の下限と上限、表全体での合計の上限
const LONG_COL_MIN_EM: usize = 6;
const LONG_COL_MAX_EM: usize = 12;
const LONG_COLS_TOTAL_EM: usize = 36;

/// 表の幅の見積もりに使う、半角 1 文字の幅（em）と、セルの左右の余白（em。CSS の padding 12px × 2）
const EM_PER_HALF_WIDTH: f64 = 0.55;
const CELL_PADDING_EM: f64 = 1.5;

/// 表示幅の概算（ASCII は 1、それ以外は 2）
fn display_width(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

/// 長い文の列の最小幅（em）を決める。2行ほどに収まる幅を目安にし、
/// 多くの列が長い表でも横にはみ出しすぎないよう、合計を抑える
fn long_column_min_ems(body_widths: &[usize]) -> Vec<Option<usize>> {
    // 半角2文字 ≒ 1em なので、2行に収めるには 幅/4 em
    let mut ems: Vec<Option<usize>> = body_widths
        .iter()
        .map(|&w| {
            (w > NOWRAP_MAX_WIDTH).then(|| w.div_ceil(4).clamp(LONG_COL_MIN_EM, LONG_COL_MAX_EM))
        })
        .collect();
    let total: usize = ems.iter().flatten().sum();
    if total > LONG_COLS_TOTAL_EM {
        for em in ems.iter_mut().flatten() {
            *em = (*em * LONG_COLS_TOTAL_EM / total).max(1);
        }
    }
    ems
}

/// 表の列ごとの折り返しと最小幅、表の幅の見積もり
struct TableLayout {
    /// 本文のセルを折り返さない列
    td_nowrap: Vec<bool>,
    /// 見出しのセルを折り返さない列
    th_nowrap: Vec<bool>,
    /// 長い文の列の最小幅（em）
    min_ems: Vec<Option<usize>>,
    /// 長い文の列を最小幅まで折り返したときの表の幅（em）。本文より広ければ、本文をこの幅まで広げる
    width_em: f64,
}

/// 表の中身（Table の開始・終了の間のイベント）から、列の折り返しと表の幅を決める
fn table_layout(body: &[Event], ncols: usize) -> TableLayout {
    // 列ごとの見出しの表示幅、本文の最大表示幅、本文のセルのうちコード以外の文字の最大幅
    let mut head_widths = vec![0usize; ncols];
    let mut body_widths = vec![0usize; ncols];
    let mut text_widths = vec![0usize; ncols];
    let (mut col, mut cur, mut cur_text, mut in_head) = (0usize, 0usize, 0usize, false);
    for ev in body {
        match ev {
            Event::Start(Tag::TableHead) => (col, in_head) = (0, true),
            Event::End(TagEnd::TableHead) => in_head = false,
            Event::Start(Tag::TableRow) => col = 0,
            Event::Start(Tag::TableCell) => (cur, cur_text) = (0, 0),
            Event::Text(t) => {
                cur += display_width(t);
                cur_text += display_width(t);
            }
            Event::Code(t) => cur += display_width(t),
            Event::End(TagEnd::TableCell) => {
                if col < ncols {
                    if in_head {
                        head_widths[col] = head_widths[col].max(cur);
                    } else {
                        body_widths[col] = body_widths[col].max(cur);
                        text_widths[col] = text_widths[col].max(cur_text);
                    }
                }
                col += 1;
            }
            _ => {}
        }
    }
    let td_nowrap: Vec<bool> = body_widths
        .iter()
        .zip(&text_widths)
        .map(|(&w, &t)| w <= NOWRAP_MAX_WIDTH || (w <= CODE_NOWRAP_MAX_WIDTH && t <= CODE_CELL_MAX_TEXT))
        .collect();
    let th_nowrap: Vec<bool> = head_widths
        .iter()
        .zip(&body_widths)
        .zip(&td_nowrap)
        .map(|((&h, &b), &nowrap)| nowrap && h <= b.max(HEADER_NOWRAP_MAX_WIDTH))
        .collect();
    // 折り返さない列には最小幅を付けない（幅 0 として渡す）
    let long_widths: Vec<usize> =
        body_widths.iter().zip(&td_nowrap).map(|(&w, &nowrap)| if nowrap { 0 } else { w }).collect();
    let min_ems = long_column_min_ems(&long_widths);
    let width_em = (0..ncols)
        .map(|c| {
            let content = match min_ems[c] {
                Some(em) => em as f64,
                None if th_nowrap[c] => body_widths[c].max(head_widths[c]) as f64 * EM_PER_HALF_WIDTH,
                None => body_widths[c] as f64 * EM_PER_HALF_WIDTH,
            };
            content + CELL_PADDING_EM
        })
        .sum();
    TableLayout { td_nowrap, th_nowrap, min_ems, width_em }
}

/// 文書の中でいちばん広い表の幅の見積もり（em）。表が無ければ 0
fn widest_table_em(events: &[Event]) -> f64 {
    let mut widest = 0.0f64;
    let mut i = 0;
    while i < events.len() {
        if let Event::Start(Tag::Table(aligns)) = &events[i] {
            let end = events[i..]
                .iter()
                .position(|e| matches!(e, Event::End(TagEnd::Table)))
                .map_or(events.len(), |p| i + p);
            widest = widest.max(table_layout(&events[i + 1..end], aligns.len()).width_em);
            i = end;
        }
        i += 1;
    }
    widest
}

/// テーブル内のセルを自前の <th>/<td> に置き換え、列の内容に合わせて折り返しを調整する
/// - 本文が短い列（コードだけの列は少し長くても）は折り返さない（class="nowrap"）。
///   見出しは、短いか本文より短ければ折り返さない
/// - 本文に長い文がある列は、細く潰れて縦に長くならないよう最小幅を付ける
fn rewrite_table_cells<'a>(
    body: Vec<Event<'a>>,
    aligns: &[pulldown_cmark::Alignment],
) -> Vec<Event<'a>> {
    let TableLayout { td_nowrap, th_nowrap, min_ems, .. } = table_layout(&body, aligns.len());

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
                let mut styles = Vec::new();
                // 最小幅は見出しのセルにだけ付ければ、列全体に効く
                if in_head && let Some(Some(em)) = min_ems.get(col) {
                    styles.push(format!("min-width: {em}em"));
                }
                match aligns.get(col) {
                    Some(pulldown_cmark::Alignment::Left) => styles.push("text-align: left".into()),
                    Some(pulldown_cmark::Alignment::Center) => styles.push("text-align: center".into()),
                    Some(pulldown_cmark::Alignment::Right) => styles.push("text-align: right".into()),
                    _ => {}
                }
                let style = if styles.is_empty() {
                    String::new()
                } else {
                    format!(" style=\"{}\"", styles.join("; "))
                };
                let nowrap_cols = if in_head { &th_nowrap } else { &td_nowrap };
                let nowrap = match nowrap_cols.get(col) {
                    Some(true) => " class=\"nowrap\"",
                    _ => "",
                };
                out.push(Event::Html(format!("<{tag}{nowrap}{style}>").into()));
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
    src: &Path,
    base_dir: &Path,
    opts: &ConvertOptions,
    own_ids: &HashSet<String>,
    lines: &mut SourceLines,
) -> Report {
    let mut report = Report::default();
    // リンク先の文書ごとの見出しの id（同じ文書を何度も読まないよう覚えておく。読めなければ None）
    let mut target_ids: HashMap<PathBuf, Option<HashSet<String>>> = HashMap::new();
    for ev in events.iter_mut() {
        let Event::Start(Tag::Link { dest_url, .. }) = ev else { continue };
        let at = location(src, lines.link(dest_url));

        // ページ内リンク（#見出し）は、この文書に見出しがあるか確かめる
        if let Some(fragment) = dest_url.strip_prefix('#') {
            if let Some(fragment) = missing_anchor(fragment, own_ids) {
                report.issues += 1;
                eprintln!("{}", tr!(
                    format!("警告: リンク先の見出しが見つかりません: #{fragment}（{at}）"),
                    format!("Warning: linked heading not found: #{fragment} (in {at})")
                ));
            }
            continue;
        }

        let Some((new_url, md_path)) = md_link_to_html(dest_url) else { continue };
        let local = base_dir.join(percent_decode(&md_path));
        let shown = tidy_path(&local); // メッセージ用（.. を整えたもの）

        if !local.is_file() {
            report.issues += 1;
            if opts.check {
                eprintln!("{}", tr!(
                    format!("リンク先の Markdown が見つかりません: {}（{at} からのリンク）", shown.display()),
                    format!("Linked Markdown file not found: {} (linked from {at})", shown.display())
                ));
                continue;
            }
            eprintln!("{}", tr!(
                format!("警告: リンク先の Markdown が見つかりません（リンクは .md のまま）: {}（{at} からのリンク）", shown.display()),
                format!("Warning: linked Markdown file not found (the link keeps .md): {} (linked from {at})", shown.display())
            ));
            continue;
        }

        // 別の文書の見出しへのリンク（design.md#認証）は、その文書に見出しがあるか確かめる
        if let Some((_, fragment)) = dest_url.split_once('#') {
            let ids = target_ids
                .entry(local.clone())
                .or_insert_with(|| fs::read_to_string(&local).ok().map(|md| markdown_anchor_ids(&md)));
            if opts.check && ids.is_none() {
                report.issues += 1;
                eprintln!("{}", tr!(
                    format!("リンク先の見出しを確認できません: {}（{at} からのリンク）", shown.display()),
                    format!("Cannot check linked heading: {} (linked from {at})", shown.display())
                ));
            }
            if let Some(fragment) = ids.as_ref().and_then(|ids| missing_anchor(fragment, ids)) {
                report.issues += 1;
                eprintln!("{}", tr!(
                    format!("警告: リンク先の見出しが見つかりません: {}#{fragment}（{at} からのリンク）", shown.display()),
                    format!("Warning: linked heading not found: {}#{fragment} (linked from {at})", shown.display())
                ));
            }
        }

        if let Some(roots) = opts.scope.as_deref()
            && !input_path(&local).is_ok_and(|path| input_in_scope(&path, roots))
        {
            if opts.check {
                continue; // 範囲外の文書内は検査しない
            }
            if local.with_extension("html").is_file() {
                eprintln!("{}", tr!(
                    format!("範囲外のため変換しません（既存の .html にリンク）: {}", shown.display()),
                    format!("Outside the folder, not converted (linked to the existing .html): {}", shown.display())
                ));
                *dest_url = CowStr::from(new_url);
            } else {
                eprintln!("{}", tr!(
                    format!("範囲外のため変換しません（リンクは .md のまま）: {}", shown.display()),
                    format!("Outside the folder, not converted (the link keeps .md): {}", shown.display())
                ));
            }
            continue;
        }

        if !opts.check {
            *dest_url = CowStr::from(new_url);
        }
        report.links.push(local);
    }
    report
}

/// リンクの # 以降（%E8%AA%8D のような形も読み解く）が ids に無ければ、その見出しの名前を返す。
/// 空の # と #top（ページの先頭）は確かめない
fn missing_anchor(fragment: &str, ids: &HashSet<String>) -> Option<String> {
    let fragment = percent_decode(fragment);
    if fragment.is_empty() || fragment.eq_ignore_ascii_case("top") || ids.contains(&fragment) {
        None
    } else {
        Some(fragment)
    }
}

/// URL の %XX を元の文字に戻す
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok());
        match (bytes[i], hex.and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(b)) => {
                out.push(b);
                i += 3;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// リンク先が Markdown ファイルなら (書き換え後の URL, パス部分) を返す。
/// 外部 URL・mailto・ページ内アンカー・他の拡張子は None
fn md_link_to_html(url: &str) -> Option<(String, String)> {
    if url.is_empty() || url.starts_with('#') || url.starts_with("//") || has_url_scheme(url) {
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
fn embed_images(events: &mut [Event], base_dir: &Path, src: &Path, lines: &mut SourceLines) {
    for ev in events.iter_mut() {
        if let Event::Start(Tag::Image { dest_url, .. }) = ev {
            let at = location(src, lines.image(dest_url));
            if let Some(data_uri) = image_to_data_uri(dest_url, base_dir, &at) {
                *dest_url = CowStr::from(data_uri);
            }
        }
    }
}

fn local_image<'a>(url: &'a str, base_dir: &Path) -> Option<(PathBuf, &'a str)> {
    // %23 などをファイル名として扱えるよう、区切ってからデコードする。
    let (resource, fragment) = url.split_at(url.find('#').unwrap_or(url.len()));
    let file = resource.split_once('?').map_or(resource, |(path, _)| path);
    if file.contains("://") || file.starts_with("//") || file.starts_with("data:") {
        return None; // リモート画像・埋め込み済みは対象外
    }
    Some((base_dir.join(percent_decode(file)), fragment))
}

/// at はメッセージに出す、画像を書いた場所（"spec.md:12"）
fn image_to_data_uri(url: &str, base_dir: &Path, at: &str) -> Option<String> {
    let (path, fragment) = local_image(url, base_dir)?;
    let mime = match path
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
    match fs::read(&path) {
        Ok(bytes) => Some(format!("data:{mime};base64,{}{fragment}", base64_encode(&bytes))),
        Err(e) => {
            eprintln!("{}", tr!(
                format!("画像を埋め込めませんでした [{}]: {e}（{at}）", path.display()),
                format!("Could not embed image [{}]: {e} (in {at})", path.display())
            ));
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

/// HTML の組み立てや画像の読み込みをせず、変換と同じ規則でリンクを検査する。
fn check_md(md: &str, src: &Path, opts: &ConvertOptions) -> Report {
    let base = src.parent().unwrap_or_else(|| Path::new("."));
    let (_, body) = frontmatter::split(md);
    let (mut events, mut lines) = parse_with_lines(md, body);
    let mut ids = HashSet::new();
    let mut issues = 0;
    let headings = heading_ids(&events);
    let aliases: Vec<String> = headings.iter().filter_map(|h| h.alias.clone()).collect();
    for (i, HeadingId { id, .. }) in headings.into_iter().enumerate() {
        if !ids.insert(id.clone()) {
            issues += 1;
            let at = location(src, lines.headings.get(i).copied());
            eprintln!("{}", tr!(
                format!("見出しの ID が重複しています: #{id}（{at}）"),
                format!("Duplicate heading ID: #{id} (in {at})")
            ));
        }
    }
    ids.extend(aliases);
    for event in &events {
        match event {
            Event::Html(html) | Event::InlineHtml(html) => ids.extend(html_ids(html)),
            Event::Start(Tag::Image { dest_url, .. }) => {
                let line = lines.image(dest_url);
                if let Some((path, _)) = local_image(dest_url, base)
                    && !path.is_file()
                {
                    issues += 1;
                    let at = location(src, line);
                    eprintln!("{}", tr!(
                        format!("画像が見つかりません: {}（{at}）", path.display()),
                        format!("Image not found: {} (in {at})", path.display())
                    ));
                }
            }
            _ => {}
        }
    }
    if let Some(html) = stale_html(src) {
        issues += 1;
        eprintln!("{}", tr!(
            format!("HTML が古くなっています（Markdown を直したあと作り直していません）: {}", html.display()),
            format!("HTML is out of date (the Markdown was changed after it was generated): {}", html.display())
        ));
    }
    let mut report = rewrite_md_links(&mut events, src, base, opts, &ids, &mut lines);
    report.issues += issues;
    report
}

/// Markdown より更新日時が古い HTML のパス。HTML が無ければ None（まだ変換していない文書は対象外）
fn stale_html(src: &Path) -> Option<PathBuf> {
    let html = src.with_extension("html");
    let md_time = fs::metadata(src).and_then(|m| m.modified()).ok()?;
    let html_time = fs::metadata(&html).and_then(|m| m.modified()).ok()?;
    (md_time > html_time).then_some(html)
}

fn process_md(target: &Path, opts: &ConvertOptions, nav: Option<&Nav>) -> MyResult<Report> {
    let markdownstr = fs::read_to_string(target)?;
    if opts.check {
        return Ok(check_md(&markdownstr, target, opts));
    }

    // 出力先パスを組み立て
    let mut out_path = env::current_dir()?;
    out_path.push(target);
    out_path.set_extension("html");

    let filetitle = out_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "document".to_owned());

    let base_dir = target.parent().unwrap_or_else(|| Path::new("."));
    let rendered = render_markdown(&markdownstr, target, base_dir, opts);

    // CSS は 既定 → コードの色（コードがあるときだけ）→ --css の順。後のものが優先される
    let mut mdcss = mycss::gen_mdcss(&opts.width, opts.table_scale, rendered.table_width_em);
    if rendered.has_code {
        mdcss.push_str(highlight::css());
    }
    for css in &opts.extra_css {
        let user_css = fs::read_to_string(css)
            .map_err(|e| tr!(
                format!("CSS ファイルを読めません [{}]: {e}", css.display()),
                format!("Cannot read CSS file [{}]: {e}", css.display())
            ))?;
        mdcss.push_str(&format!("\n/* ---- 追加 CSS: {} ---- */\n", css.display()));
        mdcss.push_str(&user_css);
    }

    let markup = html! {
        (DOCTYPE)
        html lang=[rendered.lang] {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (rendered.title.as_deref().unwrap_or(&filetitle)) }
                style { (Html::from_already_escaped(mdcss)) }
                @if rendered.has_math { (Html::from_already_escaped_const(katex::head(opts.offline))) }
                @if rendered.has_mermaid { (Html::from_already_escaped_const(mermaid::head(opts.offline))) }
            }
            body {
                (Html::from_already_escaped(theme::toggle_html(opts.theme)))
                @if let Some(nav) = nav {
                    nav class="doc-nav" { a href=(nav.href) { "← " (nav.label) } }
                }
                (Html::from_already_escaped(rendered.html))
                @if rendered.has_toc { (Html::from_already_escaped_const(toc::TOC_SCRIPT)) }
            }
        }
    };

    fs::write(&out_path, markup.into_string())?;
    println!("{}", tr!(
        format!("生成しました: {}", out_path.display()),
        format!("Generated: {}", out_path.display())
    ));
    Ok(Report { links: rendered.links, issues: 0, title: rendered.title })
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
    fn long_column_min_widths() {
        // 短い列には付けない。長い列は 2行の目安で、6〜12em に収める
        assert_eq!(long_column_min_ems(&[5, 20, 30, 46, 200]), vec![None, None, Some(8), Some(12), Some(12)]);
        assert_eq!(long_column_min_ems(&[21]), vec![Some(6)]);
        // 合計が 36em を超えるときは縮める
        assert_eq!(long_column_min_ems(&[100; 4]), vec![Some(9); 4]);
    }

    /// Markdown の最初の表の TableLayout
    fn layout_of(md: &str) -> TableLayout {
        let events = parse_markdown(md);
        let start = events.iter().position(|e| matches!(e, Event::Start(Tag::Table(_)))).unwrap();
        let end = events.iter().position(|e| matches!(e, Event::End(TagEnd::Table))).unwrap();
        let Event::Start(Tag::Table(aligns)) = &events[start] else { unreachable!() };
        table_layout(&events[start + 1..end], aligns.len())
    }

    #[test]
    fn code_only_columns_do_not_wrap() {
        // コードだけの列（「, 」の区切りは可）は 20 文字を超えても折り返さず、最小幅も付けない
        let md = "| オプション | 説明 |\n|---|---|\n| `-e`, `--embed-images` | ローカル画像を base64 で HTML に埋め込む。少し長めの説明文 |\n| `--table-scale <RATIO>` | 広い表に合わせて本文を広げる |\n";
        let l = layout_of(md);
        assert_eq!(l.td_nowrap, vec![true, false]);
        assert_eq!(l.th_nowrap, vec![true, false]);
        assert_eq!(l.min_ems[0], None);
        assert!(l.min_ems[1].is_some());
        // 文章の列は、同じ長さでもコードでなければ折り返す
        let md = "| a | b |\n|---|---|\n| 説明の文章が少し長い列です | x |\n";
        assert_eq!(layout_of(md).td_nowrap, vec![false, true]);
    }

    #[test]
    fn widest_table_decides_body_width() {
        // 列の少ない表は本文幅（800px = 50em）に収まる見積もり、列の多い表は超える見積もりになる
        let narrow = "| ID | 内容 |\n|---|---|\n| D-1 | 短い |\n";
        assert!(widest_table_em(&parse_markdown(narrow)) < 50.0);
        let head = format!("|{}\n|{}\n", " 列名 |".repeat(12), "---|".repeat(12));
        let wide = format!("{head}|{}\n", " 12345.678 |".repeat(12));
        let em = widest_table_em(&parse_markdown(&wide));
        assert!(em > 50.0, "{em}");
        // 表が無ければ 0（本文は広げない）
        assert_eq!(widest_table_em(&parse_markdown("本文だけ")), 0.0);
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
    fn anchor_ids_match_rendered_ids() {
        // リンク先の確認に使う id と、変換で実際に付く id が一致する
        let md = "---\ntitle: T\n---\n# 概要\n\n## 概要\n\n## 手動 {#custom}\n\n## `code` と **太字**\n\n<a id=\"raw\"></a>\n";
        let ids = markdown_anchor_ids(md);
        let (_, body) = frontmatter::split(md);
        let events = transform_events(parse_markdown(body));
        assert_eq!(ids, anchor_ids(&events));
        for id in ["概要", "概要-1", "custom", "code-と-太字", "raw"] {
            assert!(ids.contains(id), "{id} in {ids:?}");
        }
    }

    #[test]
    fn relative_hrefs() {
        let p = |s: &str| PathBuf::from(s);
        assert_eq!(relative_href(&p("/d"), &p("/d/index.html")), "index.html");
        assert_eq!(relative_href(&p("/d/a/b"), &p("/d/index.html")), "../../index.html");
        assert_eq!(relative_href(&p("/d/a"), &p("/d/x y/目次#1.html")), "../x%20y/目次%231.html");
    }

    #[test]
    fn heading_alias_rules() {
        for (text, alias) in [
            ("4. 評価で見ること", Some("4")),
            ("5-1. 見送りの条件", Some("5-1")),
            ("D-01 買いと売りの非対称", Some("D-01")),
            ("B-21：OBV の向き", Some("B-21")),
            ("1.2.3 Details", Some("1.2.3")),
            ("v0.7.0", Some("v0.7.0")),
            ("R0〜R4", Some("R0")),
            ("10:00 の会議", None),     // ASCII の記号が続くものは番号ではない
            ("Step one", None),          // 数字を含まない
            ("概要", None),
            ("-1 から", None),           // 英数字で始まらない
            ("ABCDEFGHIJ0123456789X 長い", None),
        ] {
            assert_eq!(heading_alias(text).as_deref(), alias, "{text}");
        }
    }

    #[test]
    fn heading_aliases_are_unique_and_do_not_shadow_ids() {
        let md = "# 1. はじめに\n\n## 2. 方針\n\n### 1. 重なる\n\n## 2026-12-18\n\n## A-1 手動 {#manual}\n";
        let events = parse_markdown(md);
        let aliases: Vec<Option<String>> = heading_ids(&events).into_iter().map(|h| h.alias).collect();
        // 1 は 2 つの見出しで重なるので付けない。2026-12-18 は見出しの id と同じなので付けない
        assert_eq!(aliases, [None, Some("2".into()), None, None, Some("A-1".into())]);
        let ids = markdown_anchor_ids(md);
        assert!(ids.contains("2") && ids.contains("A-1") && ids.contains("manual"));
        assert!(!ids.contains("1"));

        // 変換した HTML にも同じ id があり、目次の文字には入らない
        let opts = ConvertOptions {
            check: false, embed_images: false, width: "800px".into(), table_scale: 1.2, md_links: false,
            scope: None, extra_css: Vec::new(), toc: true, offline: false, theme: theme::Theme::Auto,
        };
        let html = render_markdown(md, Path::new("t.md"), Path::new("."), &opts).html;
        assert!(html.contains("<h2 id=\"2-方針\"><span id=\"2\" class=\"heading-alias\"></span>2. 方針</h2>"), "{html}");
        assert!(html.contains("<a href=\"#2-方針\">2. 方針</a>"), "{html}");
    }

    #[test]
    fn anchor_checking() {
        let ids = HashSet::from(["認証".to_string(), "api".to_string()]);
        assert_eq!(missing_anchor("認証", &ids), None);
        assert_eq!(missing_anchor("%E8%AA%8D%E8%A8%BC", &ids), None); // 「認証」を URL の形で書いたもの
        assert_eq!(missing_anchor("top", &ids), None);
        assert_eq!(missing_anchor("", &ids), None);
        assert_eq!(missing_anchor("API", &ids).as_deref(), Some("API")); // ブラウザも大文字・小文字を区別する
        assert_eq!(missing_anchor("認可", &ids).as_deref(), Some("認可"));
        assert_eq!(percent_decode("a%20b%zz%"), "a b%zz%");
        assert_eq!(html_ids("<a id=\"x\"></a><a name='y'>"), vec!["x", "y"]);
        // 属性の前が改行・タブでもよい。data-id などの別の属性は拾わない
        assert_eq!(html_ids("<a\nid=\"nl\">\t<a\tname=\"tab\">"), vec!["nl", "tab"]);
        assert_eq!(html_ids("<div data-id=\"d\" data-name=\"n\">"), Vec::<String>::new());
    }

    #[test]
    fn tidy_path_for_messages() {
        let p = |s: &str| tidy_path(Path::new(s));
        assert_eq!(p("/w/doc/00_状態/../../tests/README.md"), Path::new("/w/tests/README.md"));
        assert_eq!(p("doc/./a/../b.md"), Path::new("doc/b.md"));
        // 相対パスで先頭を越える .. は残す。ルートより上は無い
        assert_eq!(p("../x/../../y.md"), Path::new("../../y.md"));
        assert_eq!(p("/../a.md"), Path::new("/a.md"));
    }

    #[test]
    fn page_title() {
        fn events(md: &str) -> Vec<Event<'_>> {
            transform_events(parse_markdown(md))
        }
        assert_eq!(first_h1_text(&events("前文\n\n# API `v2` の仕様\n\n# 二つ目\n")).as_deref(), Some("API v2 の仕様"));
        assert_eq!(first_h1_text(&events("## 小見出しだけ\n")), None);
    }

    #[test]
    fn punctuation_is_kept_as_written() {
        // GitHub と同じく、-- や "…" や ... を記号に置き換えない
        let mut html = String::new();
        push_html(&mut html, parse_markdown("--offline と \"quoted\" と 'single' と ...\n").into_iter());
        assert_eq!(html, "<p>--offline と \"quoted\" と 'single' と ...</p>\n");
    }

    #[test]
    fn percent_encoded_local_paths() {
        // 日本語のファイル名を %XX の形で書いたリンク・画像も、元のファイルを見つける
        let dir = env::temp_dir().join(format!("mdtohtml-test-{}", std::process::id()));
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("sub/仕様 書.md"), "# 仕様\n").unwrap();
        fs::write(dir.join("sub/図.png"), b"png").unwrap();

        let opts = ConvertOptions {
            check: false,
            embed_images: true,
            width: "800px".into(),
            table_scale: 1.2,
            md_links: true,
            scope: None,
            extra_css: Vec::new(),
            toc: false,
            offline: false,
            theme: theme::Theme::Auto,
        };
        let md = "[仕様](sub/%E4%BB%95%E6%A7%98%20%E6%9B%B8.md) ![図](sub/%E5%9B%B3.png)\n";
        let r = render_markdown(md, &dir.join("a.md"), &dir, &opts);
        fs::remove_dir_all(&dir).unwrap();

        assert!(r.html.contains("href=\"sub/%E4%BB%95%E6%A7%98%20%E6%9B%B8.html\""), "{}", r.html);
        assert!(r.html.contains("src=\"data:image/png;base64,cG5n\""), "{}", r.html);
        assert_eq!(r.links, vec![dir.join("sub/仕様 書.md")]);
    }

    #[test]
    fn table_scale_parsing() {
        assert_eq!(parse_table_scale("1.4").unwrap(), 1.4);
        assert!(parse_table_scale("0.5").is_err());
        assert!(parse_table_scale("4").is_err());
        assert!(parse_table_scale("abc").is_err());
    }
}
