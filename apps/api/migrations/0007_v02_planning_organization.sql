-- V0.2: planning and organization.
-- Extends projects/stages/goals/tasks, adds templates, dependencies, availability,
-- goal criteria, focus sessions, planning events, search tags and built-in templates.

-- Goals: replace V0.1 progress_mode/manual_percent with criterion types while keeping
-- the legacy percentage column as an internal migration record.
DO $$
DECLARE
  constraint_row record;
BEGIN
  FOR constraint_row IN
    SELECT conname
    FROM pg_constraint
    WHERE conrelid = 'goals'::regclass AND contype = 'c'
  LOOP
    EXECUTE format('ALTER TABLE goals DROP CONSTRAINT %I', constraint_row.conname);
  END LOOP;
END $$;

ALTER TABLE goals RENAME COLUMN progress_mode TO criterion_type;
ALTER TABLE goals RENAME COLUMN manual_percent TO legacy_manual_percent;
UPDATE goals
SET criterion_type = CASE criterion_type
  WHEN 'task_count' THEN 'checklist'
  WHEN 'manual_percent' THEN 'artifact'
  ELSE criterion_type
END;
ALTER TABLE goals ALTER COLUMN criterion_type SET DEFAULT 'checklist';
ALTER TABLE goals
  ADD COLUMN priority smallint NULL,
  ADD COLUMN is_required boolean NOT NULL DEFAULT true,
  ADD COLUMN weight double precision NOT NULL DEFAULT 1,
  ADD COLUMN due_date date NULL,
  ADD COLUMN target_value double precision NULL,
  ADD COLUMN current_value double precision NULL,
  ADD COLUMN unit text NULL,
  ADD COLUMN completed_at timestamptz NULL,
  ADD COLUMN completion_snapshot jsonb NULL;

ALTER TABLE goals
  ADD CONSTRAINT goals_criterion_type_check
    CHECK (criterion_type IN ('checklist', 'quantity', 'exam', 'artifact', 'mastery', 'ai_judgment')),
  ADD CONSTRAINT goals_title_check
    CHECK (char_length(btrim(title)) BETWEEN 1 AND 200),
  ADD CONSTRAINT goals_priority_check
    CHECK (priority IS NULL OR priority BETWEEN 1 AND 5),
  ADD CONSTRAINT goals_weight_check
    CHECK (weight > 0),
  ADD CONSTRAINT goals_legacy_percent_check
    CHECK (legacy_manual_percent IS NULL OR legacy_manual_percent BETWEEN 0 AND 100),
  ADD CONSTRAINT goals_parent_not_self_check
    CHECK (parent_goal_id IS NULL OR parent_goal_id <> id),
  ADD CONSTRAINT goals_parent_or_stage_check
    CHECK (parent_goal_id IS NULL OR stage_id IS NULL),
  ADD CONSTRAINT goals_quantity_values_check
    CHECK (
      (criterion_type = 'quantity' AND target_value IS NOT NULL AND target_value > 0)
      OR (
        criterion_type <> 'quantity'
        AND target_value IS NULL
        AND current_value IS NULL
        AND unit IS NULL
      )
    ),
  ADD CONSTRAINT goals_current_value_check
    CHECK (current_value IS NULL OR current_value >= 0);

CREATE INDEX goals_stage_idx ON goals (stage_id);
CREATE INDEX goals_criterion_type_idx ON goals (criterion_type);

-- Stages become first-class; project details will use them in V0.2.
ALTER TABLE stages
  ADD COLUMN description text NOT NULL DEFAULT '',
  ADD COLUMN start_date date NULL,
  ADD COLUMN due_date date NULL,
  ADD COLUMN priority smallint NULL,
  ADD COLUMN is_required boolean NOT NULL DEFAULT true,
  ADD COLUMN weight double precision NOT NULL DEFAULT 1;

ALTER TABLE stages
  ADD CONSTRAINT stages_description_check
    CHECK (char_length(description) <= 2000),
  ADD CONSTRAINT stages_priority_check
    CHECK (priority IS NULL OR priority BETWEEN 1 AND 5),
  ADD CONSTRAINT stages_weight_check
    CHECK (weight > 0);

