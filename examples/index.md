# mdtohtml examples

These pages are generated from the Markdown files in [examples/](https://github.com/Kz1wg/mdtohtml/tree/master/examples) by [mdtohtml](https://github.com/Kz1wg/mdtohtml).
Each set of documents links to each other, and a single command converted the whole set:

```bash
mdtohtml -r --toc examples/en/index.md
```

`-r` follows the links to other Markdown files, converts them too, and rewrites the links to `.html`, so you can click through the documents in your browser.

- [English example: Task Manager API](en/index.md)
- [日本語のサンプル：タスク管理 API](ja/index.md)

このページは、[examples/](https://github.com/Kz1wg/mdtohtml/tree/master/examples) の Markdown を [mdtohtml](https://github.com/Kz1wg/mdtohtml) で変換したものです。
互いにリンクした文書一式を、`mdtohtml -r --toc examples/ja/index.md` の 1 コマンドで変換しています。
