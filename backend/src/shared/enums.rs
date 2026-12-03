//! 领域状态枚举集中定义。
//!
//! 三个理由让它们必须集中在一处：DB `CHECK` 约束、请求反序列化校验、响应序列化字面值
//! 必须是同一份真理；分散到各模块的 dto 里，三者迟早漂移成三套拼写。

use serde::{Deserialize, Serialize};

use crate::shared::{AppError, AppResult};

/// 生成「字面值 + serde + DB 双向转换」三件套的状态枚举。
///
/// DB 列是 `VARCHAR`，读取时得到 `String`；`parse` 的失败分支返回 `Internal` 而不是
/// `Validation`——走到那里说明 `CHECK` 约束被绕过或迁移与代码不一致，是服务端缺陷。
macro_rules! string_enum {
    (
        $(#[$meta:meta])*
        $name:ident { $($variant:ident => $value:literal),+ $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $value)] $variant),+
        }

        impl $name {
            /// 数据库与线上契约使用的字面值
            pub const fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $value),+
                }
            }

            /// 从数据库字面值还原；未知值视为服务端缺陷
            pub fn parse(value: &str) -> AppResult<Self> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    other => Err(AppError::Internal(format!(
                        concat!("unknown {} value in database: {}"),
                        stringify!($name),
                        other
                    ))),
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

string_enum! {
    /// 项目状态（六值合并，D-16）。`Deleting` 只由 purge 事务内部写入。
    ProjectStatus {
        Draft => "draft",
        Active => "active",
        Paused => "paused",
        Completed => "completed",
        Archived => "archived",
        Deleting => "deleting",
    }
}

string_enum! {
    /// 项目类型（ERD §5.1）
    ProjectType {
        Study => "study",
        SkillDevelopment => "skill_development",
        Challenge => "challenge",
        Deliverable => "deliverable",
    }
}

string_enum! {
    /// 截止日期类型；`none` 时 `deadline_at` 必须为空
    DeadlineType {
        None => "none",
        Soft => "soft",
        Fixed => "fixed",
    }
}

string_enum! {
    /// 目标类型
    GoalType {
        Outcome => "outcome",
        Performance => "performance",
        Completion => "completion",
    }
}

string_enum! {
    /// 目标状态；`achieved` 是成果，禁止删除也禁止直转 `cancelled`
    GoalStatus {
        Active => "active",
        Achieved => "achieved",
        Cancelled => "cancelled",
    }
}

string_enum! {
    /// 目标-阶段关联的贡献程度（ERD GoalStage）
    Contribution {
        Primary => "primary",
        Supporting => "supporting",
    }
}

string_enum! {
    /// 路线状态；同一项目最多一个 `active`
    RoadmapStatus {
        Draft => "draft",
        Active => "active",
        Superseded => "superseded",
    }
}

string_enum! {
    /// 路线来源
    RoadmapSource {
        User => "user",
        Ai => "ai",
        Template => "template",
    }
}

string_enum! {
    /// 阶段状态。走动作端点而非 PATCH，`pending` 不可直达 `completed`。
    StageStatus {
        Pending => "pending",
        Active => "active",
        Completed => "completed",
        Skipped => "skipped",
    }
}

string_enum! {
    /// 完成确认方式；v1 只产生 `user`
    CompletionMethod {
        User => "user",
        SystemConfirmed => "system_confirmed",
        AiSuggested => "ai_suggested",
    }
}

string_enum! {
    /// 里程碑状态
    MilestoneStatus {
        Pending => "pending",
        InProgress => "in_progress",
        Completed => "completed",
        Skipped => "skipped",
    }
}

string_enum! {
    /// 任务状态（五值）
    TaskStatus {
        Todo => "todo",
        InProgress => "in_progress",
        Blocked => "blocked",
        Completed => "completed",
        Cancelled => "cancelled",
    }
}

string_enum! {
    /// 创建来源
    CreatedSource {
        User => "user",
        Ai => "ai",
        Template => "template",
    }
}

string_enum! {
    /// 任务依赖类型；ERD §5.1 仅定义 finish_to_start
    DependencyType {
        FinishToStart => "finish_to_start",
    }
}

