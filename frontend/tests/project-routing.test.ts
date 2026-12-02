import {describe, expect, it} from "vitest";
import router from "../src/router/index.ts";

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
    expect(router.resolve("/reviews").name).toBe("reviews");
    expect(router.resolve("/sessions").name).toBe("sessions");
  });

  it("项目概览是项目布局的默认子路由", () => {
    const overview = router.resolve("/projects/p-2");
    expect(overview.name).toBe("project-overview");
    expect(overview.matched[0]?.path).toBe("/projects/:projectId");
  });
});
