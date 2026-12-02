import {
  createMemoryHistory,
  createRouter,
  createWebHistory,
  type LocationQueryRaw,
  type RouteLocationRaw,
  type RouteRecordRaw,
} from "vue-router";
import {TOKEN_KEY, USER_KEY} from "../api/http";

const routes: RouteRecordRaw[] = [
  {
    path: "/",
    redirect: "/dashboard",
  },
  {
    path: "/login",
    name: "login",
    component: () => import("../views/LoginView.vue"),
    meta: {blank: true},
  },
  {
    path: "/dashboard",
    name: "dashboard",
    meta: {title: "首页"},
    component: () => import("../views/DashboardView.vue"),
  },
  {
    path: "/projects",
    name: "projects",
    meta: {title: "学习项目"},
    component: () => import("../views/ProjectsView.vue"),
  },
  {
    path: "/projects/:projectId",
    component: () => import("../layouts/ProjectWorkspaceLayout.vue"),
    children: [
      {
        path: "",
        name: "project-overview",
        meta: {title: "项目概览"},
        component: () => import("../views/ProjectDetailView.vue"),
      },
      {
        path: "planning",
        name: "project-planning",
        meta: {title: "规划推进"},
        component: () => import("../views/RoadmapsView.vue"),
      },
      {
        path: "contents",
        name: "project-contents",
        meta: {title: "项目学习内容"},
        component: () => import("../views/projects/ProjectContentsView.vue"),
      },
      {
        path: "execution",
        name: "project-execution",
        meta: {title: "学习执行"},
        component: () => import("../views/projects/ProjectExecutionView.vue"),
      },
      {
        path: "mastery",
        name: "project-mastery",
        meta: {title: "掌握与复习"},
        component: () => import("../views/MasteryView.vue"),
      },
      {
        path: "reviews",
        name: "project-reviews",
        meta: {title: "项目复习"},
        component: () => import("../views/ReviewView.vue"),
      },
      {
        path: "practice",
        name: "project-practice",
        meta: {title: "练习与成果"},
        component: () => import("../views/PracticeView.vue"),
      },
      {
        path: "artifacts",
        name: "project-artifacts",
        meta: {title: "项目成果"},
        component: () => import("../views/ArtifactsView.vue"),
      },
      {
        path: "analytics",
        name: "project-analytics",
        meta: {title: "项目分析"},
        component: () => import("../views/ReportsView.vue"),
      },
      {
        path: "settings",
        name: "project-settings",
        meta: {title: "项目设置"},
        component: () => import("../views/ProjectSettingsView.vue"),
      },
    ],
  },
  {
    path: "/knowledge",
    name: "knowledge",
    meta: {title: "知识库"},
    component: () => import("../views/ContentsView.vue"),
  },
  {
    path: "/contents",
    redirect: (to) => ({path: "/knowledge", query: to.query}),
  },
  {
    path: "/today",
    name: "today",
    meta: {title: "今日计划"},
    component: () => import("../views/PlansView.vue"),
  },
  {
    path: "/plans",
    redirect: "/today",
  },
  {
    path: "/sessions",
    name: "sessions",
    meta: {title: "学习记录"},
    component: () => import("../views/SessionsView.vue"),
  },
  {
    path: "/mastery",
    redirect: "/projects",
  },
  {
    path: "/overall-mastery",
    name: "overall-mastery",
    meta: {title: "个人总体掌握"},
    component: () => import("../views/OverallMasteryView.vue"),
  },
  {
    path: "/reviews",
    name: "reviews",
    meta: {title: "复习中心"},
    component: () => import("../views/ReviewView.vue"),
  },
  {
    path: "/questions",
    name: "questions",
    meta: {title: "题库"},
    component: () => import("../views/QuestionsView.vue"),
  },
  {
    path: "/question-sets",
    name: "question-sets",
    meta: {title: "题组"},
    component: () => import("../views/QuestionSetsView.vue"),
  },
  {
    path: "/practice",
    name: "practice",
    meta: {title: "练习"},
    component: () => import("../views/PracticeView.vue"),
  },
  {
    path: "/artifacts",
    name: "artifacts",
    meta: {title: "全部成果"},
    component: () => import("../views/ArtifactsView.vue"),
  },
  {
    path: "/roadmaps",
    redirect: "/projects",
  },
  {
    path: "/life",
    name: "life",
    meta: {title: "生活记录"},
    component: () => import("../views/LifeView.vue"),
  },
  {
    path: "/ai",
    name: "ai",
    meta: {title: "AI 助手"},
    component: () => import("../views/AiAnalysisView.vue"),
  },
  {
    path: "/proposals",
    name: "proposals",
    meta: {title: "提案中心"},
    component: () => import("../views/ProposalsView.vue"),
  },
  {
    path: "/reports",
    name: "reports",
    meta: {title: "数据分析"},
    component: () => import("../views/ReportsView.vue"),
  },
  {
    path: "/settings",
    name: "settings",
    meta: {title: "设置"},
    component: () => import("../views/SettingsView.vue"),
  },
  {
    path: "/:pathMatch(.*)*",
    name: "not-found",
    meta: {title: "页面不存在"},
    component: () => import("../views/NotFoundView.vue"),
  },
];

function projectFromQuery(query: LocationQueryRaw): string | null {
  const project = query.project;
  return typeof project === "string" && project.trim() !== "" ? project.trim() : null;
}

/**
 * 旧链接兼容：带 project 的旧入口进入项目工作空间；不带 project 的内容进入全局知识库。
 * 这里只做跳转，不猜测项目，也不复制数据。
 */
export function legacyRedirect(path: string, query: LocationQueryRaw): RouteLocationRaw | null {
  const project = projectFromQuery(query);

  if (path === "/plans") {
    return {path: "/today", query};
  }

  if (path === "/contents") {
    return project
      ? {path: `/projects/${project}/contents`, query}
      : {path: "/knowledge", query};
  }

  if (path === "/roadmaps") {
    return project ? {path: `/projects/${project}/planning`, query} : "/projects";
  }

  if (path === "/mastery") {
    return project ? {path: `/projects/${project}/mastery`, query} : "/projects";
  }

  if (path === "/sessions" && project) {
    return {path: `/projects/${project}/execution`, query};
  }

  if (path === "/artifacts" && project) {
    return {path: `/projects/${project}/artifacts`, query};
  }

  if (path === "/reports" && project) {
    return {path: `/projects/${project}/analytics`, query};
  }

  if (path === "/practice" && project) {
    return {path: `/projects/${project}/practice`, query};
  }

  if (path === "/questions" && project) {
    return {path: `/projects/${project}/practice`, query};
  }

  return null;
}

function isExpiredToken(token: string): boolean {
  const payload = token.split(".")[1];
  if (!payload) {
    return true;
  }

  try {
    const normalized = payload.replace(/-/g, "+").replace(/_/g, "/");
    const parsed = JSON.parse(atob(normalized)) as {exp?: number};
    return typeof parsed.exp === "number" && parsed.exp * 1000 <= Date.now();
  } catch {
    return true;
  }
}

const router = createRouter({
  // 测试/SSR 环境没有 window，使用内存历史；浏览器仍使用 Web History
  history: typeof window === "undefined" ? createMemoryHistory() : createWebHistory(),
  routes,
  scrollBehavior(_to, _from, savedPosition) {
    return savedPosition ?? {top: 0};
  },
});

router.beforeEach((to) => {
  const legacy = legacyRedirect(to.path, to.query);
  if (legacy !== null) {
    return legacy;
  }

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
