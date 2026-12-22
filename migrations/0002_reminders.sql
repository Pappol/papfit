CREATE TABLE setting (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;

-- A browser that agreed to receive notifications.
CREATE TABLE push_device (
    endpoint TEXT PRIMARY KEY,
    p256dh TEXT NOT NULL,
    auth TEXT NOT NULL,
    -- The address Papfit was opened at, so that a notification can open it again.
    app_url TEXT NOT NULL
) STRICT;

CREATE TABLE reminder (
    kind TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL,
    time TEXT NOT NULL,
    -- A JSON list. Monday is 1 and Sunday is 7.
    weekdays TEXT NOT NULL,
    last_sent_on TEXT
) STRICT;

INSERT INTO reminder (kind, enabled, time, weekdays) VALUES ('weigh_in', 1, '07:30', '[1,3,5]');
