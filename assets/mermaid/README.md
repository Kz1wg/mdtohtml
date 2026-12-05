# 同梱している Mermaid

図の描画に使う [Mermaid](https://mermaid.js.org/) を、`--offline` のときに外部サーバー（CDN）に通信せずに使えるよう同梱している。
ビルド時に `src/mermaid.rs` がバイナリへ取り込み、`--offline` で図を含む文書の HTML にだけ埋め込む。
既定（`--offline` なし）では jsDelivr から読み込み、`src/mermaid.rs` の `CDN_HEAD` に書いた SRI ハッシュで改ざんを検知する。

| 項目 | 内容 |
|---|---|
| バージョン | 12.4.1 |
| 入手元 | https://registry.npmjs.org/mermaid/-/mermaid-12.4.1.tgz |
| tarball の integrity | `sha512-8uCLCSeow+N6CrNzAB54lbNFipC1DOPXZeOTeSlfvJaNUohg0A9eebmJNxs4Ik/OyEDqmF2thvyCzkwkmNnTtg==` |
| ライセンス | MIT（[LICENSE](LICENSE)）。`mermaid.min.js` に同梱されているライブラリのライセンス表記は、ファイル内のコメントに残っている |

## 同梱しているファイル

tarball の `package/` から無変更でコピーしている。

- `dist/mermaid.min.js` → `mermaid.min.js`（図の種類ごとの追加読み込みが無い、単体で動くファイル）
- `LICENSE` → `LICENSE`

## 更新するとき

1. 新しいバージョンの tarball を取得し、npm の `dist.integrity` と sha512 が一致することを確認する
2. `mermaid.min.js` と `LICENSE` を差し替え、この README のバージョンと integrity を更新する
3. `src/mermaid.rs` の `CDN_HEAD` の URL のバージョンと integrity（`openssl dgst -sha384 -binary mermaid.min.js | base64`）を更新する
4. `cargo test` で、integrity が同梱ファイルと一致すること、`</script` を含まないことを確認する
5. 矢印ラベルなどの見た目は `RENDER_SCRIPT` の `themeCSS` で調整しているので、新しいバージョンで崩れていないか図を開いて確認する