string_enum! {
    /// 任务与项目内容的关联类型（ADR-033 D-182）。
    ///
    /// 只表达计划意图，不等同掌握等级或任务完成条件。
    TaskContentRelationType {
        Required => "required",
        Supporting => "supporting",
        Practice => "practice",
    }
}

string_enum! {
    /// 学习内容类型（D-23：只保留 ERD 三值，子类型 v1 不入模型）
    ContentType {
        KnowledgePoint => "knowledge_point",
        SkillPoint => "skill_point",
        LanguageItem => "language_item",
    }
}

string_enum! {
    /// 内容状态；归档由 DELETE 驱动，不提供取消归档
    ContentStatus {
        Active => "active",
        Archived => "archived",
    }
}

string_enum! {
    /// 正文解释方式（ADR-009 §1）；未知值按 `plain_text` 渲染，不报 500
    BodyFormat {
        Markdown => "markdown",
        PlainText => "plain_text",
    }
}

string_enum! {
    /// 内容创建来源。
    ///
    /// 与阶段/路线的 [`CreatedSource`] **刻意不同**（ADR-009 §7）：内容的 AI 产物只在
    /// 提案被接受后落库，落库即已确认，不存在未确认态。
    ContentCreatedSource {
        User => "user",
        AiConfirmed => "ai_confirmed",
        Template => "template",
    }
}

string_enum! {
    /// 内容关系类型；`prerequisite` 有向且禁环，对称关系也只存一行（D-25）
    RelationType {
        Prerequisite => "prerequisite",
        Related => "related",
        Contains => "contains",
        Extends => "extends",
        Alternative => "alternative",
    }
}

string_enum! {
    /// 内容在项目中的上下文状态（D-27）。
    ///
    /// `Achieved` 只能由 M06 评价流程写入；用户提交该值由服务层转 409。
    ProjectContentStatus {
        NotStarted => "not_started",
        Learning => "learning",
        Reviewing => "reviewing",
        Achieved => "achieved",
        Waived => "waived",
    }
}

string_enum! {
    /// 一次学习活动「干了什么」（ERD §5.3）；与项目类型（长期方向）不是一回事。
    ///
    /// `review` 只表示这次主要在复习，不代表已进入 M07 复习队列。
    ActivityType {
        Theory => "theory",
        Practice => "practice",
        Review => "review",
        Mixed => "mixed",
        Other => "other",
    }
}

string_enum! {
    /// 学习活动的创建来源（ADR-010 §2）。
    ///
    /// `Imported` 只允许迁移脚本写入，API 提交即 422；`Timer` 是客户端自报，不是安全边界。
    SessionSource {
        User => "user",
        Timer => "timer",
        Imported => "imported",
    }
}

string_enum! {
    /// 活动对内容的贡献方式（ERD SessionContent）
    SessionContribution {
        Primary => "primary",
        Covered => "covered",
        Practiced => "practiced",
    }
}

string_enum! {
    /// 学习证据类型；v1 只开三类文本 / 链接证据（ADR-010 §4）。
    ///
    /// `code` / `image` / `file` 需要对象存储，延后开放——DB CHECK 与枚举同步只认这三值。
    EvidenceType {
        Note => "note",
        Link => "link",
        TestResult => "test_result",
    }
}

string_enum! {
    /// AI 分析结论的轻重分级；问题严重度与建议优先级共用同一组字面值。
    ///
    /// 三值而非连续分数：模型给出的「0.73 严重度」既不可校验也不可解释，
    /// 而 high/medium/low 能被用户直接读懂（PRD §16.4）。
    AiLevel {
        High => "high",
        Medium => "medium",
        Low => "low",
    }
}

string_enum! {
    /// 首批 AI 分析类型（M12 v1），与 Python `AnalysisType` 逐字对应。
    ///
    /// 请求体里仍用 `String` 接收、由 `ai_task::rules` 转 422——直接反序列化成枚举
    /// 会让 axum 的 `JsonRejection` 返回纯文本，破坏统一信封。
    AiAnalysisType {
        SessionSummary => "session_summary",
        ContentAnalysis => "content_analysis",
        ProblemAnalysis => "problem_analysis",
        AchievementSummary => "achievement_summary",
        NextSteps => "next_steps",
    }
}

