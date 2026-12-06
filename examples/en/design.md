# Design

[← Task Manager API](index.md) · [← API specification](spec.md)

## Creating a task

What the server checks when it receives `POST /tasks`:

```mermaid
flowchart TD
    A([POST /tasks]) --> B{Valid JWT?}
    B -- no --> E1[401 unauthorized]
    B -- yes --> C{title present?}
    C -- no --> E2[400 invalid_input]
    C -- yes --> D{100 characters or less?}
    D -- no --> E2
    D -- yes --> P[Calculate priority score]
    P --> F[(Save to the database)]
    F --> G([201 with the new task])
```

## Authentication

The client logs in once and then sends a short-lived JWT (15 minutes)[^jwt-lifetime] with each request.
Short lifetimes keep the damage small if a token leaks, without a server-side session store.

[^jwt-lifetime]: 15 minutes is short enough to limit the damage of a leaked token, and long enough that people rarely have to log in again while using the app. If the logs show frequent re-logins, we will revisit it.

```mermaid
sequenceDiagram
    actor U as User
    participant C as Client
    participant A as API server
    participant D as Database

    U->>C: Log in
    C->>A: POST /login
    A->>D: Look up the user
    D-->>A: User
    A-->>C: JWT (15 minutes)
    C->>A: GET /tasks with the JWT
    A->>A: Verify the JWT
    alt valid
        A->>D: Find tasks
        D-->>A: Tasks
        A-->>C: 200 tasks
    else expired
        A-->>C: 401 unauthorized
    end
    Note over C,A: On 401, the client asks the user to log in again
```

## Task states

Status changes that are not shown here return `409 invalid_transition` (see [Errors](spec.md#errors)).

```mermaid
stateDiagram-v2
    [*] --> todo: create
    todo --> doing: start
    doing --> todo: send back
    doing --> done: finish
    done --> [*]
    todo --> deleted: delete
    doing --> deleted: delete
    deleted --> [*]: removed after 30 days
```

## Data model

```mermaid
erDiagram
    USER ||--o{ TASK : "is assigned"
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

## Priority score

Each task gets a priority score $P$ from 0 to 100, so that lists can show the most urgent tasks first.
It grows as the due date gets closer, and grows a little for tasks that have waited a long time:

$$
P = \min\left(100,\ w_d \cdot \frac{100}{1 + \max(d, 0)} + w_a \cdot \log_2(1 + a)\right)
$$

- $d$: days until the due date (overdue tasks use $d = 0$)
- $a$: days since the task was created
- $w_d = 0.8$, $w_a = 4$: weights[^weights], to be tuned after a month of real data (see [open issues](index.md#open-issues))

For example, a task due tomorrow ($d = 1$) created 7 days ago ($a = 7$) gets $P = 0.8 \cdot 50 + 4 \cdot 3 = 52$.

[^weights]: 0.8 and 4 are first guesses. The due-date term peaks at 80 on the due date, and the age term reaches about 20 after 30 days ($4 \cdot \log_2 31 \approx 19.8$).

    If the real data shows old tasks pushing ahead of tasks that are due soon, we will lower $w_a$.
