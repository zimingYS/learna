// V0.3 (AI 共决与反馈闭环) path additions. New endpoints use permissive object
// schemas until each domain documents its full response contract; existing V0.1
// and V0.2 schemas remain the base.

const json = (schema) => ({ "application/json": { schema } });
const ok = (description) => ({ description, content: json({ $ref: "#/components/schemas/V03Object" }) });
const created = (description) => ({
  description,
  content: json({ $ref: "#/components/schemas/V03Object" }),
});
const body = () => ({ required: true, content: json({ $ref: "#/components/schemas/V03Object" }) });
const noContent = (description) => ({ description });
const errors = (...codes) => {
  const names = {
    400: "BadRequest",
    401: "Unauthorized",
    403: "Forbidden",
    404: "NotFound",
    409: "Conflict",
    503: "ServiceUnavailable",
  };
  return Object.fromEntries(
    codes.map((code) => [String(code), { $ref: `#/components/responses/${names[code]}` }]),
  );
};
const security = {
  auth: [{ cookieAuth: [] }],
  csrf: [{ cookieAuth: [], csrfToken: [] }],
};
const uuid = { type: "string", format: "uuid" };
const pathParam = (name) => ({ name, in: "path", required: true, schema: uuid });
const projectParam = pathParam("project_id");
const query = (name, description) => ({
  name,
  in: "query",
  required: false,
  description,
  schema: { type: "boolean" },
});
const op = (tag, operationId, summary, sec, responses, extra = {}) => ({
  tags: [tag],
  operationId,
  summary,
  security: sec,
  ...extra,
  responses,
});
const projectPath = (suffix) => `/projects/{project_id}${suffix}`;

