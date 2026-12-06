# 設計

[← タスク管理 API](index.md) · [← API 仕様](spec.md)

## タスクの作成

`POST /tasks` を受け取ったときに、サーバーが確かめること:

```mermaid
flowchart TD
    A([POST /tasks]) --> B{JWT は有効？}
    B -- いいえ --> E1[401 unauthorized]
    B -- はい --> C{title はある？}
    C -- いいえ --> E2[400 invalid_input]
    C -- はい --> D{100 文字以内？}
    D -- いいえ --> E2
    D -- はい --> P[優先度スコアを計算する]
    P --> F[(DB に保存する)]
    F --> G([201 と作成したタスク])
```

## 認証

クライアントは最初に一度ログインし、その後は有効期限の短い JWT（15 分）[^jwt-lifetime]をリクエストごとに付けます。
期限を短くすると、サーバー側でセッションを管理しなくても、トークンが漏れたときの被害を小さくできます。

[^jwt-lifetime]: 15 分なら、トークンが漏れたときの被害を抑えつつ、使っている途中で再ログインを求められることもほとんどありません。ログで再ログインが多いと分かったら、見直します。

```mermaid
sequenceDiagram
    actor U as ユーザー
    participant C as クライアント
    participant A as API サーバー
    participant D as DB

    U->>C: ログイン
    C->>A: POST /login
    A->>D: ユーザーを照会
    D-->>A: ユーザー情報
    A-->>C: JWT（15 分）
    C->>A: GET /tasks（JWT 付き）
    A->>A: JWT を検証
    alt 有効
        A->>D: タスクを検索
        D-->>A: タスク一覧
        A-->>C: 200 タスク一覧
    else 期限切れ
        A-->>C: 401 unauthorized
    end
    Note over C,A: 401 のときは、ユーザーに再ログインを促す
```

## タスクの状態

ここに無い状態の変更は、`409 invalid_transition` を返します（[エラー](spec.md#エラー)を参照）。

```mermaid
stateDiagram-v2
    [*] --> todo: 作成
    todo --> doing: 着手
    doing --> todo: 差し戻し
    doing --> done: 完了
    done --> [*]
    todo --> deleted: 削除
    doing --> deleted: 削除
    deleted --> [*]: 30 日後に物理削除
```

## データモデル

```mermaid
erDiagram
    USER ||--o{ TASK : "担当する"
    USER {
        uuid id PK
        string name
        string role
    }
    TASK {
        uuid id PK
        string title
        string status
        uuid assignee FK
        date due
        int priority
    }
```

## 優先度スコア

一覧で急ぎのタスクを先に見せるため、タスクごとに 0〜100 の優先度スコア $P$ を付けます。
期限が近づくほど大きくなり、長く放置されたタスクも少しずつ大きくなります。

$$
P = \min\left(100,\ w_d \cdot \frac{100}{1 + \max(d, 0)} + w_a \cdot \log_2(1 + a)\right)
$$

- $d$：期限までの日数（期限切れのタスクは $d = 0$ とする）
- $a$：作成からの日数
- $w_d = 0.8$、$w_a = 4$：重み[^weights]。1 か月分の実データを見てから調整する（[残っている課題](index.md#残っている課題)を参照）

たとえば、期限が明日（$d = 1$）で 7 日前に作ったタスク（$a = 7$）は、$P = 0.8 \cdot 50 + 4 \cdot 3 = 52$ になります。

[^weights]: 0.8 と 4 は仮の値です。期限の項は期限の当日に最大の 80 になり、放置の項は作成から 30 日でおよそ 20（$4 \cdot \log_2 31 \approx 19.8$）になるように決めました。

    実データを見て、期限の近いタスクより古いタスクが上に来すぎるようなら、$w_a$ を小さくします。
