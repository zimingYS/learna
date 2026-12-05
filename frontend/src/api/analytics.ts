import {request} from "./http";
import type {ContentType, ProjectContentStatus} from "./contents";
import type {ProjectStatus} from "./projects";

// ==================== 类型 ====================

export interface AnalyticsDateRange {
  from: string;
  to: string;
  timezone: string;
}

export interface AnalyticsDailyPoint {
  date: string;
  minutes: number;
  session_count: number;
}

export interface DashboardSummary {
  total_minutes: number;
  session_count: number;
  active_days: number;
  active_project_count: number;
}

export interface ActiveProject {
  project_id: string;
  name: string;
  minutes: number;
  session_count: number;
}

export interface DashboardData {
  range: AnalyticsDateRange;
  summary: DashboardSummary;
  daily_series: AnalyticsDailyPoint[];
  active_projects: ActiveProject[];
}

export interface AnalyticsProjectRef {
  id: string;
  name: string;
  status: ProjectStatus;
}

export interface ProjectTimeSummary {
  total_minutes: number;
  session_count: number;
  active_days: number;
}

export interface TaskStats {
  total: number;
  todo: number;
  in_progress: number;
  blocked: number;
  completed: number;
  cancelled: number;
}

export interface StageStats {
  total: number;
  pending: number;
  active: number;
  completed: number;
  skipped: number;
}

export interface ProjectAnalysisData {
  project: AnalyticsProjectRef;
  range: AnalyticsDateRange;
  summary: ProjectTimeSummary;
  daily_series: AnalyticsDailyPoint[];
  task_stats: TaskStats;
  stage_stats: StageStats;
}

export interface ContentAnalysisSummary {
  content_count: number;
  assessed_count: number;
  unassessed_count: number;
  weak_count: number;
}

export interface LevelCount {
  level: number;
  count: number;
}

export interface TypeCount {
  content_type: ContentType;
  count: number;
}

export interface ContentAnalysisItem {
  content_id: string;
  title: string;
  content_type: ContentType;
  current_status: ProjectContentStatus;
  target_mastery_level: number | null;
  recognized_level: number | null;
  self_level: number | null;
  assessed_at: string | null;
  is_weak: boolean;
}

export interface ContentAnalysisData {
  project_id: string;
  summary: ContentAnalysisSummary;
  level_distribution: LevelCount[];
  type_distribution: TypeCount[];
  items: ContentAnalysisItem[];
  weak_items: ContentAnalysisItem[];
}

export type AnalyticsGranularity = "day" | "week" | "month";

export interface AnalyticsRangeQuery {
  from?: string;
  to?: string;
  /** 趋势粒度；生活统计固定按日，调用方不传。 */
  granularity?: AnalyticsGranularity;
}

export interface ReviewLoadSummary {
  overdue: number;
  due_today: number;
  next_7_days: number;
  active_total: number;
}

export interface ReviewLoadDailyPoint {
  date: string;
  due_count: number;
}

export interface ReviewLoadItem {
  review_item_id: string;
  content_id: string;
  content_title: string;
  project_content_id: string | null;
  project_id: string | null;
  project_name: string | null;
  next_review_at: string;
  overdue: boolean;
  days_until: number;
}

export interface ReviewLoadData {
  timezone: string;
  summary: ReviewLoadSummary;
  daily_series: ReviewLoadDailyPoint[];
  items: ReviewLoadItem[];
}

export interface PlanAnalysisSummary {
  planned_minutes: number;
  actual_minutes: number;
  variance_minutes: number;
  planned_count: number;
  completed_count: number;
  skipped_count: number;
  cancelled_count: number;
  scheduled_count: number;
  completion_rate: number;
  task_completed_count: number;
}

export interface PlanDailyPoint {
  date: string;
  planned_minutes: number;
  planned_count: number;
  completed_count: number;
  actual_minutes: number;
  task_completed_count: number;
}

export interface PlanAnalysisData {
  range: AnalyticsDateRange;
  summary: PlanAnalysisSummary;
  daily_series: PlanDailyPoint[];
}

export interface LifeSleepSummary {
  nights: number;
  total_minutes: number;
  avg_duration_minutes: number;
}

export interface LifeExerciseSummary {
  sessions: number;
  total_minutes: number;
  total_distance_meters: number;
}

export interface LifeMealSummary {
  total_count: number;
  breakfast: number;
  lunch: number;
  dinner: number;
  snack: number;
}

export interface LifeBodySummary {
  latest_weight_kg: number | null;
  latest_measured_at: string | null;
  weight_change_kg: number | null;
}

export interface LifeAnalysisData {
  range: AnalyticsDateRange;
  available: boolean;
  sleep: LifeSleepSummary;
  exercise: LifeExerciseSummary;
  meal: LifeMealSummary;
  body: LifeBodySummary;
}

// ==================== API ====================

export function fetchDashboard(query: AnalyticsRangeQuery = {}): Promise<DashboardData> {
  return request<DashboardData>({
    url: "/analytics/dashboard",
    method: "GET",
    params: query,
  });
}

export function fetchProjectAnalysis(
  projectId: string,
  query: AnalyticsRangeQuery = {},
): Promise<ProjectAnalysisData> {
  return request<ProjectAnalysisData>({
    url: `/analytics/projects/${projectId}`,
    method: "GET",
    params: query,
  });
}

export function fetchContentAnalysis(projectId: string): Promise<ContentAnalysisData> {
  return request<ContentAnalysisData>({
    url: "/analytics/contents",
    method: "GET",
    params: {project_id: projectId},
  });
}
export function fetchReviewLoad(): Promise<ReviewLoadData> {
  return request<ReviewLoadData>({
    url: "/analytics/reviews",
    method: "GET",
  });
}
export function fetchPlanAnalysis(
  query: AnalyticsRangeQuery = {},
): Promise<PlanAnalysisData> {
  return request<PlanAnalysisData>({
    url: "/analytics/plans",
    method: "GET",
    params: query,
  });
}
export function fetchLifeAnalysis(
  query: AnalyticsRangeQuery = {},
): Promise<LifeAnalysisData> {
  return request<LifeAnalysisData>({
    url: "/analytics/life",
    method: "GET",
    params: query,
  });
}

export function fetchProjectPlanAnalysis(
  projectId: string,
  query: AnalyticsRangeQuery = {},
): Promise<PlanAnalysisData> {
  return request<PlanAnalysisData>({
    url: `/analytics/projects/${projectId}/plans`,
    method: "GET",
    params: query,
  });
}