const paths = {
  "/account/ai-settings": {
    get: op("Privacy", "getAccountAiSettings", "获取账户 AI 开关", security.auth, { 200: ok("账户 AI 开关"), ...errors(401) }),
    put: op("Privacy", "updateAccountAiSettings", "更新账户 AI 开关", security.csrf, { 200: ok("账户 AI 开关"), ...errors(400, 401, 403) }, { requestBody: body() }),
  },
  [projectPath("/privacy")]: {
    get: op("Privacy", "getProjectPrivacy", "获取项目隐私设置", security.auth, { 200: ok("项目隐私设置"), ...errors(401, 404) }, { parameters: [projectParam] }),
    put: op("Privacy", "updateProjectPrivacy", "更新项目隐私等级", security.csrf, { 200: ok("项目隐私设置"), ...errors(400, 401, 404) }, { parameters: [projectParam], requestBody: body() }),
  },
  [projectPath("/privacy/grants")]: {
    post: op("Privacy", "grantProjectPrivacy", "创建项目隐私授权", security.csrf, { 201: created("隐私授权"), ...errors(400, 401, 404) }, { parameters: [projectParam], requestBody: body() }),
  },
  [projectPath("/privacy/grants/{grant_id}")]: {
    delete: op("Privacy", "revokeProjectPrivacy", "撤回项目隐私授权", security.csrf, { 204: noContent("已撤回"), ...errors(401, 404) }, { parameters: [projectParam, pathParam("grant_id")] }),
  },
  "/account/reminder-settings": {
    get: op("Automation", "getReminderSettings", "获取提醒设置", security.auth, { 200: ok("提醒设置"), ...errors(401) }),
    put: op("Automation", "updateReminderSettings", "更新提醒设置", security.csrf, { 200: ok("提醒设置"), ...errors(400, 401) }, { requestBody: body() }),
  },
  "/vacations": {
    get: op("Automation", "listVacations", "获取假期列表", security.auth, { 200: ok("假期列表"), ...errors(401) }),
    post: op("Automation", "createVacation", "创建假期", security.csrf, { 201: created("假期"), ...errors(400, 401) }, { requestBody: body() }),
  },
  "/vacations/{vacation_id}": {
    patch: op("Automation", "updateVacation", "更新假期", security.csrf, { 200: ok("假期"), ...errors(400, 401, 404) }, { parameters: [pathParam("vacation_id")], requestBody: body() }),
    delete: op("Automation", "deleteVacation", "删除假期", security.csrf, { 204: noContent("已删除"), ...errors(401, 404) }, { parameters: [pathParam("vacation_id")] }),
  },
  "/notifications": {
    get: op("Automation", "listNotifications", "获取站内通知", security.auth, { 200: ok("通知列表"), ...errors(401) }, { parameters: [query("unreadOnly", "仅返回未读通知")] }),
  },
  "/notifications/read-all": {
    post: op("Automation", "markAllNotificationsRead", "全部标为已读", security.csrf, { 200: ok("已读结果"), ...errors(401) }),
  },
  "/notifications/{notification_id}/read": {
    post: op("Automation", "markNotificationRead", "单条标为已读", security.csrf, { 204: noContent("已读"), ...errors(401, 404) }, { parameters: [pathParam("notification_id")] }),
  },
  [projectPath("/reports")]: {
    get: op("Reports", "listReports", "获取项目分析报告", security.auth, { 200: ok("报告列表"), ...errors(401, 404) }, { parameters: [projectParam] }),
    post: op("Reports", "generateReport", "生成项目分析报告", security.csrf, { 201: created("分析报告"), ...errors(400, 401, 404) }, { parameters: [projectParam], requestBody: body() }),
  },
  [projectPath("/reports/{report_id}")]: {
    get: op("Reports", "getReport", "获取项目分析报告详情", security.auth, { 200: ok("分析报告"), ...errors(401, 404) }, { parameters: [projectParam, pathParam("report_id")] }),
  },
  [projectPath("/report-settings")]: {
    get: op("Reports", "getReportSettings", "获取项目报告设置", security.auth, { 200: ok("报告设置"), ...errors(401, 404) }, { parameters: [projectParam] }),
    put: op("Reports", "updateReportSettings", "更新项目报告设置", security.csrf, { 200: ok("报告设置"), ...errors(400, 401, 404) }, { parameters: [projectParam], requestBody: body() }),
  },
  "/ai/chat/sessions": {
    get: op("AI", "listAccountChatSessions", "获取账号级 AI 会话", security.auth, { 200: ok("会话列表"), ...errors(401) }),
  },
  "/ai/chat": {
    post: op("AI", "accountChat", "账号级 AI 对话（SSE）", security.csrf, { 200: ok("对话流"), ...errors(400, 401, 403, 409, 503) }, { requestBody: body() }),
  },
  "/ai/memories": {
    get: op("AI", "listMemories", "获取 AI 偏好记忆", security.auth, { 200: ok("记忆列表"), ...errors(401) }),
    post: op("AI", "createMemory", "创建 AI 偏好记忆", security.csrf, { 201: created("记忆"), ...errors(400, 401) }, { requestBody: body() }),
  },
  "/ai/memories/{memory_id}": {
    patch: op("AI", "updateMemory", "更新 AI 偏好记忆", security.csrf, { 200: ok("记忆"), ...errors(400, 401, 404) }, { parameters: [pathParam("memory_id")], requestBody: body() }),
    delete: op("AI", "deleteMemory", "删除 AI 偏好记忆", security.csrf, { 204: noContent("已删除"), ...errors(401, 404) }, { parameters: [pathParam("memory_id")] }),
  },
  "/ai/template-draft": {
    post: op("AI", "createTemplateDraft", "生成 AI 模板草案（不直接创建项目）", security.csrf, { 201: created("模板草案"), ...errors(400, 401, 403, 503) }, { requestBody: body() }),
  },
  [projectPath("/ai/change-sets")]: {
    get: op("AI", "listChangeSets", "获取项目 AI 变更集", security.auth, { 200: ok("变更集列表"), ...errors(401, 404) }, { parameters: [projectParam] }),
  },
  [projectPath("/ai/plan-proposal")]: {
    post: op("AI", "createPlanProposal", "生成 AI 排期建议（进入待确认变更集）", security.csrf, { 201: created("变更集"), ...errors(400, 401, 404, 409, 503) }, { parameters: [projectParam], requestBody: body() }),
  },
  [projectPath("/ai/change-sets/{change_set_id}/apply")]: {
    post: op("AI", "applyChangeSet", "应用 AI 变更集", security.csrf, { 200: ok("变更集"), ...errors(401, 404, 409) }, { parameters: [projectParam, pathParam("change_set_id")] }),
  },
  [projectPath("/ai/change-sets/{change_set_id}/reject")]: {
    post: op("AI", "rejectChangeSet", "拒绝 AI 变更集", security.csrf, { 200: ok("变更集"), ...errors(401, 404, 409) }, { parameters: [projectParam, pathParam("change_set_id")] }),
  },
  [projectPath("/ai/change-sets/{change_set_id}/undo")]: {
    post: op("AI", "undoChangeSet", "撤回已应用的 AI 变更集", security.csrf, { 200: ok("变更集"), ...errors(401, 404, 409) }, { parameters: [projectParam, pathParam("change_set_id")] }),
  },
  [projectPath("/ai/preauthorizations")]: {
    get: op("AI", "listPreauthorizations", "获取项目 AI 预授权", security.auth, { 200: ok("预授权列表"), ...errors(401, 404) }, { parameters: [projectParam] }),
  },
  [projectPath("/ai/preauthorizations/pause")]: {
    post: op("AI", "pausePreauthorizations", "暂停或恢复项目 AI 预授权", security.csrf, { 200: ok("预授权列表"), ...errors(401, 404) }, { parameters: [projectParam], requestBody: body() }),
  },
  [projectPath("/ai/preauthorizations/{action_type}")]: {
    put: op("AI", "updatePreauthorization", "启用或关闭单个 AI 预授权", security.csrf, { 200: ok("预授权"), ...errors(400, 401, 404) }, { parameters: [projectParam, { name: "action_type", in: "path", required: true, schema: { type: "string" } }], requestBody: body() }),
  },
  [projectPath("/ai/preauthorizations/{action_type}/run")]: {
    post: op("AI", "runPreauthorization", "立即运行人工触发的 AI 预授权", security.csrf, { 200: ok("预授权执行结果"), ...errors(401, 404, 409) }, { parameters: [projectParam, { name: "action_type", in: "path", required: true, schema: { type: "string" } }] }),
  },
  [projectPath("/ai/activity")]: {
    get: op("AI", "listAiActivity", "获取项目 AI 活动记录", security.auth, { 200: ok("活动记录"), ...errors(401, 404) }, { parameters: [projectParam] }),
  },
  [projectPath("/ai/goals/{goal_id}/evaluations")]: {
    get: op("AI", "listGoalEvaluations", "获取目标 AI 评估", security.auth, { 200: ok("评估列表"), ...errors(401, 404) }, { parameters: [projectParam, pathParam("goal_id")] }),
    post: op("AI", "createGoalEvaluation", "提交证据生成 AI 目标评估", security.csrf, { 201: created("评估"), ...errors(400, 401, 403, 404, 503) }, { parameters: [projectParam, pathParam("goal_id")], requestBody: body() }),
  },
  [projectPath("/ai/goal-evaluations/{evaluation_id}")]: {
    patch: op("AI", "decideGoalEvaluation", "采用或拒绝 AI 目标评估", security.csrf, { 200: ok("评估"), ...errors(400, 401, 404, 409) }, { parameters: [projectParam, pathParam("evaluation_id")], requestBody: body() }),
  },
};

export function applyV03(document) {
  document.info.description =
    "Learna V0.3 REST API 契约（AI 共决与反馈闭环：隐私 P0/P1/P2、AI 操作 A/B/C 与预授权、AI 规划与评估、对话增强、回顾分析、提醒与假期）。V0.3 新增接口的响应模型当前以通用对象占位，后续补齐字段级 schema。";
  const tag = { name: "Reports", description: "周报/月报与项目分析报告" };
  if (!document.tags.some((item) => item.name === tag.name)) {
    document.tags.push(tag);
  }
  document.components.schemas.V03Object = {
    type: "object",
    additionalProperties: true,
  };
  Object.assign(document.paths, paths);
}
