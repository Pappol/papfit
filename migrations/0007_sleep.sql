-- One night, stored under the day it ended on.
CREATE TABLE sleep (
    day TEXT PRIMARY KEY,
    minutes INTEGER NOT NULL,
    -- How good it felt, from 1 to 5.
    quality INTEGER NOT NULL
) STRICT;

INSERT INTO reminder (kind, enabled, time, weekdays) VALUES ('log_sleep', 1, '09:00', '[1,2,3,4,5,6,7]');
