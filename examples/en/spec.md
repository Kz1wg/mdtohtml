# API specification

[← Task Manager API](index.md) · [Design →](design.md)

A REST API over HTTPS. Every request except `POST /login` needs a JWT in the `Authorization` header (see [Authentication](design.md#authentication)).

## Data model

### Task

| Field | Type | Required | Description |
|---|---|---|---|
| `id` | UUID | yes | Task ID (UUID v7, see decision D-1 in the [overview](index.md#decisions)) |
| `title` | string | yes | Title, up to 100 characters. Leading and trailing spaces are removed before the length check[^title-length] |
| `status` | enum | yes | `todo` / `doing` / `done` / `deleted`. See [task states](design.md#task-states) for the allowed changes |
| `assignee` | UUID | no | The user who owns the task. Empty means nobody has picked it up yet |
| `due` | date | no | Due date in `YYYY-MM-DD`. Past dates are allowed so that overdue tasks can be imported |
| `priority` | number | yes | Priority score from 0 to 100, calculated by the server (see [Priority score](design.md#priority-score)) |

### User

| Field | Type | Required | Description |
|---|---|---|---|
| `id` | UUID | yes | User ID |
| `name` | string | yes | Display name |
| `role` | enum | yes | `admin` / `member`. Only admins can restore deleted tasks |

## Endpoints

| Method | Path | Description |
|---|---|---|
| `POST` | `/login` | Get a JWT |
| `GET` | `/tasks` | List tasks |
| `POST` | `/tasks` | Create a task |
| `PATCH` | `/tasks/{id}` | Update some fields of a task |
| `DELETE` | `/tasks/{id}` | Delete a task (logically) |

### List tasks

`GET /tasks?status=todo&assignee=<id>&cursor=<cursor>`

```bash
curl -H "Authorization: Bearer $TOKEN" \
  "https://api.example.com/tasks?status=todo&limit=20"
```

```json
{
  "tasks": [
    { "id": "01936f7e-...", "title": "Review the spec", "status": "todo", "priority": 72 }
  ],
  "next_cursor": "eyJpZCI6IjAxOTM2Zjdl..."
}
```

### Create a task

`POST /tasks`. Only `title` is required.

```json
{ "title": "Review the spec", "due": "2026-12-20" }
```

### Update a task

`PATCH /tasks/{id}` updates only the fields you send. Changing `status` must follow the [task states](design.md#task-states).

## Errors

Every error has the same shape:

```json
{ "error": { "code": "not_found", "message": "Task not found" } }
```

| Status | Code | When |
|---|---|---|
| 400 | `invalid_input` | A field is missing or too long[^title-length] |
| 401 | `unauthorized` | The JWT is missing or expired |
| 403 | `forbidden` | The user may not do this (for example, a member restoring a task) |
| 404 | `not_found` | The task does not exist |
| 409 | `invalid_transition` | The status change is not allowed |

[^title-length]: Length counts what a reader sees as one character. For example, the emoji 👍🏽 is made of two code points but counts as one character.
