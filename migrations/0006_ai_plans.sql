-- Why an AI model wrote this plan, shown to the user. Missing for standard plans.
ALTER TABLE diet_plan ADD COLUMN reason TEXT;
ALTER TABLE training_plan ADD COLUMN reason TEXT;
-- The plan that undoing this one brings back.
ALTER TABLE diet_plan ADD COLUMN undo_id INTEGER;
ALTER TABLE training_plan ADD COLUMN undo_id INTEGER;
