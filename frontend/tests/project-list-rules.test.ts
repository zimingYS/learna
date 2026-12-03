import {describe, expect, it} from "vitest";
import type {ProjectItem, ProjectStatus} from "../src/api/projects.ts";
import {
  groupProjects,
  PROJECT_VIEW_STORAGE_KEY,
  readProjectViewMode,
  saveProjectViewMode,
  sortProjects,
} from "../src/views/projects/project-list-rules.ts";

function project(
  id: string,
  status: ProjectStatus,
  importance: number,
  deadline: string | null = null,
  name = id,
): ProjectItem {
  return {
    id,
    name,
    description: null,
    theory_enabled: true,
    practice_enabled: true,
    project_type: "study",
    status,
    importance_level: importance,
    importance_override_until: null,
    deadline_type: deadline ? "fixed" : "none",
    deadline_at: deadline,
    archived_at: null,
    reopened_at: null,
    created_at: "2026-12-01T00:00:00Z",
    updated_at: "2026-12-01T00:00:00Z",
  };
}

describe("项目列表排序与分组", () => {
  it("按状态、重要程度、截止日期排序", () => {
    const items = [
      project("completed", "completed", 4),
      project("draft", "draft", 5),
      project("active-low", "active", 3),
      project("active-high", "active", 5),
      project("archived", "archived", 5),
      project("paused", "paused", 2),
    ];

    expect(sortProjects(items).map((item) => item.id)).toEqual([
      "active-high",
      "active-low",
      "draft",
      "paused",
      "completed",
      "archived",
    ]);
  });

  it("同状态同重要程度时截止更早的排前，无截止排最后", () => {
    const items = [
      project("none", "active", 3, null),
      project("later", "active", 3, "2026-12-20T00:00:00Z"),
      project("sooner", "active", 3, "2026-12-10T00:00:00Z"),
    ];

    expect(sortProjects(items).map((item) => item.id)).toEqual([
      "sooner",
      "later",
      "none",
    ]);
  });

  it("支持最近活跃与截止日期排序", () => {
    const recentA = project("recent-a", "active", 2, null);
    recentA.updated_at = "2026-12-03T00:00:00Z";
    const recentB = project("recent-b", "active", 5, null);
    recentB.updated_at = "2026-12-01T00:00:00Z";
    const deadlineA = project("deadline-a", "active", 1, "2026-12-08T00:00:00Z");
    const deadlineB = project("deadline-b", "active", 5, "2026-12-20T00:00:00Z");

    expect(sortProjects([recentB, recentA], "recent").map((item) => item.id)).toEqual([
      "recent-a",
      "recent-b",
    ]);
    expect(sortProjects([deadlineB, deadlineA], "deadline").map((item) => item.id)).toEqual([
      "deadline-a",
      "deadline-b",
    ]);
  });

  it("按状态顺序分组并跳过空分组", () => {
    const groups = groupProjects([
      project("active", "active", 3),
      project("completed", "completed", 3),
      project("draft", "draft", 3),
    ]);

    expect(groups.map((group) => group.status)).toEqual([
      "active",
      "draft",
      "completed",
    ]);
    expect(groups[0]?.items.map((item) => item.id)).toEqual(["active"]);
  });
});

describe("项目视图记忆", () => {
  function storage(initial: Record<string, string> = {}) {
    const data = {...initial};
    return {
      getItem(key: string) {
        return data[key] ?? null;
      },
      setItem(key: string, value: string) {
        data[key] = value;
      },
    };
  }

  it("默认卡片视图，保存后可读回列表视图", () => {
    const store = storage();
    expect(readProjectViewMode(store)).toBe("card");

    saveProjectViewMode("list", store);
    expect(readProjectViewMode(store)).toBe("list");
  });

  it("非法值与存储异常回退卡片视图", () => {
    expect(readProjectViewMode(storage({[PROJECT_VIEW_STORAGE_KEY]: "invalid"}))).toBe("card");

    const broken = {
      getItem() {
        throw new Error("denied");
      },
      setItem() {
        throw new Error("denied");
      },
    };
    expect(readProjectViewMode(broken)).toBe("card");
    expect(() => saveProjectViewMode("list", broken)).not.toThrow();
  });
});
