import {describe, expect, it} from "vitest";
import router from "../src/router/index.ts";

describe("新前端路由", () => {
  it("主导航不再带 /app 前缀", () => {
    expect(router.resolve("/dashboard").name).toBe("dashboard");
    expect(router.resolve("/projects").name).toBe("projects");
    expect(router.resolve("/reviews").name).toBe("reviews");
    expect(router.resolve("/ai-drafts").name).toBe("ai-drafts");
    expect(router.resolve("/settings").name).toBe("settings");
  });

  it("项目路由保留 projectId 上下文", () => {
    for (const path of [
      "/projects/p-1",
      "/projects/p-1/goals",
      "/projects/p-1/tasks",
      "/projects/p-1/mastery",
      "/projects/p-1/reviews",
      "/projects/p-1/ai-drafts",
      "/projects/p-1/execute",
    ]) {
      const resolved = router.resolve(path);
      expect(resolved.params.projectId).toBe("p-1");
    }
  });

  it("项目概览与学习项详情路由可解析", () => {
    expect(router.resolve("/projects/p-2").name).toBe("project-overview");
    expect(router.resolve("/projects/p-2/mastery/pc-1").name).toBe("learning-item");
  });
});
