-- Project onboarding profile: desired outcome, current independent level, and weekly time budget.
-- Existing projects keep empty text and an unknown (NULL) weekly budget until the user edits them.

ALTER TABLE projects
    ADD COLUMN outcome TEXT NOT NULL DEFAULT '',
    ADD COLUMN current_level TEXT NOT NULL DEFAULT '',
    ADD COLUMN weekly_minutes INTEGER;

ALTER TABLE projects
    ADD CONSTRAINT projects_weekly_minutes_check
    CHECK (weekly_minutes IS NULL OR weekly_minutes BETWEEN 1 AND 10080);
