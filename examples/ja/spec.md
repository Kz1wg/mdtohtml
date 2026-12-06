# API 仕様

[← タスク管理 API](index.md) · [設計 →](design.md)

HTTPS の REST API です。`POST /login` 以外のリクエストには、`Authorization` ヘッダーで JWT を付けます（[認証](design.md#認証)を参照）。

## データモデル

### Task

| フィールド | 型 | 必須 | 説明 |
|---|---|---|---|
| `id` | UUID | はい | タスク ID（UUID v7。[概要](index.md#決定事項)の決定 D-1 を参照） |
| `title` | string | はい | タイトル。100 文字以内。前後の空白を取り除いてから文字数を数える[^title-length] |
| `status` | enum | はい | `todo` / `doing` / `done` / `deleted`。変えられる組み合わせは[タスクの状態](design.md#タスクの状態)を参照 |
| `assignee` | UUID | いいえ | 担当者。空なら、まだ誰も手を付けていない |
| `due` | date | いいえ | 期限（`YYYY-MM-DD`）。期限切れのタスクを取り込めるよう、過去の日付も受け付ける |
| `priority` | number | はい | 0〜100 の優先度スコア。サーバーが計算する（[優先度スコア](design.md#優先度スコア)を参照） |

### User

| フィールド | 型 | 必須 | 説明 |
|---|---|---|---|
| `id` | UUID | はい | ユーザー ID |
| `name` | string | はい | 表示名 |
| `role` | enum | はい | `admin` / `member`。削除したタスクを戻せるのは admin だけ |

## エンドポイント

| メソッド | パス | 説明 |
|---|---|---|
| `POST` | `/login` | JWT を発行する |
| `GET` | `/tasks` | タスクの一覧を取得する |
| `POST` | `/tasks` | タスクを作成する |
| `PATCH` | `/tasks/{id}` | タスクの一部を更新する |
| `DELETE` | `/tasks/{id}` | タスクを削除する（論理削除） |

### タスク一覧の取得

`GET /tasks?status=todo&assignee=<id>&cursor=<cursor>`

```bash
curl -H "Authorization: Bearer $TOKEN" \
  "https://api.example.com/tasks?status=todo&limit=20"
```

```json
{
  "tasks": [
    { "id": "01936f7e-...", "title": "仕様をレビューする", "status": "todo", "priority": 72 }
  ],
  "next_cursor": "eyJpZCI6IjAxOTM2Zjdl..."
}
```

### タスクの作成

`POST /tasks`。必須なのは `title` だけです。

```json
{ "title": "仕様をレビューする", "due": "2026-12-20" }
```

### タスクの更新

`PATCH /tasks/{id}` は、送ったフィールドだけを更新します。`status` の変更は[タスクの状態](design.md#タスクの状態)に従います。

## エラー

エラーはすべて同じ形で返します。

```json
{ "error": { "code": "not_found", "message": "タスクが見つかりません" } }
```

| ステータス | コード | 返す場面 |
|---|---|---|
| 400 | `invalid_input` | 必須の項目が無い、または長すぎる[^title-length] |
| 401 | `unauthorized` | JWT が無い、または期限切れ |
| 403 | `forbidden` | 権限が無い（member が削除したタスクを戻そうとした、など） |
| 404 | `not_found` | タスクが存在しない |
| 409 | `invalid_transition` | 許されていない状態の変更 |

[^title-length]: 文字数は、見た目の 1 文字を 1 と数えます。たとえば絵文字の 👍🏽 は、内部では 2 つの文字の組み合わせですが、1 文字と数えます。
