# Sigaji database migration

The application uses MySQL and stores its connection URL in the untracked `.env` file. The
tracked `.env.example` contains placeholders only. The imported dump is kept outside this Git
repository at `/mnt/project/fouf9972_sigaji.sql` and must not be committed or shared publicly.

## Schema

The Laravel Rust migrations create the eight Sigaji tables from the dump. Framework migrations
also create sessions, cache, and queue tables. `users` follows the dump's columns and constraints;
`units` runs first because users reference it. The `database-mysql` framework feature is enabled.

## Data restored on this VPS

The dump was restored into the new local database `penggajian`. The application account is
restricted to `penggajian.*` on `127.0.0.1`; its credential is stored only in `.env`.

| Table | Rows |
| --- | ---: |
| `absensi` | 10,281 |
| `activity_logs` | 14,367 |
| `master_gaji` | 65 |
| `penggajian` | 370 |
| `shift_rules` | 0 |
| `subscription_requests` | 9 |
| `units` | 5 |
| `users` | 116 |

All 156 INSERT batches completed. The import used a session-only empty `sql_mode` to preserve
the legacy zero timestamp values. The application connection retains MySQL's normal SQL mode.

## Local commands

```sh
cargo check
laravel migrate
```

The current application slice includes login, unit-scoped dashboard totals, read-only lists for
employees, attendance, and payroll, manual attendance creation, payroll generation, and Rust payroll
and attendance calculation modules. Attendance imports, record edits and deletes, user and unit
management, settings, subscriptions, uploads, reports, and the rest of the frontend are still being
ported.
