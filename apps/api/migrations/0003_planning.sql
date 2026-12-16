-- Daily plan items.

CREATE TABLE plan_items (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  task_id uuid NOT NULL REFERENCES tasks(id),
  planned_for date NOT NULL,
  status text NOT NULL DEFAULT 'planned',
  completed_at timestamptz NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (status IN ('planned', 'done', 'cancelled')),
  CHECK (
    (status = 'done' AND completed_at IS NOT NULL)
    OR (status <> 'done' AND completed_at IS NULL)
  )
);

CREATE UNIQUE INDEX plan_items_one_planned_per_task_uq
  ON plan_items (task_id) WHERE status = 'planned';
CREATE INDEX plan_items_user_date_idx ON plan_items (user_id, planned_for, status);
