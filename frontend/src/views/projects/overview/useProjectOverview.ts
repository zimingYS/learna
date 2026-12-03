import {computed, onMounted, ref} from "vue";
import {
  fetchContentAnalysis,
  fetchProjectAnalysis,
  type ContentAnalysisData,
  type ProjectAnalysisData,
} from "../../../api/analytics";
import {fetchArtifacts, type ArtifactSummary} from "../../../api/artifact";
import {fetchReviewItems, type ReviewItem} from "../../../api/review";
import {
  fetchRoadmaps,
  fetchStages,
  fetchTasks,
  type RoadmapItem,
  type StageItem,
  type TaskItem,
} from "../../../api/planning";
import {
  fetchScheduledActivities,
  type ScheduledActivity,
} from "../../../api/schedule";
import {fetchSessions, fetchSession, type SessionItem} from "../../../api/sessions";
import {fetchContents} from "../../../api/contents";
import {fetchTaskContents, type TaskContentItem} from "../../../api/taskContents";
import {describeError} from "../../../api/http";
import {
  businessDayEnd,
  businessDayStart,
  businessDate,
  businessToday,
} from "../../../lib/business-date";

function pickTask(items: TaskItem[]): TaskItem | null {
  const candidates = items.filter(
    (item) =>
      item.status === "in_progress" || item.status === "todo" || item.status === "blocked",
  );
  return (
    [...candidates].sort(
      (left, right) =>
        right.priority - left.priority ||
        (left.due_at ?? "").localeCompare(right.due_at ?? "") ||
        left.created_at.localeCompare(right.created_at),
    )[0] ?? null
  );
}

function activeRoadmap(items: RoadmapItem[]): RoadmapItem | null {
  return items.find((item) => item.status === "active") ?? items[0] ?? null;
}

function stageForTask(items: StageItem[], task: TaskItem | null): StageItem | null {
  if (task?.stage_id) {
    const matched = items.find((item) => item.id === task.stage_id);
    if (matched) return matched;
  }
  return (
    items.find((item) => item.status === "active") ??
    items.find((item) => item.status === "pending") ??
    null
  );
}

