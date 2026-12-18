// V0.4 (学习效果与学习科学) path additions. New endpoints use permissive object
// schemas until each domain documents its full response contract; the long-lived
// schemas (models, mastery evidence) live in the handwritten frontend types for now.

const json = (schema) => ({ "application/json": { schema } });
const ok = (description) => ({ description, content: json({ $ref: "#/components/schemas/V04Object" }) });
const created = (description) => ({
  description,
  content: json({ $ref: "#/components/schemas/V04Object" }),
});
const body = () => ({ required: true, content: json({ $ref: "#/components/schemas/V04Object" }) });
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
const query = (name, description, schema = { type: "string" }) => ({
  name,
  in: "query",
  required: false,
  description,
  schema,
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
  "/knowledge-points": {
    get: op("Mastery", "listKnowledgePoints", "获取知识点列表", security.auth, { 200: ok("知识点列表"), ...errors(401) }),
    post: op("Mastery", "createKnowledgePoint", "创建知识点", security.csrf, { 201: created("知识点"), ...errors(400, 401, 409) }, { requestBody: body() }),
  },
  "/knowledge-points/{knowledge_point_id}": {
    patch: op("Mastery", "updateKnowledgePoint", "更新知识点", security.csrf, { 200: ok("知识点"), ...errors(400, 401, 404, 409) }, { parameters: [pathParam("knowledge_point_id")], requestBody: body() }),
    delete: op("Mastery", "deleteKnowledgePoint", "删除知识点", security.csrf, { 204: noContent("已删除"), ...errors(401, 404, 409) }, { parameters: [pathParam("knowledge_point_id")] }),
  },
  "/mastery": {
    get: op("Mastery", "listMastery", "获取全部知识点掌握度", security.auth, { 200: ok("掌握度列表"), ...errors(401) }),
  },
  "/knowledge-points/{knowledge_point_id}/evidence": {
    post: op("Mastery", "addMasteryEvidence", "为知识点添加掌握度证据", security.csrf, { 201: created("证据"), ...errors(400, 401, 404) }, { parameters: [pathParam("knowledge_point_id")], requestBody: body() }),
  },
  "/mastery/evidence/{evidence_id}/confirm": {
    post: op("Mastery", "confirmMasteryEvidence", "确认待复核证据并计入掌握度", security.csrf, { 200: ok("证据"), ...errors(401, 404, 409) }, { parameters: [pathParam("evidence_id")] }),
  },
  "/mastery/evidence/{evidence_id}/invalidate": {
    post: op("Mastery", "invalidateMasteryEvidence", "将掌握度证据标记为无效", security.csrf, { 200: ok("证据"), ...errors(400, 401, 404) }, { parameters: [pathParam("evidence_id")], requestBody: body() }),
  },
  [projectPath("/mastery")]: {
    get: op("Mastery", "getProjectMastery", "获取项目知识点掌握度", security.auth, { 200: ok("项目掌握度"), ...errors(401, 404) }, { parameters: [projectParam] }),
  },
  [projectPath("/knowledge-points")]: {
    post: op("Mastery", "linkProjectKnowledgePoint", "将知识点关联到项目", security.csrf, { 204: noContent("已关联"), ...errors(400, 401, 404, 409) }, { parameters: [projectParam], requestBody: body() }),
  },
  [projectPath("/knowledge-points/{knowledge_point_id}")]: {
    delete: op("Mastery", "unlinkProjectKnowledgePoint", "取消知识点与项目关联", security.csrf, { 204: noContent("已取消关联"), ...errors(401, 404) }, { parameters: [projectParam, pathParam("knowledge_point_id")] }),
  },
  "/goals/{goal_id}/knowledge-points": {
    put: op("Mastery", "setGoalKnowledgePoints", "设置目标的知识点、目标等级与权重", security.csrf, { 200: ok("目标知识点"), ...errors(400, 401, 404) }, { parameters: [pathParam("goal_id")], requestBody: body() }),
  },
  "/questions": {
    get: op("Practice", "listQuestions", "获取题目列表（不含答案）", security.auth, { 200: ok("题目列表"), ...errors(400, 401) }, { parameters: [query("projectId", "按项目筛选"), query("knowledgePointId", "按知识点筛选")] }),
    post: op("Practice", "createQuestion", "创建题目", security.csrf, { 201: created("题目"), ...errors(400, 401, 404) }, { requestBody: body() }),
  },
  "/questions/{question_id}": {
    get: op("Practice", "getQuestion", "获取题目详情（含答案与解析）", security.auth, { 200: ok("题目详情"), ...errors(401, 404) }, { parameters: [pathParam("question_id")] }),
    patch: op("Practice", "updateQuestion", "更新题目", security.csrf, { 200: ok("题目"), ...errors(400, 401, 404) }, { parameters: [pathParam("question_id")], requestBody: body() }),
    delete: op("Practice", "deleteQuestion", "删除题目", security.csrf, { 204: noContent("已删除"), ...errors(401, 404, 409) }, { parameters: [pathParam("question_id")] }),
  },
  "/questions/{question_id}/attempts": {
    post: op("Practice", "attemptQuestion", "提交题目作答", security.csrf, { 200: ok("作答结果"), ...errors(400, 401, 404) }, { parameters: [pathParam("question_id")], requestBody: body() }),
  },
  "/questions/export": {
    get: op("Practice", "exportQuestions", "导出题目", security.auth, { 200: ok("导出内容"), ...errors(400, 401) }, { parameters: [query("format", "json 或 csv", { type: "string", enum: ["json", "csv"] }), query("projectId", "按项目筛选")] }),
  },
  "/questions/import": {
    post: op("Practice", "importQuestions", "导入题目（支持 dryRun 预览）", security.csrf, { 200: ok("导入结果"), ...errors(400, 401) }, { requestBody: body() }),
  },
  "/cards": {
    get: op("Practice", "listCards", "获取复习卡片", security.auth, { 200: ok("卡片列表"), ...errors(400, 401) }, { parameters: [query("projectId", "按项目筛选")] }),
    post: op("Practice", "createCard", "为题目创建复习卡片", security.csrf, { 201: created("卡片"), ...errors(400, 401, 404, 409) }, { requestBody: body() }),
  },
  "/cards/{card_id}": {
    delete: op("Practice", "deleteCard", "删除复习卡片", security.csrf, { 204: noContent("已删除"), ...errors(401, 404) }, { parameters: [pathParam("card_id")] }),
  },
  "/reviews/queue": {
    get: op("Practice", "getReviewQueue", "获取今日复习队列", security.auth, { 200: ok("复习队列"), ...errors(401) }, { parameters: [query("projectId", "按项目筛选")] }),
  },
  "/reviews/catchup": {
    get: op("Practice", "getReviewCatchup", "获取复习追赶计划", security.auth, { 200: ok("追赶计划"), ...errors(401) }, { parameters: [query("projectId", "按项目筛选")] }),
  },
  "/reviews/settings": {
    get: op("Practice", "getReviewSettings", "获取账户复习设置", security.auth, { 200: ok("复习设置"), ...errors(401) }),
    put: op("Practice", "updateReviewSettings", "更新账户复习设置", security.csrf, { 200: ok("复习设置"), ...errors(400, 401) }, { requestBody: body() }),
  },
  [projectPath("/review-settings")]: {
    get: op("Practice", "getProjectReviewSettings", "获取项目复习设置覆盖", security.auth, { 200: ok("项目复习设置"), ...errors(401, 404) }, { parameters: [projectParam] }),
    put: op("Practice", "updateProjectReviewSettings", "更新项目复习设置覆盖", security.csrf, { 200: ok("项目复习设置"), ...errors(400, 401, 404) }, { parameters: [projectParam], requestBody: body() }),
  },
  "/wrong-questions": {
    get: op("Practice", "listWrongQuestions", "获取错题本", security.auth, { 200: ok("错题本"), ...errors(401) }, { parameters: [query("status", "按状态筛选")] }),
  },
  "/wrong-questions/{question_id}": {
    patch: op("Practice", "updateWrongQuestion", "更新错题状态", security.csrf, { 200: ok("错题状态"), ...errors(400, 401, 404) }, { parameters: [pathParam("question_id")], requestBody: body() }),
  },
};

export function applyV04(document) {
  document.info.version = "0.4.0";
  document.info.description =
    "Learna V0.4 REST API 契约（学习效果与学习科学：知识点与掌握度证据、题库与卡片、FSRS-4.5 复习队列与设置、错题本、导入导出，以及目标/计划/统计/报告/AI 联动）。V0.4 新增接口的响应模型当前以通用对象占位，后续补齐字段级 schema。";
  const tags = [
    { name: "Mastery", description: "知识点、掌握度证据与目标知识点" },
    { name: "Practice", description: "题库、卡片、作答、错题本与 FSRS 复习" },
  ];
  for (const tag of tags) {
    if (!document.tags.some((item) => item.name === tag.name)) {
      document.tags.push(tag);
    }
  }
  document.components.schemas.V04Object = {
    type: "object",
    additionalProperties: true,
  };
  const schemas = document.components.schemas;
  schemas.V04ReviewLoad = {
    type: "object",
    required: ["due", "overdue", "newAvailable", "total", "estimatedMinutes"],
    properties: {
      due: { type: "integer" },
      overdue: { type: "integer" },
      newAvailable: { type: "integer" },
      total: { type: "integer" },
      estimatedMinutes: { type: "integer" },
    },
  };
  schemas.V04MasteryOverview = {
    type: "object",
    required: ["knowledgePoints", "averageScore", "fullyMastered", "needsReview"],
    properties: {
      knowledgePoints: { type: "integer" },
      averageScore: { type: ["number", "null"] },
      fullyMastered: { type: "integer" },
      needsReview: { type: "integer" },
    },
  };
  schemas.V04ReviewOverview = {
    type: "object",
    required: ["dueToday", "overdue", "newAvailable", "totalAvailable", "reviewsToday", "onTimeRate"],
    properties: {
      dueToday: { type: "integer" },
      overdue: { type: "integer" },
      newAvailable: { type: "integer" },
      totalAvailable: { type: "integer" },
      reviewsToday: { type: "integer" },
      onTimeRate: { type: ["number", "null"] },
    },
  };
  if (schemas.PlanResponse?.properties) {
    schemas.PlanResponse.properties.reviewLoad = { $ref: "#/components/schemas/V04ReviewLoad" };
  }
  if (schemas.OverviewStats?.properties) {
    schemas.OverviewStats.properties.mastery = { $ref: "#/components/schemas/V04MasteryOverview" };
    schemas.OverviewStats.properties.review = { $ref: "#/components/schemas/V04ReviewOverview" };
  }
  if (schemas.ProjectStats?.properties) {
    schemas.ProjectStats.properties.mastery = { $ref: "#/components/schemas/V04MasteryOverview" };
    schemas.ProjectStats.properties.review = { $ref: "#/components/schemas/V04ReviewOverview" };
  }
  if (schemas.GoalProgress?.properties) {
    schemas.GoalProgress.properties.aiEstimated = { type: "boolean" };
  }
  Object.assign(document.paths, paths);
}
