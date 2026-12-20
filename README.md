# mdtohtml

English | [日本語](README.ja.md)

A command-line tool that turns the Markdown in your project (specs, design notes, decision logs, and the documents your AI assistant writes) into HTML that is easy to read.
Tables, math, and Mermaid diagrams are rendered, and documents that link to each other can be converted together into pages you can click through in a browser.
Each result is a single HTML file that opens in a browser and can be handed to someone as is. No server and no configuration file.

**See the [examples](https://kz1wg.github.io/mdtohtml/en/index.html) for what the output looks like.** They are a set of linked specs and design notes, converted with a single `mdtohtml -r --toc index.md`.

[![Output of mdtohtml: a table of contents fixed on the left, a note, and a table aligned with the body text](docs/images/screenshot.png)](https://kz1wg.github.io/mdtohtml/en/index.html)

## Quick start

```bash
brew install kz1wg/tap/mdtohtml     # macOS / Linux (or use the one-line install below)
mdtohtml spec.md                    # writes spec.html next to spec.md
mdtohtml -r --toc docs/index.md     # converts index.md and every document it links to
```

- On Windows, run `irm https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.ps1 | iex` in PowerShell. See [Installation](#installation) for other ways
- With an AI agent, just ask: "Turn docs/spec.md into HTML with mdtohtml. Run `mdtohtml --help` to see how to use it." ([more](#using-it-from-an-ai-agent))

## Philosophy

Development projects are full of Markdown: specifications, design notes, decisions, and work logs.
When you develop together with AI, there are even more of them.
Markdown is easy to write, but long documents and documents with large tables or diagrams can be hard to read as is.

mdtohtml turns that Markdown into **HTML that people can read easily and understand accurately**.
When you develop with AI, the intended workflow is: whenever the AI writes or edits Markdown, convert it with mdtohtml and read the HTML.
It is built on these principles:

- **Readability comes first**: tables line up with the body text, which widens when a table has many columns; short columns do not wrap, a table of contents gives an overview, and math and diagrams are rendered
- **Keep documents connected**: development documents link to each other, from specs to design notes to decisions. With `-r`, you give one entry document and mdtohtml converts everything it links to and rewrites the links to `.html`. You can click through the documents in a browser, like a small documentation site ([more](#link-conversion--l---r))
- **One self-contained file**: open it in a browser and read. No server and no configuration file. With `-e` and `--offline`, images, math, and diagrams all fit into a single shareable file
- **One command is enough**: the defaults already produce readable HTML. Add options only when you need them
- **Easy to use for both people and AI**: `mdtohtml --help` covers the purpose, examples, supported syntax (math, Mermaid diagrams, and more), output location, exit codes, and caveats. An AI agent can use the tool just by reading `--help`
- **Safety first**: the only external resources are what documents with math or diagrams need in order to render. Versions are pinned and protected with SRI (tamper detection), and you can also produce HTML that makes no external requests

## Installation

### One-line install (recommended)

**macOS / Linux** (in a terminal)

```bash
curl -fsSL https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.sh | sh
```

**Windows** (in PowerShell)

```powershell
irm https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.ps1 | iex
```

- Downloads the latest release for your OS and CPU from [Releases](https://github.com/Kz1wg/mdtohtml/releases)
- Verifies the SHA256 of the download and refuses to install a corrupted or tampered file
- Installs to `~/.local/bin` on macOS / Linux and `%LOCALAPPDATA%\Programs\mdtohtml` on Windows, without administrator rights
  - On Windows, the folder is added to your user PATH automatically and works in new terminals
  - On macOS / Linux, if `~/.local/bin` is not on your PATH, the installer tells you how to add it
- Run the same command again to update to the latest version
- Use environment variables to choose the version (`MDTOHTML_VERSION`, such as `v0.5.1`) or the folder (`MDTOHTML_INSTALL_DIR`). Give them to `sh` or set them before `irm`:

  ```bash
  curl -fsSL https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.sh | MDTOHTML_VERSION=v0.5.1 sh
  ```

  ```powershell
  $env:MDTOHTML_VERSION = 'v0.5.1'; irm https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.ps1 | iex
  ```

- From v0.8.0, the Linux build runs on glibc 2.17 or later, and the Windows build does not need the Visual C++ runtime. There is no build for Linux with musl (such as Alpine); install with `cargo install mdtohtml-cli` instead

To uninstall, delete `mdtohtml` (`mdtohtml.exe` on Windows) from that folder.
On Windows, you can also remove the folder from your user PATH in the environment variable settings.

### Homebrew (macOS / Linux)

```bash
brew install kz1wg/tap/mdtohtml
```

- Installs the same prebuilt binary as the one-line install. Neither Rust nor Xcode's Command Line Tools are needed
- The first time, Homebrew asks whether to trust this tap (`Do you want to proceed with the trust change?`). Answer `y`
- Update with `brew upgrade mdtohtml`

### Install a prebuilt binary manually

Download the zip for your OS from [Releases](https://github.com/Kz1wg/mdtohtml/releases) and extract it.

| OS | File |
|---|---|
| Windows (x64) | `mdtohtml-x86_64-pc-windows-msvc.zip` |
| Windows (Arm) | `mdtohtml-aarch64-pc-windows-msvc.zip` |
| macOS (Apple Silicon / M-series) | `mdtohtml-aarch64-apple-darwin.zip` |
| macOS (Intel) | `mdtohtml-x86_64-apple-darwin.zip` |
| Linux (x64) | `mdtohtml-x86_64-unknown-linux-gnu.zip` |
| Linux (Arm) | `mdtohtml-aarch64-unknown-linux-gnu.zip` |

Put the extracted `mdtohtml` (`mdtohtml.exe` on Windows) in a folder on your PATH.

- **Windows**: if SmartScreen shows a warning the first time, choose "More info" → "Run anyway".
- **macOS**: the binary is not signed. If it is blocked, run `xattr -d com.apple.quarantine mdtohtml`.

### Install with Cargo

If you have Rust installed, you can install it from [crates.io](https://crates.io/crates/mdtohtml-cli).
The package is named `mdtohtml-cli` because `mdtohtml` on crates.io is a different project. The command is still `mdtohtml`.

```bash
cargo install mdtohtml-cli
```

### Build from source

```bash
cargo install --path .
```

After installing, you can run `mdtohtml` from any directory.
To try it without installing, run something like `cargo run -- test.markdown` in the project directory.

### Updating

How you update depends on how you installed mdtohtml. If you do not remember, run `mdtohtml --install-info`. It lists every `mdtohtml` on your PATH in the order they are used, with the version, how each was installed, and the commands to update or remove it.

| Installed with | Update | Remove |
|---|---|---|
| Install script (macOS / Linux) | Run the same `curl … \| sh` command again | `rm ~/.local/bin/mdtohtml` |
| Install script (Windows) | Run the same `irm … \| iex` command again | Delete `%LOCALAPPDATA%\Programs\mdtohtml` and remove it from your user PATH |
| Homebrew | `brew upgrade mdtohtml` | `brew uninstall mdtohtml` |
| `cargo install mdtohtml-cli` | `cargo install mdtohtml-cli` (replaces it when a newer version exists) | `cargo uninstall mdtohtml-cli` |
| `cargo install --path .` | `cargo install --path .` in the source folder | `cargo uninstall mdtohtml-cli` |

- Use only one of these. Installing in two ways, such as with the install script and cargo, puts `mdtohtml` in two places (such as `~/.local/bin` and `~/.cargo/bin`), and the one earlier on your PATH is used. If you update only one, the old version keeps running
- `mdtohtml -V` tells you when there is more than one `mdtohtml` on your PATH, and the install scripts tell you about other copies after installing
- `cargo install mdtohtml` (without `-cli`) installs a different tool with the same command name. `mdtohtml --install-info` tells you if that happened

## Usage

```bash
mdtohtml README.md                  # generates README.html
mdtohtml a.md b.md docs/*.md        # convert several files at once
mdtohtml --check -r docs/index.md   # check documents and links without writing HTML
mdtohtml -r --toc docs/index.md     # convert index.md and every document it links to, ready to click through
mdtohtml -e report.md               # embed images so the HTML is a single shareable file
mdtohtml --toc spec.md              # add a table of contents
mdtohtml -e --offline report.md     # a fully self-contained HTML file with no external requests
```

### Where the HTML goes

The HTML file is written next to its Markdown file, with the extension changed to `.html`.
There is no option to write it somewhere else. **Put the Markdown where you want to read the HTML.**

- Organize the Markdown into the folders you want first (for example, `docs/`). The HTML files end up in the same layout
- Put images inside the documents folder (for example, `docs/images/`) and refer to them with relative paths, such as `![Flow](images/flow.png)` (`../images/flow.png` from a subfolder). The images then show both on GitHub and in the HTML, and you can hand the whole folder to someone as is. To share a single HTML file, embed the images with `-e`
- To keep the HTML out of your repository, add it to `.gitignore` (for example, `docs/**/*.html`)

An existing HTML file with the same name is overwritten.
If two inputs such as `spec.md` and `spec.markdown` would both write to `spec.html` in one run, the first result is kept and the later input is reported as an error (exit code `1`).
Supported extensions are `.md`, `.markdown`, and `.mdown`.

## Options

| Option | Description |
|---|---|
| `--toc` | Add a table of contents built from `##` and `###` headings |
| `-e`, `--embed-images` | Embed local images as base64, including paths with a query such as `figure.png?v=2` |
| `--offline` | Embed KaTeX (used for math) and Mermaid (used for diagrams) in the HTML so the file makes no external requests |
| `--check` | Check links, images, heading IDs, output paths, and out-of-date HTML without writing HTML |
| `-l`, `--md-links` | Rewrite links to Markdown files so they point to the `.html` files |
| `-r`, `--recursive` | Also convert the Markdown files that are linked to (implies `-l`) |
| `--width <WIDTH>` | Maximum width of the body text (default `800px`). A plain number is treated as px; values such as `90%` or `60em` also work |
| `--table-scale <RATIO>` | How far the body text may widen to fit a wide table (default `1.2`, range 1.0–3.0) |
| `--css <FILE>` | Load an extra CSS file to override colors and other styles (can be repeated) |
| `--theme <MODE>` | Colors when the page is opened: `auto` (default, follows the viewer's OS), `light`, or `dark`. The buttons on the page can still switch them, and printing is always light |
| `-h` | Show a short summary of the help |
| `--help` | Show the full help, including examples, supported syntax, output location, exit codes, and caveats |
| `--help-mermaid` | Show how to write Mermaid diagrams: common diagram types, examples (including a Gantt chart for schedules), and caveats |
| `--help-math` | Show how to write math, with examples and caveats (such as `$` signs for amounts) |
| `--help-css` | Show the color variables and classes you can change with `--css`, with an example |
| `--install-info` | Show every `mdtohtml` on your PATH with its version, how it was installed, and how to update or remove it |
| `-V`, `--version` | Show version |

### Language

Messages and help are shown in English or Japanese.
The language is taken from `MDTOHTML_LANG` (`en` / `ja`), then `LC_ALL` / `LC_MESSAGES` / `LANG`, then the OS language.
The table of contents title (Contents / 目次) follows the same language.

## Using it from an AI agent

Once mdtohtml is installed, AI agents that can run commands in a terminal (Claude Code, Codex CLI, Gemini CLI, Cursor, and others) can use it too.
No special setup is needed. Just ask in your own words.

### Just ask

> Turn docs/spec.md into HTML with mdtohtml. Run `mdtohtml --help` to see how to use it.

mdtohtml is a new tool, so the AI may not know it yet.
Adding "run `mdtohtml --help`" lets the AI read how to use it and choose the right options by itself.

To get more than a plain conversion, say what you want:

| What you want | What to say (example) | Option the AI uses |
|---|---|---|
| A table of contents | "with a table of contents" | `--toc` |
| The linked documents converted too, so you can follow the links in a browser | "docs/index.md and the documents it links to" | `-r` |
| HTML that loads nothing from the internet (for internal documents) | "so that it doesn't load anything from the internet" | `--offline` |
| Images inside the HTML, so you can share a single file | "with the images embedded" | `-e` |

If the AI says that `mdtohtml` is not found, restart your terminal or editor after installing so that it picks up the new PATH.

### Set it up once

If you use it often, add something like this to `CLAUDE.md` (Claude Code) or `AGENTS.md` (read by many AI coding tools).
The agent will then turn the documents it writes into HTML without being asked each time:

```markdown
## Documentation

- Write specs, design notes, and decisions as Markdown in docs/, and link to each document from docs/index.md
- Put images in docs/images/ and refer to them with relative paths
- After writing or updating documents, run `mdtohtml -r --toc docs/index.md` to turn them into HTML
- Run `mdtohtml --help` to see how to use mdtohtml
```

### What an AI agent can rely on

- `mdtohtml --help` explains everything (`-h` shows only a summary)
- Each generated file is printed to standard output as `Generated: <path>` (`生成しました: <path>` in Japanese)
- Set `MDTOHTML_LANG=en` (or `ja`) to fix the output language
- Exit codes for conversion: `0` = every file was converted, `1` = some files could not be converted (reasons go to standard error), `2` = invalid arguments. Warnings (a link target not found, an image that could not be embedded, and so on) also go to standard error, but the file is still converted and the exit code stays `0`

## Supported Markdown

- Tables (GFM), strikethrough, and task lists (`- [x]`)
- Syntax highlighting in code blocks (Rust, Python, JavaScript, Bash, and more)
- Math: `$...$` (inline) and `$$...$$` (block), rendered with KaTeX
- Diagrams: ` ```mermaid ` code blocks are drawn with [Mermaid](https://mermaid.js.org/) (flowcharts, sequence diagrams, state diagrams, ER diagrams, Gantt charts, and more)
- Alerts: GitHub-style `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`, and `> [!CAUTION]` are shown in colored boxes
- Footnotes: write `[^1]` in the text and `[^1]: Note` anywhere in the document (same syntax as GitHub)
- Front matter: metadata between `---` lines at the very top of the document (`title:`, `status:`, and so on)
- Automatic heading ids, using the same rules as GitHub
  - Examples: `## Getting Started` → `#getting-started`, `## 設定方法` → `#設定方法`
  - Duplicate headings get `-1`, `-2`, and so on
  - To set an id yourself, write `## Heading {#custom-id}`
- Short ids for numbered headings: a heading that starts with a number or an ID, such as `## 4. Results`, `### 5-1. Limits`, or `### D-01 Decision`, can also be linked as `#4`, `#5-1`, or `#D-01`. Write a reference to a section as `[section 4](plan.md#4)`
  - The short id is added only when no other heading in the document starts with the same number and it differs from every heading id

### Math and diagram examples

Here is how to write them and how they look. GitHub also renders them in this README.

**Math**

```markdown
The solutions of the quadratic equation $ax^2 + bx + c = 0$ are:

$$x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$$
```

The solutions of the quadratic equation $ax^2 + bx + c = 0$ are:

$$x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$$

**Diagrams (Mermaid)**

````markdown
```mermaid
flowchart LR
    A[spec.md] --> B[mdtohtml]
    B -->|default| C[spec.html<br/>math and diagrams load from a CDN]
    B -->|"--offline"| D[spec.html<br/>no external requests]
```
````

```mermaid
flowchart LR
    A[spec.md] --> B[mdtohtml]
    B -->|default| C[spec.html<br/>math and diagrams load from a CDN]
    B -->|"--offline"| D[spec.html<br/>no external requests]
```

Besides flowcharts, every diagram type Mermaid supports works, including sequence diagrams, state diagrams, ER diagrams, and Gantt charts.
See the [Mermaid documentation](https://mermaid.js.org/intro/) for the syntax. `mdtohtml --help-mermaid` and `mdtohtml --help-math` show a short guide with examples and caveats in the terminal.

## Display

- **Tables**: tables are as wide as the body text, so their edges line up with it. Only in a document with a table that has too many columns to fit does the body text widen to fit it (up to 1.2 times the default width). Anything wider scrolls horizontally inside the table
- **Short columns**: columns that only hold short values, such as IDs or statuses, stay on one line instead of wrapping, and so do columns with only code, such as option names or paths, even if they are a little longer. If only the header is long, the header wraps instead
- **Long-text columns**: columns with long values, such as descriptions, keep a reasonable width instead of being squeezed into a tall, narrow strip
- **Heading links**: when a `#heading` link is followed, the target heading is briefly highlighted
- **Dark mode**: the buttons at the top right of the page (above the table of contents when it is shown on the left) switch between Auto ◐, Light ☀, and Dark ☾. Auto (the default) follows the OS setting at the time you view the page, so a file converted at night shows in light colors in the morning. To open in Light or Dark regardless of the OS, convert with `--theme light` or `--theme dark`. The choice made with the buttons is not remembered; reopening the page goes back to the initial colors. Switching uses no JavaScript. Code blocks switch to a dark color theme as well, and Mermaid diagrams keep their light colors inside a white frame
- **Printing**: always printed in light colors, whichever mode is selected. The buttons are not printed, and colors such as checkbox fills are kept
- **Line breaks in Japanese and Chinese**: a line break inside a paragraph between Japanese or Chinese characters is removed, so no stray space appears between sentences (line breaks between English words are kept)
- **Bold in Japanese and Chinese**: bold that ends right after punctuation such as 」 or ）, as in `**「重要」**です`, is shown as bold (in standard Markdown and on GitHub the `**` stays as plain text). English-only text is parsed as before
- **Alerts**: `> [!NOTE]` and the others are shown in boxes with the same titles and colors as on GitHub
- **Footnotes**: as on GitHub, footnotes are numbered in the order they are referenced and collected at the end of the document. Click a number to jump to its footnote, and click ↩ to jump back
- **Front matter**: shown as a small table above the body text, instead of turning into a horizontal rule and a large heading
- **Page title**: the browser tab shows `title:` from the front matter, or the first `#` heading (the file name if neither exists)
- **Table of contents (`--toc`)**: a table of contents of the `##` and `###` headings is placed right after the first `#` heading
  - When there is room to the left of the body text, it stays fixed on the left and highlights the section you are reading. It keeps clear of the body text, even when the body widens for a wide table
  - On narrow screens and when printing, it is shown in a box above the body text

## Link conversion (`-l` / `-r`)

Development documents often link to each other:

```text
docs/
├── index.md          entry point, links to every document
├── spec.md           specification, links to design.md#authentication and others
├── design.md         design notes
├── decisions/
│   └── 2026-12-db.md a decision record
└── images/
    └── flow.png      images used by the documents
```

Run `mdtohtml -r --toc docs/index.md`, and every document reachable from `index.md` is converted, with the links between them rewritten to `.html`.
Open the generated `docs/index.html` in a browser and click through the whole set. Zip the folder to hand it to someone as is.
The [examples](https://kz1wg.github.io/mdtohtml/en/index.html) were made this way.

### `-l`: rewrite links

With `-l`, a link such as `[Design](design.md#overview)` becomes `design.html#overview`.

- External URLs, `mailto:`, in-page links (`#...`), and links to non-Markdown files are left unchanged
- If the linked Markdown file does not exist, a warning is shown and the link keeps its `.md` extension
- If the linked heading does not exist (`design.md#overview` or `#overview` in the same document), a warning is shown. Links often break when a heading is renamed, so this catches them. The conversion continues

### `-r`: convert linked documents too

With `-r`, the linked Markdown files are converted too (and `-l` is turned on).

- Only files under the folder of the file you specified are followed
  - Links to files outside that folder are not converted and keep their `.md` extension
  - If a matching `.html` file already exists, the link points to it instead
- Each path is converted only once, so circular links do not cause loops
- A symbolic link to a file uses its own name. If `alias.md` points to `spec.md` and the document links to both, you get both `alias.html` and `spec.html`. Relative links are resolved from each file’s location. Both the symbolic link and its target must be inside the folders being followed
- At most 30 files are converted in one run
- Each page reached by following links gets a small link back to the document you specified (for example `← Project docs`) at its top, showing that document's title

## Check documents without writing HTML (`--check`)

Run `mdtohtml --check docs/index.md` to check the following without creating or updating HTML. You can omit `-l` and `-e`.

- Missing Markdown files and missing anchors in the same or another Markdown document
- Missing local files referenced by Markdown image syntax
- Duplicate explicit heading IDs within a document
- Conflicting HTML output paths among the documents checked
- HTML that is out of date: an existing `.html` file older than its Markdown, which means the Markdown was changed and the HTML was not regenerated. Documents without an `.html` file yet are skipped
  - This compares file modification times. Right after a `git clone` or checkout of a repository that also commits the HTML, the times may not reflect the order of edits, so the check can report HTML as out of date

Use `mdtohtml --check -r docs/index.md` to check inside linked documents too. The usual scope and limit for `-r` apply. External URLs and image contents are skipped.

Details go to standard error and counts go to standard output. Each problem shows where it is, such as `docs/spec.md:12` (warnings during conversion show it too). Exit codes are `0` for a clean check, `1` for problems including read failures and hitting the recursion limit, and `2` for invalid arguments.

## Notes

- **Math**: KaTeX is loaded from a CDN (jsDelivr), only for documents that contain math
  - The version is pinned and SRI (tamper detection) is used, so a modified file on the CDN will not run
  - Without a network connection, math is shown as plain TeX
  - Use `--offline` when working offline, sharing files outside your organization, or avoiding external requests. KaTeX (JS, CSS, and fonts) is then embedded in the HTML, so math works anywhere and nothing is fetched from external servers. Those files become about 650 KB larger
- **Diagrams (Mermaid)**: Mermaid is loaded from a CDN (jsDelivr), only for documents that contain diagrams
  - As with math, the version is pinned and SRI is used. Without a network connection, the diagram source is shown as is
  - With `--offline`, Mermaid is embedded in the HTML, which makes those files about 5.8 MB larger
  - Mermaid runs with its strictest security setting (`securityLevel: "strict"`), so HTML and click handlers in diagram labels do not run
- **Embedding images (`-e`)**: only local images are embedded. Images referenced by URL are not
- **Transparent images in dark mode**: images with a transparent background, such as diagrams exported from draw.io, keep their transparency. Black lines and text in them can be hard to see on the dark background (the same as on GitHub). Export such images with a white background if they need to be read in dark mode
- **HTML inside Markdown**: HTML written in the Markdown (including `<script>`) is passed through unchanged. The tool assumes the Markdown was written by you or someone you trust. Check Markdown from other people before converting and opening it

## Customizing the look

### Override with `--css` (recommended)

Pass your own CSS file with `--css`. It is loaded after the built-in CSS,
so you only need to write the variables you want to change.

```css
/* company.css: for work documents */
:root {
    --color-th-bg:   #00598f;
    --color-heading: #00395c;
}
```

```bash
mdtohtml --css company.css report.md
```

- `--css` can be given more than once. Later files take precedence
- Run `mdtohtml --help-css` for the list of color variables and the main classes
- Besides variables, you can write ordinary CSS rules (for example `body { font-family: ...; }`)
- `--color-...` are the light colors. To change the dark mode colors, use the same names prefixed with `dark-`. They apply both when the OS is in dark mode and when Dark is selected with the buttons:

```css
:root {
    --dark-color-th-bg:   #1f4f6f;
    --dark-color-heading: #9fc6e6;
}
```

The main variables are listed below. All of them are in `LIGHT_VARS` (light colors) and `DARK_VARS` (dark mode colors) at the end of [src/mycss.rs](src/mycss.rs).

| Variable | Purpose |
|---|---|
| `--color-heading` | Heading text color |
| `--color-link` | Link text color |
| `--color-th-bg` | Table header background |
| `--color-inline-code-*` | Inline code colors |
| `--color-code-bg` / `--color-code-text` | Code block background and plain text color |
| `--color-checkbox` | Color of checked checkboxes |
| `--color-target-flash` | Highlight color for the heading a link jumps to |
| `--color-alert-*` | Alert colors (`note` / `tip` / `important` / `warning` / `caution`) |

### Changing the default look

Edit [src/mycss.rs](src/mycss.rs) directly and reinstall with `cargo install --path .`.
To change the color theme of code blocks, replace `"Solarized (light)"` and `"Solarized (dark)"` in [src/highlight.rs](src/highlight.rs), and adjust `--color-code-bg` / `--color-code-text` (light) and their `DARK_VARS` values (dark) in [src/mycss.rs](src/mycss.rs) to match.
