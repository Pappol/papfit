# Migrations

Name files `0001_short_name.sql`, numbered in order. They are embedded in the binary and applied when
the server starts, after an automatic backup.

- Never edit a migration that has been released. Add a new one.
- Prefer additive changes, so that the previous version's data can always be restored.
