// V0.5 (知识体系与内容管理) path additions. New endpoints use a permissive
// object schema until every domain publishes field-level contracts; the
// long-lived models (KB revisions, attachments, shares) are documented in the
// frontend feature modules.

const json = (schema) => ({ "application/json": { schema } });
const ok = (description) => ({ description, content: json({ $ref: "#/components/schemas/V05Object" }) });
const created = (description) => ({
  description,
  content: json({ $ref: "#/components/schemas/V05Object" }),
});
const body = () => ({ required: true, content: json({ $ref: "#/components/schemas/V05Object" }) });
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
const p = pathParam("project_id");

const paths = {
  "/kb/public/tree": {
    get: op("Knowledge Base", "getPublicKbTree", "读取公共知识库树", security.auth, {
      200: ok("公共知识库文件夹与文档"),
      ...errors(401),
    }),
  },
  "/kb/public/folders": {
    post: op(
      "Knowledge Base",
      "createPublicFolder",
      "在公共知识库创建文件夹",
      security.csrf,
      { 201: created("已创建的公共文件夹"), ...errors(400, 401, 403, 409) },
      { requestBody: body() },
    ),
  },
  "/kb/public/documents": {
    post: op(
      "Knowledge Base",
      "createPublicDocument",
      "在公共知识库创建文档草稿",
      security.csrf,
      { 201: created("已创建的公共文档"), ...errors(400, 401, 403, 409) },
      { requestBody: body() },
    ),
  },
  "/kb/recycle": {
    get: op("Knowledge Base", "listKbRecycleBin", "列出知识库回收站文档", security.auth, {
      200: ok("回收站文档"),
      ...errors(401),
    }),
  },
  "/kb/recycle/{document_id}/restore": {
    post: op(
      "Knowledge Base",
      "restoreKbDocument",
      "从回收站恢复文档",
      security.csrf,
      { 200: ok("已恢复文档"), ...errors(401, 404) },
      { parameters: [pathParam("document_id")] },
    ),
  },
  "/kb/recycle/{document_id}": {
    delete: op(
      "Knowledge Base",
      "purgeKbDocument",
      "彻底删除回收站中的文档",
      security.csrf,
      { 204: noContent("已彻底删除"), ...errors(401, 404) },
      { parameters: [pathParam("document_id")] },
    ),
  },
  [projectPath("/kb/references")]: {
    post: op(
      "Knowledge Base",
      "addKbReference",
      "把公共文档引用到项目知识库",
      security.csrf,
      { 201: created("引用"), ...errors(400, 401, 403, 404, 409) },
      { parameters: [p], requestBody: body() },
    ),
  },
  [projectPath("/kb/references/{document_id}")]: {
    delete: op(
      "Knowledge Base",
      "removeKbReference",
      "移除项目对公共文档的引用",
      security.csrf,
      { 204: noContent("已移除引用"), ...errors(401, 403, 404) },
      { parameters: [p, pathParam("document_id")] },
    ),
  },
  [projectPath("/kb/documents/{document_id}/annotations")]: {
    get: op(
      "Knowledge Base",
      "listKbAnnotations",
      "列出项目内对公共文档的批注",
      security.auth,
      { 200: ok("批注列表"), ...errors(401, 404) },
      { parameters: [p, pathParam("document_id")] },
    ),
    post: op(
      "Knowledge Base",
      "createKbAnnotation",
      "为引用的公共文档添加项目批注",
      security.csrf,
      { 201: created("批注"), ...errors(400, 401, 403, 404) },
      { parameters: [p, pathParam("document_id")], requestBody: body() },
    ),
  },
  "/kb/annotations/{annotation_id}": {
    patch: op(
      "Knowledge Base",
      "updateKbAnnotation",
      "修改公共文档批注",
      security.csrf,
      { 200: ok("批注"), ...errors(400, 401, 403, 404) },
      { parameters: [pathParam("annotation_id")], requestBody: body() },
    ),
    delete: op(
      "Knowledge Base",
      "deleteKbAnnotation",
      "删除公共文档批注",
      security.csrf,
      { 204: noContent("已删除批注"), ...errors(401, 403, 404) },
      { parameters: [pathParam("annotation_id")] },
    ),
  },
  "/kb/documents/{document_id}/references": {
    get: op(
      "Knowledge Base",
      "listKbDocumentReferences",
      "列出引用该公共文档的项目（删除前确认）",
      security.auth,
      { 200: ok("引用方项目列表"), ...errors(401, 404) },
      { parameters: [pathParam("document_id")] },
    ),
  },
  "/kb/documents/{document_id}/versions": {
    get: op(
      "Knowledge Base",
      "listKbDocumentVersions",
      "读取文档不可变版本列表",
      security.auth,
      { 200: ok("版本列表"), ...errors(401, 404) },
      { parameters: [pathParam("document_id")] },
    ),
  },
  "/kb/documents/{document_id}/publish": {
    post: op(
      "Knowledge Base",
      "publishKbDocument",
      "发布草稿并生成新版本（并发检查 expectedVersion）",
      security.csrf,
      { 201: created("新版本"), ...errors(400, 401, 403, 404, 409) },
      { parameters: [pathParam("document_id")], requestBody: body() },
    ),
  },
  "/kb/documents/{document_id}/versions/restore": {
    post: op(
      "Knowledge Base",
      "restoreKbDocumentVersion",
      "以旧版本内容生成新版本",
      security.csrf,
      { 201: created("新版本"), ...errors(400, 401, 403, 404, 409) },
      { parameters: [pathParam("document_id")], requestBody: body() },
    ),
  },
  "/kb/documents/{document_id}/make-public": {
    post: op(
      "Knowledge Base",
      "makeKbDocumentPublic",
      "把项目私有文档显式转为公共文档并保留项目引用",
      security.csrf,
      { 200: ok("已转为公共文档"), ...errors(400, 401, 403, 404, 409) },
      { parameters: [pathParam("document_id")] },
    ),
  },
  "/attachments": {
    get: op(
      "Attachments",
      "listAttachments",
      "按项目或关联实体列出附件",
      security.auth,
      { 200: ok("附件列表"), ...errors(400, 401) },
      {
        parameters: [
          query("projectId", "按项目筛选"),
          query("entityType", "按关联实体类型筛选"),
          query("entityId", "按关联实体 ID 筛选"),
        ],
      },
    ),
    post: op(
      "Attachments",
      "uploadAttachment",
      "上传附件（JSON Base64，原始字节不可变，按 sha256 去重）",
      security.csrf,
      { 201: created("附件元数据"), ...errors(400, 401, 403, 409) },
      { requestBody: body() },
    ),
  },
  "/attachments/{attachment_id}": {
    get: op(
      "Attachments",
      "getAttachment",
      "获取附件元数据",
      security.auth,
      { 200: ok("附件元数据"), ...errors(401, 404) },
      { parameters: [pathParam("attachment_id")] },
    ),
    delete: op(
      "Attachments",
      "deleteAttachment",
      "删除附件",
      security.csrf,
      { 204: noContent("已删除"), ...errors(401, 403, 404, 409) },
      { parameters: [pathParam("attachment_id")] },
    ),
  },
  "/attachments/{attachment_id}/download": {
    get: op(
      "Attachments",
      "downloadAttachment",
      "下载附件原始字节（仅所有者）",
      security.auth,
      { 200: { description: "二进制附件内容" }, ...errors(401, 404) },
      { parameters: [pathParam("attachment_id")] },
    ),
  },
  "/attachments/{attachment_id}/text": {
    get: op(
      "Attachments",
      "getAttachmentText",
      "读取提取文本与提取状态",
      security.auth,
      { 200: ok("提取文本"), ...errors(401, 404) },
      { parameters: [pathParam("attachment_id")] },
    ),
    put: op(
      "Attachments",
      "setAttachmentText",
      "人工补充/替换提取文本",
      security.csrf,
      { 200: ok("提取文本"), ...errors(400, 401, 403, 404) },
      { parameters: [pathParam("attachment_id")], requestBody: body() },
    ),
  },
  "/attachments/{attachment_id}/links": {
    post: op(
      "Attachments",
      "linkAttachment",
      "把附件关联到项目/任务/记录条目/文档版本/会话",
      security.csrf,
      { 201: created("附件关联"), ...errors(400, 401, 403, 404, 409) },
      { parameters: [pathParam("attachment_id")], requestBody: body() },
    ),
  },
  "/archive-shares": {
    post: op(
      "Sharing",
      "createArchiveShare",
      "创建同账户档案共享（最小单位为记录条目）",
      security.csrf,
      { 201: created("共享"), ...errors(400, 401, 403, 404) },
      { requestBody: body() },
    ),
  },
  [projectPath("/archive-shares")]: {
    get: op(
      "Sharing",
      "listArchiveShares",
      "列出项目的档案共享",
      security.auth,
      { 200: ok("共享列表"), ...errors(401, 404) },
      {
        parameters: [p, query("includeRevoked", "是否包含已撤销共享", { type: "boolean" })],
      },
    ),
  },
  "/archive-shares/{share_id}": {
    delete: op(
      "Sharing",
      "revokeArchiveShare",
      "撤销档案共享",
      security.csrf,
      { 204: noContent("已撤销"), ...errors(401, 403, 404) },
      { parameters: [pathParam("share_id")] },
    ),
  },
  "/archive-shares/{share_id}/annotations": {
    post: op(
      "Sharing",
      "createArchiveAnnotation",
      "为目标项目的共享条目添加批注",
      security.csrf,
      { 201: created("批注"), ...errors(400, 401, 403, 404) },
      { parameters: [pathParam("share_id")], requestBody: body() },
    ),
  },
  [projectPath("/shared-entries")]: {
    get: op(
      "Sharing",
      "listSharedEntries",
      "读取目标项目可见的共享条目（含批注）",
      security.auth,
      { 200: ok("共享条目列表"), ...errors(401, 404) },
      { parameters: [p] },
    ),
  },
  [projectPath("/archive-annotations")]: {
    get: op(
      "Sharing",
      "listArchiveAnnotations",
      "列出目标项目的档案批注",
      security.auth,
      { 200: ok("批注列表"), ...errors(401, 404) },
      { parameters: [p, query("entryId", "按共享条目筛选")] },
    ),
  },
  "/archive-annotations/{annotation_id}": {
    delete: op(
      "Sharing",
      "deleteArchiveAnnotation",
      "删除目标项目档案批注",
      security.csrf,
      { 204: noContent("已删除批注"), ...errors(401, 403, 404) },
      { parameters: [pathParam("annotation_id")] },
    ),
  },
  [projectPath("/archive-copies")]: {
    post: op(
      "Sharing",
      "copySharedEntry",
      "显式复制共享条目到目标项目学习日",
      security.csrf,
      { 201: created("复制结果"), ...errors(400, 401, 403, 404) },
      { parameters: [p], requestBody: body() },
    ),
  },
  "/exports": {
    get: op("Sharing", "listExports", "列出档案导出任务", security.auth, {
      200: ok("导出列表"),
      ...errors(401),
    }),
    post: op(
      "Sharing",
      "createExport",
      "创建手动 ZIP 归档导出",
      security.csrf,
      { 201: created("导出任务"), ...errors(400, 401, 403, 404) },
      { requestBody: body() },
    ),
  },
  "/exports/{export_id}": {
    delete: op(
      "Sharing",
      "deleteExport",
      "删除导出任务与临时文件",
      security.csrf,
      { 204: noContent("已删除"), ...errors(401, 404) },
      { parameters: [pathParam("export_id")] },
    ),
  },
  "/exports/{export_id}/download": {
    get: op(
      "Sharing",
      "downloadExport",
      "下载 ZIP 导出（24 小时内有效）",
      security.auth,
      { 200: { description: "ZIP 归档文件" }, ...errors(401, 404) },
      { parameters: [pathParam("export_id")] },
    ),
  },
};

