<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink} from "vue-router";
import {fetchDashboard, type DashboardData} from "../api/analytics";
import {describeError} from "../api/http";
import {fetchOverallMastery, type OverallMasteryItem} from "../api/mastery";
import {fetchProjects, type ProjectItem, type ProjectType} from "../api/projects";
import {
  fetchDailyGoals,
  fetchScheduledActivities,
  type DailyGoal,
  type ScheduledActivity,
  type ScheduleActivityType,
} from "../api/schedule";
import {fetchSessions, type SessionItem} from "../api/sessions";
import {fetchReviewItems, type ReviewItem} from "../api/review";
import {
  hasDailyGoal as goalConfigured,
  hasLearningTrend,
  todayActivitySummary,
} from "./dashboard/dashboard-rules";
import {useAuthStore} from "../stores/auth";
import {daysUntil, PROJECT_STATUS_LABELS, PROJECT_TYPE_LABELS} from "./projects/project-rules";
import {ACTIVITY_TYPE_LABELS, formatMinutes, formatTimeRange} from "./sessions/session-rules";
import {activityStartContext, sessionStartPath} from "./sessions/session-start";

const authStore = useAuthStore();

const projects = ref<ProjectItem[]>([]);
const sessions = ref<SessionItem[]>([]);
const dashboard = ref<DashboardData | null>(null);
const goals = ref<DailyGoal[]>([]);
const activities = ref<ScheduledActivity[]>([]);
const overall = ref<OverallMasteryItem[]>([]);
const dueReviews = ref<ReviewItem[]>([]);
const overdueReviews = ref<ReviewItem[]>([]);
const loading = ref(true);
const error = ref("");

function toDateString(date: Date): string {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");

  return `${year}-${month}-${day}`;
}

const now = new Date();
const today = toDateString(now);
const rangeStart = new Date(now);
rangeStart.setDate(rangeStart.getDate() - 29);

const displayName = computed(() => authStore.user?.display_name?.trim() || "Learner");

const greeting = computed(() => {
  const hour = new Date().getHours();

  if (hour < 6) {
    return "夜深了";
  }
  if (hour < 12) {
    return "早上好";
  }
  if (hour < 18) {
    return "下午好";
  }

  return "晚上好";
});

const WEEKDAYS = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
const dateText = `${now.getMonth() + 1} 月 ${now.getDate()} 日`;
const weekdayText = WEEKDAYS[now.getDay()];

const todayGoal = computed(
  () => goals.value.find((goal) => goal.goal_date === today)?.target_minutes ?? 0,
);
const todayMinutes = computed(
  () => dashboard.value?.daily_series.find((point) => point.date === today)?.minutes ?? 0,
);
const todayRatio = computed(() =>
  todayGoal.value > 0
    ? Math.min(100, Math.round((todayMinutes.value / todayGoal.value) * 100))
    : 0,
);

const weekPoints = computed(() => dashboard.value?.daily_series.slice(-7) ?? []);
const weekMinutes = computed(() =>
  weekPoints.value.reduce((sum, point) => sum + point.minutes, 0),
);
const weekActiveDays = computed(
  () => weekPoints.value.filter((point) => point.minutes > 0).length,
);
const weekMax = computed(() => Math.max(...weekPoints.value.map((point) => point.minutes), 1));

const masteryCounts = computed(() =>
  [0, 1, 2, 3, 4].map(
    (level) => overall.value.filter((item) => item.current_level === level).length,
  ),
);
const masteryTotal = computed(() => overall.value.length);
const masteryAverage = computed(() =>
  masteryTotal.value > 0
    ? overall.value.reduce((sum, item) => sum + item.current_level, 0) / masteryTotal.value
    : null,
);
const masteryPercent = computed(() =>
  masteryAverage.value === null ? null : Number(((masteryAverage.value / 4) * 100).toFixed(1)),
);

const LEVEL_COLORS = ["#cbd5e1", "#8b5cf6", "#f59e0b", "#3b82f6", "#22a95a"];

const donutStyle = computed(() => {
  const total = masteryTotal.value;
  if (total === 0) {
    return {background: "conic-gradient(#eef2f9 0 100%)"};
  }

  let offset = 0;
  const segments = masteryCounts.value.map((count, level) => {
    const start = (offset / total) * 360;
    offset += count;
    const end = (offset / total) * 360;
    return `${LEVEL_COLORS[level]} ${start}deg ${end}deg`;
  });

  return {background: `conic-gradient(${segments.join(", ")})`};
});

const donutLegend = computed(() =>
  masteryCounts.value
    .map((count, level) => ({level, count, color: LEVEL_COLORS[level]}))
    .filter((item) => item.count > 0),
);

const liveProjects = computed(() => projects.value.filter((item) => item.status !== "archived"));
const completedCount = computed(
  () => liveProjects.value.filter((item) => item.status === "completed").length,
);
const projectRate = computed(() =>
  liveProjects.value.length > 0
    ? Math.round((completedCount.value / liveProjects.value.length) * 100)
    : 0,
);

const dueSoonCount = computed(
  () =>
    liveProjects.value.filter((item) => {
      if (item.status !== "active" || item.deadline_at === null) {
        return false;
      }
      const days = daysUntil(item.deadline_at);
      return days !== null && days >= 0 && days <= 7;
    }).length,
);

const featuredProjects = computed(() =>
  [...liveProjects.value]
    .filter((item) => item.status !== "completed")
    .sort(
      (left, right) =>
        right.importance_level - left.importance_level ||
        right.updated_at.localeCompare(left.updated_at),
    )
    .slice(0, 3),
);

const projectMinutes = computed(() => {
  const map = new Map<string, number>();
  dashboard.value?.active_projects.forEach((item) => {
    map.set(item.project_id, item.minutes);
  });
  return map;
});
const projectMaxMinutes = computed(() =>
  Math.max(...(dashboard.value?.active_projects.map((item) => item.minutes) ?? []), 1),
);

function projectRatio(project: ProjectItem): number {
  const minutes = projectMinutes.value.get(project.id) ?? 0;
  return Math.min(100, Math.round((minutes / projectMaxMinutes.value) * 100));
}

const todayActivities = computed(() =>
  activities.value.filter((item) => item.status !== "cancelled").slice(0, 3),
);
const primaryActivity = computed(
  () => todayActivities.value.find((item) => item.status !== "completed") ?? todayActivities.value[0] ?? null,
);
const nextProject = computed(() => featuredProjects.value[0] ?? null);
const todayPlan = computed(() => todayActivitySummary(activities.value));
const dueReviewCount = computed(() => dueReviews.value.length + overdueReviews.value.length);
const hasLearningTrendNow = computed(() => hasLearningTrend(dashboard.value?.daily_series ?? []));
const hasProjects = computed(() => liveProjects.value.length > 0);
const hasAnySessions = computed(() => sessions.value.length > 0);