export function useProjectOverview(projectId: string) {
  const loading = ref(true);
  const error = ref("");
  const analysis = ref<ProjectAnalysisData | null>(null);
  const contentAnalysis = ref<ContentAnalysisData | null>(null);
  const reviews = ref<ReviewItem[]>([]);
  const sessions = ref<SessionItem[]>([]);
  const todayActivities = ref<ScheduledActivity[]>([]);
  const roadmap = ref<RoadmapItem | null>(null);
  const stages = ref<StageItem[]>([]);
  const tasks = ref<TaskItem[]>([]);
  const nextTaskContents = ref<TaskContentItem[]>([]);
  const artifactTotal = ref(0);
  const artifacts = ref<ArtifactSummary[]>([]);
  const sessionContentTitles = ref<Record<string, string[]>>({});

  async function load(): Promise<void> {
    loading.value = true;
    error.value = "";
    const today = businessToday();
    const results = await Promise.allSettled([
      fetchProjectAnalysis(projectId, {from: businessDate(29), to: businessDate(0)}),
      fetchContentAnalysis(projectId),
      fetchReviewItems({page: 1, page_size: 100, project_id: projectId, status: "active"}),
      fetchSessions({page: 1, page_size: 5, primary_project_id: projectId}),
      fetchScheduledActivities({from: today, to: today, project_id: projectId}),
      fetchRoadmaps(projectId, 1, 50),
      fetchTasks(projectId, {page: 1, page_size: 100}),
      fetchArtifacts({page: 1, page_size: 3, project_id: projectId}),
    ]);

    const [analysisResult, contentResult, reviewResult, sessionResult, activityResult, roadmapResult, taskResult, artifactResult] = results;

    if (analysisResult?.status === "fulfilled") analysis.value = analysisResult.value;
    if (contentResult?.status === "fulfilled") contentAnalysis.value = contentResult.value;
    if (reviewResult?.status === "fulfilled") reviews.value = reviewResult.value.items;
    if (sessionResult?.status === "fulfilled") sessions.value = sessionResult.value.items;
    if (activityResult?.status === "fulfilled") todayActivities.value = activityResult.value.items;
    if (taskResult?.status === "fulfilled") tasks.value = taskResult.value.items;
    if (artifactResult?.status === "fulfilled") {
      artifactTotal.value = artifactResult.value.total;
      artifacts.value = artifactResult.value.items;
    }
    if (roadmapResult?.status === "fulfilled") roadmap.value = activeRoadmap(roadmapResult.value.items);

    const failed = results.find((result) => result.status === "rejected");
    if (failed?.status === "rejected") {
      error.value = describeError(failed.reason);
    }

    if (roadmap.value) {
      try {
        stages.value = (await fetchStages(projectId, roadmap.value.id)).items;
      } catch (cause: unknown) {
        error.value ||= describeError(cause);
      }
    }

    const next = nextTask.value;
    if (next) {
      try {
        nextTaskContents.value = (await fetchTaskContents(projectId, next.id)).items;
      } catch (cause: unknown) {
        error.value ||= describeError(cause);
      }
    }

    await loadSessionContentTitles();
    loading.value = false;
  }

  // 近期活动只取 5 条：详情里的内容 ID 用一次全局内容列表映射成标题，避免逐条再查内容。
  async function loadSessionContentTitles(): Promise<void> {
    if (sessions.value.length === 0) {
      sessionContentTitles.value = {};
      return;
    }

    const [detailResults, contentResult] = await Promise.all([
      Promise.allSettled(sessions.value.map((item) => fetchSession(item.id))),
      fetchContents({page: 1, page_size: 100, status: "all"}).catch(() => null),
    ]);

    const titleById = new Map(
      (contentResult?.items ?? []).map((item) => [item.id, item.title]),
    );
    const next: Record<string, string[]> = {};

    detailResults.forEach((result, index) => {
      if (result.status !== "fulfilled") return;
      const titles = result.value.contents
        .map((item) => titleById.get(item.content_id))
        .filter((title): title is string => Boolean(title));
      if (titles.length > 0) {
        next[sessions.value[index].id] = [...new Set(titles)];
      }
    });

    sessionContentTitles.value = next;
  }

  onMounted(load);

  const orderedStages = computed(() =>
    [...stages.value].sort((left, right) => left.sequence_no - right.sequence_no),
  );
  const nextTask = computed(() => pickTask(tasks.value));
  const currentStage = computed(() => stageForTask(orderedStages.value, nextTask.value));


  const stageTasks = computed(() => {
    const stage = currentStage.value;
    if (!stage) return [];
    return tasks.value.filter(
      (task) => task.stage_id === stage.id && task.status !== "cancelled",
    );
  });
  const stageDone = computed(
    () => stageTasks.value.filter((task) => task.status === "completed").length,
  );
  const stageTotal = computed(() => stageTasks.value.length);

  const taskTotal = computed(() => {
    const stats = analysis.value?.task_stats;
    return stats ? stats.todo + stats.in_progress + stats.blocked + stats.completed : 0;
  });
  const taskDone = computed(() => analysis.value?.task_stats.completed ?? 0);
  const contentTotal = computed(
    () => contentAnalysis.value?.summary.content_count ?? 0,
  );
  const weakCount = computed(() => contentAnalysis.value?.summary.weak_count ?? 0);
  const totalMinutes = computed(() => analysis.value?.summary.total_minutes ?? 0);

  const reviewCounts = computed(() => {
    const start = businessDayStart(businessToday()).getTime();
    const end = businessDayEnd(businessToday()).getTime();
    let dueToday = 0;
    let overdue = 0;

    for (const item of reviews.value) {
      if (item.next_review_at === null) continue;
      const time = new Date(item.next_review_at).getTime();
      if (time < start) {
        overdue += 1;
      } else if (time <= end) {
        dueToday += 1;
      }
    }

    return {dueToday, overdue};
  });

  const metrics = computed(() => ({
    taskDone: taskDone.value,
    taskTotal: taskTotal.value,
    contentTotal: contentTotal.value,
    totalMinutes: totalMinutes.value,
    pendingReviews: reviewCounts.value.dueToday + reviewCounts.value.overdue,
  }));

  const unscheduledCount = computed(() => {
    const scheduledTaskIds = new Set(
      todayActivities.value
        .map((item) => item.task_id)
        .filter((id): id is string => Boolean(id)),
    );
    return tasks.value.filter(
      (task) =>
        (task.status === "todo" || task.status === "in_progress" || task.status === "blocked") &&
        !scheduledTaskIds.has(task.id),
    ).length;
  });

  return {
    loading,
    error,
    analysis,
    reviewCounts,
    sessions,
    sessionContentTitles,
    todayActivities,
    roadmap,
    nextTask,
    nextTaskContents,
    currentStage,
    stageDone,
    stageTotal,
    weakCount,
    metrics,
    artifacts,
    artifactTotal,
    unscheduledCount,
    reload: load,
  };
}
