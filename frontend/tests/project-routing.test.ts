import {describe, expect, it} from "vitest";
import router, {legacyRedirect} from "../src/router/index.ts";

describe("项目工作空间路由", () => {
  it("每个项目子页面都携带 projectId", () => {
    const routes = [
      "/projects/p-1",
      "/projects/p-1/planning",
      "/projects/p-1/contents",
      "/projects/p-1/execution",
      "/projects/p-1/mastery",
      "/projects/p-1/reviews",
      "/projects/p-1/practice",
      "/projects/p-1/artifacts",
      "/projects/p-1/analytics",
      "/projects/p-1/settings",
    ];

    for (const path of routes) {
      const resolved = router.resolve(path);
      expect(resolved.params.projectId).toBe("p-1");
      expect(resolved.matched.some((record) => record.path === "/projects/:projectId")).toBe(true);
    }
  });

  it("全局知识库、今日计划、复习中心仍独立存在", () => {
    expect(router.resolve("/knowledge").name).toBe("knowledge");
    expect(router.resolve("/today").name).toBe("today");
    expect(router.resolve("/app/reviews").name).toBe("rebuild-reviews");
    expect(router.resolve("/sessions").name).toBe("sessions");
  });

  it("项目概览是项目布局的默认子路由", () => {
    const overview = router.resolve("/projects/p-2");
    expect(overview.name).toBe("project-overview");
    expect(overview.matched[0]?.path).toBe("/projects/:projectId");
  });
});

describe("旧路由兼容", () => {
  it("带项目的旧入口进入对应项目页", () => {
    expect(legacyRedirect("/roadmaps", {project: "p-1"})).toMatchObject({path: "/projects/p-1/planning"});
    expect(legacyRedirect("/contents", {project: "p-1"})).toMatchObject({path: "/projects/p-1/contents"});
    expect(legacyRedirect("/mastery", {project: "p-1"})).toMatchObject({path: "/projects/p-1/mastery"});
    expect(legacyRedirect("/sessions", {project: "p-1"})).toMatchObject({path: "/projects/p-1/execution"});
    expect(legacyRedirect("/artifacts", {project: "p-1"})).toMatchObject({path: "/projects/p-1/artifacts"});
    expect(legacyRedirect("/reports", {project: "p-1"})).toMatchObject({path: "/projects/p-1/analytics"});
    expect(legacyRedirect("/practice", {project: "p-1"})).toMatchObject({path: "/projects/p-1/practice"});
    expect(legacyRedirect("/questions", {project: "p-1"})).toMatchObject({path: "/projects/p-1/practice"});
  });

  it("无项目的旧入口保留全局视图，不猜测项目", () => {
    expect(legacyRedirect("/contents", {q: "rust"})).toMatchObject({path: "/knowledge"});
    expect(legacyRedirect("/roadmaps", {})).toBe("/projects");
    expect(legacyRedirect("/mastery", {})).toBe("/projects");
    expect(legacyRedirect("/sessions", {})).toBeNull();
    expect(legacyRedirect("/artifacts", {})).toBeNull();
    expect(legacyRedirect("/reports", {})).toBeNull();
  });

  it("/plans 迁到今日计划", () => {
    expect(legacyRedirect("/plans", {})).toMatchObject({path: "/today"});
  });
});