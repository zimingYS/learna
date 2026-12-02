import {request} from "./http";
import type {RoadmapItem, StageItem} from "./planning";

// 与 openapi AiAnalysisType 一致
export type AiAnalysisType =
  | "session_summary"
  | "content_analysis"
  | "problem_analysis"
  | "achievement_summary"
  | "next_steps";

// 与 openapi AiLevel 一致
export type AiLevel = "high" | "medium" | "low";

export interface AiFinding {
  title: string;
  detail: string;
  evidence: string[];
}

export interface AiProblem {
  title: string;
  detail: string;
  severity: AiLevel;
  evidence: string[];
}

export interface AiSuggestion {
  action: string;
  rationale: string;
  priority: AiLevel;
  related: string | null;
}

// 本次分析实际读取的数据范围（PRD §16.4 可解释性）
export interface AiContextSummary {
  period_days: number;
  project_id: string | null;
  session_count: number;
  total_minutes: number;
  content_count: number;
  evidence_count: number;
  task_count: number;
  truncated: boolean;
}

export interface AiAnalysisResult {
  analysis_type: AiAnalysisType;
  headline: string;
  findings: AiFinding[];
  problems: AiProblem[];
  suggestions: AiSuggestion[];
  data_note: string | null;
  model: string;
  generated_at: string;
  context: AiContextSummary;
}

export interface AiStatus {
  available: boolean;
  model: string | null;
  reason: string | null;
}

export interface AiAnalysisInput {
  analysis_type: AiAnalysisType;
  period_days?: number;
  project_id?: string | null;
  focus?: string | null;
}

// 模型往返远慢于普通接口（后端 reqwest 90s、ai-service 模型侧 60s），
// 用统一 12s 会必然超时，因此单请求放宽
const ANALYSIS_TIMEOUT_MS = 100_000;

export function fetchAiStatus(): Promise<AiStatus> {
  return request<AiStatus>({method: "GET", url: "/ai/status"});
}

export function createAnalysis(input: AiAnalysisInput): Promise<AiAnalysisResult> {
  return request<AiAnalysisResult>({
    method: "POST",
    url: "/ai/analysis",
    data: input,
    timeout: ANALYSIS_TIMEOUT_MS,
  });
}
export interface GenerateRoadmapInput {
  project_id: string;
  goal_description: string;
}

export interface GeneratedRoadmapData {
  roadmap: RoadmapItem;
  stages: StageItem[];
  model: string;
  generated_at: string;
}

export function generateAiRoadmap(input: GenerateRoadmapInput): Promise<GeneratedRoadmapData> {
  return request<GeneratedRoadmapData>({
    method: "POST",
    url: "/ai/roadmaps/generate",
    data: input,
    timeout: ANALYSIS_TIMEOUT_MS,
  });
}