const subline = computed(() => {
  if (loading.value) {
    return "正在整理你的学习看板…";
  }
  if (dueSoonCount.value > 0) {
    return `有 ${dueSoonCount.value} 个项目将在 7 天内截止，今天也推进一点吧。`;
  }
  return "今天也要加油学习哦！";
});

const aiTip = computed(() => {
  if (dueSoonCount.value > 0) {
    return `优先推进临近截止的项目；今天已学习 ${todayMinutes.value} 分钟，先从最小的一步开始。`;
  }
  if (todayMinutes.value > 0) {
    return `今天已学习 ${todayMinutes.value} 分钟，保持节奏，再完成一项小任务就很不错。`;
  }
  return "今天还没有学习记录。选一个项目，安排 25 分钟就能重新进入状态。";
});

const CHART = {
  width: 640,
  height: 190,
  left: 46,
  right: 12,
  top: 16,
  bottom: 158,
};

const chartPoints = computed(() => {
  const points = dashboard.value?.daily_series.slice(-14) ?? [];
  const max = Math.max(
    ...points.map((point) => point.minutes),
    todayGoal.value,
    60,
  );
  const innerWidth = CHART.width - CHART.left - CHART.right;
  const innerHeight = CHART.bottom - CHART.top;

  return points.map((point, index) => ({
    x:
      CHART.left +
      (points.length <= 1 ? 0 : (index / (points.length - 1)) * innerWidth),
    y: CHART.bottom - (point.minutes / max) * innerHeight,
    date: point.date,
    minutes: point.minutes,
  }));
});

const chartMax = computed(() =>
  Math.max(
    ...(dashboard.value?.daily_series.slice(-14).map((point) => point.minutes) ?? []),
    todayGoal.value,
    60,
  ),
);

const chartLine = computed(() =>
  chartPoints.value
    .map((point, index) => `${index === 0 ? "M" : "L"}${point.x} ${point.y}`)
    .join(" "),
);

const chartArea = computed(() => {
  const points = chartPoints.value;
  const first = points[0];
  const last = points[points.length - 1];
  if (!first || !last) {
    return "";
  }
  return `${chartLine.value} L${last.x} ${CHART.bottom} L${first.x} ${CHART.bottom} Z`;
});

const chartGrid = computed(() =>
  [0, 0.5, 1].map((ratio) => ({
    y: CHART.bottom - ratio * (CHART.bottom - CHART.top),
    label: Math.round(chartMax.value * ratio),
  })),
);

const targetY = computed(() =>
  todayGoal.value > 0
    ? CHART.bottom - (todayGoal.value / chartMax.value) * (CHART.bottom - CHART.top)
    : null,
);

function shortDate(value: string): string {
  const [, month, day] = value.split("-");
  return `${Number(month)}/${Number(day)}`;
}

const chartXLabels = computed(() => {
  const points = chartPoints.value;
  const first = points[0];
  const last = points[points.length - 1];
  if (!first || !last) {
    return [];
  }
  const middle = points[Math.floor(points.length / 2)] ?? first;
  const candidates = [
    {x: first.x, label: shortDate(first.date)},
    {x: middle.x, label: shortDate(middle.date)},
    {x: last.x, label: shortDate(last.date)},
  ];
  return candidates.filter(
    (item, index) => candidates.findIndex((other) => other.label === item.label) === index,
  );
});

const ACTIVITY_TYPE_TEXT: Record<ScheduleActivityType, string> = {
  task: "任务",
  review: "复习",
  free_learning: "自由学习",
};

const ACTIVITY_ICON_PATHS: Record<ScheduleActivityType, string[]> = {
  task: ["M4 5h16v15H4Z", "M8 9h8M8 13h6"],
  review: ["M3 12a9 9 0 1 0 9-9", "M3 4v5h5", "M12 8v4l3 2"],
  free_learning: ["M12 3.5 13.9 8.6 19 10.5l-5.1 1.9L12 17.5l-1.9-5.1L5 10.5l5.1-1.9Z"],
};

const PROJECT_ICON_PATHS: Record<ProjectType, string[]> = {
  study: ["M4 5h16v14H4Z", "M8 9h8M8 13h6"],
  skill_development: ["m8 8-4 4 4 4", "m16 8 4 4-4 4", "m13 6-2 12"],
  challenge: ["m13 2-9 12h7l-1 8 9-12h-7Z"],
  deliverable: ["M8 21h8", "M12 17v4", "M7 4h10v5a5 5 0 0 1-10 0Z", "M7 6H4v2a3 3 0 0 0 3 3", "M17 6h3v2a3 3 0 0 1-3 3"],
};

function activityAction(activity: ScheduledActivity): {label: string; to: string} {
  if (activity.activity_type === "review") {
    return {label: "去复习", to: "/reviews"};
  }
  return {label: "开始学习", to: sessionStartPath(activityStartContext(activity))};
}

function activityProjectName(activity: ScheduledActivity): string {
  if (activity.project_id === null) {
    return "未归属项目";
  }
  return projects.value.find((item) => item.id === activity.project_id)?.name ?? "未知项目";
}

function projectDeadline(project: ProjectItem): string {
  if (project.deadline_at === null) {
    return "无截止日期";
  }
  const days = daysUntil(project.deadline_at);
  if (days === null) {
    return "无截止日期";
  }
  if (days < 0) {
    return `已逾期 ${Math.abs(days)} 天`;
  }
  return days === 0 ? "今天截止" : `距截止 ${days} 天`;
}

function sessionTitle(session: SessionItem): string {
  const title = session.title?.trim();
  return title && title.length > 0 ? title : ACTIVITY_TYPE_LABELS[session.activity_type];
}

