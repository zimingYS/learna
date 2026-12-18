import { apiDownload, apiRequest } from "../../shared/api/client";

export type AttachmentPrivacyLevel = "p0" | "p1" | "p2";
export type AttachmentEntityType =
  | "project"
  | "task"
  | "record_entry"
  | "kb_document_version"
  | "chat_session";

export const ATTACHMENT_PRIVACY_LABELS: Record<AttachmentPrivacyLevel, string> = {
  p0: "P0 · 仅本地",
  p1: "P1 · 本地与内部 AI",
  p2: "P2 · 本地与云 AI",
};

export const ATTACHMENT_ENTITY_LABELS: Record<AttachmentEntityType, string> = {
  project: "项目",
  task: "任务",
  record_entry: "学习记录条目",
  kb_document_version: "知识库文档版本",
  chat_session: "AI 会话",
};

export interface Attachment {
  id: string;
  projectId: string | null;
  fileName: string;
  mimeType: string;
  sizeBytes: number;
  sha256: string;
  privacyLevel: AttachmentPrivacyLevel;
  generated: boolean;
  extractionStatus: string;
  extractor: string | null;
  extractorVersion: string | null;
  createdAt: string;
  updatedAt: string;
  deletedAt: string | null;
}

export interface AttachmentLink {
  id: string;
  attachmentId: string;
  entityType: string;
  entityId: string;
  projectId: string | null;
  createdAt: string;
}

export interface AttachmentTextResponse {
  id: string;
  extractionStatus: string;
  extractedText: string | null;
  extractor: string | null;
  extractorVersion: string | null;
}

export interface UploadAttachmentInput {
  file: File;
  projectId?: string | null;
  privacyLevel?: AttachmentPrivacyLevel;
  generated?: boolean;
}

export async function uploadAttachment(input: UploadAttachmentInput): Promise<Attachment> {
  const contentBase64 = await readFileAsBase64(input.file);
  return apiRequest<Attachment>("/attachments", {
    method: "POST",
    body: {
      fileName: input.file.name,
      mimeType: input.file.type || "application/octet-stream",
      contentBase64,
      projectId: input.projectId ?? null,
      privacyLevel: input.privacyLevel ?? "p2",
      generated: input.generated ?? false,
    },
  });
}

export function listAttachments(filters: {
  projectId?: string;
  entityType?: string;
  entityId?: string;
} = {}): Promise<Attachment[]> {
  const params = new URLSearchParams();
  if (filters.projectId) params.set("projectId", filters.projectId);
  if (filters.entityType) params.set("entityType", filters.entityType);
  if (filters.entityId) params.set("entityId", filters.entityId);
  const query = params.toString();
  return apiRequest<{ items: Attachment[] }>(`/attachments${query ? `?${query}` : ""}`).then(
    (response) => response.items,
  );
}

export function getAttachmentText(attachmentId: string): Promise<AttachmentTextResponse> {
  return apiRequest<AttachmentTextResponse>(`/attachments/${encodeURIComponent(attachmentId)}/text`);
}

export function setAttachmentManualText(
  attachmentId: string,
  text: string,
): Promise<AttachmentTextResponse> {
  return apiRequest<AttachmentTextResponse>(
    `/attachments/${encodeURIComponent(attachmentId)}/text`,
    { method: "PUT", body: { text } },
  );
}

export function linkAttachment(
  attachmentId: string,
  entityType: AttachmentEntityType,
  entityId: string,
): Promise<AttachmentLink> {
  return apiRequest<AttachmentLink>(
    `/attachments/${encodeURIComponent(attachmentId)}/links`,
    { method: "POST", body: { entityType, entityId } },
  );
}

export function deleteAttachment(attachmentId: string): Promise<void> {
  return apiRequest<void>(`/attachments/${encodeURIComponent(attachmentId)}`, {
    method: "DELETE",
  });
}

export async function downloadAttachment(attachment: Attachment): Promise<void> {
  const { blob } = await apiDownload(`/attachments/${encodeURIComponent(attachment.id)}/download`);
  saveBlob(blob, attachment.fileName);
}

function readFileAsBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error("读取文件失败，请重试。"));
    reader.onload = () => {
      const result = reader.result;
      if (typeof result !== "string") {
        reject(new Error("无法读取文件内容。"));
        return;
      }
      const separator = result.indexOf(",");
      resolve(separator >= 0 ? result.slice(separator + 1) : result);
    };
    reader.readAsDataURL(file);
  });
}

export function saveBlob(blob: Blob, fileName: string): void {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}