-- Tasks: priority, estimates, buffers, split history.
ALTER TABLE tasks
  ADD COLUMN priority smallint NULL,
  ADD COLUMN estimated_minutes integer NULL,
  ADD COLUMN buffer_minutes integer NOT NULL DEFAULT 0,
  ADD COLUMN is_required boolean NOT NULL DEFAULT true,
  ADD COLUMN weight double precision NOT NULL DEFAULT 1,
  ADD COLUMN split_at timestamptz NULL,
  ADD COLUMN split_from_task_id uuid NULL REFERENCES tasks(id);

ALTER TABLE tasks
  ADD CONSTRAINT tasks_priority_check
    CHECK (priority IS NULL OR priority BETWEEN 1 AND 5),
  ADD CONSTRAINT tasks_estimate_check
    CHECK (estimated_minutes IS NULL OR estimated_minutes > 0),
  ADD CONSTRAINT tasks_buffer_check
    CHECK (buffer_minutes >= 0),
  ADD CONSTRAINT tasks_weight_check
    CHECK (weight > 0),
  ADD CONSTRAINT tasks_split_from_not_self_check
    CHECK (split_from_task_id IS NULL OR split_from_task_id <> id);

CREATE INDEX tasks_split_from_idx ON tasks (split_from_task_id);

-- Projects: type, dates, priority and roll-up metadata. Template columns are
-- added after template tables are created below.
ALTER TABLE projects
  ADD COLUMN project_type text NOT NULL DEFAULT 'other',
  ADD COLUMN start_date date NULL,
  ADD COLUMN due_date date NULL,
  ADD COLUMN priority smallint NULL,
  ADD COLUMN is_required boolean NOT NULL DEFAULT true,
  ADD COLUMN weight double precision NOT NULL DEFAULT 1;

ALTER TABLE projects
  ADD CONSTRAINT projects_project_type_check
    CHECK (project_type IN ('exam', 'skill', 'short_term', 'other')),
  ADD CONSTRAINT projects_priority_check
    CHECK (priority IS NULL OR priority BETWEEN 1 AND 5),
  ADD CONSTRAINT projects_weight_check
    CHECK (weight > 0),
  ADD CONSTRAINT projects_parent_not_self_check
    CHECK (parent_project_id IS NULL OR parent_project_id <> id);

-- Account-level weekly availability: weekday 0 = Monday ... 6 = Sunday.
CREATE TABLE account_availability (
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  weekday smallint NOT NULL,
  minutes smallint NOT NULL,
  PRIMARY KEY (user_id, weekday),
  CHECK (weekday BETWEEN 0 AND 6),
  CHECK (minutes BETWEEN 0 AND 1440)
);

-- Goal criterion supporting records.
CREATE TABLE goal_checklist_items (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  goal_id uuid NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
  title text NOT NULL,
  is_required boolean NOT NULL DEFAULT true,
  weight double precision NOT NULL DEFAULT 1,
  done boolean NOT NULL DEFAULT false,
  position integer NOT NULL DEFAULT 0,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 200),
  CHECK (weight > 0)
);

CREATE INDEX goal_checklist_items_goal_idx ON goal_checklist_items (goal_id, position, created_at);

CREATE TABLE goal_exam_attempts (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  goal_id uuid NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
  title text NOT NULL DEFAULT '',
  score_percent double precision NULL,
  passed boolean NOT NULL,
  taken_on date NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(title) <= 120),
  CHECK (score_percent IS NULL OR (score_percent BETWEEN 0 AND 100))
);

CREATE INDEX goal_exam_attempts_goal_idx
  ON goal_exam_attempts (goal_id, taken_on DESC, created_at DESC);

CREATE TABLE goal_checkpoints (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  goal_id uuid NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
  title text NOT NULL,
  due_date date NULL,
  note text NOT NULL DEFAULT '',
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 120)
);

CREATE INDEX goal_checkpoints_goal_idx ON goal_checkpoints (goal_id, due_date NULLS LAST, created_at);