const quickLinks = [
  {
    to: "/projects",
    label: "创建项目",
    tone: "brand",
    paths: ["M12 5v14M5 12h14"],
  },
  {
    to: "/sessions",
    label: "记录活动",
    tone: "green",
    paths: ["M4 5h16v15H4Z", "M8 9h8M8 13h6"],
  },
  {
    to: "/life",
    label: "生活记录",
    tone: "amber",
    paths: ["M20.5 14.5A8.5 8.5 0 1 1 9.5 3.5a7 7 0 0 0 11 11Z"],
  },
  {
    to: "/reports",
    label: "查看报告",
    tone: "violet",
    paths: ["M6 20v-6M12 20V6M18 20v-9", "M3 20h18"],
  },
];

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";

  const [
    projectResult,
    sessionResult,
    dashboardResult,
    goalResult,
    activityResult,
    overallResult,
    dueReviewResult,
    overdueReviewResult,
  ] = await Promise.allSettled([
    fetchProjects({page: 1, page_size: 100, include_archived: true}),
    fetchSessions({page: 1, page_size: 4}),
    fetchDashboard({from: toDateString(rangeStart), to: today, granularity: "day"}),
    fetchDailyGoals({from: today, to: today}),
    fetchScheduledActivities({from: today, to: today}),
    fetchOverallMastery({page_size: 100}),
    fetchReviewItems({page: 1, page_size: 100, due: "today", status: "active"}),
    fetchReviewItems({page: 1, page_size: 100, due: "overdue", status: "active"}),
  ]);

  const failures: string[] = [];

  if (projectResult.status === "fulfilled") {
    projects.value = projectResult.value.items;
  } else {
    failures.push(describeError(projectResult.reason));
  }

  if (sessionResult.status === "fulfilled") {
    sessions.value = sessionResult.value.items;
  } else {
    failures.push(describeError(sessionResult.reason));
  }

  if (dashboardResult.status === "fulfilled") {
    dashboard.value = dashboardResult.value;
  } else {
    failures.push(describeError(dashboardResult.reason));
  }

  if (goalResult.status === "fulfilled") {
    goals.value = goalResult.value.items;
  }

  if (activityResult.status === "fulfilled") {
    activities.value = [...activityResult.value.items].sort((left, right) =>
      (left.starts_at ?? "").localeCompare(right.starts_at ?? ""),
    );
  }

  if (overallResult.status === "fulfilled") {
    overall.value = overallResult.value.items;
  }
  if (dueReviewResult?.status === "fulfilled") {
    dueReviews.value = dueReviewResult.value.items;
  }
  if (overdueReviewResult?.status === "fulfilled") {
    overdueReviews.value = overdueReviewResult.value.items;
  }

  if (failures.length > 0) {
    error.value = failures[0] ?? "部分学习数据加载失败";
  }

  loading.value = false;
}

onMounted(() => {
  void load();
});
</script>

