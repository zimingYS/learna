const json = (schema) => ({ "application/json": { schema } });
const ref = (name) => ({ $ref: `#/components/schemas/${name}` });
const ok = (description, schema) => ({ description, content: json(schema) });
const errors = (...codes) => {
  const names = {
    400: "BadRequest",
    401: "Unauthorized",
    403: "Forbidden",
    404: "NotFound",
    409: "Conflict",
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
const nullableUuid = { type: ["string", "null"], format: "uuid" };
const nullableString = { type: ["string", "null"] };
const pathParam = (name) => ({ name, in: "path", required: true, schema: uuid });
const op = (tag, operationId, summary, sec, responses, extra = {}) => ({
  tags: [tag],
  operationId,
  summary,
  security: sec,
  ...extra,
  responses,
});
const questionRef = (description) => ok(description, ref("Question"));
const paths = {
  "/plan/qa-mode": {
    put: op(
      "Planning",
      "setQaMode",
      "切换某学习日为答疑日或普通学习日",
      security.csrf,
      { 200: ok("更新后的当日计划", ref("PlanResponse")), ...errors(400, 401, 404, 409) },
      { requestBody: { required: true, content: json(ref("SetQaModeRequest")) } },
    ),
  },
  "/learning-questions": {
    get: op(
      "Questions",
      "listQuestions",
      "列出疑问、尝试记录与能力证据",
      security.auth,
      { 200: ok("疑问与能力证据", ref("QaOverview")), ...errors(400, 401, 404) },
      {
        parameters: [
          { name: "status", in: "query", required: false, schema: { type: "string", enum: ["open", "resolved"] } },
          { name: "projectId", in: "query", required: false, schema: uuid },
        ],
      },
    ),
    post: op(
      "Questions",
      "createQuestion",
      "创建待解决疑问（可带来源任务与资料引用）",
      security.csrf,
      { 201: ok("已创建的疑问", ref("Question")), ...errors(400, 401, 404, 409) },
      { requestBody: { required: true, content: json(ref("CreateQuestionRequest")) } },
    ),
  },
  "/learning-questions/{question_id}/attempts": {
    post: op(
      "Questions",
      "addQuestionAttempt",
      "追加一次尝试记录",
      security.csrf,
      { 200: questionRef("已更新的疑问"), ...errors(400, 401, 404, 409) },
      { parameters: [pathParam("question_id")], requestBody: { required: true, content: json(ref("AddQuestionAttemptRequest")) } },
    ),
  },
  "/learning-questions/{question_id}/materials": {
    put: op(
      "Questions",
      "updateQuestionMaterials",
      "更新疑问的资料引用",
      security.csrf,
      { 200: questionRef("已更新的疑问"), ...errors(400, 401, 404, 409) },
      { parameters: [pathParam("question_id")], requestBody: { required: true, content: json(ref("UpdateQuestionMaterialsRequest")) } },
    ),
  },
  "/learning-questions/{question_id}/resolve": {
    post: op(
      "Questions",
      "resolveQuestion",
      "解决疑问，可记录验证题/验证说明并写入能力证据",
      security.csrf,
      { 200: questionRef("已解决的疑问"), ...errors(400, 401, 404, 409) },
      { parameters: [pathParam("question_id")], requestBody: { required: true, content: json(ref("ResolveQuestionRequest")) } },
    ),
  },
  "/learning-questions/{question_id}/reopen": {
    post: op(
      "Questions",
      "reopenQuestion",
      "重新打开已解决的疑问（保留能力证据）",
      security.csrf,
      { 200: questionRef("已重新打开的疑问"), ...errors(400, 401, 404, 409) },
      { parameters: [pathParam("question_id")] },
    ),
  },
};

export function applyV06(document) {
  document.info.version = "0.6.0";
  document.info.description =
    "Learna V0.6 REST API 契约（答疑日、待解决疑问、尝试记录、资料引用、能力证据与项目成果引导）。";
  if (!document.tags.some((tag) => tag.name === "Questions")) {
    document.tags.push({ name: "Questions", description: "待解决疑问、尝试记录与能力证据" });
  }
  const schemas = document.components.schemas;
  schemas.MaterialRef = {
    type: "object",
    additionalProperties: false,
    required: ["kind", "id", "title", "projectId", "version", "location"],
    properties: {
      kind: { type: "string", enum: ["kb_document", "attachment"] },
      id: uuid,
      title: { type: "string" },
      projectId: nullableUuid,
      version: { type: ["integer", "null"] },
      location: { type: "string" },
    },
  };
  schemas.MaterialRefInput = {
    type: "object",
    additionalProperties: false,
    required: ["kind", "id"],
    properties: {
      kind: { type: "string", enum: ["kb_document", "attachment"] },
      id: uuid,
      location: nullableString,
    },
  };
  schemas.QuestionAttempt = {
    type: "object",
    required: ["id", "note", "createdAt"],
    properties: {
      id: uuid,
      note: { type: "string" },
      createdAt: { type: "string", format: "date-time" },
    },
  };
  schemas.Question = {
    type: "object",
    required: [
      "id", "projectId", "projectName", "taskId", "taskTitle", "question", "attemptedMethods",
      "status", "answerExplanation", "verificationQuestion", "verificationNote", "materialRefs",
      "attempts", "createdAt", "updatedAt", "resolvedAt",
    ],
    properties: {
      id: uuid,
      projectId: uuid,
      projectName: { type: "string" },
      taskId: nullableUuid,
      taskTitle: nullableString,
      question: { type: "string" },
      attemptedMethods: { type: "string" },
      status: { type: "string", enum: ["open", "resolved"] },
      answerExplanation: { type: "string" },
      verificationQuestion: { type: "string" },
      verificationNote: { type: "string" },
      materialRefs: { type: "array", items: ref("MaterialRef") },
      attempts: { type: "array", items: ref("QuestionAttempt") },
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
      resolvedAt: { type: ["string", "null"], format: "date-time" },
    },
  };
  schemas.AbilityEvidence = {
    type: "object",
    required: ["id", "projectId", "projectName", "taskId", "questionId", "kind", "description", "createdAt"],
    properties: {
      id: uuid,
      projectId: uuid,
      projectName: { type: "string" },
      taskId: nullableUuid,
      questionId: nullableUuid,
      kind: { type: "string", enum: ["independent", "recall"] },
      description: { type: "string" },
      createdAt: { type: "string", format: "date-time" },
    },
  };
  schemas.QaOverview = {
    type: "object",
    required: ["questions", "evidence"],
    properties: {
      questions: { type: "array", items: ref("Question") },
      evidence: { type: "array", items: ref("AbilityEvidence") },
    },
  };
  schemas.CreateQuestionRequest = {
    type: "object",
    additionalProperties: false,
    required: ["projectId", "question"],
    properties: {
      projectId: uuid,
      taskId: nullableUuid,
      question: { type: "string" },
      attemptedMethods: nullableString,
      materialRefs: { type: "array", items: ref("MaterialRefInput") },
    },
  };
  schemas.AddQuestionAttemptRequest = {
    type: "object",
    additionalProperties: false,
    required: ["note"],
    properties: { note: { type: "string" } },
  };
  schemas.UpdateQuestionMaterialsRequest = {
    type: "object",
    additionalProperties: false,
    required: ["refs"],
    properties: { refs: { type: "array", items: ref("MaterialRefInput") } },
  };
  schemas.ResolveQuestionRequest = {
    type: "object",
    additionalProperties: false,
    required: ["answerExplanation"],
    properties: {
      answerExplanation: { type: "string" },
      verificationQuestion: nullableString,
      verificationNote: nullableString,
      independentlyVerified: { type: "boolean" },
    },
  };
  schemas.SetQaModeRequest = {
    type: "object",
    additionalProperties: false,
    properties: {
      date: nullableString,
      enabled: { type: "boolean" },
    },
  };
  if (schemas.PlanResponse?.properties) {
    schemas.PlanResponse.properties.qaMode = { type: "boolean" };
    schemas.PlanResponse.properties.openQuestionCount = { type: "integer" };
    for (const field of ["qaMode", "openQuestionCount"]) {
      if (!schemas.PlanResponse.required.includes(field)) schemas.PlanResponse.required.push(field);
    }
  }
  document.paths = { ...document.paths, ...paths };
}
