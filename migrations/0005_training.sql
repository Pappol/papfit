-- Plans are never changed. A new one takes over from its first day, so that earlier days keep theirs.
CREATE TABLE training_plan (
    id INTEGER PRIMARY KEY,
    starts_on TEXT NOT NULL,
    level INTEGER NOT NULL,
    season TEXT NOT NULL,
    -- A JSON list with one workout or null for each day, starting on Monday.
    week TEXT NOT NULL
) STRICT;

CREATE TABLE training_log (
    id INTEGER PRIMARY KEY,
    day TEXT NOT NULL,
    sport TEXT NOT NULL,
    status TEXT NOT NULL,
    minutes INTEGER NOT NULL,
    -- Estimated with the latest weight, or missing without one.
    kcal INTEGER,
    -- A JSON copy of the planned workout, or missing for anything else the user did.
    planned TEXT
) STRICT;

CREATE INDEX training_log_day ON training_log (day);
CREATE UNIQUE INDEX training_log_planned ON training_log (day) WHERE planned IS NOT NULL;

INSERT INTO reminder (kind, enabled, time, weekdays) VALUES ('weekly_report', 1, '19:00', '[7]');