<template>
  <main class="dashboard">
    <header class="greet">
      <div class="greet-text">
        <h1>{{ greeting }}，{{ displayName }}<span aria-hidden="true" class="wave">👋</span></h1>
        <p>{{ subline }}</p>
      </div>

      <div class="date-card">
        <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
             stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
          <path d="M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2Z"/>
          <path d="M8 3v4M16 3v4M4 10h16"/>
        </svg>
        <div>
          <strong>{{ dateText }}</strong>
          <span>{{ weekdayText }}</span>
        </div>
      </div>
    </header>

    <p v-if="error" class="notice" role="alert">{{ error }}</p>

    <section class="today-action" aria-labelledby="today-action-title">
      <p class="action-kicker">今天先做这件事</p>

      <template v-if="primaryActivity">
        <h2 id="today-action-title">
          {{ primaryActivity.title?.trim() || ACTIVITY_TYPE_TEXT[primaryActivity.activity_type] }}
        </h2>
        <p class="action-reason">
          来自今日计划 · {{ activityProjectName(primaryActivity) }} ·
          预计 {{ primaryActivity.planned_minutes }} 分钟
        </p>
        <div class="action-actions">
          <RouterLink class="action-btn action-btn--primary" :to="activityAction(primaryActivity).to">
            {{ activityAction(primaryActivity).label }}
          </RouterLink>
          <RouterLink class="action-btn" to="/today">调整今日计划</RouterLink>
        </div>
      </template>

      <template v-else-if="dueReviewCount > 0">
        <h2 id="today-action-title">先复习 {{ dueReviewCount }} 项到期内容</h2>
        <p class="action-reason">复习优先于新内容；完成后系统自动计算下次复习时间。</p>
        <div class="action-actions">
          <RouterLink class="action-btn action-btn--primary" to="/reviews">去复习</RouterLink>
          <RouterLink class="action-btn" to="/today">安排今天</RouterLink>
        </div>
      </template>

      <template v-else-if="nextProject">
        <h2 id="today-action-title">为「{{ nextProject.name }}」安排下一步</h2>
        <p class="action-reason">今天还没有计划活动。进入项目查看下一任务，或去今日计划添加。</p>
        <div class="action-actions">
          <RouterLink
            class="action-btn action-btn--primary"
            :to="`/projects/${nextProject.id}`"
          >
            进入项目
          </RouterLink>
          <RouterLink class="action-btn" to="/today">安排今天</RouterLink>
        </div>
      </template>

      <template v-else>
        <h2 id="today-action-title">先创建一个学习项目</h2>
        <p class="action-reason">项目会把规划、内容、学习记录、掌握与复习串起来。</p>
        <div class="action-actions">
          <RouterLink class="action-btn action-btn--primary" to="/projects">去创建项目</RouterLink>
        </div>
      </template>
    </section>

    <section class="stat-grid" aria-label="学习概览">
      <article class="stat-card">
        <div class="stat-head">
          <span class="stat-icon stat-icon--brand">
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="9"/>
              <path d="M12 7v5l3 2"/>
            </svg>
          </span>
          <span class="stat-label">今日学习</span>
        </div>
        <p v-if="goalConfigured(todayGoal)" class="stat-value">
          {{ todayMinutes }}<span class="stat-unit">/ {{ todayGoal }} 分钟</span>
        </p>
        <p v-else class="stat-value stat-value--unset">尚未设置今日目标</p>
        <div v-if="goalConfigured(todayGoal)" class="stat-bar">
          <span :style="{width: `${todayRatio}%`}"/>
        </div>
        <p class="stat-caption">
          {{ todayGoal > 0 ? `已完成 ${todayRatio}% 的今日目标` : "可在今日计划中设置目标" }}
        </p>
      </article>

      <article class="stat-card">
        <div class="stat-head">
          <span class="stat-icon stat-icon--green">
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
              <path d="m20 6-11 11-5-5"/>
            </svg>
          </span>
          <span class="stat-label">本周学习</span>
        </div>
        <p class="stat-value">{{ weekMinutes }}<span class="stat-unit">分钟</span></p>
        <div class="mini-bars" aria-hidden="true">
          <span
            v-for="point in weekPoints"
            :key="point.date"
            :class="['mini-bar', {'mini-bar--empty': point.minutes === 0}]"
            :style="{height: `${Math.max(12, Math.round((point.minutes / weekMax) * 100))}%`}"
          />
        </div>
        <p class="stat-caption">近 7 天 · 活跃 {{ weekActiveDays }} 天</p>
      </article>

      <article class="stat-card">
        <div class="stat-head">
          <span class="stat-icon stat-icon--amber">
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
              <path d="m12 3 2.7 5.5 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.4l6.1-.9Z"/>
            </svg>
          </span>
          <span class="stat-label">掌握度参考</span>
        </div>
        <p v-if="masteryPercent !== null" class="stat-value">
          {{ masteryPercent }}<span class="stat-unit">%</span>
        </p>
        <p v-else class="stat-value stat-value--unset">尚未形成掌握度数据</p>
        <div class="mastery-strip">
          <span
            v-for="item in donutLegend"
            :key="item.level"
            :style="{width: `${(item.count / (masteryTotal || 1)) * 100}%`, background: item.color}"
          />
        </div>
        <p class="stat-caption">
          基于 {{ masteryTotal }} 份总体快照的均值
          <RouterLink class="caption-link" to="/overall-mastery">查看</RouterLink>
        </p>
      </article>

      <article class="stat-card">
        <div class="stat-head">
          <span class="stat-icon stat-icon--violet">
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
              <path d="M8 21h8M12 17v4M7 4h10v5a5 5 0 0 1-10 0Z"/>
              <path d="M7 6H4v2a3 3 0 0 0 3 3M17 6h3v2a3 3 0 0 1-3 3"/>
            </svg>
          </span>
          <span class="stat-label">已完成项目占比</span>
        </div>
        <p class="stat-value">{{ projectRate }}<span class="stat-unit">%</span></p>
        <div class="stat-bar stat-bar--violet">
          <span :style="{width: `${projectRate}%`}"/>
        </div>
        <p class="stat-caption">已完成 {{ completedCount }} / {{ liveProjects.length }} 个项目</p>
      </article>
    </section>

    <div class="dashboard-grid">
      <div class="main-col">
        <section class="panel tasks-panel">
          <header class="panel-head">
            <div class="panel-title">
              <span class="panel-icon panel-icon--rose">
                <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                     stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                  <circle cx="12" cy="12" r="8"/>
                  <circle cx="12" cy="12" r="3"/>
                  <path d="M12 2v4M12 18v4M2 12h4M18 12h4"/>
                </svg>
              </span>
              <h2>今日学习任务</h2>
              <span class="panel-caption">已安排 {{ todayPlan.planned }} · 待执行 {{ todayPlan.pending }} · 已完成 {{ todayPlan.completed }}</span>
            </div>
            <RouterLink class="panel-link" to="/today">查看全部 →</RouterLink>
          </header>

          <div v-if="loading" class="skeleton-list">
            <span v-for="index in 3" :key="index" class="skeleton-row"/>
          </div>

          <ul v-else-if="todayActivities.length > 0" class="task-list">
            <li v-for="activity in todayActivities" :key="activity.id" class="task-row">
              <span
                :class="['task-check', {'task-check--done': activity.status === 'completed'}]"
                aria-hidden="true"
              >
                <svg v-if="activity.status === 'completed'" fill="none" stroke="currentColor"
                     stroke-linecap="round" stroke-linejoin="round" stroke-width="2.2"
                     viewBox="0 0 24 24">
                  <path d="m5 12 4 4 10-10"/>
                </svg>
              </span>

              <span class="task-icon">
                <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                     stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                  <path v-for="path in ACTIVITY_ICON_PATHS[activity.activity_type]" :key="path" :d="path"/>
                </svg>
              </span>

              <div class="task-body">
                <p class="task-title">
                  {{ activity.title?.trim() || `${ACTIVITY_TYPE_TEXT[activity.activity_type]}` }}
                </p>
                <p class="task-meta">
                  {{ ACTIVITY_TYPE_TEXT[activity.activity_type] }}
                  <span aria-hidden="true">·</span>
                  今日安排
                </p>
              </div>

              <span class="task-minutes">预计 {{ activity.planned_minutes }} 分钟</span>
              <RouterLink class="task-btn" :to="activityAction(activity).to">
                {{ activityAction(activity).label }}
              </RouterLink>
            </li>
          </ul>

          <div v-else-if="!loading" class="panel-empty">
            <p v-if="!hasProjects">先创建项目，再安排今天的学习。</p>
            <p v-else-if="!hasAnySessions && todayPlan.planned === 0">有项目但尚未安排任务，先从项目规划或全局今日计划添加。</p>
            <p v-else>今天还没有计划活动。</p>
            <RouterLink class="empty-btn" to="/today">去安排今天</RouterLink>
          </div>
        </section>

        <section class="panel trend-panel">
          <header class="panel-head">
            <div class="panel-title">
              <span class="panel-icon panel-icon--brand">
                <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                     stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                  <path d="M4 19h16M6 15l4-4 3 3 5-6"/>
                </svg>
              </span>
              <h2>学习进度概览</h2>
            </div>
            <span class="panel-note">近 14 天 · 到期复习 {{ dueReviewCount }} 项</span>
          </header>

          <div class="trend-grid">
            <div v-if="!hasLearningTrendNow" class="trend-empty">
              还没有有效学习记录。完成一次带时长的学习后，才会生成趋势。
            </div>
            <div v-else class="chart-wrap">
              <svg class="chart" role="img" aria-label="近 14 天学习时长趋势" viewBox="0 0 640 190">
                <defs>
                  <linearGradient id="areaFill" x1="0" x2="0" y1="0" y2="1">
                    <stop offset="0%" stop-color="#3b82f6" stop-opacity="0.2"/>
                    <stop offset="100%" stop-color="#3b82f6" stop-opacity="0"/>
                  </linearGradient>
                </defs>

                <g v-for="line in chartGrid" :key="line.label">
                  <line
                    :x1="CHART.left"
                    :x2="CHART.width - CHART.right"
                    :y1="line.y"
                    :y2="line.y"
                    class="chart-grid-line"
                  />
                  <text :x="CHART.left - 8" :y="line.y + 4" class="chart-axis-text" text-anchor="end">
                    {{ line.label }}
                  </text>
                </g>

                <line
                  v-if="targetY !== null"
                  :x1="CHART.left"
                  :x2="CHART.width - CHART.right"
                  :y1="targetY"
                  :y2="targetY"
                  class="chart-target-line"
                />

                <path :d="chartArea" fill="url(#areaFill)"/>
                <path :d="chartLine" class="chart-line"/>
                <circle
                  v-for="point in chartPoints"
                  :key="point.date"
                  :cx="point.x"
                  :cy="point.y"
                  class="chart-dot"
                  r="3"
                />
                <text
                  v-for="label in chartXLabels"
                  :key="label.label"
                  :x="label.x"
                  :y="CHART.height - 6"
                  class="chart-axis-text"
                  text-anchor="middle"
                >
                  {{ label.label }}
                </text>
              </svg>

              <div class="chart-legend">
                <span class="legend-item"><span class="legend-dot legend-dot--brand"/>学习时长</span>
                <span class="legend-item"><span class="legend-dot legend-dot--target"/>目标线</span>
              </div>
            </div>

            <div class="mastery-card">
              <p class="mastery-title">掌握度分布（参考）</p>
              <div class="donut-wrap">
                <span class="donut" :style="donutStyle"/>
                <strong class="donut-center">
                  {{ masteryPercent ?? "—" }}<small v-if="masteryPercent !== null">%</small>
                </strong>
              </div>
              <ul class="donut-legend">
                <li v-for="item in donutLegend" :key="item.level">
                  <span class="legend-dot" :style="{background: item.color}"/>
                  <span>L{{ item.level }}</span>
                  <strong>{{ item.count }}</strong>
                </li>
                <li v-if="donutLegend.length === 0" class="donut-empty">尚未形成掌握度数据</li>
              </ul>
            </div>
          </div>
        </section>

        <section class="ai-banner">
          <div class="ai-copy">
            <p class="ai-kicker">
              <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                   stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                <path d="M12 3.5 13.9 8.6 19 10.5l-5.1 1.9L12 17.5l-1.9-5.1L5 10.5l5.1-1.9Z"/>
                <path d="M18.5 15.5l.7 1.9 1.9.7-1.9.7-.7 1.9-.7-1.9-1.9-.7 1.9-.7Z"/>
              </svg>
              AI 学习助手
            </p>
            <h3>为你定制今天的学习建议</h3>
            <p>{{ aiTip }}</p>
            <RouterLink class="ai-link" to="/ai">查看建议 →</RouterLink>
          </div>
          <div class="ai-robot" aria-hidden="true">
            <svg viewBox="0 0 120 120">
              <circle cx="92" cy="26" r="5" fill="#dbe6ff"/>
              <circle cx="24" cy="88" r="4" fill="#e3d9ff"/>
              <rect x="26" y="34" width="68" height="54" rx="18" fill="#dbe7ff"/>
              <rect x="34" y="44" width="52" height="34" rx="13" fill="#3b82f6"/>
              <circle cx="48" cy="60" r="4" fill="#fff"/>
              <circle cx="72" cy="60" r="4" fill="#fff"/>
              <path d="M52 70c4 3 12 3 16 0" fill="none" stroke="#fff" stroke-linecap="round" stroke-width="3"/>
              <path d="M60 34V24" stroke="#8bb4ff" stroke-linecap="round" stroke-width="4"/>
              <circle cx="60" cy="20" r="4" fill="#f0b429"/>
              <rect x="38" y="88" width="44" height="10" rx="5" fill="#c7d9ff"/>
              <path d="M60 88v10" stroke="#fff" stroke-width="3"/>
            </svg>
          </div>
        </section>
      </div>

      <aside class="side-col">
        <section class="panel projects-panel">
          <header class="panel-head">
            <div class="panel-title">
              <span class="panel-icon panel-icon--green">
                <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                     stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                  <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/>
                </svg>
              </span>
              <h2>我的项目</h2>
            </div>
            <RouterLink class="panel-link" to="/projects">管理全部 →</RouterLink>
          </header>

          <div v-if="loading" class="skeleton-list">
            <span v-for="index in 3" :key="index" class="skeleton-row"/>
          </div>

          <ul v-else-if="featuredProjects.length > 0" class="project-list">
            <li v-for="project in featuredProjects" :key="project.id">
              <RouterLink class="project-row" :to="`/projects/${project.id}`">
                <span :class="['project-icon', `project-icon--${project.project_type}`]">
                  <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                       stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                    <path v-for="path in PROJECT_ICON_PATHS[project.project_type]" :key="path" :d="path"/>
                  </svg>
                </span>
                <span class="project-body">
                  <span class="project-name">{{ project.name }}</span>
                  <span class="project-meta">
                    {{ PROJECT_TYPE_LABELS[project.project_type] }}
                    <span aria-hidden="true">·</span>
                    {{ PROJECT_STATUS_LABELS[project.status] }}
                  </span>
                  <span :class="['project-bar', `project-bar--${project.project_type}`]">
                    <span :style="{width: `${projectRatio(project)}%`}"/>
                  </span>
                  <span class="project-caption">
                    {{ projectMinutes.get(project.id) ? `近 30 天 ${projectMinutes.get(project.id)} 分钟` : projectDeadline(project) }}
                  </span>
                </span>
                <span class="project-rate">投入 {{ projectRatio(project) }}%</span>
              </RouterLink>
            </li>
          </ul>

          <div v-else-if="!loading" class="panel-empty">
            <p>还没有在推进的项目。</p>
            <RouterLink class="empty-btn" to="/projects">去创建项目</RouterLink>
          </div>
        </section>

        <section class="panel activity-panel">
          <header class="panel-head">
            <div class="panel-title">
              <span class="panel-icon panel-icon--violet">
                <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                     stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                  <circle cx="12" cy="12" r="9"/>
                  <path d="M12 7v5l3 2"/>
                </svg>
              </span>
              <h2>近期活动</h2>
            </div>
            <RouterLink class="panel-link" to="/sessions">查看全部 →</RouterLink>
          </header>

          <div v-if="loading" class="skeleton-list">
            <span v-for="index in 3" :key="index" class="skeleton-row"/>
          </div>

          <ul v-else-if="sessions.length > 0" class="activity-list">
            <li v-for="session in sessions" :key="session.id" class="activity-row">
              <span :class="['activity-icon', `activity-icon--${session.activity_type}`]" aria-hidden="true">
                <svg fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"
                     stroke-width="1.8" viewBox="0 0 24 24">
                  <path d="m5 12 4 4 10-10"/>
                </svg>
              </span>
              <div class="activity-body">
                <p class="activity-title">{{ sessionTitle(session) }}</p>
                <p class="activity-meta">
                  {{ ACTIVITY_TYPE_LABELS[session.activity_type] }}
                  <span aria-hidden="true">·</span>
                  {{ formatMinutes(session.duration_minutes) }}
                  <span aria-hidden="true">·</span>
                  {{ formatTimeRange(session.started_at, session.ended_at) }}
                </p>
              </div>
            </li>
          </ul>

          <div v-else-if="!loading" class="panel-empty">
            <p>还没有学习活动。</p>
            <RouterLink class="empty-btn" to="/sessions">记一次活动</RouterLink>
          </div>
        </section>

        <section class="panel quick-panel">
          <header class="panel-head">
            <div class="panel-title">
              <span class="panel-icon panel-icon--amber">
                <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                     stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                  <path d="M12 5v14M5 12h14"/>
                </svg>
              </span>
              <h2>快速入口</h2>
            </div>
          </header>

          <div class="quick-grid">
            <RouterLink
              v-for="link in quickLinks"
              :key="link.to"
              class="quick-item"
              :to="link.to"
            >
              <span :class="['quick-icon', `quick-icon--${link.tone}`]">
                <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                     stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
                  <path v-for="path in link.paths" :key="path" :d="path"/>
                </svg>
              </span>
              <span>{{ link.label }}</span>
            </RouterLink>
          </div>
        </section>
      </aside>
    </div>
  </main>