CREATE TABLE goal_events (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  goal_id uuid NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
  event_type text NOT NULL,
  payload jsonb NOT NULL DEFAULT '{}'::jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK (event_type IN ('created', 'criterion_updated', 'weight_updated', 'completed', 'reopened'))
);

CREATE INDEX goal_events_goal_idx ON goal_events (goal_id, created_at ASC);

-- Dependencies between tasks in the same project (enforced by the service).
CREATE TABLE task_dependencies (
  task_id uuid NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  depends_on_task_id uuid NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (task_id, depends_on_task_id),
  CHECK (task_id <> depends_on_task_id)
);

CREATE INDEX task_dependencies_depends_on_idx ON task_dependencies (depends_on_task_id);

-- Plan item history is the source for plan-adjustment metrics and future reviews.
CREATE TABLE plan_item_events (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  plan_item_id uuid NOT NULL REFERENCES plan_items(id) ON DELETE CASCADE,
  task_id uuid NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  event_type text NOT NULL,
  from_date date NULL,
  to_date date NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK (event_type IN ('created', 'rescheduled', 'cancelled', 'completed'))
);

CREATE UNIQUE INDEX plan_item_events_one_created_uq
  ON plan_item_events (plan_item_id) WHERE event_type = 'created';
CREATE INDEX plan_item_events_user_type_created_idx
  ON plan_item_events (user_id, event_type, created_at);
CREATE INDEX plan_item_events_plan_item_idx ON plan_item_events (plan_item_id);

-- Backfill plan event history for V0.1 data. A V0.1 plan item has no events yet.
INSERT INTO plan_item_events
  (id, user_id, plan_item_id, task_id, event_type, from_date, to_date, created_at)
SELECT gen_random_uuid(), pi.user_id, pi.id, pi.task_id, 'created', NULL, pi.planned_for, pi.created_at
FROM plan_items pi;

INSERT INTO plan_item_events
  (id, user_id, plan_item_id, task_id, event_type, from_date, to_date, created_at)
SELECT gen_random_uuid(), pi.user_id, pi.id, pi.task_id, 'cancelled', pi.planned_for, NULL, pi.updated_at
FROM plan_items pi
WHERE pi.status = 'cancelled';

INSERT INTO plan_item_events
  (id, user_id, plan_item_id, task_id, event_type, from_date, to_date, created_at)
SELECT gen_random_uuid(), pi.user_id, pi.id, pi.task_id, 'completed', pi.planned_for, NULL, pi.completed_at
FROM plan_items pi
WHERE pi.status = 'done';

-- Focus sessions (timer / pomodoro). Unique running session per account.
CREATE TABLE focus_sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  task_id uuid NOT NULL REFERENCES tasks(id),
  mode text NOT NULL DEFAULT 'timer',
  status text NOT NULL DEFAULT 'running',
  started_at timestamptz NOT NULL DEFAULT now(),
  ended_at timestamptz NULL,
  minutes integer NULL,
  record_id uuid NULL REFERENCES record_sessions(id),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (mode IN ('timer', 'pomodoro')),
  CHECK (status IN ('running', 'completed', 'cancelled')),
  CHECK (
    (status = 'running' AND ended_at IS NULL AND minutes IS NULL)
    OR (status = 'completed' AND ended_at IS NOT NULL AND minutes IS NOT NULL AND minutes > 0)
    OR (status = 'cancelled' AND ended_at IS NOT NULL AND minutes IS NULL)
  )
);

CREATE UNIQUE INDEX focus_sessions_one_running_per_user_uq
  ON focus_sessions (user_id) WHERE status = 'running';
CREATE INDEX focus_sessions_task_idx ON focus_sessions (task_id, status);
CREATE INDEX focus_sessions_user_started_idx ON focus_sessions (user_id, started_at DESC);

