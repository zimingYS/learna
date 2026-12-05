import {request} from "./http";
import type {QuestionDetail, QuestionType} from "./question";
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
export interface GenerateQuestionsInput {
  question_type: QuestionType;
  count?: number;
  difficulty?: number | null;
  content_id?: string | null;
  project_id?: string | null;
  topic?: string | null;
  reference_text?: string | null;
}

export interface QuestionGenerationData {
  items: QuestionDetail[];
  model: string;
  generated_at: string;
}

/** AI 生成题初始为 pending_review，必须经用户逐题审核后才能进入正式统计。 */
export function generateAiQuestions(
  input: GenerateQuestionsInput,
): Promise<QuestionGenerationData> {
  return request<QuestionGenerationData>({
    method: "POST",
    url: "/ai/questions/generate",
    data: input,
    timeout: ANALYSIS_TIMEOUT_MS,
  });
}

export interface TaskBreakdownInput {
  project_id: string;
  goal_id: string;
}

export interface AiTaskDraftItem {
  title: string;
  description: string | null;
  estimated_minutes: number | null;
  priority: number;
  rationale: string | null;
}

export interface TaskBreakdownData {
  tasks: AiTaskDraftItem[];
  model: string;
  generated_at: string;
}

/** AI 只返回任务草案；用户确认后再调用正式任务接口。 */
export function generateTaskBreakdown(
  input: TaskBreakdownInput,
): Promise<TaskBreakdownData> {
  return request<TaskBreakdownData>({
    method: "POST",
    url: "/ai/tasks/breakdown",
    data: input,
    timeout: ANALYSIS_TIMEOUT_MS,
  });
}

export interface PrioritySuggestionData {
  suggested_level: number;
  rationale: string;
  confidence: "high" | "medium" | "low";
  model: string;
  generated_at: string;
}

/** AI 只返回优先级建议，用户确认后才修改重要程度。 */
export function fetchPrioritySuggestion(projectId: string): Promise<PrioritySuggestionData> {
  return request<PrioritySuggestionData>({
    method: "POST",
    url: `/ai/projects/${projectId}/priority-suggestion`,
    data: {project_id: projectId},
    timeout: ANALYSIS_TIMEOUT_MS,
  });
}

export interface GoalSuggestionInput {
  project_id: string;
  stage_id: string;
}

export interface AiGoalDraftItem {
  title: string;
  description: string | null;
  expected_result: string | null;
  completion_criteria: string[];
  rationale: string | null;
}

export interface GoalSuggestionData {
  goals: AiGoalDraftItem[];
  model: string;
  generated_at: string;
}

/** AI 只返回阶段目标草案，用户确认后再创建正式目标。 */
export function generateGoalSuggestions(input: GoalSuggestionInput): Promise<GoalSuggestionData> {
  return request<GoalSuggestionData>({
    method: "POST",
    url: `/ai/projects/${input.project_id}/stages/${input.stage_id}/goals/suggest`,
    data: input,
    timeout: ANALYSIS_TIMEOUT_MS,
  });
}

export interface MilestoneSuggestionInput {
  project_id: string;
  stage_id: string;
  goal_id?: string | null;
}

export interface AiMilestoneDraftItem {
  title: string;
  description: string | null;
  rationale: string | null;
}

export interface MilestoneSuggestionData {
  milestones: AiMilestoneDraftItem[];
  model: string;
  generated_at: string;
}

/** AI 只返回里程碑草案，用户确认后再创建正式里程碑。 */
export function generateMilestoneSuggestions(
  input: MilestoneSuggestionInput,
): Promise<MilestoneSuggestionData> {
  return request<MilestoneSuggestionData>({
    method: "POST",
    url: `/ai/projects/${input.project_id}/stages/${input.stage_id}/milestones/suggest`,
    data: input,
    timeout: ANALYSIS_TIMEOUT_MS,
  });
}
