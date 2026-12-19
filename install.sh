#!/bin/sh
# mdtohtml のインストーラ（macOS / Linux）
#
#   curl -fsSL https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.sh | sh
#
# GitHub Releases から OS に合った実行ファイルをダウンロードし、SHA256 を照合してから
# ~/.local/bin に置く。管理者権限は使わない。
#
# 環境変数で変えられること:
#   MDTOHTML_VERSION      入れるバージョン（例: v0.5.1）。既定は最新版
#   MDTOHTML_INSTALL_DIR  置き場所。既定は ~/.local/bin
#   MDTOHTML_BASE_URL     ダウンロード元（テスト・ミラー用）。既定は GitHub Releases
#
# メッセージは MDTOHTML_LANG・LC_ALL・LC_MESSAGES・LANG が ja で始まれば日本語、それ以外は英語
#
# 全体を main にまとめ、最後の行で呼ぶ。curl | sh で通信が途中で切れても、
# 途中までのスクリプトが実行されることはない
set -eu

REPO="Kz1wg/mdtohtml"

# ── 表示言語 ────────────────────────────────────────────────
lang_tag="${MDTOHTML_LANG:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}"
case "$lang_tag" in
    ja* | JA*) JA=1 ;;
    *)         JA=0 ;;
esac

# msg "日本語" "English": 表示言語に合わせて 1 行出す
msg() {
    if [ "$JA" = 1 ]; then printf '%s\n' "$1"; else printf '%s\n' "$2"; fi
}

# err "日本語" "English": エラーを出して終了する
err() {
    if [ "$JA" = 1 ]; then printf 'エラー: %s\n' "$1" >&2; else printf 'Error: %s\n' "$2" >&2; fi
    exit 1
}

need() {
    command -v "$1" >/dev/null 2>&1 ||
        err "$1 が見つかりません。インストールしてから再実行してください" "$1 not found. Install it and run this again"
}

main() {
VERSION="${MDTOHTML_VERSION:-latest}"
# v を省いた指定（0.7.0）も受け付ける
case "$VERSION" in
    latest | v*) ;;
    *) VERSION="v$VERSION" ;;
esac
INSTALL_DIR="${MDTOHTML_INSTALL_DIR:-$HOME/.local/bin}"

# ── 対象の判定 ──────────────────────────────────────────────
os="$(uname -s)"
arch="$(uname -m)"
# Apple Silicon（M チップ）の Mac で、Rosetta 経由のターミナルから実行すると x86_64 と報告される。
# その場合も Apple Silicon 版を入れる
if [ "$os/$arch" = "Darwin/x86_64" ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = "1" ]; then
    arch="arm64"
fi
case "$os/$arch" in
    Darwin/arm64 | Darwin/aarch64) target="aarch64-apple-darwin" ;;
    Darwin/x86_64)                 target="x86_64-apple-darwin" ;;
    Linux/x86_64 | Linux/amd64)    target="x86_64-unknown-linux-gnu" ;;
    Linux/aarch64 | Linux/arm64)   target="aarch64-unknown-linux-gnu" ;;
    *) err "この環境（$os / ${arch}）向けの実行ファイルはありません。Rust を入れていれば、cargo install mdtohtml-cli でインストールできます" \
           "No prebuilt binary for this system ($os / $arch). If you have Rust, install it with: cargo install mdtohtml-cli" ;;
esac
# Linux 版は glibc 向け。Alpine など musl の Linux では動かない
if [ "$os" = Linux ] && ldd --version 2>&1 | grep -qi musl; then
    err "musl の Linux（Alpine など）向けの実行ファイルはありません。Rust を入れていれば、cargo install mdtohtml-cli でインストールできます" \
        "No prebuilt binary for Linux with musl (Alpine and others). If you have Rust, install it with: cargo install mdtohtml-cli"
fi

if [ -n "${MDTOHTML_BASE_URL:-}" ]; then
    base="$MDTOHTML_BASE_URL"
elif [ "$VERSION" = "latest" ]; then
    base="https://github.com/$REPO/releases/latest/download"
else
    base="https://github.com/$REPO/releases/download/$VERSION"
fi

need curl
need tar
if command -v sha256sum >/dev/null 2>&1; then
    sha256() { sha256sum "$1" | cut -d ' ' -f 1; }
elif command -v shasum >/dev/null 2>&1; then
    sha256() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
else
    err "sha256sum または shasum が見つかりません" "sha256sum or shasum not found"
fi

archive="mdtohtml-$target.tar.gz"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/mdtohtml.XXXXXX")"
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT
trap 'exit 130' INT TERM