-- Project templates: built-ins have user_id NULL and are read-only. Editing a
-- user template creates a new version; the current row stores the latest copy.
CREATE TABLE project_templates (
  id uuid PRIMARY KEY,
  user_id uuid NULL REFERENCES users(id),
  is_builtin boolean NOT NULL DEFAULT false,
  name text NOT NULL,
  description text NOT NULL DEFAULT '',
  project_type text NOT NULL,
  current_version integer NOT NULL DEFAULT 1,
  snapshot jsonb NOT NULL,
  deleted_at timestamptz NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 120),
  CHECK (project_type IN ('exam', 'skill', 'short_term', 'other')),
  CHECK (current_version >= 1),
  CHECK (is_builtin OR user_id IS NOT NULL)
);

CREATE INDEX project_templates_visible_idx
  ON project_templates (is_builtin, user_id) WHERE deleted_at IS NULL;

CREATE TABLE project_template_versions (
  template_id uuid NOT NULL REFERENCES project_templates(id) ON DELETE CASCADE,
  version integer NOT NULL,
  name text NOT NULL,
  description text NOT NULL DEFAULT '',
  project_type text NOT NULL,
  snapshot jsonb NOT NULL,
  created_at timestamptz NOT NULL,
  PRIMARY KEY (template_id, version),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 120),
  CHECK (project_type IN ('exam', 'skill', 'short_term', 'other')),
  CHECK (version >= 1)
);

ALTER TABLE projects
  ADD COLUMN template_id uuid NULL REFERENCES project_templates(id),
  ADD COLUMN template_version integer NULL,
  ADD CONSTRAINT projects_template_version_check
    CHECK ((template_id IS NULL) = (template_version IS NULL));

-- Tags and tag links. Tags are public (cross-project, per account) or private
-- to a project. Category belongs to the account and is shared by both scopes.
CREATE TABLE tag_categories (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 60)
);

CREATE UNIQUE INDEX tag_categories_user_name_uq
  ON tag_categories (user_id, lower(name));

CREATE TABLE tags (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  scope text NOT NULL DEFAULT 'public',
  project_id uuid NULL REFERENCES projects(id),
  category_id uuid NULL REFERENCES tag_categories(id) ON DELETE SET NULL,
  name text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (scope IN ('public', 'project')),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 60),
  CHECK (
    (scope = 'public' AND project_id IS NULL)
    OR (scope = 'project' AND project_id IS NOT NULL)
  )
);

CREATE UNIQUE INDEX tags_public_name_uq
  ON tags (user_id, lower(name)) WHERE scope = 'public';
CREATE UNIQUE INDEX tags_project_name_uq
  ON tags (user_id, project_id, lower(name)) WHERE scope = 'project';
CREATE INDEX tags_user_scope_idx ON tags (user_id, scope, project_id);

CREATE TABLE tag_links (
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  tag_id uuid NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  entity_type text NOT NULL,
  entity_id uuid NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tag_id, entity_type, entity_id),
  CHECK (entity_type IN ('project', 'stage', 'goal', 'task', 'record_entry', 'kb_document'))
);

CREATE INDEX tag_links_entity_idx ON tag_links (user_id, entity_type, entity_id);
CREATE INDEX tag_links_tag_idx ON tag_links (tag_id);

