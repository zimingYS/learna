import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { applyV02 } from "./openapi-v02.mjs";
import { applyV03 } from "./openapi-v03.mjs";
import { applyV04 } from "./openapi-v04.mjs";
import { applyV05 } from "./openapi-v05.mjs";
import { applyV06 } from "./openapi-v06.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const outputPath = resolve(root, "apps", "api", "openapi.json");

const s = (name) => ({ $ref: `#/components/schemas/${name}` });
const json = (schema) => ({ "application/json": { schema } });
const ok = (description, schema) => ({ description, content: json(schema) });
const error = (name) => ({ $ref: `#/components/responses/${name}` });
const errorCodes = {
  400: "BadRequest",
  401: "Unauthorized",
  403: "Forbidden",
  404: "NotFound",
  409: "Conflict",
  503: "ServiceUnavailable",
};
const errors = (...codes) =>
  Object.fromEntries(codes.map((code) => [String(code), error(errorCodes[code])]));
const body = (name) => ({ required: true, content: json(s(name)) });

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

const idParam = (name) => ({
  name,
  in: "path",
  required: true,
  schema: uuid,
});
const dateParam = (name) => ({
  name,
  in: "path",
  required: true,
  schema: date,
});
const queryParam = (name, schema, description, required = false) => ({
  name,
  in: "query",
  required,
  description,
  schema,
});

const security = {
  none: [],
  auth: [{ cookieAuth: [] }],
  csrf: [{ cookieAuth: [], csrfToken: [] }],
};

const tags = [
  { name: "Auth", description: "注册、登录、登出和当前会话" },
  { name: "Account", description: "账户资料与学习时区" },
  { name: "Projects", description: "项目" },
  { name: "Goals", description: "目标" },
  { name: "Tasks", description: "任务" },
  { name: "Planning", description: "今日计划与计划项" },
  { name: "Records", description: "学习记录" },
  { name: "Archives", description: "每日档案" },
  { name: "Stats", description: "统计" },
  { name: "Knowledge Base", description: "项目知识库" },
  { name: "AI", description: "AI 对话与记录解析" },
];

