-- M01 Phase 2：账号状态与数据权利
--
-- PRD §15 要求账号注销与数据导出。v1 采用物理删除 + 外键级联，status 只在注销事务内
-- 作为中间状态；正常查询只认 active。

ALTER TABLE users
    ADD COLUMN status VARCHAR(20) NOT NULL DEFAULT 'active';

ALTER TABLE users
    ADD CONSTRAINT ck_users_status
        CHECK (status IN ('active', 'disabled', 'deleting'));
