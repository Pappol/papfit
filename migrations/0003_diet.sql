-- Holds at most one row. The height is stored with the goal.
CREATE TABLE body (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    sex TEXT NOT NULL,
    birth_year INTEGER NOT NULL,
    activity TEXT NOT NULL
) STRICT;

-- Plans are never changed. A new one takes over from its first day, so that earlier days keep theirs.
CREATE TABLE diet_plan (
    id INTEGER PRIMARY KEY,
    starts_on TEXT NOT NULL,
    target_kcal INTEGER NOT NULL,
    -- A JSON list with the meals of each day, starting on Monday.
    week TEXT NOT NULL
) STRICT;

CREATE TABLE meal_log (
    day TEXT NOT NULL,
    meal TEXT NOT NULL,
    status TEXT NOT NULL,
    -- A JSON copy of the planned meal, so that a new plan does not change the past.
    planned TEXT NOT NULL,
    PRIMARY KEY (day, meal)
) STRICT;

-- Anything eaten outside the plan.
CREATE TABLE extra (
    id INTEGER PRIMARY KEY,
    day TEXT NOT NULL,
    name TEXT,
    kcal INTEGER NOT NULL
) STRICT;

CREATE INDEX extra_day ON extra (day);

INSERT INTO reminder (kind, enabled, time, weekdays) VALUES ('log_meals', 1, '21:00', '[1,2,3,4,5,6,7]');
