import {
  createRouter,
  createWebHistory,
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
    meta: {blank: true}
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
    name: "project-detail",
    meta: {title: "项目详情"},
    component: () => import("../views/ProjectDetailView.vue"),
  },
  {
    path: "/contents",
    name: "contents",
    meta: {title: "学习内容"},
    component: () => import("../views/ContentsView.vue"),
  },
  {
    path: "/sessions",
    name: "sessions",
    meta: {title: "学习活动"},
    component: () => import("../views/SessionsView.vue"),
  },
  {
    path: "/mastery",
    name: "mastery",
    meta: {title: "掌握度评价"},
    component: () => import("../views/MasteryView.vue"),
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
    meta: {title: "复习管理"},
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
    meta: {title: "成果档案"},
    component: () => import("../views/ArtifactsView.vue"),
  },
  {
    path: "/roadmaps",
    name: "roadmaps",
    meta: {title: "规划工作台"},
    component: () => import("../views/RoadmapsView.vue"),
  },
  {
    path: "/plans",
    name: "plans",
    meta: {title: "学习计划"},
    component: () => import("../views/PlansView.vue"),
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
    meta: {title: "AI 分析"},
    component: () => import("../views/AiAnalysisView.vue"),
  },
  {
    path: "/proposals",
    name: "proposals",
    meta: {title: "AI 提案"},
    component: () => import("../views/ProposalsView.vue"),
  },
  {
    path: "/reports",
    name: "reports",
    meta: {title: "报告"},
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
  history: createWebHistory(),
  routes,
  scrollBehavior(_to, _from, savedPosition) {
    return savedPosition ?? {top: 0};
  },
});

// 全局守卫：未登录一律进登录页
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
