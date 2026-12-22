CREATE TABLE weigh_in (
    day TEXT PRIMARY KEY,
    kg REAL NOT NULL
) STRICT;

-- Holds at most one row.
CREATE TABLE goal (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    height_cm REAL NOT NULL,
    target_kg REAL NOT NULL
) STRICT;
