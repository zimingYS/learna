import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";
import type { ProjectDetail } from "../projects/api";

type Schemas = components["schemas"];

export type TemplateSummary = Schemas["TemplateSummary"];
export type TemplateDetail = Schemas["TemplateDetail"];
export type TemplateSnapshot = Schemas["TemplateSnapshot"];
export type TemplateVersionSummary = Schemas["TemplateVersionSummary"];
export type CreateTemplateInput = Schemas["CreateTemplateInput"];
export type UpdateTemplateInput = Schemas["UpdateTemplateInput"];
export type CreateProjectFromTemplateInput = Schemas["CreateProjectFromTemplateInput"];

export async function listTemplates(): Promise<TemplateSummary[]> {
  const response = await apiRequest<{ items: TemplateSummary[] }>("/templates");
  return response.items;
}

export function getTemplate(templateId: string): Promise<TemplateDetail> {
  return apiRequest<TemplateDetail>(`/templates/${encodeURIComponent(templateId)}`);
}

export function createTemplate(input: CreateTemplateInput): Promise<TemplateDetail> {
  return apiRequest<TemplateDetail>("/templates", { method: "POST", body: input });
}

export function updateTemplate(
  templateId: string,
  input: UpdateTemplateInput,
): Promise<TemplateDetail> {
  return apiRequest<TemplateDetail>(`/templates/${encodeURIComponent(templateId)}`, {
    method: "PATCH",
    body: input,
  });
}

export function deleteTemplate(templateId: string): Promise<void> {
  return apiRequest<void>(`/templates/${encodeURIComponent(templateId)}`, {
    method: "DELETE",
  });
}

export function createProjectFromTemplate(
  input: CreateProjectFromTemplateInput,
): Promise<ProjectDetail> {
  return apiRequest<ProjectDetail>("/projects/from-template", {
    method: "POST",
    body: input,
  });
}