string_enum! {
    /// 自评与系统评价的分歧程度（ERD §5.4）。
    ///
    /// 只在**两侧都有等级**时才谈得上分歧，其余情况存 NULL 表示「未比较」——
    /// 与 `none`（比较过且一致）是两件事。把「没系统评价」写成 `none` 就是伪造一致性
    /// （PRD §7.2）。三档差值边界见 ADR-011 D6：|自评−系统| 0→none、1→mild、≥2→significant。
    DisagreementStatus {
        None => "none",
        Mild => "mild",
        Significant => "significant",
    }
}

string_enum! {
    /// 证据充分程度四级（PRD §7.3 / ADR-011 D2）。
    ///
    /// 系统评价必须连同证据充分程度一起展示——只给等级不给「凭什么」等于让用户盲信。
    /// 自评行无证据分析，恒为 NULL，不在此枚举内。
    EvidenceAdequacy {
        Insufficient => "insufficient",
        Limited => "limited",
        FairlySufficient => "fairly_sufficient",
        Sufficient => "sufficient",
    }
}

string_enum! {
    /// 复习队列项的作用域（ERD V1.2 §5.4）。
    ///
    /// `project_content` = 项目独立复习；`personal_content` = 用户级复习。
    /// 二者语义不同：项目复习的 `project_content_id` 必须非空，个人级必须为空。
    ReviewScopeType {
        ProjectContent => "project_content",
        PersonalContent => "personal_content",
    }
}

string_enum! {
    /// 复习类型（ERD V1.2 §5.4）。
    ///
    /// `wrong_question` 等 M08 错题模型接入后才有生产者，当前仅占位。
    ReviewType {
        SpacedRepetition => "spaced_repetition",
        WrongQuestion => "wrong_question",
        Manual => "manual",
    }
}

string_enum! {
    /// 复习队列项状态（ERD V1.2 §5.4）。
    ///
    /// 与 `WrongQuestionState.status` 同名不同义，不要合并（ERD §9 提醒）。
    ReviewItemStatus {
        Active => "active",
        Paused => "paused",
        Completed => "completed",
        Disabled => "disabled",
    }
}

string_enum! {
    /// 复习反馈四级（PRD §8.2，SM-2 标准反馈）。
    ReviewPerformance {
        Again => "again",
        Hard => "hard",
        Good => "good",
        Easy => "easy",
    }
}

string_enum! {
    /// 复习策略作用域（ERD V1.2 §5.4）。
    ///
    /// 解析优先级：content > project > global。
    ReviewPolicyScopeType {
        Global => "global",
        Project => "project",
        Content => "content",
    }
}

string_enum! {
    /// 重排操作来源（ERD V1.2 §5.4）。
    RescheduleOperationSource {
        User => "user",
        Ai => "ai",
        System => "system",
    }
}
string_enum! {
    /// 题型（PRD §9.1）。Phase 1 只开放前四类；其余在创建/修订时返回 422（ADR-013 D-47）。
    QuestionType {
        SingleChoice => "single_choice",
        MultipleChoice => "multiple_choice",
        TrueFalse => "true_false",
        FillBlank => "fill_blank",
        ShortAnswer => "short_answer",
        Calculation => "calculation",
        Programming => "programming",
        Essay => "essay",
        Translation => "translation",
    }
}

string_enum! {
    /// 题目来源（ERD V1.2 §5.7）。
    QuestionSource {
        UserCreated => "user_created",
        AiGenerated => "ai_generated",
        Imported => "imported",
        ImageOcr => "image_ocr",
    }
}

string_enum! {
    /// 题目审核状态（PRD §9.4）。每次进入 `approved` 都必须写审核留痕。
    QuestionReviewStatus {
        Draft => "draft",
        PendingReview => "pending_review",
        Approved => "approved",
        Rejected => "rejected",
    }
}

