# mdtohtml

English | [日本語](README.ja.md)

A command-line tool that converts Markdown into clean, readable HTML.
The CSS is embedded in the output, so each generated file can be opened directly in a browser.

> Messages and `--help` output are in Japanese.

## Installation

### Prebuilt binaries (no Rust needed)

Download the zip for your OS from [Releases](https://github.com/Kz1wg/mdtohtml/releases) and extract it.

| OS | File |
|---|---|
| Windows | `mdtohtml-x86_64-pc-windows-msvc.zip` |
| macOS (Apple Silicon) | `mdtohtml-aarch64-apple-darwin.zip` |
| macOS (Intel) | `mdtohtml-x86_64-apple-darwin.zip` |
| Linux | `mdtohtml-x86_64-unknown-linux-gnu.zip` |

Put the extracted `mdtohtml` (`mdtohtml.exe` on Windows) in a folder on your PATH.

- **Windows**: if SmartScreen shows a warning the first time, choose "More info" → "Run anyway".
- **macOS**: the binary is not signed. If it is blocked, run `xattr -d com.apple.quarantine mdtohtml`.

### Build from source

```bash
cargo install --path .
```

After installing, you can run `mdtohtml` from any directory.
To try it without installing, run something like `cargo run -- test.markdown` in the project directory.

## Usage

```bash
mdtohtml README.md                  # generates README.html
mdtohtml a.md b.md docs/*.md        # convert several files at once
mdtohtml -r index.md                # also convert the Markdown files it links to
mdtohtml -e report.md               # embed images so the HTML is a single shareable file
mdtohtml --toc spec.md              # add a table of contents
mdtohtml -e --offline report.md     # a fully self-contained HTML file with no external requests
```

The HTML file is written next to the source file, with the extension changed to `.html`.
An existing HTML file with the same name is overwritten.
Supported extensions are `.md`, `.markdown`, and `.mdown`.

## Options

| Option | Description |
|---|---|
| `-e`, `--embed-images` | Embed local images into the HTML as base64 |
| `--width <WIDTH>` | Maximum width of the body text (default `800px`). A plain number is treated as px; values such as `90%` or `60em` also work |
| `--table-scale <RATIO>` | How far tables may extend beyond the body width (default `1.2`, range 1.0–3.0) |
| `-l`, `--md-links` | Rewrite links to Markdown files so they point to the `.html` files |
| `-r`, `--recursive` | Also convert the Markdown files that are linked to (implies `-l`) |
| `--css <FILE>` | Load an extra CSS file to override colors and other styles (can be repeated) |
| `--toc` | Add a table of contents built from `##` and `###` headings |
| `--offline` | Embed KaTeX (used for math) and Mermaid (used for diagrams) in the HTML so the file makes no external requests |
| `-h`, `--help` | Show help |
| `-V`, `--version` | Show version |

## Supported Markdown

- Tables (GFM), strikethrough, and task lists (`- [x]`)
- Syntax highlighting in code blocks (Rust, Python, JavaScript, Bash, and more)
- Math: `$...$` (inline) and `$$...$$` (block), rendered with KaTeX
- Diagrams: ` ```mermaid ` code blocks are drawn with [Mermaid](https://mermaid.js.org/) (flowcharts, sequence diagrams, state diagrams, ER diagrams, Gantt charts, and more)
- Automatic heading ids, using the same rules as GitHub
  - Examples: `## Getting Started` → `#getting-started`, `## 設定方法` → `#設定方法`
  - Duplicate headings get `-1`, `-2`, and so on
  - To set an id yourself, write `## Heading {#custom-id}`

## Display

- **Tables**: a table with a lot of content extends beyond the body text, up to 1.2 times its width. Anything wider scrolls horizontally inside the table
- **Short columns**: columns that only hold short values, such as IDs or statuses, stay on one line instead of wrapping
- **Heading links**: when a `#heading` link is followed, the target heading is briefly highlighted
- **Printing**: colors such as checkbox fills are kept when printing
- **Table of contents (`--toc`)**: a table of contents of the `##` and `###` headings is placed right after the first `#` heading
  - When there is room to the left of the body text, it stays fixed on the left and highlights the section you are reading
  - On narrow screens and when printing, it is shown in a box above the body text

## Link conversion (`-l` / `-r`)

With `-l`, a link such as `[Design](design.md#overview)` becomes `design.html#overview`.

- External URLs, `mailto:`, in-page links (`#...`), and links to non-Markdown files are left unchanged
- If the linked Markdown file does not exist, a warning is shown and the link keeps its `.md` extension

With `-r`, the linked Markdown files are converted too.

- Only files under the folder of the file you specified are followed
  - Links to files outside that folder are not converted and keep their `.md` extension
  - If a matching `.html` file already exists, the link points to it instead
- Each file is converted only once, so circular links do not cause loops
- At most 30 files are converted in one run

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
- Besides variables, you can write ordinary CSS rules (for example `body { font-family: ...; }`)

The main variables are listed below. All of them are in `:root { ... }` at the top of [src/mycss.rs](src/mycss.rs).

| Variable | Purpose |
|---|---|
| `--color-heading` | Heading text color |
| `--color-link` | Link text color |
| `--color-th-bg` | Table header background |
| `--color-inline-code-*` | Inline code colors |
| `--color-checkbox` | Color of checked checkboxes |
| `--color-target-flash` | Highlight color for the heading a link jumps to |

### Changing the default look

Edit [src/mycss.rs](src/mycss.rs) directly and reinstall with `cargo install --path .`.
To change the color theme of code blocks, replace `"Solarized (light)"` in [src/highlight.rs](src/highlight.rs).