DO $$
BEGIN
  -- Seeded content is idempotent only because migrations run once; fixed UUIDs let
  -- future migrations reference the built-ins deterministically.
  INSERT INTO project_templates
    (id, user_id, is_builtin, name, description, project_type, current_version, snapshot, created_at, updated_at)
  VALUES
    (
      '0190b100-0000-7000-8000-000000000101', NULL, true,
      '考试 / 证书备考', '三阶段备考骨架：基础、强化、冲刺，包含目标、任务与相对日期。',
      'exam', 1,
      $json${
        "schemaVersion": 1,
        "stages": [
          {"ref":"stage-1","name":"基础阶段","description":"打牢知识点基础","priority":3,"startOffsetDays":0,"dueOffsetDays":14,"isRequired":true,"weight":1,"position":0},
          {"ref":"stage-2","name":"强化阶段","description":"刷题与专项训练","priority":3,"startOffsetDays":15,"dueOffsetDays":30,"isRequired":true,"weight":1.5,"position":1},
          {"ref":"stage-3","name":"冲刺阶段","description":"模拟考试与查漏补缺","priority":3,"startOffsetDays":31,"dueOffsetDays":45,"isRequired":true,"weight":1.5,"position":2}
        ],
        "goals": [
          {"ref":"goal-1","stageRef":"stage-1","parentRef":null,"title":"完成基础知识学习","description":"按章节通读并整理基础知识点","criterionType":"checklist","priority":null,"dueOffsetDays":14,"isRequired":true,"weight":1.5,"checklistItems":[]},
          {"ref":"goal-2","stageRef":"stage-2","parentRef":null,"title":"完成真题训练","description":"完成若干套真题并订正","criterionType":"quantity","priority":null,"dueOffsetDays":30,"isRequired":true,"weight":1.5,"targetValue":5,"unit":"套","checklistItems":[]},
          {"ref":"goal-3","stageRef":"stage-3","parentRef":null,"title":"通过模拟考试","description":"在模拟考试中达到合格线","criterionType":"exam","priority":null,"dueOffsetDays":45,"isRequired":true,"weight":1.5,"checklistItems":[]}
        ],
        "tasks": [
          {"ref":"task-1","goalRef":"goal-1","title":"通读教材对应章节","notes":"","priority":null,"estimatedMinutes":120,"bufferMinutes":15,"isRequired":true,"weight":1,"dependsOnRefs":[]},
          {"ref":"task-2","goalRef":"goal-1","title":"整理章节思维导图","notes":"","priority":null,"estimatedMinutes":60,"bufferMinutes":10,"isRequired":true,"weight":1,"dependsOnRefs":["task-1"]},
          {"ref":"task-3","goalRef":"goal-2","title":"完成第一套历年真题","notes":"","priority":null,"estimatedMinutes":150,"bufferMinutes":20,"isRequired":true,"weight":1,"dependsOnRefs":["task-2"]},
          {"ref":"task-4","goalRef":"goal-3","title":"参加一次全真模拟考试","notes":"","priority":null,"estimatedMinutes":180,"bufferMinutes":0,"isRequired":true,"weight":1,"dependsOnRefs":["task-3"]}
        ]
      }$json$::jsonb,
      now(), now()
    ),
    (
      '0190b100-0000-7000-8000-000000000102', NULL, true,
      '技能学习', '入门、进阶、实战三阶段，包含清单、数量、产出物三类目标。',
      'skill', 1,
      $json${
        "schemaVersion": 1,
        "stages": [
          {"ref":"stage-1","name":"入门","description":"搭建环境并熟悉基本概念","priority":3,"startOffsetDays":0,"dueOffsetDays":14,"isRequired":true,"weight":1,"position":0},
          {"ref":"stage-2","name":"进阶","description":"通过大量练习掌握核心技能","priority":3,"startOffsetDays":15,"dueOffsetDays":30,"isRequired":true,"weight":1,"position":1},
          {"ref":"stage-3","name":"实战","description":"完成一个可展示的小项目","priority":3,"startOffsetDays":31,"dueOffsetDays":45,"isRequired":true,"weight":1,"position":2}
        ],
        "goals": [
          {"ref":"goal-1","stageRef":"stage-1","parentRef":null,"title":"搭建环境并跑通示例","description":"完成开发环境与第一个示例程序","criterionType":"checklist","priority":null,"dueOffsetDays":7,"isRequired":true,"weight":1.5,"checklistItems":[]},
          {"ref":"goal-2","stageRef":"stage-2","parentRef":null,"title":"完成核心练习","description":"完成规定数量的针对性练习","criterionType":"quantity","priority":null,"dueOffsetDays":30,"isRequired":true,"weight":1,"targetValue":10,"unit":"次","checklistItems":[]},
          {"ref":"goal-3","stageRef":"stage-3","parentRef":null,"title":"完成入门项目","description":"完成一个小而完整的作品并复盘","criterionType":"artifact","priority":null,"dueOffsetDays":45,"isRequired":true,"weight":2,"checklistItems":[{"title":"需求说明","isRequired":true,"weight":1},{"title":"核心功能","isRequired":true,"weight":2},{"title":"测试与验证","isRequired":true,"weight":1},{"title":"复盘文档","isRequired":true,"weight":1}]}
        ],
        "tasks": [
          {"ref":"task-1","goalRef":"goal-1","title":"安装开发环境","notes":"","priority":null,"estimatedMinutes":60,"bufferMinutes":10,"isRequired":true,"weight":1,"dependsOnRefs":[]},
          {"ref":"task-2","goalRef":"goal-1","title":"运行官方示例并记录踩坑","notes":"","priority":null,"estimatedMinutes":45,"bufferMinutes":10,"isRequired":true,"weight":1,"dependsOnRefs":["task-1"]},
          {"ref":"task-3","goalRef":"goal-2","title":"完成 5 次基础练习","notes":"","priority":null,"estimatedMinutes":120,"bufferMinutes":15,"isRequired":true,"weight":1,"dependsOnRefs":["task-2"]},
          {"ref":"task-4","goalRef":"goal-2","title":"完成 5 次进阶练习","notes":"","priority":null,"estimatedMinutes":180,"bufferMinutes":20,"isRequired":true,"weight":1,"dependsOnRefs":["task-3"]},
          {"ref":"task-5","goalRef":"goal-3","title":"实现项目核心功能并提交","notes":"","priority":null,"estimatedMinutes":240,"bufferMinutes":30,"isRequired":true,"weight":1,"dependsOnRefs":["task-4"]}
        ]
      }$json$::jsonb,
      now(), now()
    ),
    (
      '0190b100-0000-7000-8000-000000000103', NULL, true,
      '短期主题冲刺', '一周以内的主题学习：知识梳理 + 学习笔记产出。',
      'short_term', 1,
      $json${
        "schemaVersion": 1,
        "stages": [
          {"ref":"stage-1","name":"主题冲刺","description":"集中完成一个主题的学习与产出","priority":3,"startOffsetDays":0,"dueOffsetDays":7,"isRequired":true,"weight":1,"position":0}
        ],
        "goals": [
          {"ref":"goal-1","stageRef":"stage-1","parentRef":null,"title":"完成主题知识梳理","description":"收集资料并整理关键概念与问题清单","criterionType":"checklist","priority":null,"dueOffsetDays":4,"isRequired":true,"weight":1.5,"checklistItems":[]},
          {"ref":"goal-2","stageRef":"stage-1","parentRef":null,"title":"产出主题学习笔记","description":"形成一份可复用的学习笔记","criterionType":"artifact","priority":null,"dueOffsetDays":7,"isRequired":true,"weight":2,"checklistItems":[{"title":"主题笔记初稿","isRequired":true,"weight":1},{"title":"关键问题清单","isRequired":true,"weight":1},{"title":"参考来源","isRequired":false,"weight":1}]}
        ],
        "tasks": [
          {"ref":"task-1","goalRef":"goal-1","title":"收集并筛选主题资料","notes":"","priority":null,"estimatedMinutes":45,"bufferMinutes":10,"isRequired":true,"weight":1,"dependsOnRefs":[]},
          {"ref":"task-2","goalRef":"goal-1","title":"整理关键概念与问题清单","notes":"","priority":null,"estimatedMinutes":60,"bufferMinutes":10,"isRequired":true,"weight":1,"dependsOnRefs":["task-1"]},
          {"ref":"task-3","goalRef":"goal-2","title":"完成学习笔记初稿","notes":"","priority":null,"estimatedMinutes":90,"bufferMinutes":15,"isRequired":true,"weight":1,"dependsOnRefs":["task-2"]}
        ]
      }$json$::jsonb,
      now(), now()
    )
  ON CONFLICT (id) DO NOTHING;

  INSERT INTO project_template_versions
    (template_id, version, name, description, project_type, snapshot, created_at)
  SELECT id, 1, name, description, project_type, snapshot, created_at
  FROM project_templates
  WHERE is_builtin = true
  ON CONFLICT (template_id, version) DO NOTHING;
END $$;
