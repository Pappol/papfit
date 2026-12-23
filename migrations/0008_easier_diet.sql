-- A planned meal replaced on one day only.
CREATE TABLE meal_swap (
    day TEXT NOT NULL,
    meal TEXT NOT NULL,
    -- The dish fits the calories of this plan, so another plan for the day ends the swap.
    plan_id INTEGER NOT NULL,
    -- The JSON of a planned meal.
    dish TEXT NOT NULL,
    PRIMARY KEY (day, meal)
) STRICT;

-- Holds at most one row. What to buy is calculated from the plan and the swaps.
CREATE TABLE shopping_list (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    starts_on TEXT NOT NULL,
    days INTEGER NOT NULL
) STRICT;

CREATE TABLE shopping_bought (
    -- In lower case.
    food TEXT PRIMARY KEY,
    -- The JSON of how much was needed when it was ticked off. If more is needed later, the tick ends.
    amount TEXT NOT NULL
) STRICT;
