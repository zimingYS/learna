-- M10 生活记录 Phase 1：四类记录 + AI 数据授权
--
-- 依据 ERD V1.2 §5.9；ADR-019（D-93 ~ D-100）。
-- 生活表不得被核心学习表外键引用；本域只引用 users。

CREATE TABLE sleep_records
(
    id               UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id         UUID        NOT NULL,
    record_date      DATE        NOT NULL,
    sleep_start_at   TIMESTAMPTZ NOT NULL,
    wake_at          TIMESTAMPTZ NOT NULL,
    duration_minutes INTEGER     NOT NULL,
    note             TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_sleep_records_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_sleep_records_duration CHECK (duration_minutes > 0),
    CONSTRAINT ck_sleep_records_interval CHECK (wake_at > sleep_start_at),
    CONSTRAINT ck_sleep_records_note CHECK (note IS NULL OR length(note) <= 500)
);

CREATE INDEX idx_sleep_records_owner_date
    ON sleep_records (owner_id, record_date DESC);

CREATE TABLE exercise_records
(
    id               UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id         UUID        NOT NULL,
    record_date      DATE        NOT NULL,
    exercise_type    VARCHAR(40) NOT NULL,
    duration_minutes INTEGER     NOT NULL,
    distance_meters  INTEGER,
    note             TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_exercise_records_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_exercise_records_type CHECK (length(btrim(exercise_type)) BETWEEN 1 AND 40),
    CONSTRAINT ck_exercise_records_duration CHECK (duration_minutes > 0),
    CONSTRAINT ck_exercise_records_distance CHECK (distance_meters IS NULL OR distance_meters >= 0),
    CONSTRAINT ck_exercise_records_note CHECK (note IS NULL OR length(note) <= 500)
);

CREATE INDEX idx_exercise_records_owner_date
    ON exercise_records (owner_id, record_date DESC);

CREATE TABLE meal_records
(
    id          UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id    UUID        NOT NULL,
    record_date DATE        NOT NULL,
    meal_type   VARCHAR(20) NOT NULL,
    content     TEXT        NOT NULL,
    note        TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_meal_records_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_meal_records_type
        CHECK (meal_type IN ('breakfast', 'lunch', 'dinner', 'snack')),
    CONSTRAINT ck_meal_records_content CHECK (length(btrim(content)) BETWEEN 1 AND 2000),
    CONSTRAINT ck_meal_records_note CHECK (note IS NULL OR length(note) <= 500)
);

CREATE INDEX idx_meal_records_owner_date
    ON meal_records (owner_id, record_date DESC);

CREATE TABLE body_measurements
(
    id          UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id    UUID        NOT NULL,
    measured_at TIMESTAMPTZ NOT NULL,
    weight_kg   NUMERIC(5, 2) NOT NULL,
    note        TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_body_measurements_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_body_measurements_weight CHECK (weight_kg > 0 AND weight_kg < 500),
    CONSTRAINT ck_body_measurements_note CHECK (note IS NULL OR length(note) <= 500)
);

CREATE INDEX idx_body_measurements_owner_measured
    ON body_measurements (owner_id, measured_at DESC);

CREATE TABLE ai_data_permissions
(
    id            UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id      UUID        NOT NULL,
    data_category VARCHAR(20) NOT NULL,
    granted       BOOLEAN     NOT NULL,
    purpose       TEXT        NOT NULL,
    granted_at    TIMESTAMPTZ NOT NULL,
    revoked_at    TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_ai_data_permissions_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_ai_data_permissions_category
        CHECK (data_category IN ('sleep', 'exercise', 'meal', 'body', 'all')),
    CONSTRAINT ck_ai_data_permissions_purpose
        CHECK (length(btrim(purpose)) BETWEEN 1 AND 500)
);

-- 同一 owner + category 只允许一条有效授权；撤销行保留
CREATE UNIQUE INDEX ux_ai_data_permissions_active
    ON ai_data_permissions (owner_id, data_category)
    WHERE revoked_at IS NULL;
CREATE INDEX idx_ai_data_permissions_owner
    ON ai_data_permissions (owner_id, data_category);