</template>

<style scoped>
.dashboard {
  max-width: var(--page-width-l);
  margin: 0 auto;
  color: var(--ink-1);
}

/* ==============================
   问候
============================== */

.greet {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 20px;

  margin-bottom: 22px;
}

.greet-text h1 {
  margin: 0;

  color: var(--ink-1);
  font-size: 30px;
  font-weight: 760;
  letter-spacing: -0.8px;
}

.wave {
  margin-left: 8px;
  font-size: 24px;
}

.greet-text p {
  margin: 9px 0 0;
  color: var(--ink-3);
  font-size: 14px;
}

.date-card {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 11px;

  padding: 11px 18px;

  border-radius: var(--radius-md);

  background: rgb(255 255 255 / 78%);
  box-shadow: var(--shadow-xs);
}

.date-card svg {
  width: 18px;
  height: 18px;
  color: var(--brand);
}

.date-card strong {
  display: block;

  color: var(--ink-1);
  font-size: 13px;
  font-weight: 650;
}

.date-card span {
  color: var(--ink-4);
  font-size: 11.5px;
}

.notice {
  padding: 10px 14px;
  margin: 0 0 16px;

  border: 1px solid var(--rose-line);
  border-radius: var(--radius-sm);

  background: var(--rose-soft);
  color: var(--rose-ink);

  font-size: 13px;
}