# ── ダウンロードと照合 ──────────────────────────────────────
msg "ダウンロードしています: ${archive}（${VERSION}）" "Downloading $archive ($VERSION)"
curl -fsSL "$base/$archive" -o "$tmp/$archive" ||
    err "ダウンロードに失敗しました: $base/$archive" "Download failed: $base/$archive"
curl -fsSL "$base/SHA256SUMS.txt" -o "$tmp/SHA256SUMS.txt" ||
    err "チェックサムのダウンロードに失敗しました: $base/SHA256SUMS.txt" "Failed to download checksums: $base/SHA256SUMS.txt"

expected="$(awk -v f="$archive" '$2 == f || $2 == "*" f { print $1 }' "$tmp/SHA256SUMS.txt")"
[ -n "$expected" ] || err "SHA256SUMS.txt に $archive がありません" "$archive is not listed in SHA256SUMS.txt"
actual="$(sha256 "$tmp/$archive")"
[ "$expected" = "$actual" ] ||
    err "SHA256 が一致しません。ダウンロードしたファイルが壊れているか、改ざんされている可能性があります" \
        "SHA256 mismatch. The download is corrupted or has been tampered with"

# ── 配置 ────────────────────────────────────────────────────
tar -xzf "$tmp/$archive" -C "$tmp"
mkdir -p "$INSTALL_DIR"
cp "$tmp/mdtohtml-$target/mdtohtml" "$INSTALL_DIR/mdtohtml.tmp"
chmod 755 "$INSTALL_DIR/mdtohtml.tmp"
mv -f "$INSTALL_DIR/mdtohtml.tmp" "$INSTALL_DIR/mdtohtml"

# 置いた実行ファイルが、この環境で本当に動くか確かめる。標準エラー出力は、動かなかったとき
# （glibc が足りないなど）だけ見せる（動いたときの PATH 上の重なりの注意は、下で詳しく出す）
"$INSTALL_DIR/mdtohtml" --version 2>"$tmp/version.err" || {
    cat "$tmp/version.err" >&2
    err "$INSTALL_DIR/mdtohtml を置きましたが、この環境では動きませんでした。Rust を入れていれば、cargo install mdtohtml-cli でインストールできます" \
        "Installed $INSTALL_DIR/mdtohtml, but it does not run on this system. If you have Rust, install it with: cargo install mdtohtml-cli"
}
msg "インストールしました: $INSTALL_DIR/mdtohtml" "Installed: $INSTALL_DIR/mdtohtml"

# ── ほかの場所の mdtohtml ───────────────────────────────────
# cargo install などで、PATH 上のほかの場所にも mdtohtml があると、PATH で先にあるほうが
# 使われる。片方だけ更新すると古い版が動き続けるので、知らせる（消すかどうかは利用者が決める）
first=""
others=""
old_ifs=$IFS
IFS=:
set -f
for dir in $PATH; do
    f="${dir:-.}/mdtohtml"
    [ -f "$f" ] && [ -x "$f" ] || continue
    [ -n "$first" ] || first="$f"
    [ "$f" -ef "$INSTALL_DIR/mdtohtml" ] && continue
    case "$others" in *"$f
"*) continue ;; esac
    others="$others$f
"
done
set +f
IFS=$old_ifs
if [ -n "$others" ]; then
    echo
    if [ -n "$first" ] && ! [ "$first" -ef "$INSTALL_DIR/mdtohtml" ]; then
        msg "注意: PATH で先にある $first が使われます（いま入れたものではありません）。" \
            "Note: $first comes earlier on your PATH, so it is used instead of the one just installed."
    else
        msg "注意: PATH 上のほかの場所にも mdtohtml があります（使われるのは、いま入れたものです）。" \
            "Note: there are other copies of mdtohtml on your PATH (the one just installed is used)."
    fi
    printf '%s' "$others" | while IFS= read -r f; do
        echo "  $f"
    done
    msg "片方だけ更新すると古い版が動き続けます。使わないほうを削除してください。それぞれの入れ方と削除のしかたは次で確かめられます:" \
        "Updating only one of them leaves the old version running. Remove the ones you do not use. To see how each was installed and how to remove it, run:"
    echo "  \"$INSTALL_DIR/mdtohtml\" --install-info"
fi

case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        echo
        msg "$INSTALL_DIR が PATH に入っていません。シェルの設定ファイル（~/.zshrc、~/.bashrc など）に次の行を追加してください:" \
            "$INSTALL_DIR is not on your PATH. Add this line to your shell profile (~/.zshrc, ~/.bashrc, ...):"
        echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
        ;;
esac
echo
msg "使い方: mdtohtml --help" "Usage: mdtohtml --help"
}

main "$@"
