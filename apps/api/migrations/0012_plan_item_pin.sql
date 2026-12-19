-- A manually selected main task for a learning day. Pinning is exclusive per
-- user and day among planned items; completed, cancelled or moved items lose
-- their pin.
ALTER TABLE plan_items ADD COLUMN pinned_at TIMESTAMPTZ;

CREATE UNIQUE INDEX plan_items_one_pinned_per_day_uq
    ON plan_items (user_id, planned_for)
    WHERE status = 'planned' AND pinned_at IS NOT NULL;