export function applyV05(document) {
  document.info.version = "0.5.0";
  document.info.description =
    "Learna V0.5 REST API 契约（知识体系与内容管理：公共/项目知识库、不可变版本与引用批注、统一附件与提取文本、档案共享/复制/ZIP 导出、搜索与 AI 上下文扩展）。V0.5 新增接口的响应模型目前以通用对象占位，字段级契约见前端领域类型与 Rust 模型。";
  const tags = [
    { name: "Attachments", description: "统一附件库、关联与提取文本" },
    { name: "Sharing", description: "档案共享、批注、显式复制与 ZIP 导出" },
  ];
  for (const tag of tags) {
    if (!document.tags.some((item) => item.name === tag.name)) {
      document.tags.push(tag);
    }
  }
  const schemas = document.components.schemas;
  schemas.V05Object = { type: "object", additionalProperties: true };

  if (schemas.EntityType?.enum) {
    for (const value of ["analysis_report", "attachment"]) {
      if (!schemas.EntityType.enum.includes(value)) schemas.EntityType.enum.push(value);
    }
  }
  if (schemas.CitationType?.enum) {
    for (const value of ["analysis_report", "attachment", "shared_record"]) {
      if (!schemas.CitationType.enum.includes(value)) schemas.CitationType.enum.push(value);
    }
  }
  if (schemas.Citation?.properties) {
    schemas.Citation.properties.version = { type: ["integer", "null"], minimum: 1 };
  }
  if (schemas.ChatSession?.properties) {
    schemas.ChatSession.properties.projectId = { type: ["string", "null"], format: "uuid" };
  }
  if (schemas.SearchResultItem) {
    schemas.SearchResultItem.required = [
      "entityType",
      "id",
      "projectId",
      "projectName",
      "title",
      "snippet",
      "archived",
      "updatedAt",
    ];
    schemas.SearchResultItem.properties = {
      entityType: { $ref: "#/components/schemas/EntityType" },
      id: uuid,
      projectId: { type: ["string", "null"], format: "uuid" },
      projectName: { type: ["string", "null"] },
      title: { type: "string" },
      snippet: { type: "string" },
      archived: { type: "boolean" },
      updatedAt: { type: "string", format: "date-time" },
    };
  }
  if (schemas.SearchResponse?.properties) {
    schemas.SearchResponse.properties.query = { type: "string" };
  }
  const searchPath = document.paths["/search"]?.get;
  if (searchPath) {
    searchPath.parameters = [
      ...(searchPath.parameters ?? []),
      {
        name: "includeArchived",
        in: "query",
        required: false,
        description: "是否包含归档项目内容（默认排除，结果中始终带 archived 标记）",
        schema: { type: "boolean" },
      },
    ];
  }

  if (schemas.KbFolder) {
    schemas.KbFolder.required = ["id", "projectId", "parentId", "name", "scope", "createdAt", "updatedAt"];
    schemas.KbFolder.properties = {
      id: uuid,
      projectId: { type: ["string", "null"], format: "uuid" },
      parentId: nullableUuidRef(),
      name: { type: "string" },
      scope: { type: "string", enum: ["public", "project"] },
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
    };
  }
  if (schemas.KbDocumentSummary) {
    schemas.KbDocumentSummary.required = [
      "id",
      "projectId",
      "folderId",
      "title",
      "aiExcluded",
      "scope",
      "currentVersion",
      "createdAt",
      "updatedAt",
    ];
    schemas.KbDocumentSummary.properties = {
      id: uuid,
      projectId: { type: ["string", "null"], format: "uuid" },
      folderId: nullableUuidRef(),
      title: { type: "string" },
      aiExcluded: { type: "boolean" },
      scope: { type: "string", enum: ["public", "project"] },
      currentVersion: nullableIntegerRef(),
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
    };
  }
  if (schemas.KbDocument) {
    schemas.KbDocument.required = [
      "id",
      "projectId",
      "folderId",
      "title",
      "aiExcluded",
      "contentMd",
      "scope",
      "draftRevision",
      "currentVersionId",
      "currentVersion",
      "createdAt",
      "updatedAt",
    ];
    schemas.KbDocument.properties = {
      id: uuid,
      projectId: { type: ["string", "null"], format: "uuid" },
      folderId: nullableUuidRef(),
      title: { type: "string" },
      aiExcluded: { type: "boolean" },
      contentMd: { type: "string" },
      scope: { type: "string", enum: ["public", "project"] },
      draftRevision: { type: "integer" },
      currentVersionId: nullableUuidRef(),
      currentVersion: nullableIntegerRef(),
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
    };
  }
  if (schemas.KbTree) {
    schemas.KbTree.required = ["folders", "documents", "references"];
    schemas.KbTree.properties.references = {
      type: "array",
      items: { $ref: "#/components/schemas/V05Object" },
    };
  }
  schemas.KbDocumentVersion = {
    type: "object",
    required: [
      "id",
      "documentId",
      "version",
      "contentMd",
      "attachmentId",
      "isCurrent",
      "changeNote",
      "createdAt",
    ],
    properties: {
      id: uuid,
      documentId: uuid,
      version: { type: "integer" },
      contentMd: { type: "string" },
      attachmentId: nullableUuidRef(),
      isCurrent: { type: "boolean" },
      changeNote: { type: ["string", "null"] },
      createdAt: { type: "string", format: "date-time" },
    },
  };
  schemas.V05KbAnnotation = {
    type: "object",
    required: ["id", "projectId", "documentId", "body", "createdAt", "updatedAt"],
    properties: {
      id: uuid,
      projectId: uuid,
      documentId: uuid,
      body: { type: "string" },
      createdAt: { type: "string", format: "date-time" },
      updatedAt: { type: "string", format: "date-time" },
    },
  };
  schemas.V05KbDocumentRef = {
    type: "object",
    required: [
      "id",
      "projectId",
      "documentId",
      "title",
      "currentVersion",
      "updatedAt",
      "sourceAvailable",
    ],
    properties: {
      id: uuid,
      projectId: uuid,
      documentId: uuid,
      title: { type: "string" },
      currentVersion: nullableIntegerRef(),
      updatedAt: { type: "string", format: "date-time" },
      sourceAvailable: { type: "boolean" },
    },
  };

  const deleteDoc = document.paths["/kb/documents/{documentId}"]?.delete;
  if (deleteDoc) {
    deleteDoc.parameters = [
      ...(deleteDoc.parameters ?? []),
      query(
        "confirm",
        "公共文档被项目引用时必须先读取引用方列表并传 true 确认删除",
        { type: "boolean" },
      ),
    ];
  }
  Object.assign(document.paths, paths);
}

function nullableUuidRef() {
  return { type: ["string", "null"], format: "uuid" };
}
function nullableIntegerRef() {
  return { type: ["integer", "null"] };
}
