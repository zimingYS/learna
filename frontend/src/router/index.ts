import {
  createMemoryHistory,
  createRouter,
  createWebHistory,
  type RouteRecordRaw,
} from "vue-router";
import {TOKEN_KEY, USER_KEY} from "../api/http";

const routes: RouteRecordRaw[] = [
  {
    path: "/login",
    name: "login",
    component: () => import("../rebuild/pages/RebuildLoginPage.vue"),
    meta: {blank: true, title: "登录"},
  },
  {
    path: "/",
    component: () => import("../rebuild/layouts/RebuildLayout.vue"),
    meta: {blank: true},
    children: [
      {path: "", redirect: "/dashboard"},
      {
        path: "dashboard",
        name: "dashboard",
        meta: {title: "工作台"},
        component: () => import("../rebuild/pages/RebuildDashboardPage.vue"),
      },
      {
        path: "projects",
        name: "projects",
        meta: {title: "项目"},
        component: () => import("../rebuild/pages/RebuildProjectsPage.vue"),
      },
      {
        path: "projects/:projectId/initialize",
        name: "project-initialize",
        meta: {title: "项目初始化"},
        component: () => import("../rebuild/pages/RebuildProjectSetupPage.vue"),
      },
      {
        path: "projects/:projectId",
        name: "project-overview",
        meta: {title: "项目概览"},
        component: () => import("../rebuild/pages/RebuildProjectDetailPage.vue"),
      },
      {
        path: "projects/:projectId/content",
        name: "project-content",
        meta: {title: "学习内容"},
        component: () => import("../rebuild/pages/RebuildProjectContentPage.vue"),
      },
      {
        path: "projects/:projectId/practice",
        name: "project-practice",
        meta: {title: "练习与成果"},
        component: () => import("../rebuild/pages/RebuildProjectPracticePage.vue"),
      },
      {
        path: "projects/:projectId/practice/:sessionId",
        name: "project-practice-session",
        meta: {title: "练习执行"},
        component: () => import("../rebuild/pages/RebuildPracticeSessionPage.vue"),
      },
      {
        path: "projects/:projectId/analysis",
        name: "project-analysis",
        meta: {title: "项目分析"},
        component: () => import("../rebuild/pages/RebuildProjectAnalysisPage.vue"),
      },
      {
        path: "projects/:projectId/settings",
        name: "project-settings",
        meta: {title: "项目设置"},
        component: () => import("../rebuild/pages/RebuildProjectSettingsPage.vue"),
      },
      {
        path: "projects/:projectId/goals",
        name: "project-goals",
        meta: {title: "目标与阶段"},
        component: () => import("../rebuild/pages/RebuildProjectGoalsPage.vue"),
      },
      {
        path: "projects/:projectId/tasks",
        name: "project-tasks",
        meta: {title: "任务"},
        component: () => import("../rebuild/pages/RebuildProjectTasksPage.vue"),
      },
      {
        path: "projects/:projectId/sessions",
        name: "project-sessions",
        meta: {title: "学习记录"},
        component: () => import("../rebuild/pages/RebuildProjectSessionsPage.vue"),
      },
      {
        path: "projects/:projectId/tasks/:taskId",
        name: "project-task-detail",
        meta: {title: "任务详情"},
        component: () => import("../rebuild/pages/RebuildTaskDetailPage.vue"),
      },
      {
        path: "projects/:projectId/mastery",
        name: "project-mastery",
        meta: {title: "掌握度"},
        component: () => import("../rebuild/pages/RebuildProjectMasteryPage.vue"),
      },
      {
        path: "projects/:projectId/mastery/:projectContentId",
        name: "learning-item",
        meta: {title: "学习项详情"},
        component: () => import("../rebuild/pages/RebuildLearningItemPage.vue"),
      },
      {
        path: "projects/:projectId/reviews",
        name: "project-reviews",
        meta: {title: "项目复习"},
        component: () => import("../rebuild/pages/RebuildProjectReviewPage.vue"),
      },
      {
        path: "projects/:projectId/reviews/:reviewId/execute",
        name: "review-execute",
        meta: {title: "复习执行", focus: true},
        component: () => import("../rebuild/pages/RebuildReviewExecutionPage.vue"),
      },
      {
        path: "projects/:projectId/ai-drafts",
        name: "project-ai-drafts",
        meta: {title: "项目 AI 建议"},
        component: () => import("../rebuild/pages/RebuildProjectAiPage.vue"),
      },
      {
        path: "projects/:projectId/execute",
        name: "learning-execute",
        meta: {title: "学习执行", focus: true},
        component: () => import("../rebuild/pages/RebuildLearningExecutionPage.vue"),
      },
      {
        path: "reviews",
        name: "reviews",
        meta: {title: "复习中心"},
        component: () => import("../rebuild/pages/RebuildReviewCenterPage.vue"),
      },
      {
        path: "ai-drafts",
        name: "ai-drafts",
        meta: {title: "AI 建议收件箱"},
        component: () => import("../rebuild/pages/RebuildAiInboxPage.vue"),
      },
      {
        path: "search",
        name: "search",
        meta: {title: "搜索"},
        component: () => import("../rebuild/pages/RebuildSearchPage.vue"),
      },
      {
        path: "learning-assets",
        name: "learning-assets",
        meta: {title: "学习资产"},
        component: () => import("../rebuild/pages/RebuildAssetsPage.vue"),
      },
      {
        path: "learning-assets/:collectionId/read/:nodeId",
        name: "learning-asset-reader",
        meta: {title: "学习资产阅读"},
        component: () => import("../rebuild/pages/RebuildAssetReaderPage.vue"),
      },
      {
        path: "sessions",
        alias: "/records",
        name: "sessions",
        meta: {title: "学习记录"},
        component: () => import("../rebuild/pages/RebuildSessionsPage.vue"),
      },
      {
        path: "mastery",
        name: "mastery",
        meta: {title: "掌握度"},
        component: () => import("../rebuild/pages/RebuildMasteryPage.vue"),
      },
      {
        path: "analytics",
        name: "analytics",
        meta: {title: "数据分析"},
        component: () => import("../rebuild/pages/RebuildAnalyticsPage.vue"),
      },
      {
        path: "assistant",
        name: "assistant",
        meta: {title: "AI 助手"},
        component: () => import("../rebuild/pages/RebuildAssistantPage.vue"),
      },
      {
        path: "settings",
        name: "settings",
        meta: {title: "设置"},
        component: () => import("../rebuild/pages/RebuildSettingsPage.vue"),
      },
      {
        path: "settings/mastery",
        name: "settings-mastery",
        meta: {title: "掌握度规则"},
        component: () => import("../rebuild/pages/RebuildSettingsPage.vue"),
      },
      {
        path: "settings/ai",
        name: "settings-ai",
        meta: {title: "AI 服务"},
        component: () => import("../rebuild/pages/RebuildSettingsPage.vue"),
      },
      {
        path: "settings/data",
        name: "settings-data",
        meta: {title: "数据与审计"},
        component: () => import("../rebuild/pages/RebuildSettingsPage.vue"),
      },
      {
        path: "design",
        name: "design",
        meta: {title: "设计系统"},
        component: () => import("../rebuild/pages/RebuildDesignPreview.vue"),
      },
    ],
  },
  {
    path: "/:pathMatch(.*)*",
    name: "not-found",
    meta: {title: "页面不存在", blank: true},
    component: () => import("../rebuild/pages/RebuildNotFoundPage.vue"),
  },
];

function isExpiredToken(token: string): boolean {
  const payload = token.split(".")[1];
  if (!payload) return true;

  try {
    const normalized = payload.replace(/-/g, "+").replace(/_/g, "/");
    const parsed = JSON.parse(atob(normalized)) as {exp?: number};
    return typeof parsed.exp === "number" && parsed.exp * 1000 <= Date.now();
  } catch {
    return true;
  }
}

const router = createRouter({
  history: typeof window === "undefined" ? createMemoryHistory() : createWebHistory(),
  routes,
  scrollBehavior(_to, _from, savedPosition) {
    return savedPosition ?? {top: 0};
  },
});

router.beforeEach((to) => {
  const token = localStorage.getItem(TOKEN_KEY);
  if (token !== null && isExpiredToken(token)) {
    localStorage.removeItem(TOKEN_KEY);
    localStorage.removeItem(USER_KEY);
  }

  if (!localStorage.getItem(TOKEN_KEY) && to.name !== "login") {
    return {name: "login"};
  }
});

router.afterEach((to) => {
  const title = (to.meta.title as string | undefined) ?? "Learna";
  document.title = title === "Learna" ? "Learna" : `${title} · Learna`;
});

export default router;
