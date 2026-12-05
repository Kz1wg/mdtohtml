# 同梱している KaTeX

数式の描画に使う [KaTeX](https://katex.org/) を、`--offline` のときに外部サーバー（CDN）に通信せずに使えるよう同梱している。
ビルド時に `src/katex.rs` がバイナリへ取り込み、`--offline` で数式を含む文書の HTML にだけ埋め込む（フォントは data URI にする）。
既定（`--offline` なし）では jsDelivr から読み込み、`src/katex.rs` の `CDN_HEAD` に書いた SRI ハッシュで改ざんを検知する。

| 項目 | 内容 |
|---|---|
| バージョン | 0.16.11 |
| 入手元 | https://registry.npmjs.org/katex/-/katex-0.16.11.tgz |
| tarball の integrity | `sha512-RQrI8rlHY92OLf3rho/Ts8i/XvjgguEjOkO1BEXcU3N8BqPpSzBNwV/G0Ukr+P/l3ivvJUE/Fa/CwbS6HesGNQ==` |
| ライセンス | MIT（[LICENSE](LICENSE)） |

## 同梱しているファイル

tarball の `package/` から無変更でコピーしている。

- `dist/katex.min.js` → `katex.min.js`
- `dist/katex.min.css` → `katex.min.css`
- `dist/fonts/*.woff2` → `fonts/`（woff / ttf は不要なので入れていない）
- `LICENSE` → `LICENSE`

## 更新するとき

1. 新しいバージョンの tarball を取得し、npm の `dist.integrity` と sha512 が一致することを確認する
2. 上のファイルを差し替え、この README のバージョンと integrity を更新する
3. フォントの増減があれば `src/katex.rs` の `FONTS` を合わせる
4. `src/katex.rs` の `CDN_HEAD` の URL のバージョンと integrity（`openssl dgst -sha384 -binary <file> | base64`）を更新する
5. `cargo test` で、フォント参照がすべて置き換わっていること、integrity が同梱ファイルと一致することを確認する
