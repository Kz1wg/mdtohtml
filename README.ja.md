# mdtohtml

[English](README.md) | 日本語

開発プロジェクトの Markdown を、人が読みやすい HTML ファイルに変換するコマンドラインツールです。
CSS は HTML の中に埋め込むので、生成されたファイル1つをブラウザで開くだけで表示できます。

**実際の表示は[サンプル](https://kz1wg.github.io/mdtohtml/ja/index.html)で見られます。** 互いにリンクした仕様書・設計書を、`mdtohtml -r --toc index.md` の 1 コマンドで変換したものです。

[![mdtohtml の出力例。左に固定された目次、Note の注記、本文より広く表示される表](docs/images/screenshot.png)](https://kz1wg.github.io/mdtohtml/en/index.html)

## このツールの考え方

開発プロジェクトでは、仕様書、設計メモ、決定事項、作業の記録などを Markdown で書きます。
AI と一緒に開発していると、こうした文書はさらに増えます。
Markdown は書きやすい一方で、長い文書や大きな表、図を含む文書は、そのままでは読みにくいことがあります。

mdtohtml は、こうした Markdown を、**人が読みやすく、内容を的確に把握できる HTML** にするためのツールです。
AI と開発するときは、AI が Markdown を書いたり直したりするたびに mdtohtml で HTML にして、人はその HTML を読む、という使い方を想定しています。
次の考え方で作っています。

- **読みやすさを最優先にする**：表は内容に合わせて広がり、短い列は折り返しません。目次で全体を見渡せます。数式や図も、そのまま表示します
- **文書のつながりを保つ**：開発の文書は、仕様書から設計書へ、設計書から決定事項へと、互いにリンクし合っています。`-r` を付ければ、入口の文書を 1 つ指定するだけで、リンク先もまとめて変換し、リンクも `.html` に書き換えます。ブラウザでリンクをたどって読めるので、小さなドキュメントサイトのように使えます（[詳しく](#リンクの変換-l---r)）
- **1 ファイルで完結させる**：ブラウザで開くだけで読めます。サーバーも設定ファイルもいりません。`-e` と `--offline` を付ければ、画像・数式・図まで含めて 1 ファイルで共有できます
- **コマンド 1 つで済ませる**：既定のままで見やすい HTML になります。オプションは必要なときだけ足します
- **人にも AI にも使い方が分かるようにする**：`mdtohtml --help` に、目的・使用例・出力先・終了コード・注意点をまとめています。AI エージェントにも、`--help` を読ませれば使ってもらえます
- **安全を優先する**：外部から読み込むのは、数式・図を含む文書の表示に必要なものだけです。バージョンを固定し、改ざん検知（SRI）を付けています。外部に通信しない HTML も作れます

## インストール

### コマンド 1 行でインストールする（おすすめ）

**Mac / Linux**（ターミナルで実行）

```bash
curl -fsSL https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.sh | sh
```

**Windows**（PowerShell で実行）

```powershell
irm https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.ps1 | iex
```

- 使っている OS と CPU に合った最新版を、[Releases](https://github.com/Kz1wg/mdtohtml/releases) からダウンロードします
- ダウンロードしたファイルの SHA256 を照合し、壊れていたり改ざんされていたりしたらインストールしません
- 置き場所は、Mac / Linux は `~/.local/bin`、Windows は `%LOCALAPPDATA%\Programs\mdtohtml` です。管理者権限は使いません
  - Windows は、置き場所をユーザーの PATH に自動で追加します。新しく開いたターミナルから使えます
  - Mac / Linux は、`~/.local/bin` が PATH に入っていなければ、追加する方法を表示します
- 同じコマンドをもう一度実行すると、最新版に更新します
- 環境変数で、バージョン（`MDTOHTML_VERSION=v0.5.1`）や置き場所（`MDTOHTML_INSTALL_DIR`）を指定できます

アンインストールするときは、置き場所の `mdtohtml`（Windows では `mdtohtml.exe`）を削除します。
Windows では、必要なら環境変数の設定画面で、ユーザーの PATH からそのフォルダを外します。

### ビルド済みの実行ファイルを手動で入れる

[Releases](https://github.com/Kz1wg/mdtohtml/releases) から、使っている OS 向けの zip をダウンロードして展開します。

| OS | ファイル |
|---|---|
| Windows（x64） | `mdtohtml-x86_64-pc-windows-msvc.zip` |
| Windows（Arm） | `mdtohtml-aarch64-pc-windows-msvc.zip` |
| Mac（Apple Silicon / M チップ） | `mdtohtml-aarch64-apple-darwin.zip` |
| Mac（Intel） | `mdtohtml-x86_64-apple-darwin.zip` |
| Linux（x64） | `mdtohtml-x86_64-unknown-linux-gnu.zip` |
| Linux（Arm） | `mdtohtml-aarch64-unknown-linux-gnu.zip` |

展開した `mdtohtml`（Windows では `mdtohtml.exe`）を、PATH の通ったフォルダに置いてください。

- **Windows**：初回の実行時に SmartScreen の警告が出たら、「詳細情報」→「実行」を選びます。
- **Mac**：署名していないため、ブロックされたら `xattr -d com.apple.quarantine mdtohtml` を実行します。

### Cargo でインストールする

Rust を入れていれば、[crates.io](https://crates.io/crates/mdtohtml-cli) からインストールできます。
crates.io の `mdtohtml` は別のプロジェクトなので、パッケージ名は `mdtohtml-cli` です。コマンド名は `mdtohtml` のままです。

```bash
cargo install mdtohtml-cli
```

### ソースからビルドする

```bash
cargo install --path .
```

インストールすると、どのフォルダからでも `mdtohtml` コマンドを使えます。
インストールせずに試すときは、プロジェクトのフォルダで `cargo run -- test.markdown` のように実行します。

## 使い方

```bash
mdtohtml README.md                  # README.html を生成
mdtohtml a.md b.md docs/*.md        # 複数ファイルをまとめて変換
mdtohtml -r --toc docs/index.md     # index.md とリンク先をまとめて変換し、ブラウザでたどって読めるようにする
mdtohtml -e report.md               # 画像を埋め込み、HTML 1ファイルで共有できるようにする
mdtohtml --toc spec.md              # 目次を付ける
mdtohtml -e --offline report.md     # 外部に通信しない、完全に 1 ファイルの HTML にする
```

HTML は、元の Markdown と同じフォルダに、拡張子を `.html` に変えた名前で出力されます。
同名の HTML がすでにある場合は上書きします。
変換できる拡張子は `.md` / `.markdown` / `.mdown` です。

## オプション

| オプション | 説明 |
|---|---|
| `--toc` | `##` と `###` の見出しから目次を作る |
| `-e`, `--embed-images` | ローカル画像を base64 で HTML に埋め込む |
| `--offline` | 数式表示用の KaTeX と図表示用の Mermaid を HTML に埋め込み、外部に通信しない HTML にする |
| `-l`, `--md-links` | Markdown ファイルへのリンクを `.html` へのリンクに書き換える |
| `-r`, `--recursive` | リンク先の Markdown も辿って一括変換する（`-l` を含む） |
| `--width <WIDTH>` | 本文の最大幅（既定 `800px`）。数値だけなら px として扱う。`90%`、`60em` なども指定できる |
| `--table-scale <RATIO>` | テーブルが本文幅の何倍まで広がれるか（既定 `1.2`、1.0〜3.0） |
| `--css <FILE>` | 追加の CSS ファイルを読み込み、色などを上書きする（複数指定可） |
| `--theme <MODE>` | 開いたときの表示の色。`auto`（既定。見る人の OS の設定に合わせる）・`light`・`dark`。開いた後もページのボタンで切り替えられ、印刷は常にライト |
| `-h` | ヘルプの要約を表示する |
| `--help` | 使用例・出力先・終了コード・注意点を含む詳しいヘルプを表示する |
| `-V`, `--version` | バージョンを表示する |

### 表示言語

メッセージとヘルプは、日本語か英語で表示します。
`MDTOHTML_LANG`（`ja` / `en`）→ `LC_ALL`・`LC_MESSAGES`・`LANG` → OS の言語設定、の順に見て決めます。
目次の見出し（目次 / Contents）も同じ言語になります。

## AI エージェントから使う

mdtohtml をインストールしておけば、ターミナルでコマンドを実行できる AI エージェント（Claude Code、Codex CLI、Gemini CLI、Cursor など）からも使えます。
特別な設定は要りません。普段の言葉で頼めば使ってくれます。

### 普段の言葉で頼む

> docs/spec.md を mdtohtml で HTML にして。使い方は `mdtohtml --help` で確かめて。

mdtohtml は新しいツールなので、AI はまだ知らないかもしれません。
「`mdtohtml --help` で確かめて」と添えると、AI が使い方を読み、合うオプションを自分で選んでくれます。

ただ変換するだけでなく、次のようにしたいときは、そのことを伝えます。

| したいこと | 頼み方の例 | AI が使うオプション |
|---|---|---|
| 目次を付ける | 「目次を付けて」 | `--toc` |
| リンクしている文書もまとめて変換し、ブラウザでたどれるようにする | 「docs/index.md と、そこからリンクしている文書も」 | `-r` |
| インターネットから何も読み込まない HTML にする（社内の文書など） | 「インターネットに接続しなくても表示できるように」 | `--offline` |
| 画像を HTML の中に入れて、ファイル 1 つで渡せるようにする | 「画像も埋め込んで」 | `-e` |

AI から「`mdtohtml` が見つからない」と言われたら、インストールしたあとにターミナルやエディタを開き直してください。新しい PATH が読み込まれます。

### 毎回頼まなくて済むようにする

よく使うなら、Claude Code の `CLAUDE.md` や、多くの AI コーディングツールが読む `AGENTS.md` に次のように書いておきます。
AI が文書をまとめるたびに、頼まなくても人が読める HTML まで作ってくれます。

```markdown
## ドキュメント

- 仕様・設計・決定事項は docs/ に Markdown で書き、docs/index.md から各文書へリンクする
- 文書を書いたり更新したりしたら、`mdtohtml -r --toc docs/index.md` を実行して HTML にする
- mdtohtml の使い方は `mdtohtml --help` で確認する
```

### AI エージェントが頼りにできること

- 使い方は `mdtohtml --help` ですべて分かります（`-h` は要約だけ）
- 生成したファイルは「生成しました: <パス>」（英語では `Generated: <path>`）の形で標準出力に表示します
- 出力の言語を固定したいときは、`MDTOHTML_LANG=en`（または `ja`）を指定します
- 終了コード：`0` = すべて変換できた、`1` = 変換できなかったファイルがある（理由は標準エラー出力に表示）、`2` = 引数の指定が正しくない。警告（リンク先が見つからない、画像を埋め込めないなど）も標準エラー出力に表示するが、そのファイルは変換するので終了コードは `0` のまま

## 対応している Markdown 記法

- 表（GFM）、取り消し線、タスクリスト（`- [x]`）
- コードブロックのシンタックスハイライト（Rust, Python, JavaScript, Bash など）
- 数式：`$...$`（インライン）と `$$...$$`（ブロック）を KaTeX で表示する
- 図：` ```mermaid ` のコードブロックを [Mermaid](https://mermaid.js.org/) で図にする（フローチャート、シーケンス図、状態遷移図、ER 図、ガントチャートなど）
- 注記：GitHub 形式の `> [!NOTE]`、`> [!TIP]`、`> [!IMPORTANT]`、`> [!WARNING]`、`> [!CAUTION]` を、色付きの枠で表示する
- 脚注：本文に `[^1]`、文書のどこかに `[^1]: 補足` と書く（GitHub と同じ書き方）
- メタデータ（front matter）：文書の先頭の `---` で囲んだ `title:` や `status:` など
- 見出しへの id の自動付与（GitHub と同じ規則）
  - 例：`## Getting Started` → `#getting-started`、`## 設定方法` → `#設定方法`
  - 同じ見出しが重なったときは `-1`、`-2` を付ける
  - 手動で指定するときは `## 見出し {#custom-id}` と書く

### 数式と図の例

書き方と、その表示結果です。GitHub でも、この README の中で表示されます。

**数式**

```markdown
二次方程式 $ax^2 + bx + c = 0$ の解は、次のとおりです。

$$x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$$
```

二次方程式 $ax^2 + bx + c = 0$ の解は、次のとおりです。

$$x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$$

**図（Mermaid）**

````markdown
```mermaid
flowchart LR
    A[spec.md] --> B[mdtohtml]
    B -->|既定| C[spec.html<br/>数式・図は CDN から読み込む]
    B -->|"--offline"| D[spec.html<br/>外部に通信しない]
```
````

```mermaid
flowchart LR
    A[spec.md] --> B[mdtohtml]
    B -->|既定| C[spec.html<br/>数式・図は CDN から読み込む]
    B -->|"--offline"| D[spec.html<br/>外部に通信しない]
```

フローチャートのほか、シーケンス図、状態遷移図、ER 図、ガントチャートなど、Mermaid が対応している図はすべて使えます。
書き方は [Mermaid のドキュメント](https://mermaid.js.org/intro/)を参照してください。

## 表示の特徴

- **テーブル**：内容が多いときだけ、本文幅の 1.2 倍まで左右に広がる。それ以上は表の中で横スクロールする
- **短い列**：ID や状態のように値が短い列は、折り返さずに1行で表示する。見出しだけが長いときは、見出しの方を折り返す
- **長い文の列**：説明文のように長い値がある列は、細く潰れて縦に長くならないよう、ある程度の幅を確保する
- **見出しへのリンク**：`#見出し` へのリンクで飛ぶと、飛んだ先の見出しが一瞬ハイライトされる
- **ダークモード**：ページの右上（目次を左に出しているときは目次の上）のボタンで「自動 ◐ / ライト ☀ / ダーク ☾」を切り替えられる。自動（既定）は、開いて見るときの OS の設定に合わせるので、夜に変換したファイルも朝には明るい色で表示する。OS の設定に関係なくライトやダークで開きたいときは、`--theme light` / `--theme dark` を付けて変換する。ボタンで選んだものは覚えず、開き直すと最初の色に戻る。切り替えに JavaScript は使わない。コードブロックも暗い配色になり、Mermaid の図は白い枠の中に明るい配色のまま描く
- **印刷**：どのモードを選んでいても明るい色で印刷する。ボタンは印刷されず、チェックボックスなどの色は印刷しても消えない
- **日本語の改行**：段落の途中の改行の前後が日本語の文字なら、改行をつなげて、文の間に余計な空白が入らないようにする（英語の単語の間の改行はそのまま）
- **日本語の太字**：`**「重要」**です` のように、約物（」や ） など）のすぐ後で閉じる太字も太字にする（標準の Markdown や GitHub では `**` がそのまま残る形。英語だけの文はこれまでどおり）
- **注記**：`> [!NOTE]` などを、GitHub と同じ見出しと色の枠で表示する
- **脚注**：GitHub と同じく、参照された順に番号を付けて、文書の最後にまとめる。番号を押すと脚注へ、「↩」を押すと本文の元の場所へ移動する
- **メタデータ**：文書の先頭の `---` で囲んだ部分を、区切り線と大きな見出しに化けさせず、本文の上に小さな表で表示する
- **ページの題名**：ブラウザのタブには、メタデータの `title:`、無ければ最初の `#` 見出しを表示する（どちらも無ければファイル名）
- **目次（`--toc`）**：最初の `#` 見出しの直後に、`##` と `###` の見出しの目次を入れる
  - 画面の左に余白があるときは左側に固定し、今読んでいる節を強調する。本文より広い表とも重ならない位置に置く
  - 画面が狭いとき・印刷するときは、本文の上に枠付きで表示する

## リンクの変換（`-l` / `-r`）

開発の文書は、互いにリンクし合っていることがよくあります。

```text
docs/
├── index.md          入口。各文書へのリンクを並べる
├── spec.md           仕様。design.md#認証 などへのリンクを含む
├── design.md         設計
└── decisions/
    └── 2026-12-db.md 決定事項
```

`mdtohtml -r --toc docs/index.md` を実行すると、`index.md` からたどれる文書をすべて変換し、文書間のリンクも `.html` に書き換えます。
生成された `docs/index.html` をブラウザで開けば、リンクをたどって全体を読めます。フォルダごと zip にすれば、そのまま人に渡せます。
[サンプル](https://kz1wg.github.io/mdtohtml/ja/index.html)も、この方法で作っています。

### `-l`：リンクを書き換える

`-l` を付けると、`[設計](design.md#概要)` は `design.html#概要` に書き換わります。

- 外部 URL、`mailto:`、ページ内リンク（`#...`）、Markdown 以外のファイルへのリンクは書き換えません
- リンク先の Markdown が存在しない場合は、警告を出してリンクを `.md` のまま残します
- リンク先の見出し（`design.md#概要` や、同じ文書の `#概要`）が無い場合も、警告を出します。見出しの名前を変えたときに切れたリンクに気付けます。変換は続けます

### `-r`：リンク先もまとめて変換する

`-r` を付けると、リンク先の Markdown も辿って変換します（`-l` も有効になります）。

- 辿るのは、最初に指定したファイルのフォルダ以下だけです
  - その外にあるリンク先は変換せず、リンクも `.md` のまま残します
  - ただし、対応する `.html` がすでにある場合は、そちらへリンクします
- 同じファイルを2回変換することはありません。循環しているリンクでも止まります
- 一度に変換するのは最大 30 ファイルまでです

## 注意事項

- **数式**：数式を含む文書だけ、KaTeX を CDN（jsDelivr）から読み込みます
  - バージョンを固定し、SRI（改ざん検知）を付けています。CDN 上のファイルが書き換えられても実行されません
  - ネットにつながらない環境では、数式は TeX の文字のまま表示されます
  - オフラインで使うとき、社外に渡すとき、外部への通信を避けたいときは `--offline` を付けてください。KaTeX（JS・CSS・フォント）を HTML に埋め込むので、どこでも表示でき、外部に通信しません。その HTML は 650KB ほど大きくなります
- **図（Mermaid）**：図を含む文書だけ、Mermaid を CDN（jsDelivr）から読み込みます
  - 数式と同じく、バージョンを固定して SRI を付けています。ネットにつながらない環境では、図のコードがそのまま表示されます
  - `--offline` を付けると Mermaid を HTML に埋め込みます。その HTML は 5.8MB ほど大きくなります
  - Mermaid は最も厳しいセキュリティ設定（`securityLevel: "strict"`）で動かします。図のラベルに書いた HTML やクリック時の処理は動きません
- **画像の埋め込み（`-e`）**：埋め込むのはローカルの画像だけです。URL で指定した画像は埋め込みません
- **ダークモードでの背景が透明な画像**：draw.io などで書き出した背景が透明な図は、透明のまま表示します。黒い線や文字が暗い背景に溶けて見えにくくなることがあります（GitHub と同じ）。ダークモードでも読む必要がある図は、背景を白にして書き出してください
- **Markdown 中の HTML**：Markdown に書いた HTML（`<script>` なども含む）は、そのまま出力されます。自分や信頼できる人が書いた Markdown を変換する前提のツールです。他人から受け取った Markdown を変換するときは、中身を確認してから開いてください

## 見た目のカスタマイズ

### `--css` で上書きする（おすすめ）

自分で用意した CSS ファイルを `--css` で指定すると、既定の CSS の後に読み込まれます。
変えたい色の変数だけを書けば、その部分だけが上書きされます。

```css
/* company.css：会社の資料用 */
:root {
    --color-th-bg:   #00598f;
    --color-heading: #00395c;
}
```

```bash
mdtohtml --css company.css report.md
```

- `--css` は複数指定できます。後に指定したものが優先されます
- 変数だけでなく、普通の CSS ルール（例：`body { font-family: ...; }`）も書けます
- `--color-…` はライトの色です。ダークモードの色を変えたいときは、頭に `dark-` を付けた同じ名前の変数を書きます。OS がダークモードのときにも、ボタンでダークを選んだときにも使われます

```css
:root {
    --dark-color-th-bg:   #1f4f6f;
    --dark-color-heading: #9fc6e6;
}
```

主な変数は次のとおりです。全部の変数は [src/mycss.rs](src/mycss.rs) の最後にある `LIGHT_VARS`（ライトの色）と `DARK_VARS`（ダークモードの色）にあります。

| 変数 | 用途 |
|---|---|
| `--color-heading` | 見出しの文字色 |
| `--color-link` | リンクの文字色 |
| `--color-th-bg` | テーブル見出しの背景色 |
| `--color-inline-code-*` | インラインコードの配色 |
| `--color-code-bg` / `--color-code-text` | コードブロックの背景と、色の付かない文字の色 |
| `--color-checkbox` | チェック済みチェックボックスの色 |
| `--color-target-flash` | リンクで飛んだ先の見出しのハイライト色 |
| `--color-alert-*` | 注記（`note` / `tip` / `important` / `warning` / `caution`）の色 |

### 既定の見た目を変える

[src/mycss.rs](src/mycss.rs) を直接書き換えて、`cargo install --path .` で再インストールします。
コードブロックの配色テーマは、[src/highlight.rs](src/highlight.rs) の `"Solarized (light)"` と `"Solarized (dark)"` を書き換え、[src/mycss.rs](src/mycss.rs) の `--color-code-bg` / `--color-code-text`（ライト）と、`DARK_VARS` の同じ変数（ダーク）もそれに合わせると変えられます。