string_enum! {
    /// 题组类型（ERD V1.2 §5.7；ADR-013 D-54）。
    ///
    /// Phase 2 只开放 `manual`（有序试卷）；`wrong_book` 是错题动态视图，不落成员行。
    QuestionSetType {
        Manual => "manual",
        Auto => "auto",
        WrongBook => "wrong_book",
    }
}

string_enum! {
    /// 题目版本创建者与审核操作者（ERD V1.2 §5.7）。
    ///
    /// 与 [`CreatedSource`] 区分：本枚举只有 `user` / `ai` 两值，不承载 `template`。
    QuestionActor {
        User => "user",
        Ai => "ai",
    }
}

string_enum! {
    /// 练习模式（ERD V1.2 §5.7）。
    ///
    /// Phase 1 开放 `knowledge_point` / `random` / `wrong_question` / `custom`；
    /// `question_set` 与 `timed` 随题组、限时测试一起在后续阶段开放。
    PracticeMode {
        KnowledgePoint => "knowledge_point",
        Random => "random",
        WrongQuestion => "wrong_question",
        Custom => "custom",
        QuestionSet => "question_set",
        Timed => "timed",
    }
}

string_enum! {
    /// 练习会话状态（ERD V1.2 §5.7）。
    PracticeSessionStatus {
        InProgress => "in_progress",
        Completed => "completed",
        Abandoned => "abandoned",
    }
}

string_enum! {
    /// 判分来源（PRD §9.3）。
    ///
    /// AI 评分只能是 `ai_assisted`，不得伪装成权威判分；用户改判写 `user_corrected`。
    PracticeGradedBy {
        Auto => "auto",
        SelfRated => "self",
        AiAssisted => "ai_assisted",
        UserCorrected => "user_corrected",
    }
}

string_enum! {
    /// 错题处置状态（ERD V1.2 §5.7）。
    ///
    /// 与 [`ReviewItemStatus`] **同名不同义**，不要合并（ERD §9 提醒）。
    /// `mastered` 是可被推翻的用户判断，回到 `active` 时不清空历史计数。
    WrongQuestionStatus {
        Active => "active",
        Mastered => "mastered",
        Ignored => "ignored",
    }
}
string_enum! {
    /// 实践成果类型（ERD V1.2 §5.8）。
    ///
    /// 新增类型必须同步前端筛选与统计口径（ADR-014 D-59）。
    ArtifactType {
        CodeProject => "code_project",
        RunningResult => "running_result",
        DesignWork => "design_work",
        Writing => "writing",
        Audio => "audio",
        Certificate => "certificate",
        Other => "other",
    }
}

string_enum! {
    /// 实践成果外部链接类型（ERD V1.2 §5.8）。
    ///
    /// 只表示链接语义，不代表 URL 可达性；URL 仅允许 http/https（ADR-014 D-65）。
    ArtifactLinkType {
        GitRepo => "git_repo",
        Commit => "commit",
        PullRequest => "pull_request",
        Demo => "demo",
        Other => "other",
    }
}

string_enum! {
    /// 成果附件角色（ERD V1.2 §5.8）。
    ArtifactAssetRole {
        Screenshot => "screenshot",
        Document => "document",
        Audio => "audio",
        Video => "video",
        Archive => "archive",
        Other => "other",
    }
}
string_enum! {
    /// 计划活动类型（ERD V1.2 §5.5）。
    ///
    /// 与 M05 的学习活动 `ActivityType` **不是同一个枚举**，不要合并。
    ScheduleActivityType {
        Task => "task",
        Review => "review",
        FreeLearning => "free_learning",
    }
}

string_enum! {
    /// 计划活动状态（ERD V1.2 §5.5）。
    ///
    /// `proposed` 预留给 AI 提案；Phase 1 手工创建一律 `scheduled`。
    ScheduleActivityStatus {
        Proposed => "proposed",
        Scheduled => "scheduled",
        Completed => "completed",
        Skipped => "skipped",
        Cancelled => "cancelled",
    }
}
string_enum! {
    /// 生活记录类型（ERD V1.2 §5.9）。
    LifeRecordType {
        Sleep => "sleep",
        Exercise => "exercise",
        Meal => "meal",
        Body => "body",
    }
}

