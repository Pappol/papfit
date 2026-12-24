-- A random key that the app chose for something new, so that sending it twice adds it once.
ALTER TABLE extra ADD COLUMN request_key TEXT;
CREATE UNIQUE INDEX extra_request_key ON extra (request_key);
ALTER TABLE training_log ADD COLUMN request_key TEXT;
CREATE UNIQUE INDEX training_log_request_key ON training_log (request_key);
-- The plan that this one was started to undo, so that undoing it twice goes back only once.
ALTER TABLE diet_plan ADD COLUMN undoes_id INTEGER;
ALTER TABLE training_plan ADD COLUMN undoes_id INTEGER;