/* ==============================
   今日行动
============================== */

.today-action {
  padding: 22px 24px;
  margin-bottom: 16px;

  border: 1px solid var(--brand-line);
  border-radius: var(--radius-lg);

  background: linear-gradient(135deg, #f5f9ff 0%, #ffffff 64%);
  box-shadow: var(--shadow-sm);
}

.action-kicker {
  margin: 0 0 6px;
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 700;
  letter-spacing: 0.4px;
}

.today-action h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 21px;
  font-weight: 700;
  line-height: 1.4;
  overflow-wrap: anywhere;
}

.action-reason {
  margin: 7px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.action-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 14px;
}

.action-btn {
  display: inline-flex;
  align-items: center;

  min-height: 36px;
  padding: 0 15px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);

  background: var(--surface);
  color: var(--ink-2);

  font-size: 12.5px;
  font-weight: 650;
  text-decoration: none;
}

.action-btn--primary {
  border-color: transparent;
  background: var(--brand-strong);
  color: #fff;
}

.action-btn:hover {
  border-color: var(--brand);
  color: var(--brand-strong);
}

.action-btn--primary:hover {
  color: #fff;
  filter: brightness(1.04);
}

.caption-link {
  margin-left: 4px;
  color: var(--brand-strong);
  font-weight: 650;
  text-decoration: none;
}

.caption-link:hover {
  text-decoration: underline;
}

/* ==============================
   指标卡
============================== */

.stat-grid {
  display: grid;
  gap: 16px;
  grid-template-columns: repeat(4, 1fr);

  margin-bottom: 16px;
}

