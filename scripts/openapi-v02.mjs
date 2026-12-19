// V0.2 (规划与组织) OpenAPI additions and contract overrides.
// The V0.1 definitions in generate-openapi.mjs remain the base for auth,
// records, archives, knowledge base, AI, and existing paths. This module
// replaces the changed project/planning/stats schemas and adds V0.2 paths.

const ref = (name) => ({ $ref: `#/components/schemas/${name}` });
const json = (schema) => ({ "application/json": { schema } });
const ok = (description, schema) => ({ description, content: json(schema) });
const noContent = (description) => ({ description });

const responseNames = {
  400: "BadRequest",
  401: "Unauthorized",
  403: "Forbidden",
  404: "NotFound",
  409: "Conflict",
  503: "ServiceUnavailable",
};
const errors = (...codes) =>
  Object.fromEntries(codes.map((code) => [String(code), { $ref: `#/components/responses/${responseNames[code]}` }]));
const body = (name) => ({ required: true, content: json(ref(name)) });

const uuid = { type: "string", format: "uuid" };
const date = { type: "string", format: "date" };
const dateTime = { type: "string", format: "date-time" };
const nullableUuid = { type: ["string", "null"], format: "uuid" };
const nullableDate = { type: ["string", "null"], format: "date" };
const nullableDateTime = { type: ["string", "null"], format: "date-time" };
const nullableString = { type: ["string", "null"] };
const nullableInteger = { type: ["integer", "null"] };
const nullableNumber = { type: ["number", "null"] };
const nullableObject = { type: ["object", "null"], additionalProperties: true };
const arrayOf = (name) => ({ type: "array", items: ref(name) });
const enumOf = (...values) => ({ type: "string", enum: values });

const idParam = (name) => ({ name, in: "path", required: true, schema: uuid });
const pathParam = (name, schema) => ({ name, in: "path", required: true, schema });
const queryParam = (name, schema, description, required = false) => ({
  name,
  in: "query",
  required,
  description,
  schema,
});

const security = {
  auth: [{ cookieAuth: [] }],
  csrf: [{ cookieAuth: [], csrfToken: [] }],
};

const tags = [
  { name: "Stages", description: "项目阶段" },
  { name: "Templates", description: "学习项目模板" },
  { name: "Availability", description: "每周可用学习时间" },
  { name: "Focus", description: "任务专注计时" },
  { name: "Tags", description: "公共/项目标签与分类" },
  { name: "Search", description: "全局关键词搜索" },
];