const schemas = {
  User: {
    type: "object",
    required: ["id", "email", "displayName", "timezone", "createdAt", "updatedAt"],
    properties: {
      id: uuid,
      email: { type: "string", format: "email" },
      displayName: { type: "string" },
      timezone: { type: "string" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  SessionResponse: {
    type: "object",
    required: ["user", "csrfToken", "currentLearningDate"],
    properties: {
      user: s("User"),
      csrfToken: { type: "string" },
      currentLearningDate: date,
    },
  },
  AccountResponse: {
    type: "object",
    required: ["user", "currentLearningDate"],
    properties: {
      user: s("User"),
      currentLearningDate: date,
    },
  },
  LoginInput: {
    type: "object",
    required: ["email", "password"],
    properties: {
      email: { type: "string", format: "email" },
      password: { type: "string" },
    },
  },
  RegisterInput: {
    type: "object",
    required: ["email", "password", "timezone"],
    properties: {
      email: { type: "string", format: "email" },
      password: { type: "string", minLength: 8, maxLength: 128 },
      displayName: { type: "string", minLength: 1, maxLength: 80 },
      timezone: { type: "string", description: "IANA 时区，例如 Asia/Shanghai" },
    },
  },
  UpdateAccountInput: {
    type: "object",
    properties: {
      displayName: { type: "string", minLength: 1, maxLength: 80 },
      timezone: { type: "string", description: "IANA 时区，例如 Asia/Shanghai" },
    },
  },
  ProjectStatus: {
    type: "string",
    enum: ["active", "paused", "completed", "archived"],
  },
  Project: {
    type: "object",
    required: [
      "id",
      "name",
      "description",
      "status",
      "aiExcluded",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      name: { type: "string" },
      description: { type: "string" },
      status: s("ProjectStatus"),
      aiExcluded: { type: "boolean" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  ProjectListResponse: {
    type: "object",
    required: ["items"],
    properties: {
      items: { type: "array", items: s("Project") },
    },
  },
  GoalProgress: {
    type: "object",
    required: ["percent", "done", "total"],
    properties: {
      percent: { type: "number" },
      done: nullableInteger,
      total: nullableInteger,
    },
  },
  ProgressMode: {
    type: "string",
    enum: ["task_count", "manual_percent"],
  },
  Goal: {
    type: "object",
    required: [
      "id",
      "projectId",
      "title",
      "description",
      "progressMode",
      "manualPercent",
      "progress",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      projectId: uuid,
      title: { type: "string" },
      description: { type: "string" },
      progressMode: s("ProgressMode"),
      manualPercent: {
        type: ["integer", "null"],
        minimum: 0,
        maximum: 100,
      },
      progress: s("GoalProgress"),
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
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  ProjectDetail: {
    type: "object",
    required: ["project", "goals", "tasks"],
    properties: {
      project: s("Project"),
      goals: { type: "array", items: s("Goal") },
      tasks: { type: "array", items: s("Task") },
    },
  },
  ProjectRef: {
    type: "object",
    required: ["id", "name"],
    properties: {
      id: uuid,
      name: { type: "string" },
    },
  },
  CreateProjectInput: {
    type: "object",
    required: ["name"],
    properties: {
      name: { type: "string", minLength: 1 },
      description: { type: "string" },
    },
  },
  UpdateProjectInput: {
    type: "object",
    properties: {
      name: { type: "string", minLength: 1 },
      description: { type: "string" },
      status: s("ProjectStatus"),
      aiExcluded: { type: "boolean" },
    },
  },
  CreateGoalInput: {
    type: "object",
    required: ["title"],
    properties: {
      title: { type: "string", minLength: 1 },
      description: { type: "string" },
      progressMode: s("ProgressMode"),
      manualPercent: {
        type: ["integer", "null"],
        minimum: 0,
        maximum: 100,
      },
    },
  },
  UpdateGoalInput: {
    type: "object",
    properties: {
      title: { type: "string", minLength: 1 },
      description: { type: "string" },
      progressMode: s("ProgressMode"),
      manualPercent: {
        type: ["integer", "null"],
        minimum: 0,
        maximum: 100,
      },
    },
  },
  CreateTaskInput: {
    type: "object",
    required: ["title"],
    properties: {
      title: { type: "string", minLength: 1 },
      notes: { type: "string" },
      goalId: nullableUuid,
    },
  },
  UpdateTaskInput: {
    type: "object",
    properties: {
      title: { type: "string", minLength: 1 },
      notes: { type: "string" },
      goalId: nullableUuid,
    },
  },
  PlanItemStatus: {
    type: "string",
    enum: ["planned", "done", "cancelled"],
  },
  PlanItem: {
    type: "object",
    required: [
      "id",
      "plannedFor",
      "status",
      "completedAt",
      "pinnedAt",
      "task",
      "project",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      plannedFor: date,
      status: s("PlanItemStatus"),
      completedAt: nullableDateTime,
      pinnedAt: nullableDateTime,
      task: s("Task"),
      project: s("ProjectRef"),
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  PlanResponse: {
    type: "object",
    required: ["date", "items"],
    properties: {
      date,
      items: { type: "array", items: s("PlanItem") },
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
    properties: {
      plannedFor: date,
    },
  },
  RecordEntry: {
    type: "object",
    required: ["id", "projectId", "projectName", "content", "minutes", "aiExcluded"],
    properties: {
      id: uuid,
      projectId: uuid,
      projectName: { type: "string" },
      content: { type: "string" },
      minutes: { type: "integer", minimum: 1 },
      aiExcluded: { type: "boolean" },
    },
  },
  Record: {
    type: "object",
    required: [
      "id",
      "learnedOn",
      "occurredAt",
      "totalMinutes",
      "createdVia",
      "entries",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      learnedOn: date,
      occurredAt: dateTime,
      totalMinutes: { type: "integer", minimum: 1 },
      createdVia: { type: "string", enum: ["manual", "ai_assisted"] },
      entries: { type: "array", items: s("RecordEntry") },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  ArchiveEntry: {
    type: "object",
    required: ["id", "recordId", "content", "minutes", "aiExcluded", "occurredAt"],
    properties: {
      id: uuid,
      recordId: uuid,
      content: { type: "string" },
      minutes: { type: "integer", minimum: 1 },
      aiExcluded: { type: "boolean" },
      occurredAt: dateTime,
    },
  },
  ArchiveSection: {
    type: "object",
    required: ["project", "totalMinutes", "entries"],
    properties: {
      project: s("ProjectRef"),
      totalMinutes: { type: "integer", minimum: 0 },
      entries: { type: "array", items: s("ArchiveEntry") },
    },
  },
  Archive: {
    type: "object",
    required: ["date", "totalMinutes", "sections"],
    properties: {
      date,
      totalMinutes: { type: "integer", minimum: 0 },
      sections: { type: "array", items: s("ArchiveSection") },
    },
  },
  RecordEntryInput: {
    type: "object",
    required: ["projectId", "content", "minutes"],
    properties: {
      projectId: uuid,
      content: { type: "string", minLength: 1 },
      minutes: { type: "integer", minimum: 1 },
      aiExcluded: { type: "boolean" },
    },
  },
  CreateRecordRequest: {
    type: "object",
    required: ["totalMinutes", "entries"],
    properties: {
      totalMinutes: { type: "integer", minimum: 1 },
      createdVia: { type: "string", enum: ["manual", "ai_assisted"] },
      requestId: { type: "string", minLength: 1, maxLength: 128 },
      entries: { type: "array", minItems: 1, items: s("RecordEntryInput") },
    },
  },
  UpdateRecordRequest: {
    type: "object",
    required: ["totalMinutes", "entries"],
    properties: {
      totalMinutes: { type: "integer", minimum: 1 },
      entries: { type: "array", minItems: 1, items: s("RecordEntryInput") },
    },
  },
  PlanCompletion: {
    type: "object",
    required: ["done", "planned", "percent"],
    properties: {
      done: { type: "integer", minimum: 0 },
      planned: { type: "integer", minimum: 0 },
      percent: nullableNumber,
    },
  },
  ProjectMinutes: {
    type: "object",
    required: ["projectId", "projectName", "minutes"],
    properties: {
      projectId: uuid,
      projectName: { type: "string" },
      minutes: { type: "integer", minimum: 0 },
    },
  },
  PeriodStats: {
    type: "object",
    required: ["from", "to", "totalMinutes", "byProject", "planCompletion"],
    properties: {
      from: date,
      to: date,
      totalMinutes: { type: "integer", minimum: 0 },
      byProject: { type: "array", items: s("ProjectMinutes") },
      planCompletion: s("PlanCompletion"),
    },
  },
  OverviewGoal: {
    type: "object",
    required: ["projectId", "projectName", "goalId", "title", "progress"],
    properties: {
      projectId: uuid,
      projectName: { type: "string" },
      goalId: uuid,
      title: { type: "string" },
      progress: s("GoalProgress"),
    },
  },
  OverviewStats: {
    type: "object",
    required: ["timezone", "generatedAt", "week", "last30Days", "activeDays7", "goals"],
    properties: {
      timezone: { type: "string" },
      generatedAt: dateTime,
      week: s("PeriodStats"),
      last30Days: s("PeriodStats"),
      activeDays7: { type: "integer", minimum: 0 },
      goals: { type: "array", items: s("OverviewGoal") },
    },
  },
  ProjectPeriodStats: {
    type: "object",
    required: ["from", "to", "totalMinutes", "planCompletion"],
    properties: {
      from: date,
      to: date,
      totalMinutes: { type: "integer", minimum: 0 },
      planCompletion: s("PlanCompletion"),
    },
  },
  ProjectStats: {
    type: "object",
    required: [
      "projectId",
      "timezone",
      "generatedAt",
      "week",
      "last30Days",
      "activeDays7",
    ],
    properties: {
      projectId: uuid,
      timezone: { type: "string" },
      generatedAt: dateTime,
      week: s("ProjectPeriodStats"),
      last30Days: s("ProjectPeriodStats"),
      activeDays7: { type: "integer", minimum: 0 },
    },
  },
  KbFolder: {
    type: "object",
    required: ["id", "projectId", "parentId", "name", "createdAt", "updatedAt"],
    properties: {
      id: uuid,
      projectId: uuid,
      parentId: nullableUuid,
      name: { type: "string" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  KbDocumentSummary: {
    type: "object",
    required: [
      "id",
      "projectId",
      "folderId",
      "title",
      "aiExcluded",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      projectId: uuid,
      folderId: nullableUuid,
      title: { type: "string" },
      aiExcluded: { type: "boolean" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  KbDocument: {
    type: "object",
    required: [
      "id",
      "projectId",
      "folderId",
      "title",
      "aiExcluded",
      "contentMd",
      "createdAt",
      "updatedAt",
    ],
    properties: {
      id: uuid,
      projectId: uuid,
      folderId: nullableUuid,
      title: { type: "string" },
      aiExcluded: { type: "boolean" },
      contentMd: { type: "string" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  KbTree: {
    type: "object",
    required: ["folders", "documents"],
    properties: {
      folders: { type: "array", items: s("KbFolder") },
      documents: { type: "array", items: s("KbDocumentSummary") },
    },
  },
  KbSearchItem: {
    type: "object",
    required: ["id", "folderId", "title", "snippet", "updatedAt"],
    properties: {
      id: uuid,
      folderId: nullableUuid,
      title: { type: "string" },
      snippet: { type: "string" },
      updatedAt: dateTime,
    },
  },
  KbSearchResponse: {
    type: "object",
    required: ["items"],
    properties: {
      items: { type: "array", items: s("KbSearchItem") },
    },
  },
  CreateFolderRequest: {
    type: "object",
    required: ["name"],
    properties: {
      name: { type: "string", minLength: 1 },
      parentId: nullableUuid,
    },
  },
  UpdateFolderRequest: {
    type: "object",
    properties: {
      name: { type: "string", minLength: 1 },
      parentId: nullableUuid,
    },
  },
  CreateDocumentRequest: {
    type: "object",
    required: ["title"],
    properties: {
      title: { type: "string", minLength: 1 },
      folderId: nullableUuid,
      contentMd: { type: "string" },
      aiExcluded: { type: "boolean" },
    },
  },
  UpdateDocumentRequest: {
    type: "object",
    properties: {
      title: { type: "string", minLength: 1 },
      folderId: nullableUuid,
      contentMd: { type: "string" },
      aiExcluded: { type: "boolean" },
    },
  },
  CitationType: {
    type: "string",
    enum: ["project", "goal", "task", "plan_item", "record_entry", "kb_document"],
  },
  Citation: {
    type: "object",
    required: ["index", "type", "id", "label", "href"],
    properties: {
      index: { type: "integer", minimum: 1 },
      type: s("CitationType"),
      id: uuid,
      label: { type: "string" },
      href: { type: "string" },
    },
  },
  ChatSession: {
    type: "object",
    required: ["id", "projectId", "title", "createdAt", "updatedAt"],
    properties: {
      id: uuid,
      projectId: uuid,
      title: { type: "string" },
      createdAt: dateTime,
      updatedAt: dateTime,
    },
  },
  ChatMessage: {
    type: "object",
    required: ["id", "role", "content", "citations", "model", "createdAt"],
    properties: {
      id: uuid,
      role: { type: "string", enum: ["user", "assistant"] },
      content: { type: "string" },
      citations: { type: "array", items: s("Citation") },
      model: nullableString,
      createdAt: dateTime,
    },
  },
  ChatSessionDetail: {
    type: "object",
    required: ["session", "messages"],
    properties: {
      session: s("ChatSession"),
      messages: { type: "array", items: s("ChatMessage") },
    },
  },
  ChatSessionListResponse: {
    type: "object",
    required: ["items"],
    properties: {
      items: { type: "array", items: s("ChatSession") },
    },
  },
  ChatRequest: {
    type: "object",
    required: ["message"],
    properties: {
      sessionId: nullableUuid,
      message: { type: "string", minLength: 1 },
    },
  },
  ParseRecordRequest: {
    type: "object",
    required: ["text"],
    properties: {
      text: { type: "string", minLength: 1 },
    },
  },
  ParseEntry: {
    type: "object",
    required: ["projectId", "projectName", "content", "minutes"],
    properties: {
      projectId: uuid,
      projectName: { type: "string" },
      content: { type: "string" },
      minutes: nullableInteger,
    },
  },
  ParseCandidate: {
    type: "object",
    required: ["totalMinutes", "entries", "warnings"],
    properties: {
      totalMinutes: nullableInteger,
      entries: { type: "array", items: s("ParseEntry") },
      warnings: { type: "array", items: { type: "string" } },
    },
  },
  ParseRecordResponse: {
    type: "object",
    required: ["candidate", "redactions", "model"],
    properties: {
      candidate: s("ParseCandidate"),
      redactions: { type: "array", items: { type: "string" } },
      model: { type: "string" },
    },
  },
  ChatStreamMeta: {
    type: "object",
    required: ["sessionId", "userMessage", "redactions"],
    properties: {
      sessionId: uuid,
      userMessage: s("ChatMessage"),
      redactions: { type: "array", items: { type: "string" } },
    },
  },
  ChatDelta: {
    type: "object",
    required: ["text"],
    properties: {
      text: { type: "string" },
    },
  },
  ChatDone: {
    type: "object",
    required: ["message"],
    properties: {
      message: s("ChatMessage"),
    },
  },
  ErrorDetail: {
    type: "object",
    required: ["code", "message", "requestId"],
    properties: {
      code: { type: "string" },
      message: { type: "string" },
      details: nullableObject,
      requestId: { type: "string" },
    },
  },
  ErrorResponse: {
    type: "object",
    required: ["error"],
    properties: {
      error: s("ErrorDetail"),
    },
  },
};

const paths = {
  "/auth/register": {
    post: {
      tags: ["Auth"],
      operationId: "register",
      summary: "注册并登录",
      security: security.none,
      requestBody: body("RegisterInput"),
      responses: {
        201: ok("注册成功；设置会话 Cookie", s("SessionResponse")),
        ...errors(400, 409),
      },
    },
  },
  "/auth/login": {
    post: {
      tags: ["Auth"],
      operationId: "login",
      summary: "登录",
      security: security.none,
      requestBody: body("LoginInput"),
      responses: {
        200: ok("登录成功；设置会话 Cookie", s("SessionResponse")),
        ...errors(400, 401),
      },
    },
  },
  "/auth/logout": {
    post: {
      tags: ["Auth"],
      operationId: "logout",
      summary: "登出当前会话",
      security: security.csrf,
      responses: {
        204: { description: "已登出；清除 Cookie" },
        ...errors(401, 403),
      },
    },
  },
  "/auth/me": {
    get: {
      tags: ["Auth"],
      operationId: "getCurrentSession",
      summary: "获取当前会话与用户",
      security: security.auth,
      responses: {
        200: ok("当前会话", s("SessionResponse")),
        ...errors(401),
      },
    },
  },
  "/account": {
    patch: {
      tags: ["Account"],
      operationId: "updateAccount",
      summary: "更新账户资料",
      security: security.csrf,
      requestBody: body("UpdateAccountInput"),
      responses: {
        200: ok("已更新", s("AccountResponse")),
        ...errors(400, 401, 403),
      },
    },
  },
  "/projects": {
    get: {
      tags: ["Projects"],
      operationId: "listProjects",
      summary: "列出项目",
      security: security.auth,
      parameters: [
        queryParam("status", s("ProjectStatus"), "按状态筛选"),
      ],
      responses: {
        200: ok("项目列表", s("ProjectListResponse")),
        ...errors(400, 401),
      },
    },
    post: {
      tags: ["Projects"],
      operationId: "createProject",
      summary: "创建项目",
      security: security.csrf,
      requestBody: body("CreateProjectInput"),
      responses: {
        201: ok("已创建", s("Project")),
        ...errors(400, 401, 403),
      },
    },
  },
  "/projects/{projectId}": {
    get: {
      tags: ["Projects"],
      operationId: "getProject",
      summary: "获取项目详情",
      security: security.auth,
      parameters: [idParam("projectId")],
      responses: {
        200: ok("项目详情", s("ProjectDetail")),
        ...errors(401, 404),
      },
    },
    patch: {
      tags: ["Projects"],
      operationId: "updateProject",
      summary: "更新项目",
      security: security.csrf,
      parameters: [idParam("projectId")],
      requestBody: body("UpdateProjectInput"),
      responses: {
        200: ok("已更新", s("Project")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/projects/{projectId}/goals": {
    post: {
      tags: ["Goals"],
      operationId: "createGoal",
      summary: "创建目标",
      security: security.csrf,
      parameters: [idParam("projectId")],
      requestBody: body("CreateGoalInput"),
      responses: {
        201: ok("已创建", s("Goal")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/goals/{goalId}": {
    patch: {
      tags: ["Goals"],
      operationId: "updateGoal",
      summary: "更新目标",
      security: security.csrf,
      parameters: [idParam("goalId")],
      requestBody: body("UpdateGoalInput"),
      responses: {
        200: ok("已更新", s("Goal")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/projects/{projectId}/tasks": {
    post: {
      tags: ["Tasks"],
      operationId: "createTask",
      summary: "创建任务",
      security: security.csrf,
      parameters: [idParam("projectId")],
      requestBody: body("CreateTaskInput"),
      responses: {
        201: ok("已创建", s("Task")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/tasks/{taskId}": {
    patch: {
      tags: ["Tasks"],
      operationId: "updateTask",
      summary: "更新任务",
      security: security.csrf,
      parameters: [idParam("taskId")],
      requestBody: body("UpdateTaskInput"),
      responses: {
        200: ok("已更新", s("Task")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/plan": {
    get: {
      tags: ["Planning"],
      operationId: "getPlan",
      summary: "获取学习日的计划",
      security: security.auth,
      parameters: [
        queryParam("date", date, "学习日；省略时取账户当前学习日"),
        queryParam("projectId", uuid, "按项目筛选"),
      ],
      responses: {
        200: ok("计划", s("PlanResponse")),
        ...errors(400, 401, 404),
      },
    },
  },
  "/plan-items": {
    post: {
      tags: ["Planning"],
      operationId: "createPlanItem",
      summary: "把任务安排到某个学习日",
      security: security.csrf,
      requestBody: body("CreatePlanItemRequest"),
      responses: {
        201: ok("已安排", s("PlanItem")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/plan-items/{planItemId}": {
    patch: {
      tags: ["Planning"],
      operationId: "updatePlanItem",
      summary: "调整计划日期",
      security: security.csrf,
      parameters: [idParam("planItemId")],
      requestBody: body("UpdatePlanItemRequest"),
      responses: {
        200: ok("已调整", s("PlanItem")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Planning"],
      operationId: "cancelPlanItem",
      summary: "取消计划项（不删除任务）",
      security: security.csrf,
      parameters: [idParam("planItemId")],
      responses: {
        204: { description: "已取消" },
        ...errors(401, 403, 404, 409),
      },
    },
  },
  "/plan-items/{planItemId}/pin": {
    post: {
      tags: ["Planning"],
      operationId: "pinPlanItem",
      summary: "把计划项设为当日主任务",
      security: security.csrf,
      parameters: [idParam("planItemId")],
      responses: {
        200: ok("已设为主任务", s("PlanItem")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Planning"],
      operationId: "unpinPlanItem",
      summary: "取消计划项的当日主任务标记",
      security: security.csrf,
      parameters: [idParam("planItemId")],
      responses: {
        200: ok("已取消主任务", s("PlanItem")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/plan-items/{planItemId}/complete": {
    post: {
      tags: ["Planning"],
      operationId: "completePlanItem",
      summary: "完成计划项",
      security: security.csrf,
      parameters: [idParam("planItemId")],
      responses: {
        200: ok("已完成", s("PlanItem")),
        ...errors(401, 403, 404, 409),
      },
    },
  },
  "/records": {
    post: {
      tags: ["Records"],
      operationId: "createRecord",
      summary: "创建学习记录",
      security: security.csrf,
      requestBody: body("CreateRecordRequest"),
      responses: {
        201: ok("已创建", s("Record")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/records/{recordId}": {
    get: {
      tags: ["Records"],
      operationId: "getRecord",
      summary: "获取学习记录",
      security: security.auth,
      parameters: [idParam("recordId")],
      responses: {
        200: ok("学习记录", s("Record")),
        ...errors(401, 404),
      },
    },
    put: {
      tags: ["Records"],
      operationId: "updateRecord",
      summary: "整体替换学习记录",
      security: security.csrf,
      parameters: [idParam("recordId")],
      requestBody: body("UpdateRecordRequest"),
      responses: {
        200: ok("已更新", s("Record")),
        ...errors(400, 401, 403, 404),
      },
    },
  },
  "/archives/{date}": {
    get: {
      tags: ["Archives"],
      operationId: "getArchive",
      summary: "获取某学习日的档案",
      security: security.auth,
      parameters: [dateParam("date")],
      responses: {
        200: ok("学习日档案；无记录时返回空档案", s("Archive")),
        ...errors(400, 401),
      },
    },
  },
  "/stats/overview": {
    get: {
      tags: ["Stats"],
      operationId: "getOverviewStats",
      summary: "获取跨项目统计",
      security: security.auth,
      responses: {
        200: ok("统计", s("OverviewStats")),
        ...errors(401),
      },
    },
  },
  "/projects/{projectId}/stats": {
    get: {
      tags: ["Stats"],
      operationId: "getProjectStats",
      summary: "获取项目统计",
      security: security.auth,
      parameters: [idParam("projectId")],
      responses: {
        200: ok("项目统计", s("ProjectStats")),
        ...errors(401, 404),
      },
    },
  },
  "/projects/{projectId}/kb/tree": {
    get: {
      tags: ["Knowledge Base"],
      operationId: "getKbTree",
      summary: "获取项目知识库树",
      security: security.auth,
      parameters: [idParam("projectId")],
      responses: {
        200: ok("知识库树", s("KbTree")),
        ...errors(401, 404),
      },
    },
  },
  "/projects/{projectId}/kb/search": {
    get: {
      tags: ["Knowledge Base"],
      operationId: "searchKb",
      summary: "搜索项目知识库",
      security: security.auth,
      parameters: [
        idParam("projectId"),
        queryParam("q", { type: "string", minLength: 1 }, "搜索词", true),
      ],
      responses: {
        200: ok("搜索结果", s("KbSearchResponse")),
        ...errors(400, 401, 404),
      },
    },
  },
  "/projects/{projectId}/kb/folders": {
    post: {
      tags: ["Knowledge Base"],
      operationId: "createFolder",
      summary: "创建知识库文件夹",
      security: security.csrf,
      parameters: [idParam("projectId")],
      requestBody: body("CreateFolderRequest"),
      responses: {
        201: ok("已创建", s("KbFolder")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/kb/folders/{folderId}": {
    patch: {
      tags: ["Knowledge Base"],
      operationId: "updateFolder",
      summary: "重命名或移动文件夹",
      security: security.csrf,
      parameters: [idParam("folderId")],
      requestBody: body("UpdateFolderRequest"),
      responses: {
        200: ok("已更新", s("KbFolder")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Knowledge Base"],
      operationId: "deleteFolder",
      summary: "删除空文件夹",
      security: security.csrf,
      parameters: [idParam("folderId")],
      responses: {
        204: { description: "已删除" },
        ...errors(401, 403, 404, 409),
      },
    },
  },
  "/projects/{projectId}/kb/documents": {
    post: {
      tags: ["Knowledge Base"],
      operationId: "createDocument",
      summary: "创建知识库文档",
      security: security.csrf,
      parameters: [idParam("projectId")],
      requestBody: body("CreateDocumentRequest"),
      responses: {
        201: ok("已创建", s("KbDocument")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
  },
  "/kb/documents/{documentId}": {
    get: {
      tags: ["Knowledge Base"],
      operationId: "getDocument",
      summary: "获取知识库文档",
      security: security.auth,
      parameters: [idParam("documentId")],
      responses: {
        200: ok("文档", s("KbDocument")),
        ...errors(401, 404),
      },
    },
    patch: {
      tags: ["Knowledge Base"],
      operationId: "updateDocument",
      summary: "更新知识库文档",
      security: security.csrf,
      parameters: [idParam("documentId")],
      requestBody: body("UpdateDocumentRequest"),
      responses: {
        200: ok("已更新", s("KbDocument")),
        ...errors(400, 401, 403, 404, 409),
      },
    },
    delete: {
      tags: ["Knowledge Base"],
      operationId: "deleteDocument",
      summary: "删除知识库文档",
      security: security.csrf,
      parameters: [idParam("documentId")],
      responses: {
        204: { description: "已删除" },
        ...errors(401, 403, 404),
      },
    },
  },
  "/projects/{projectId}/ai/chat/sessions": {
    get: {
      tags: ["AI"],
      operationId: "listChatSessions",
      summary: "列出项目的 AI 对话",
      security: security.auth,
      parameters: [idParam("projectId")],
      responses: {
        200: ok("对话列表", s("ChatSessionListResponse")),
        ...errors(401, 404),
      },
    },
  },
  "/ai/chat/sessions/{sessionId}": {
    get: {
      tags: ["AI"],
      operationId: "getChatSession",
      summary: "获取 AI 对话详情",
      security: security.auth,
      parameters: [idParam("sessionId")],
      responses: {
        200: ok("对话详情", s("ChatSessionDetail")),
        ...errors(401, 404),
      },
    },
    delete: {
      tags: ["AI"],
      operationId: "deleteChatSession",
      summary: "删除 AI 对话",
      security: security.csrf,
      parameters: [idParam("sessionId")],
      responses: {
        204: { description: "已删除" },
        ...errors(401, 403, 404),
      },
    },
  },
  "/projects/{projectId}/ai/chat": {
    post: {
      tags: ["AI"],
      operationId: "chat",
      summary: "发送消息并接收 SSE 流",
      description:
        "事件顺序为 meta、delta*、done；错误时返回 error。事件名由 `event:` 行给出，数据为 JSON。",
      security: security.csrf,
      parameters: [idParam("projectId")],
      requestBody: body("ChatRequest"),
      responses: {
        200: {
          description: "Server-Sent Events 流",
          content: {
            "text/event-stream": {
              schema: { type: "string" },
              examples: {
                meta: {
                  summary: "meta 事件",
                  value: `event: meta\ndata: ${JSON.stringify({
                    sessionId: "018f7c9e-6e5a-7e1f-9d60-0a4e8d8d8b00",
                    userMessage: {
                      id: "018f7c9e-6e5a-7e1f-9d60-0a4e8d8d8b01",
                      role: "user",
                      content: "总结本周学习进展",
                      citations: [],
                      model: null,
                      createdAt: "2026-12-17T08:00:00Z",
                    },
                    redactions: [],
                  })}\n\n`,
                },
                done: {
                  summary: "done 事件",
                  value: `event: done\ndata: ${JSON.stringify({
                    message: {
                      id: "018f7c9e-6e5a-7e1f-9d60-0a4e8d8d8b02",
                      role: "assistant",
                      content: "本周累计学习 120 分钟。",
                      citations: [
                        {
                          index: 1,
                          type: "record_entry",
                          id: "018f7c9e-6e5a-7e1f-9d60-0a4e8d8d8b03",
                          label: "记录条目",
                          href: "/records/018f7c9e-6e5a-7e1f-9d60-0a4e8d8d8b04",
                        },
                      ],
                      model: "mock",
                      createdAt: "2026-12-17T08:00:02Z",
                    },
                  })}\n\n`,
                },
              },
            },
          },
        },
        ...errors(400, 401, 403, 404, 409, 503),
      },
    },
  },
  "/ai/parse-record": {
    post: {
      tags: ["AI"],
      operationId: "parseRecord",
      summary: "把文本解析为记录候选",
      security: security.csrf,
      requestBody: body("ParseRecordRequest"),
      responses: {
        200: ok("记录候选；不会写入数据库", s("ParseRecordResponse")),
        ...errors(400, 401, 403, 503),
      },
    },
  },
};

const document = {
  openapi: "3.1.0",
  info: {
    title: "Learna API",
    version: "0.1.0",
    description:
      "Learna V0.1 REST API 契约。所有 /api/v1 下的受保护接口使用会话 Cookie；非 GET/HEAD/OPTIONS 请求还需 X-CSRF-Token 请求头。",
  },
  servers: [{ url: "/api/v1", description: "V0.1 API 基础路径" }],
  tags,
  paths,
  components: {
    securitySchemes: {
      cookieAuth: {
        type: "apiKey",
        in: "cookie",
        name: "learna_session",
        description: "由注册或登录接口设置的 HttpOnly 会话 Cookie。",
      },
      csrfToken: {
        type: "apiKey",
        in: "header",
        name: "X-CSRF-Token",
        description: "会话响应中的 csrfToken；受保护的非安全方法必须携带。",
      },
    },
    schemas,
    responses: {
      BadRequest: {
        description: "请求校验失败（code = validation_error）",
        content: json(s("ErrorResponse")),
      },
      Unauthorized: {
        description: "未认证或凭据无效（code = unauthorized / invalid_credentials）",
        content: json(s("ErrorResponse")),
      },
      Forbidden: {
        description: "CSRF 校验失败或资源禁止访问（code = csrf_failed / ai_excluded 等）",
        content: json(s("ErrorResponse")),
      },
      NotFound: {
        description: "资源不存在或不属于当前账户",
        content: json(s("ErrorResponse")),
      },
      Conflict: {
        description: "违反业务约束（如 email_taken、task_already_planned、folder_not_empty）",
        content: json(s("ErrorResponse")),
      },
      ServiceUnavailable: {
        description: "AI 提供方未配置或暂不可用",
        content: json(s("ErrorResponse")),
      },
    },
  },
};

applyV02(document);
applyV03(document);
applyV04(document);
applyV05(document);
applyV06(document);

mkdirSync(dirname(outputPath), { recursive: true });
writeFileSync(outputPath, `${JSON.stringify(document, null, 2)}\n`, "utf8");
console.log(`Wrote ${outputPath}`);