.stat-card {
  position: relative;
  display: flex;
  overflow: hidden;
  flex-direction: column;

  padding: 20px 22px 17px;

  border-radius: var(--radius-lg);

  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.stat-card::after {
  position: absolute;
  top: -34px;
  right: -26px;

  width: 96px;
  height: 96px;

  border-radius: 50%;

  background: radial-gradient(circle, rgb(59 130 246 / 7%), transparent 68%);
  content: "";
}

.stat-head {
  display: flex;
  align-items: center;
  gap: 10px;
}

.stat-icon {
  display: flex;
  align-items: center;
  justify-content: center;

  width: 30px;
  height: 30px;

  border-radius: 10px;
}

.stat-icon svg {
  width: 17px;
  height: 17px;
}

.stat-icon--brand {
  background: var(--brand-soft);
  color: var(--brand);
}

.stat-icon--green {
  background: var(--green-soft);
  color: var(--green);
}

.stat-icon--amber {
  background: var(--amber-soft);
  color: var(--amber);
}

.stat-icon--violet {
  background: var(--violet-soft);
  color: var(--violet);
}

.stat-label {
  color: var(--ink-3);
  font-size: 13px;
  font-weight: 500;
}

.stat-value {
  margin: 16px 0 11px;

  color: var(--ink-1);
  font-size: 34px;
  font-weight: 760;
  letter-spacing: -1px;
  line-height: 1;
}

.stat-unit {
  margin-left: 5px;

  color: var(--ink-4);
  font-size: 12.5px;
  font-weight: 500;
  letter-spacing: 0;
}

.stat-bar {
  overflow: hidden;

  height: 7px;
  margin-bottom: 10px;

  border-radius: var(--radius-pill);

  background: var(--surface-sunken);
}

.stat-bar span {
  display: block;
  height: 100%;

  border-radius: var(--radius-pill);

  background: var(--brand-grad);
}

.stat-bar--violet span {
  background: linear-gradient(90deg, #a78bfa, var(--violet));
}

.mini-bars {
  display: flex;
  align-items: flex-end;
  gap: 5px;

  height: 34px;
  margin-bottom: 10px;
}

.mini-bar {
  flex: 1;

  min-height: 4px;

  border-radius: 4px 4px 2px 2px;

  background: linear-gradient(180deg, #7ce0a8, #22a95a);
}

.mini-bar--empty {
  min-height: 4px;
  height: 4px !important;
  background: var(--surface-sunken);
}

.mastery-strip {
  display: flex;
  overflow: hidden;

  height: 7px;
  margin-bottom: 10px;

  border-radius: var(--radius-pill);

  background: var(--surface-sunken);
}

.mastery-strip span {
  height: 100%;
}

.stat-caption {
  margin: auto 0 0;
  padding-top: 8px;
  color: var(--ink-4);
  font-size: 11.5px;
}

/* ==============================
   主网格
============================== */

.dashboard-grid {
  display: grid;
  align-items: start;
  gap: 16px;
  grid-template-columns: minmax(0, 1.5fr) minmax(320px, 0.9fr);
}

.main-col,
.side-col {
  display: grid;
  gap: 16px;
}

.panel {
  padding: 20px 22px;

  border-radius: var(--radius-lg);

  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;

  margin-bottom: 16px;
}

.panel-title {
  display: flex;
  align-items: center;
  gap: 10px;
}

.panel-icon {
  display: flex;
  align-items: center;
  justify-content: center;

  width: 28px;
  height: 28px;

  border-radius: 9px;
}

.panel-icon svg {
  width: 15px;
  height: 15px;
}

.panel-icon--brand {
  background: var(--brand-soft);
  color: var(--brand);
}

.panel-icon--green {
  background: var(--green-soft);
  color: var(--green);
}

.panel-icon--amber {
  background: var(--amber-soft);
  color: var(--amber);
}

.panel-icon--violet {
  background: var(--violet-soft);
  color: var(--violet);
}

.panel-icon--rose {
  background: var(--rose-soft);
  color: var(--rose);
}

.panel-title h2 {
  margin: 0;

  color: var(--ink-1);
  font-size: 15.5px;
  font-weight: 700;
  letter-spacing: -0.2px;
}

.panel-link {
  color: var(--ink-3);
  font-size: 12.5px;
  font-weight: 500;
  text-decoration: none;

  transition: color 0.18s var(--ease);
}

.panel-link:hover {
  color: var(--brand);
}

.panel-note {
  color: var(--ink-4);
  font-size: 12px;
}

/* ==============================
   今日任务
============================== */

.task-list {
  padding: 0;
  margin: 0;
  list-style: none;
}

.task-row {
  display: flex;
  align-items: center;
  gap: 12px;

  padding: 12px 0;
}

.task-row + .task-row {
  border-top: 1px solid var(--line);
}

.task-check {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;

  width: 16px;
  height: 16px;

  border: 2px solid #b8c9ee;
  border-radius: 50%;

  color: #fff;
}

.task-check svg {
  width: 10px;
  height: 10px;
}

.task-check--done {
  border-color: var(--green);
  background: var(--green);
}

.task-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;

  width: 38px;
  height: 38px;

  border-radius: 11px;

  background: var(--brand-soft);
  color: var(--brand);
}

.task-icon svg {
  width: 18px;
  height: 18px;
}

.task-body {
  min-width: 0;
  flex: 1;
}

.task-title {
  overflow: hidden;

  margin: 0;

  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.task-meta {
  display: flex;
  align-items: center;
  gap: 5px;

  margin: 5px 0 0;

  color: var(--ink-4);
  font-size: 11.5px;
}

.task-minutes {
  flex-shrink: 0;

  padding: 6px 11px;

  border-radius: var(--radius-pill);

  background: var(--brand-soft);
  color: var(--brand-strong);

  font-size: 11.5px;
  font-weight: 600;
}

.task-btn {
  flex-shrink: 0;

  padding: 7px 13px;

  border: 1px solid var(--brand-line);
  border-radius: var(--radius-pill);

  background: #f7faff;
  color: var(--brand-strong);

  font-size: 12px;
  font-weight: 600;
  text-decoration: none;

  transition: background-color 0.18s var(--ease), border-color 0.18s var(--ease);
}

.task-btn:hover {
  border-color: var(--brand);
  background: var(--brand-soft);
}

/* ==============================
   趋势与掌握
============================== */

.trend-grid {
  display: grid;
  align-items: center;
  gap: 20px;
  grid-template-columns: minmax(0, 1.65fr) minmax(210px, 0.85fr);
}

.chart-wrap {
  min-width: 0;
}

.chart {
  display: block;
  width: 100%;
  height: auto;
}

.chart-grid-line {
  stroke: #edf1f8;
  stroke-width: 1;
}

.chart-axis-text {
  fill: #9aa6ba;
  font-size: 10px;
}

.chart-target-line {
  stroke: #b9c6dc;
  stroke-dasharray: 5 5;
  stroke-width: 1.2;
}

.chart-line {
  fill: none;
  stroke: var(--brand);
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 2.4;
}

.chart-dot {
  fill: #fff;
  stroke: var(--brand);
  stroke-width: 2;
}

.chart-legend {
  display: flex;
  align-items: center;
  gap: 16px;

  margin-top: 4px;

  color: var(--ink-3);
  font-size: 11.5px;
}

.legend-item {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.legend-dot {
  display: inline-block;

  width: 7px;
  height: 7px;

  border-radius: 50%;
}

.legend-dot--brand {
  background: var(--brand);
}

.legend-dot--target {
  background: #b9c6dc;
}

.mastery-card {
  display: flex;
  flex-direction: column;
  align-items: center;

  padding: 4px 0;
}

.mastery-title {
  margin: 0 0 12px;
  color: var(--ink-2);
  font-size: 12px;
  font-weight: 600;
}

.donut-wrap {
  position: relative;
  display: grid;
  place-items: center;

  width: 132px;
  height: 132px;
}

.donut {
  display: block;

  width: 132px;
  height: 132px;

  border-radius: 50%;
}

.donut::after {
  position: absolute;

  border-radius: 50%;

  background: var(--surface);
  content: "";

  inset: 20px;
}

.donut-center {
  position: absolute;

  color: var(--ink-1);
  font-size: 21px;
  font-weight: 750;
  letter-spacing: -0.5px;
}

.donut-center small {
  margin-left: 1px;
  color: var(--ink-4);
  font-size: 11px;
  font-weight: 500;
}

.donut-legend {
  display: grid;
  gap: 5px;

  padding: 0;
  margin: 14px 0 0;

  width: 100%;
  list-style: none;
}

.donut-legend li {
  display: flex;
  align-items: center;
  gap: 7px;

  color: var(--ink-3);
  font-size: 11.5px;
}

.donut-legend li strong {
  margin-left: auto;
  color: var(--ink-2);
  font-weight: 600;
}

.donut-empty {
  justify-content: center;
  color: var(--ink-4) !important;
}

/* ==============================
   AI 横幅
============================== */

.ai-banner {
  position: relative;
  display: flex;
  overflow: hidden;
  align-items: center;
  justify-content: space-between;
  gap: 16px;

  padding: 22px 24px;

  border-radius: var(--radius-lg);

  background: linear-gradient(120deg, #eef4ff 0%, #e8eeff 48%, #f1ecff 100%);
}

.ai-copy {
  position: relative;
  z-index: 1;
  max-width: 560px;
}

.ai-kicker {
  display: inline-flex;
  align-items: center;
  gap: 6px;

  margin: 0 0 8px;

  color: var(--brand-strong);
  font-size: 12px;
  font-weight: 650;
}

.ai-kicker svg {
  width: 15px;
  height: 15px;
}

.ai-copy h3 {
  margin: 0 0 7px;

  color: var(--ink-1);
  font-size: 17px;
  font-weight: 720;
  letter-spacing: -0.3px;
}

.ai-copy p {
  margin: 0;

  color: var(--ink-2);
  font-size: 12.5px;
  line-height: 1.65;
}

.ai-link {
  display: inline-flex;
  align-items: center;

  margin-top: 13px;
  padding: 8px 15px;

  border-radius: var(--radius-pill);

  background: var(--surface);
  color: var(--brand-strong);

  font-size: 12px;
  font-weight: 650;
  text-decoration: none;

  box-shadow: 0 6px 16px -10px rgb(59 130 246 / 50%);
}

.ai-link:hover {
  background: var(--brand);
  color: #fff;
}

.ai-robot {
  position: relative;
  z-index: 1;

  flex-shrink: 0;

  width: 110px;
  height: 110px;

  opacity: 0.96;
}

.ai-robot svg {
  width: 100%;
  height: 100%;
}

/* ==============================
   项目
============================== */

.project-list {
  padding: 0;
  margin: 0;
  list-style: none;
}

.project-row {
  display: flex;
  align-items: center;
  gap: 11px;

  padding: 11px 0;

  color: inherit;
  text-decoration: none;
}

.project-list li + li .project-row {
  border-top: 1px solid var(--line);
}

.project-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;

  width: 40px;
  height: 40px;

  border-radius: 12px;
}

.project-icon svg {
  width: 19px;
  height: 19px;
}

.project-icon--study {
  background: #eaf2ff;
  color: #3b82f6;
}

.project-icon--skill_development {
  background: #e9f9ef;
  color: #22a95a;
}

.project-icon--challenge {
  background: #fff3e2;
  color: #e39a0b;
}

.project-icon--deliverable {
  background: #f2ecff;
  color: #8b5cf6;
}

.project-body {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 4px;
}

.project-name {
  overflow: hidden;

  color: var(--ink-1);
  font-size: 13px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.project-meta {
  display: flex;
  align-items: center;
  gap: 4px;

  color: var(--ink-4);
  font-size: 10.5px;
}

.project-bar {
  overflow: hidden;

  height: 5px;
  margin-top: 2px;

  border-radius: var(--radius-pill);

  background: var(--surface-sunken);
}

.project-bar span {
  display: block;
  height: 100%;

  border-radius: var(--radius-pill);

  background: var(--brand-grad);
}

.project-bar--study span {
  background: linear-gradient(90deg, #69a4ff, #3b82f6);
}

.project-bar--skill_development span {
  background: linear-gradient(90deg, #6fdc9d, #22a95a);
}

.project-bar--challenge span {
  background: linear-gradient(90deg, #ffc766, #e39a0b);
}

.project-bar--deliverable span {
  background: linear-gradient(90deg, #b9a2ff, #8b5cf6);
}

.project-caption {
  color: var(--ink-4);
  font-size: 10.5px;
}

.project-rate {
  flex-shrink: 0;

  color: var(--ink-3);
  font-size: 11.5px;
  font-weight: 600;
}

/* ==============================
   近期活动
============================== */

.activity-list {
  display: grid;
  gap: 10px;

  padding: 0;
  margin: 0;
  list-style: none;
}

.activity-row {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

.activity-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;

  width: 28px;
  height: 28px;

  border-radius: 9px;

  background: var(--green-soft);
  color: var(--green);
}

.activity-icon--theory {
  background: var(--brand-soft);
  color: var(--brand);
}

.activity-icon--review {
  background: var(--violet-soft);
  color: var(--violet);
}

.activity-icon--mixed {
  background: var(--amber-soft);
  color: var(--amber);
}

.activity-icon--other {
  background: var(--slate-soft);
  color: var(--ink-3);
}

.activity-icon svg {
  width: 14px;
  height: 14px;
}

.activity-body {
  min-width: 0;
}

.activity-title {
  overflow: hidden;

  margin: 0;

  color: var(--ink-1);
  font-size: 12.5px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.activity-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;

  margin: 4px 0 0;

  color: var(--ink-4);
  font-size: 10.5px;
}

/* ==============================
   快速入口
============================== */

.quick-grid {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(2, 1fr);
}

.quick-item {
  display: flex;
  align-items: center;
  gap: 9px;

  padding: 9px 10px;

  border-radius: var(--radius-sm);

  color: var(--ink-2);
  font-size: 12px;
  font-weight: 500;
  text-decoration: none;

  transition: background-color 0.18s var(--ease);
}

.quick-item:hover {
  background: var(--surface-muted);
}

.quick-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;

  width: 32px;
  height: 32px;

  border-radius: 10px;
}

.quick-icon svg {
  width: 16px;
  height: 16px;
}

.quick-icon--brand {
  background: var(--brand-soft);
  color: var(--brand);
}

.quick-icon--green {
  background: var(--green-soft);
  color: var(--green);
}

.quick-icon--amber {
  background: var(--amber-soft);
  color: var(--amber);
}

.quick-icon--violet {
  background: var(--violet-soft);
  color: var(--violet);
}

/* ==============================
   空态与骨架
============================== */

.panel-empty {
  padding: 22px 0 8px;
  text-align: center;
}

.panel-empty p {
  margin: 0 0 12px;
  color: var(--ink-3);
  font-size: 13px;
}

.empty-btn {
  display: inline-flex;
  align-items: center;

  height: 32px;
  padding: 0 16px;

  border-radius: var(--radius-pill);

  background: var(--brand-soft);
  color: var(--brand-strong);

  font-size: 12.5px;
  font-weight: 600;
  text-decoration: none;
}

.skeleton-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.skeleton-row {
  height: 40px;

  border-radius: var(--radius-sm);

  background: linear-gradient(90deg, var(--surface-muted) 0%, #fff 50%, var(--surface-muted) 100%);
  background-size: 200% 100%;

  animation: shimmer 1.4s ease-in-out infinite;
}

@keyframes shimmer {
  to {
    background-position: -200% 0;
  }
}

/* ==============================
   响应式
============================== */

@media (max-width: 1180px) {
  .dashboard-grid {
    grid-template-columns: 1fr;
  }

  .side-col {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .quick-panel {
    grid-column: 1 / -1;
  }
}

.panel-caption {
  color: var(--ink-4);
  font-size: 10.5px;
  font-weight: 400;
}

.stat-value--unset {
  font-size: 19px;
  line-height: 1.4;
  letter-spacing: 0;
}

.trend-empty {
  padding: 48px 20px;
  border: 1px dashed var(--line-strong);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
  text-align: center;
}

@media (max-width: 980px) {
  .stat-grid {
    grid-template-columns: repeat(2, 1fr);
  }

  .trend-grid {
    grid-template-columns: 1fr;
  }

  .mastery-card {
    padding-top: 8px;
  }
}

@media (max-width: 720px) {
  .greet {
    flex-direction: column;
  }

  .date-card {
    display: none;
  }

  .stat-grid {
    grid-template-columns: 1fr;
  }

  .side-col {
    grid-template-columns: 1fr;
  }

  .task-minutes {
    display: none;
  }
}
</style>