const schemas = {
  ProjectType: enumOf("exam", "skill", "short_term", "other"),
  CriterionType: enumOf("checklist", "quantity", "exam", "artifact", "mastery", "ai_judgment"),
  GoalProgress: {
    type: "object",
    required: [
      "percent",
      "computableCount",
      "totalCount",
      "done",
      "total",
      "achieved",
      "pendingConfirmation",
      "aiEstimated",
    ],
    properties: {
      percent: nullableInteger,
      computableCount: { type: "integer", minimum: 0 },
      totalCount: { type: "integer", minimum: 0 },
      done: nullableInteger,
      total: nullableInteger,
      achieved: { type: "boolean" },
      pendingConfirmation: { type: "boolean" },
      aiEstimated: { type: "boolean" },
    },
  },
  Project: {
    type: "object",
    required: [
      "id",
      "name",
      "description",
      "outcome",
      "currentLevel",
      "weeklyMinutes",
      "status",
      "aiExcluded",
      "projectType",
      "parentProjectId",
      "startDate",
      "dueDate",
      "priority",
      "isRequired",
      "weight",
      "templateId",
      "templateVersion",
      "effectivePriority",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      name: { type: "string" },
      description: { type: "string" },
      outcome: { type: "string" },
      currentLevel: { type: "string" },
      weeklyMinutes: { type: ["integer", "null"], minimum: 1, maximum: 10080 },
      status: ref("ProjectStatus"),
      aiExcluded: { type: "boolean" },
      projectType: ref("ProjectType"),
      parentProjectId: nullableUuid,
      startDate: nullableDate,
      dueDate: nullableDate,
      priority: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      templateId: nullableUuid,
      templateVersion: nullableInteger,
      effectivePriority: { type: "integer", minimum: 1, maximum: 5 },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  GoalChecklistItem: {
    type: "object",
    required: ["id", "goalId", "title", "isRequired", "weight", "done", "position", "createdAt", "updatedAt"],
    properties: {
      id: uuid,
      goalId: uuid,
      title: { type: "string" },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      done: { type: "boolean" },
      position: { type: "integer" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  GoalCheckpoint: {
    type: "object",
    required: ["id", "goalId", "title", "dueDate", "note", "createdAt", "updatedAt"],
    properties: {
      id: uuid,
      goalId: uuid,
      title: { type: "string" },
      dueDate: nullableDate,
      note: { type: "string" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  GoalExamAttempt: {
    type: "object",
    required: ["id", "goalId", "title", "scorePercent", "passed", "takenOn", "createdAt"],
    properties: {
      id: uuid,
      goalId: uuid,
      title: { type: "string" },
      scorePercent: nullableNumber,
      passed: { type: "boolean" },
      takenOn: date,
      createdAt: dateTime,
    },
  },
  Goal: {
    type: "object",
    required: [
      "id",
      "projectId",
      "stageId",
      "parentGoalId",
      "title",
      "description",
      "criterionType",
      "priority",
      "isRequired",
      "weight",
      "dueDate",
      "targetValue",
      "currentValue",
      "unit",
      "completedAt",
      "completionSnapshot",
      "effectivePriority",
      "progress",
      "checklistItems",
      "examAttempts",
      "checkpoints",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      projectId: uuid,
      stageId: nullableUuid,
      parentGoalId: nullableUuid,
      title: { type: "string" },
      description: { type: "string" },
      criterionType: ref("CriterionType"),
      priority: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      dueDate: nullableDate,
      targetValue: nullableNumber,
      currentValue: nullableNumber,
      unit: nullableString,
      completedAt: nullableDateTime,
      completionSnapshot: nullableObject,
      effectivePriority: { type: "integer", minimum: 1, maximum: 5 },
      progress: ref("GoalProgress"),
      checklistItems: arrayOf("GoalChecklistItem"),
      examAttempts: arrayOf("GoalExamAttempt"),
      checkpoints: arrayOf("GoalCheckpoint"),
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  Stage: {
    type: "object",
    required: [
      "id",
      "projectId",
      "name",
      "description",
      "position",
      "startDate",
      "dueDate",
      "priority",
      "isRequired",
      "weight",
      "effectivePriority",
      "progress",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      projectId: uuid,
      name: { type: "string" },
      description: { type: "string" },
      position: { type: "integer" },
      startDate: nullableDate,
      dueDate: nullableDate,
      priority: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      effectivePriority: { type: "integer", minimum: 1, maximum: 5 },
      progress: ref("GoalProgress"),
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  Task: {
    type: "object",
    required: [
      "id",
      "projectId",
      "goalId",
      "title",
      "notes",
      "completedAt",
      "priority",
      "estimatedMinutes",
      "bufferMinutes",
      "isRequired",
      "weight",
      "splitAt",
      "splitFromTaskId",
      "effectivePriority",
      "actualMinutes",
      "dependsOnTaskIds",
      "resumePoint",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      projectId: uuid,
      goalId: nullableUuid,
      title: { type: "string" },
      notes: { type: "string" },
      completedAt: nullableDateTime,
      priority: nullableInteger,
      estimatedMinutes: nullableInteger,
      bufferMinutes: { type: "integer", minimum: 0 },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      splitAt: nullableDateTime,
      splitFromTaskId: nullableUuid,
      effectivePriority: { type: "integer", minimum: 1, maximum: 5 },
      actualMinutes: { type: "integer", minimum: 0 },
      dependsOnTaskIds: { type: "array", items: uuid },
      resumePoint: { type: "string" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  ProjectDetail: {
    type: "object",
    required: ["project", "stages", "goals", "tasks", "subprojects", "projectProgress"],
    properties: {
      project: ref("Project"),
      stages: arrayOf("Stage"),
      goals: arrayOf("Goal"),
      tasks: arrayOf("Task"),
      subprojects: arrayOf("Project"),
      projectProgress: ref("GoalProgress"),
    },
  },
  GoalCompletionResult: {
    type: "object",
    required: ["goal"],
    properties: { goal: ref("Goal") },
  },
  SplitTaskResponse: {
    type: "object",
    required: ["original", "tasks"],
    properties: {
      original: ref("Task"),
      tasks: arrayOf("Task"),
    },
  },
  CreateProjectInput: {
    type: "object",
    required: ["name"],
    properties: {
      name: { type: "string", minLength: 1 },
      description: { type: "string" },
      outcome: { type: "string", maxLength: 1000 },
      currentLevel: { type: "string", maxLength: 1000 },
      weeklyMinutes: { type: ["integer", "null"], minimum: 1, maximum: 10080 },
      projectType: ref("ProjectType"),
      parentProjectId: nullableUuid,
      startDate: nullableDate,
      dueDate: nullableDate,
      priority: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  UpdateProjectInput: {
    type: "object",
    properties: {
      name: { type: "string", minLength: 1 },
      description: { type: "string" },
      outcome: { type: "string", maxLength: 1000 },
      currentLevel: { type: "string", maxLength: 1000 },
      weeklyMinutes: { type: ["integer", "null"], minimum: 1, maximum: 10080 },
      status: ref("ProjectStatus"),
      aiExcluded: { type: "boolean" },
      projectType: ref("ProjectType"),
      parentProjectId: nullableUuid,
      startDate: nullableDate,
      dueDate: nullableDate,
      priority: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  CreateStageInput: {
    type: "object",
    required: ["name"],
    properties: {
      name: { type: "string", minLength: 1 },
      description: { type: "string" },
      position: { type: "integer", minimum: 0 },
      startDate: nullableDate,
      dueDate: nullableDate,
      priority: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  UpdateStageInput: {
    type: "object",
    properties: {
      name: { type: "string", minLength: 1 },
      description: { type: "string" },
      position: { type: "integer", minimum: 0 },
      startDate: nullableDate,
      dueDate: nullableDate,
      priority: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  ChecklistItemInput: {
    type: "object",
    required: ["title"],
    properties: {
      title: { type: "string", minLength: 1 },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  CreateGoalInput: {
    type: "object",
    required: ["title", "criterionType"],
    properties: {
      title: { type: "string", minLength: 1 },
      description: { type: "string" },
      criterionType: ref("CriterionType"),
      parentGoalId: nullableUuid,
      stageId: nullableUuid,
      priority: nullableInteger,
      dueDate: nullableDate,
      targetValue: nullableNumber,
      currentValue: nullableNumber,
      unit: nullableString,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      checklistItems: arrayOf("ChecklistItemInput"),
    },
  },
  UpdateGoalInput: {
    type: "object",
    properties: {
      title: { type: "string", minLength: 1 },
      description: { type: "string" },
      criterionType: ref("CriterionType"),
      parentGoalId: nullableUuid,
      stageId: nullableUuid,
      priority: nullableInteger,
      dueDate: nullableDate,
      targetValue: nullableNumber,
      currentValue: nullableNumber,
      unit: nullableString,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  CreateChecklistItemInput: {
    type: "object",
    required: ["title"],
    properties: {
      title: { type: "string", minLength: 1 },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  UpdateChecklistItemInput: {
    type: "object",
    properties: {
      title: { type: "string", minLength: 1 },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      done: { type: "boolean" },
    },
  },
  CreateExamAttemptInput: {
    type: "object",
    required: ["passed", "takenOn"],
    properties: {
      title: { type: "string" },
      scorePercent: nullableNumber,
      passed: { type: "boolean" },
      takenOn: date,
    },
  },
  CreateCheckpointInput: {
    type: "object",
    required: ["title"],
    properties: {
      title: { type: "string", minLength: 1 },
      dueDate: nullableDate,
      note: { type: "string" },
    },
  },
  UpdateCheckpointInput: {
    type: "object",
    properties: {
      title: { type: "string", minLength: 1 },
      dueDate: nullableDate,
      note: { type: "string" },
    },
  },
  CreateTaskInput: {
    type: "object",
    required: ["title"],
    properties: {
      title: { type: "string", minLength: 1 },
      notes: { type: "string" },
      goalId: nullableUuid,
      priority: nullableInteger,
      estimatedMinutes: nullableInteger,
      bufferMinutes: { type: "integer", minimum: 0 },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      dependsOnTaskIds: { type: "array", items: uuid },
    },
  },
  UpdateTaskInput: {
    type: "object",
    properties: {
      title: { type: "string", minLength: 1 },
      notes: { type: "string" },
      goalId: nullableUuid,
      priority: nullableInteger,
      estimatedMinutes: nullableInteger,
      bufferMinutes: { type: "integer", minimum: 0 },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      dependsOnTaskIds: { type: "array", items: uuid },
    },
  },
  SplitTaskPart: {
    type: "object",
    required: ["title"],
    properties: {
      title: { type: "string", minLength: 1 },
      notes: { type: "string" },
      priority: nullableInteger,
      estimatedMinutes: nullableInteger,
      bufferMinutes: { type: "integer", minimum: 0 },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  SplitTaskInput: {
    type: "object",
    required: ["tasks"],
    properties: {
      tasks: { type: "array", minItems: 2, items: ref("SplitTaskPart") },
    },
  },
  PlanItem: {
    type: "object",
    required: [
      "id",
      "plannedFor",
      "status",
      "completedAt",
      "pinnedAt",
      "overdue",
      "dependenciesMet",
      "task",
      "project",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      plannedFor: date,
      status: ref("PlanItemStatus"),
      completedAt: nullableDateTime,
      pinnedAt: nullableDateTime,
      overdue: { type: "boolean" },
      dependenciesMet: { type: "boolean" },
      task: ref("Task"),
      project: ref("ProjectRef"),
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  PlanCapacity: {
    type: "object",
    required: ["configured", "availableMinutes", "plannedMinutes", "remainingMinutes", "overloaded"],
    properties: {
      configured: { type: "boolean" },
      availableMinutes: { type: "integer", minimum: 0 },
      plannedMinutes: { type: "integer", minimum: 0 },
      remainingMinutes: { type: "integer" },
      overloaded: { type: "boolean" },
    },
  },
  PlanResponse: {
    type: "object",
    required: ["date", "items", "capacity", "overdueItems"],
    properties: {
      date,
      items: arrayOf("PlanItem"),
      capacity: ref("PlanCapacity"),
      overdueItems: arrayOf("PlanItem"),
    },
  },
  CreatePlanItemRequest: {
    type: "object",
    required: ["taskId", "plannedFor"],
    properties: {
      taskId: uuid,
      plannedFor: date,
    },
  },
  UpdatePlanItemRequest: {
    type: "object",
    required: ["plannedFor"],
    properties: { plannedFor: date },
  },
  PlanCompletion: {
    type: "object",
    required: ["done", "planned", "percent"],
    properties: {
      done: { type: "integer", minimum: 0 },
      planned: { type: "integer", minimum: 0 },
      percent: nullableInteger,
    },
  },
  PlanAdjustment: {
    type: "object",
    required: ["adjusted", "planned", "percent"],
    properties: {
      adjusted: { type: "integer", minimum: 0 },
      planned: { type: "integer", minimum: 0 },
      percent: nullableNumber,
    },
  },
  EstimateVariance: {
    type: "object",
    required: ["sampleCount", "medianRatio"],
    properties: {
      sampleCount: { type: "integer", minimum: 0 },
      medianRatio: nullableNumber,
    },
  },
  PeriodStats: {
    type: "object",
    required: ["from", "to", "totalMinutes", "byProject", "planCompletion", "planAdjustment", "estimateVariance"],
    properties: {
      from: date,
      to: date,
      totalMinutes: { type: "integer", minimum: 0 },
      byProject: arrayOf("ProjectMinutes"),
      planCompletion: ref("PlanCompletion"),
      planAdjustment: ref("PlanAdjustment"),
      estimateVariance: ref("EstimateVariance"),
    },
  },
  ProjectPeriodStats: {
    type: "object",
    required: ["from", "to", "totalMinutes", "planCompletion", "planAdjustment", "estimateVariance"],
    properties: {
      from: date,
      to: date,
      totalMinutes: { type: "integer", minimum: 0 },
      planCompletion: ref("PlanCompletion"),
      planAdjustment: ref("PlanAdjustment"),
      estimateVariance: ref("EstimateVariance"),
    },
  },
  TemplateSnapshot: {
    type: "object",
    required: ["schemaVersion", "stages", "goals", "tasks"],
    properties: {
      schemaVersion: { type: "integer", minimum: 1 },
      stages: arrayOf("TemplateStage"),
      goals: arrayOf("TemplateGoal"),
      tasks: arrayOf("TemplateTask"),
    },
  },
  TemplateStage: {
    type: "object",
    required: [
      "ref",
      "name",
      "description",
      "priority",
      "startOffsetDays",
      "dueOffsetDays",
      "isRequired",
      "weight",
      "position",
    ],
    properties: {
      ref: { type: "string" },
      name: { type: "string" },
      description: { type: "string" },
      priority: nullableInteger,
      startOffsetDays: nullableInteger,
      dueOffsetDays: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      position: nullableInteger,
    },
  },
  TemplateChecklistItem: {
    type: "object",
    required: ["title", "isRequired", "weight"],
    properties: {
      title: { type: "string" },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
    },
  },
  TemplateGoal: {
    type: "object",
    required: [
      "ref",
      "stageRef",
      "parentRef",
      "title",
      "description",
      "criterionType",
      "priority",
      "dueOffsetDays",
      "isRequired",
      "weight",
      "targetValue",
      "unit",
      "checklistItems",
    ],
    properties: {
      ref: { type: "string" },
      stageRef: nullableString,
      parentRef: nullableString,
      title: { type: "string" },
      description: { type: "string" },
      criterionType: ref("CriterionType"),
      priority: nullableInteger,
      dueOffsetDays: nullableInteger,
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      targetValue: nullableNumber,
      unit: nullableString,
      checklistItems: arrayOf("TemplateChecklistItem"),
    },
  },
  TemplateTask: {
    type: "object",
    required: [
      "ref",
      "goalRef",
      "title",
      "notes",
      "priority",
      "estimatedMinutes",
      "bufferMinutes",
      "isRequired",
      "weight",
      "dependsOnRefs",
    ],
    properties: {
      ref: { type: "string" },
      goalRef: nullableString,
      title: { type: "string" },
      notes: { type: "string" },
      priority: nullableInteger,
      estimatedMinutes: nullableInteger,
      bufferMinutes: { type: "integer", minimum: 0 },
      isRequired: { type: "boolean" },
      weight: { type: "number", minimum: 0 },
      dependsOnRefs: { type: "array", items: { type: "string" } },
    },
  },
  TemplateSummary: {
    type: "object",
    required: [
      "id",
      "name",
      "description",
      "projectType",
      "isBuiltin",
      "currentVersion",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      name: { type: "string" },
      description: { type: "string" },
      projectType: ref("ProjectType"),
      isBuiltin: { type: "boolean" },
      currentVersion: { type: "integer", minimum: 1 },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  TemplateList: {
    type: "object",
    required: ["items"],
    properties: { items: arrayOf("TemplateSummary") },
  },
  TemplateVersionSummary: {
    type: "object",
    required: ["version", "createdAt"],
    properties: {
      version: { type: "integer", minimum: 1 },
      createdAt: dateTime,
    },
  },
  TemplateDetail: {
    allOf: [
      ref("TemplateSummary"),
      {
        type: "object",
        required: ["snapshot", "versions"],
        properties: {
          snapshot: ref("TemplateSnapshot"),
          versions: arrayOf("TemplateVersionSummary"),
        },
      },
    ],
  },
  CreateTemplateInput: {
    type: "object",
    required: ["name"],
    properties: {
      name: { type: "string", minLength: 1 },
      description: { type: "string" },
      projectType: ref("ProjectType"),
      sourceProjectId: nullableUuid,
      snapshot: ref("TemplateSnapshot"),
    },
  },
  UpdateTemplateInput: {
    type: "object",
    properties: {
      name: { type: "string", minLength: 1 },
      description: { type: "string" },
      projectType: ref("ProjectType"),
      snapshot: ref("TemplateSnapshot"),
    },
  },
  CreateProjectFromTemplateInput: {
    type: "object",
    required: ["templateId", "name", "projectType"],
    properties: {
      templateId: uuid,
      templateVersion: nullableInteger,
      name: { type: "string", minLength: 1 },
      projectType: ref("ProjectType"),
      description: { type: "string" },
      startDate: nullableDate,
      dueDate: nullableDate,
    },
  },
  AvailabilityDay: {
    type: "object",
    required: ["weekday", "minutes"],
    properties: {
      weekday: { type: "integer", minimum: 0, maximum: 6 },
      minutes: { type: "integer", minimum: 0, maximum: 1440 },
    },
  },
  AvailabilityResponse: {
    type: "object",
    required: ["configured", "days"],
    properties: {
      configured: { type: "boolean" },
      days: arrayOf("AvailabilityDay"),
    },
  },
  AvailabilityDayInput: {
    type: "object",
    required: ["weekday", "minutes"],
    properties: {
      weekday: { type: "integer", minimum: 0, maximum: 6 },
      minutes: { type: "integer", minimum: 0, maximum: 1440 },
    },
  },
  UpdateAvailabilityInput: {
    type: "object",
    required: ["days"],
    properties: {
      days: arrayOf("AvailabilityDayInput"),
    },
  },
  FocusMode: enumOf("timer", "pomodoro"),
  FocusStatus: enumOf("running", "completed", "cancelled"),
  FocusOutcome: enumOf("completed", "continue", "stuck", "note_only", "cancelled"),
  CompleteFocusOutcome: enumOf("completed", "continue", "stuck", "note_only"),
  FocusSession: {
    type: "object",
    required: [
      "id",
      "taskId",
      "taskTitle",
      "taskNotes",
      "projectId",
      "projectName",
      "mode",
      "status",
      "startedAt",
      "pausedAt",
      "pausedSeconds",
      "elapsedSeconds",
      "outcome",
      "endedAt",
      "minutes",
      "recordId",
      "dependenciesMet",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      taskId: uuid,
      taskTitle: { type: "string" },
      taskNotes: { type: "string" },
      projectId: uuid,
      projectName: { type: "string" },
      mode: ref("FocusMode"),
      status: ref("FocusStatus"),
      startedAt: dateTime,
      pausedAt: nullableDateTime,
      pausedSeconds: { type: "integer", minimum: 0 },
      elapsedSeconds: nullableInteger,
      outcome: { anyOf: [ref("FocusOutcome"), { type: "null" }] },
      endedAt: nullableDateTime,
      minutes: nullableInteger,
      recordId: nullableUuid,
      dependenciesMet: { type: "boolean" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  CurrentFocusResponse: {
    type: "object",
    required: ["session"],
    properties: { session: { anyOf: [ref("FocusSession"), { type: "null" }] } },
  },
  StartFocusInput: {
    type: "object",
    required: ["taskId", "mode"],
    properties: {
      taskId: uuid,
      mode: ref("FocusMode"),
    },
  },
  CompleteFocusInput: {
    type: "object",
    properties: {
      minutes: nullableInteger,
      note: nullableString,
      requestId: { type: "string", minLength: 1, maxLength: 128 },
      outcome: ref("CompleteFocusOutcome"),
      stopPoint: { type: "string", maxLength: 1000 },
      question: { type: "string", maxLength: 2000 },
      projectId: nullableUuid,
    },
  },
  CompleteFocusResponse: {
    type: "object",
    required: ["session", "record"],
    properties: {
      session: ref("FocusSession"),
      record: ref("Record"),
    },
  },
  EntityType: enumOf("project", "stage", "goal", "task", "record_entry", "kb_document"),
  TagScope: enumOf("public", "project"),
  TagCategory: {
    type: "object",
    required: ["id", "name", "createdAt", "updatedAt"],
    properties: {
      id: uuid,
      name: { type: "string" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  TagCategoryList: {
    type: "object",
    required: ["items"],
    properties: { items: arrayOf("TagCategory") },
  },
  CreateTagCategoryInput: {
    type: "object",
    required: ["name"],
    properties: { name: { type: "string", minLength: 1 } },
  },
  UpdateTagCategoryInput: {
    type: "object",
    properties: { name: { type: "string", minLength: 1 } },
  },
  Tag: {
    type: "object",
    required: ["id", "scope", "projectId", "categoryId", "categoryName", "name", "createdAt", "updatedAt"],
    properties: {
      id: uuid,
      scope: ref("TagScope"),
      projectId: nullableUuid,
      categoryId: nullableUuid,
      categoryName: nullableString,
      name: { type: "string" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  TagList: {
    type: "object",
    required: ["items"],
    properties: { items: arrayOf("Tag") },
  },
  CreateTagInput: {
    type: "object",
    required: ["name", "scope"],
    properties: {
      name: { type: "string", minLength: 1 },
      scope: ref("TagScope"),
      projectId: nullableUuid,
      categoryId: nullableUuid,
    },
  },
  UpdateTagInput: {
    type: "object",
    properties: {
      name: { type: "string", minLength: 1 },
      categoryId: nullableUuid,
    },
  },
  EntityTagsResponse: {
    type: "object",
    required: ["items"],
    properties: { items: arrayOf("Tag") },
  },
  AttachTagInput: {
    type: "object",
    required: ["tagId"],
    properties: { tagId: uuid },
  },
  SearchResultItem: {
    type: "object",
    required: ["entityType", "id", "projectId", "projectName", "title", "snippet", "updatedAt"],
    properties: {
      entityType: ref("EntityType"),
      id: uuid,
      projectId: uuid,
      projectName: { type: "string" },
      title: { type: "string" },
      snippet: { type: "string" },
      updatedAt: dateTime,
    },
  },
  SearchResponse: {
    type: "object",
    required: ["query", "items"],
    properties: {
      query: { type: "string" },
      items: arrayOf("SearchResultItem"),
    },
  },
};

const paths = {
  "/projects/{projectId}/stages": {
    post: {
      tags: ["Stages"],
      operationId: "createStage",
      summary: "创建项目阶段",
      security: security.csrf,
      parameters: [idParam("projectId")],
      requestBody: body("CreateStageInput"),
      responses: {
        201: ok("已创建", ref("Stage")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/stages/{stageId}": {
    patch: {
      tags: ["Stages"],
      operationId: "updateStage",
      summary: "更新项目阶段",
      security: security.csrf,
      parameters: [idParam("stageId")],
      requestBody: body("UpdateStageInput"),
      responses: {
        200: ok("已更新", ref("Stage")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/goals/{goalId}/complete": {
    post: {
      tags: ["Goals"],
      operationId: "completeGoal",
      summary: "确认完成目标并保存完成快照",
      security: security.csrf,
      parameters: [idParam("goalId")],
      responses: {
        200: ok("已确认完成", ref("GoalCompletionResult")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/goals/{goalId}/reopen": {
    post: {
      tags: ["Goals"],
      operationId: "reopenGoal",
      summary: "重开已完成目标",
      security: security.csrf,
      parameters: [idParam("goalId")],
      responses: {
        200: ok("已重开", ref("GoalCompletionResult")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/goals/{goalId}/checklist-items": {
    post: {
      tags: ["Goals"],
      operationId: "createChecklistItem",
      summary: "为目标添加清单项",
      security: security.csrf,
      parameters: [idParam("goalId")],
      requestBody: body("CreateChecklistItemInput"),
      responses: {
        201: ok("已创建", ref("Goal")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/checklist-items/{itemId}": {
    patch: {
      tags: ["Goals"],
      operationId: "updateChecklistItem",
      summary: "更新清单项（含完成状态）",
      security: security.csrf,
      parameters: [idParam("itemId")],
      requestBody: body("UpdateChecklistItemInput"),
      responses: {
        200: ok("已更新", ref("Goal")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Goals"],
      operationId: "deleteChecklistItem",
      summary: "删除清单项",
      security: security.csrf,
      parameters: [idParam("itemId")],
      responses: {
        200: ok("已删除", ref("Goal")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/goals/{goalId}/exam-attempts": {
    post: {
      tags: ["Goals"],
      operationId: "createExamAttempt",
      summary: "为目标添加考试成绩",
      security: security.csrf,
      parameters: [idParam("goalId")],
      requestBody: body("CreateExamAttemptInput"),
      responses: {
        201: ok("已创建", ref("Goal")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/exam-attempts/{attemptId}": {
    delete: {
      tags: ["Goals"],
      operationId: "deleteExamAttempt",
      summary: "删除考试成绩",
      security: security.csrf,
      parameters: [idParam("attemptId")],
      responses: {
        200: ok("已删除", ref("Goal")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/goals/{goalId}/checkpoints": {
    post: {
      tags: ["Goals"],
      operationId: "createCheckpoint",
      summary: "为目标添加检查点",
      security: security.csrf,
      parameters: [idParam("goalId")],
      requestBody: body("CreateCheckpointInput"),
      responses: {
        201: ok("已创建", ref("Goal")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/checkpoints/{checkpointId}": {
    patch: {
      tags: ["Goals"],
      operationId: "updateCheckpoint",
      summary: "更新检查点",
      security: security.csrf,
      parameters: [idParam("checkpointId")],
      requestBody: body("UpdateCheckpointInput"),
      responses: {
        200: ok("已更新", ref("Goal")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Goals"],
      operationId: "deleteCheckpoint",
      summary: "删除检查点",
      security: security.csrf,
      parameters: [idParam("checkpointId")],
      responses: {
        200: ok("已删除", ref("Goal")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/tasks/{taskId}/split": {
    post: {
      tags: ["Tasks"],
      operationId: "splitTask",
      summary: "把未完成任务拆分为多个新任务",
      security: security.csrf,
      parameters: [idParam("taskId")],
      requestBody: body("SplitTaskInput"),
      responses: {
        200: ok("已拆分", ref("SplitTaskResponse")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/templates": {
    get: {
      tags: ["Templates"],
      operationId: "listTemplates",
      summary: "列出可用模板（内置与当前账户）",
      security: security.auth,
      responses: {
        200: ok("模板列表", ref("TemplateList")),
        ...errors(401),
      },
    },
    post: {
      tags: ["Templates"],
      operationId: "createTemplate",
      summary: "手动创建模板或从现有项目另存为模板",
      security: security.csrf,
      requestBody: body("CreateTemplateInput"),
      responses: {
        201: ok("已创建", ref("TemplateDetail")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/templates/{templateId}": {
    get: {
      tags: ["Templates"],
      operationId: "getTemplate",
      summary: "获取模板详情与版本",
      security: security.auth,
      parameters: [idParam("templateId")],
      responses: {
        200: ok("模板详情", ref("TemplateDetail")),
        ...errors(401, 404),
      },
    },
    patch: {
      tags: ["Templates"],
      operationId: "updateTemplate",
      summary: "编辑模板（生成新版本）",
      security: security.csrf,
      parameters: [idParam("templateId")],
      requestBody: body("UpdateTemplateInput"),
      responses: {
        200: ok("已更新", ref("TemplateDetail")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Templates"],
      operationId: "deleteTemplate",
      summary: "删除用户模板（内置模板不可删除）",
      security: security.csrf,
      parameters: [idParam("templateId")],
      responses: {
        204: noContent("已删除"),
        ...errors(401, 403, 404),
      },
    },
  },
  "/projects/from-template": {
    post: {
      tags: ["Templates"],
      operationId: "createProjectFromTemplate",
      summary: "从模板新建项目（只创建，不向已有项目追加）",
      security: security.csrf,
      requestBody: body("CreateProjectFromTemplateInput"),
      responses: {
        201: ok("项目已创建", ref("ProjectDetail")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/account/availability": {
    get: {
      tags: ["Availability"],
      operationId: "getAvailability",
      summary: "获取每周可用学习时间",
      security: security.auth,
      responses: {
        200: ok("可用时间", ref("AvailabilityResponse")),
        ...errors(401),
      },
    },
    put: {
      tags: ["Availability"],
      operationId: "updateAvailability",
      summary: "保存每周可用学习时间（7 天 0–1440 分钟）",
      security: security.csrf,
      requestBody: body("UpdateAvailabilityInput"),
      responses: {
        200: ok("已保存", ref("AvailabilityResponse")),
        ...errors(400, 401, 403),
      },
    },
    delete: {
      tags: ["Availability"],
      operationId: "deleteAvailability",
      summary: "清除每周可用时间配置",
      security: security.csrf,
      responses: {
        204: noContent("已清除"),
        ...errors(401, 403),
      },
    },
  },
  "/focus-sessions/current": {
    get: {
      tags: ["Focus"],
      operationId: "getCurrentFocus",
      summary: "获取进行中的专注会话",
      security: security.auth,
      responses: {
        200: ok("当前会话", ref("CurrentFocusResponse")),
        ...errors(401),
      },
    },
  },
  "/focus-sessions": {
    post: {
      tags: ["Focus"],
      operationId: "startFocus",
      summary: "开始任务专注（timer 或 pomodoro）",
      security: security.csrf,
      requestBody: body("StartFocusInput"),
      responses: {
        201: ok("已开始专注", ref("FocusSession")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/focus-sessions/{focusSessionId}/pause": {
    post: {
      tags: ["Focus"],
      operationId: "pauseFocus",
      summary: "暂停正在进行的专注",
      security: security.csrf,
      parameters: [idParam("focusSessionId")],
      responses: {
        200: ok("已暂停", ref("FocusSession")),
        ...errors(401, 403, 404, 409),
      },
    },
  },
  "/focus-sessions/{focusSessionId}/resume": {
    post: {
      tags: ["Focus"],
      operationId: "resumeFocus",
      summary: "继续已暂停的专注",
      security: security.csrf,
      parameters: [idParam("focusSessionId")],
      responses: {
        200: ok("已继续", ref("FocusSession")),
        ...errors(401, 403, 404, 409),
      },
    },
  },
  "/focus-sessions/{focusSessionId}/complete": {
    post: {
      tags: ["Focus"],
      operationId: "completeFocus",
      summary: "结束专注并按结果写入学习记录",
      security: security.csrf,
      parameters: [idParam("focusSessionId")],
      requestBody: body("CompleteFocusInput"),
      responses: {
        200: ok("已结束并生成记录", ref("CompleteFocusResponse")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/focus-sessions/{focusSessionId}": {
    delete: {
      tags: ["Focus"],
      operationId: "cancelFocus",
      summary: "取消专注（不写学习记录）",
      security: security.csrf,
      parameters: [idParam("focusSessionId")],
      responses: {
        204: noContent("已取消"),
        ...errors(401, 403, 404, 409),
      },
    },
  },
  "/tag-categories": {
    get: {
      tags: ["Tags"],
      operationId: "listTagCategories",
      summary: "列出标签分类",
      security: security.auth,
      responses: {
        200: ok("分类列表", ref("TagCategoryList")),
        ...errors(401),
      },
    },
    post: {
      tags: ["Tags"],
      operationId: "createTagCategory",
      summary: "创建标签分类",
      security: security.csrf,
      requestBody: body("CreateTagCategoryInput"),
      responses: {
        201: ok("已创建", ref("TagCategory")),
        ...errors(400, 401, 403, 409),
      },
    },
  },
  "/tag-categories/{categoryId}": {
    patch: {
      tags: ["Tags"],
      operationId: "updateTagCategory",
      summary: "重命名标签分类",
      security: security.csrf,
      parameters: [idParam("categoryId")],
      requestBody: body("UpdateTagCategoryInput"),
      responses: {
        200: ok("已更新", ref("TagCategory")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Tags"],
      operationId: "deleteTagCategory",
      summary: "删除标签分类（只解除标签分类）",
      security: security.csrf,
      parameters: [idParam("categoryId")],
      responses: {
        204: noContent("已删除"),
        ...errors(401, 403, 404),
      },
    },
  },
  "/tags": {
    get: {
      tags: ["Tags"],
      operationId: "listTags",
      summary: "列出公共或项目标签",
      security: security.auth,
      parameters: [
        queryParam("scope", ref("TagScope"), "标签作用域"),
        queryParam("projectId", uuid, "项目内标签所属项目"),
        queryParam("categoryId", uuid, "按分类筛选"),
        queryParam("q", { type: "string" }, "按名称关键词筛选"),
      ],
      responses: {
        200: ok("标签列表", ref("TagList")),
        ...errors(400, 401, 404),
      },
    },
    post: {
      tags: ["Tags"],
      operationId: "createTag",
      summary: "创建公共标签或项目内标签",
      security: security.csrf,
      requestBody: body("CreateTagInput"),
      responses: {
        201: ok("已创建", ref("Tag")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/tags/{tagId}": {
    patch: {
      tags: ["Tags"],
      operationId: "updateTag",
      summary: "重命名标签或调整分类",
      security: security.csrf,
      parameters: [idParam("tagId")],
      requestBody: body("UpdateTagInput"),
      responses: {
        200: ok("已更新", ref("Tag")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Tags"],
      operationId: "deleteTag",
      summary: "删除标签及其挂载关系",
      security: security.csrf,
      parameters: [idParam("tagId")],
      responses: {
        204: noContent("已删除"),
        ...errors(401, 403, 404),
      },
    },
  },
  "/entities/{entityType}/{entityId}/tags": {
    get: {
      tags: ["Tags"],
      operationId: "listEntityTags",
      summary: "列出实体挂载的标签",
      security: security.auth,
      parameters: [pathParam("entityType", ref("EntityType")), idParam("entityId")],
      responses: {
        200: ok("实体标签", ref("EntityTagsResponse")),
        ...errors(400, 401, 404),
      },
    },
    post: {
      tags: ["Tags"],
      operationId: "attachTag",
      summary: "给实体挂载标签",
      security: security.csrf,
      parameters: [pathParam("entityType", ref("EntityType")), idParam("entityId")],
      requestBody: body("AttachTagInput"),
      responses: {
        201: ok("已挂载", ref("EntityTagsResponse")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/entities/{entityType}/{entityId}/tags/{tagId}": {
    delete: {
      tags: ["Tags"],
      operationId: "detachTag",
      summary: "卸载实体标签",
      security: security.csrf,
      parameters: [
        pathParam("entityType", ref("EntityType")),
        idParam("entityId"),
        idParam("tagId"),
      ],
      responses: {
        204: noContent("已卸载"),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/search": {
    get: {
      tags: ["Search"],
      operationId: "globalSearch",
      summary: "全局关键词搜索（项目/阶段/目标/任务/记录条目/知识库文档）",
      security: security.auth,
      parameters: [
        queryParam("q", { type: "string", minLength: 1, maxLength: 100 }, "关键词", true),
        queryParam("types", { type: "string" }, "逗号分隔的实体类型"),
        queryParam("projectId", uuid, "按项目筛选"),
        queryParam("tagId", uuid, "按标签筛选"),
      ],
      responses: {
        200: ok("搜索结果", ref("SearchResponse")),
        ...errors(400, 401),
      },
    },
  },
};

export function applyV02(document) {
  document.info.version = "0.3.0";
  document.info.description =
    "Learna V0.2 REST API 契约。范围：规划与组织（项目结构、目标标准与进度、规划约束、模板、标签与搜索）。V0.2 不扩展 AI。所有 /api/v1 下的受保护接口使用会话 Cookie；非 GET/HEAD/OPTIONS 请求还需 X-CSRF-Token 请求头。";
  document.servers = [{ url: "/api/v1", description: "V0.2 API 基础路径" }];
  for (const tag of tags) {
    if (!document.tags.some((item) => item.name === tag.name)) {
      document.tags.push(tag);
    }
  }
  const target = document.components.schemas;
  for (const [name, schema] of Object.entries(schemas)) {
    target[name] = schema;
  }
  delete target.ProgressMode;
  Object.assign(document.paths, paths);
}