string_enum! {
    /// 餐次（ERD V1.2 §5.9）。
    MealType {
        Breakfast => "breakfast",
        Lunch => "lunch",
        Dinner => "dinner",
        Snack => "snack",
    }
}

string_enum! {
    /// 健康数据 AI 授权类别（ERD V1.2 §5.9）。
    ///
    /// `all` 是总开关，不替代类别级授权（ADR-019 D-96）。
    ConsentCategory {
        Sleep => "sleep",
        Exercise => "exercise",
        Meal => "meal",
        Body => "body",
        All => "all",
    }
}
string_enum! {
    /// AI 提案类型（ERD V1.2 §5.5）。
    ///
    /// Phase 1 只产生 `schedule_change` / `roadmap_change`（ADR-020 D-101）。
    ProposalType {
        ContentCreate => "content_create",
        RoadmapChange => "roadmap_change",
        ScheduleChange => "schedule_change",
        MasteryChange => "mastery_change",
    }
}

string_enum! {
    /// AI 提案状态（ERD V1.2 §5.5）。
    ///
    /// Phase 1 不写入 `expired`；过期由 `created_at + 7d` 计算为 `is_expired`（ADR-020 D-105）。
    ProposalStatus {
        Pending => "pending",
        Accepted => "accepted",
        Rejected => "rejected",
        Expired => "expired",
        Applied => "applied",
    }
}
string_enum! {
    /// 项目临时标记类型（PRD §5.3；ERD V1.2 §5.6）。
    ///
    /// 不同标记可并存，冲突只作提示，不静默覆盖（ADR-021 D-113）。
    PriorityMarkerType {
        ThisWeekFocus => "this_week_focus",
        Sprint => "sprint",
        MinimumCommitment => "minimum_commitment",
        ReducedCommitment => "reduced_commitment",
        PausedCommitment => "paused_commitment",
    }
}

string_enum! {
    /// 项目临时标记状态。
    ///
    /// 到期由 `effective_until` 实时判定，读取时追平为 `expired`；取消置 `cancelled`，不物理删除。
    PriorityOverrideStatus {
        Active => "active",
        Expired => "expired",
        Cancelled => "cancelled",
    }
}

string_enum! {
    /// 投入保障统计周期（PRD §5.4；ERD V1.2 §5.6）。
    CommitmentPeriodType {
        Daily => "daily",
        Weekly => "weekly",
        Monthly => "monthly",
    }
}

string_enum! {
    /// 投入保障指标类型。
    CommitmentMetricType {
        LearningDays => "learning_days",
        LearningMinutes => "learning_minutes",
    }
}

string_enum! {
    /// 项目业务事件类型（ERD V1.2 §5.6）。
    ///
    /// `deleted` 保留但不写入：事件随项目级联删除，写入没有可查询价值（ADR-021 D-116）。
    ProjectEventType {
        Created => "created",
        StatusChanged => "status_changed",
        ImportanceChanged => "importance_changed",
        DeadlineChanged => "deadline_changed",
        ModuleToggled => "module_toggled",
        PriorityOverrideChanged => "priority_override_changed",
        CommitmentRuleChanged => "commitment_rule_changed",
        Archived => "archived",
        Reopened => "reopened",
        Deleted => "deleted",
    }
}

string_enum! {
    /// 项目事件操作者。
    ProjectEventActor {
        User => "user",
        System => "system",
        Ai => "ai",
    }
}

string_enum! {
    /// 报表时间序列粒度（M11 Phase 4）。
    ///
    /// 周桶以周一为起点，月桶以自然月起点标记；统计区间仍由 from/to 裁剪。
    TimeGranularity {
        Day => "day",
        Week => "week",
        Month => "month",
    }
}
string_enum! {
    /// 轻量待办状态。完成必须落 `completed_at`，与项目任务状态机无关。
    TodoStatus {
        Open => "open",
        Done => "done",
    }
}
