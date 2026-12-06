# Task Manager API

A small task management service for teams.
This set of documents is the kind of record you build up while developing with an AI assistant: what we decided, why, and what is left.

> [!NOTE]
> This is a sample project for [mdtohtml](https://github.com/Kz1wg/mdtohtml). The three documents link to each other, and `mdtohtml -r --toc index.md` converted all of them at once.

## Documents

| Document | What it covers |
|---|---|
| [API specification](spec.md) | Data model, endpoints, errors |
| [Design](design.md) | Request flow, authentication, task states, priority score |

## Goals

- Manage the team's tasks in one place
- Make the owner and the due date of every task clear
- Keep the API small enough to read in ten minutes

### Out of scope

- Gantt charts and calendar views
- Sync with external calendars

## Decisions

| ID | Decision | Reason | Status |
|---|---|---|---|
| D-1 | Use UUID v7 for every ID | Sortable by creation time, so lists need no extra index | Decided |
| D-2 | Delete tasks logically, then physically after 30 days | Accidental deletions can be undone from the admin screen | Decided |
| D-3 | Cursor-based paging for `GET /tasks` | Offset paging skips or repeats rows when tasks are added during paging | Decided |
| D-4 | Notifications by email and Slack | Not needed for the first release; see [open issues](#open-issues) | On hold |

See [Design](design.md#authentication) for why the API uses short-lived JWTs.

## Progress

- [x] Write the [API specification](spec.md)
- [x] Agree on the [task states](design.md#task-states)
- [x] Implement `POST /tasks` and `GET /tasks`
- [ ] Implement `PATCH /tasks/{id}`
- [ ] Load test with 1,000 concurrent users

## Open issues

1. **Notifications**: decide whether to send them from the API server or from a separate worker
2. **Audit log**: decide how long to keep it, and who can read it
3. **Priority score**: tune the weights in the [formula](design.md#priority-score) after a month of real data

## Change history

| Date | Change |
|---|---|
| 2026-12-01 | First version |
| 2026-12-04 | Added error format to the [specification](spec.md#errors) |
| 2026-12-06 | Added the priority score to the [design](design.md#priority-score) |
