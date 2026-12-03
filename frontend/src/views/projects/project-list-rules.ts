import type {ProjectItem, ProjectStatus} from "../../api/projects";

export type ProjectViewMode = "card" | "list";
export type ProjectSortMode = "importance" | "recent" | "deadline";

export const PROJECT_VIEW_STORAGE_KEY = "learna.projects.view";
export const PROJECT_SORT_STORAGE_KEY = "learna.projects.sort";

export const PROJECT_SORT_OPTIONS: {value: ProjectSortMode; label: string}[] = [
  {value: "importance", label: "重要程度"},
  {value: "recent", label: "最近活跃"},
  {value: "deadline", label: "截止日期"},
];

export const PROJECT_STATUS_ORDER: ProjectStatus[] = [
  "active",
  "draft",
  "paused",
  "completed",
  "archived",
];

function statusRank(status: ProjectStatus): number {
  const index = PROJECT_STATUS_ORDER.indexOf(status);
  return index === -1 ? PROJECT_STATUS_ORDER.length : index;
}

function deadlineValue(project: ProjectItem): number {
  if (project.deadline_at === null) {
    return Number.POSITIVE_INFINITY;
  }
  const time = new Date(project.deadline_at).getTime();
  return Number.isNaN(time) ? Number.POSITIVE_INFINITY : time;
}

/** 项目列表排序：状态优先（进行中→草稿→暂停→完成→归档），同状态按所选排序方式。 */
export function sortProjects(items: ProjectItem[], mode: ProjectSortMode = "importance"): ProjectItem[] {
  return [...items].sort((left, right) => {
    const statusDiff = statusRank(left.status) - statusRank(right.status);
    if (statusDiff !== 0) return statusDiff;

    if (mode === "recent") {
      return (
        right.updated_at.localeCompare(left.updated_at) ||
        right.importance_level - left.importance_level ||
        left.name.localeCompare(right.name, "zh-CN")
      );
    }

    if (mode === "deadline") {
      return (
        deadlineValue(left) - deadlineValue(right) ||
        right.importance_level - left.importance_level ||
        left.name.localeCompare(right.name, "zh-CN")
      );
    }

    return (
      right.importance_level - left.importance_level ||
      deadlineValue(left) - deadlineValue(right) ||
      left.name.localeCompare(right.name, "zh-CN")
    );
  });
}

export function groupProjects(
  items: ProjectItem[],
): {status: ProjectStatus; items: ProjectItem[]}[] {
  const groups: {status: ProjectStatus; items: ProjectItem[]}[] = [];

  for (const status of PROJECT_STATUS_ORDER) {
    const groupItems = items.filter((item) => item.status === status);
    if (groupItems.length > 0) {
      groups.push({status, items: groupItems});
    }
  }

  return groups;
}

export function readProjectViewMode(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage === "undefined"
    ? null
    : localStorage,
): ProjectViewMode {
  try {
    return storage?.getItem(PROJECT_VIEW_STORAGE_KEY) === "list" ? "list" : "card";
  } catch {
    return "card";
  }
}

export function saveProjectViewMode(
  mode: ProjectViewMode,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage === "undefined"
    ? null
    : localStorage,
): void {
  try {
    storage?.setItem(PROJECT_VIEW_STORAGE_KEY, mode);
  } catch {
    // 隐私模式/存储禁用时保持默认卡片视图，不影响列表使用
  }
}
export function readProjectSortMode(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage === "undefined"
    ? null
    : localStorage,
): ProjectSortMode {
  try {
    const value = storage?.getItem(PROJECT_SORT_STORAGE_KEY);
    return value === "recent" || value === "deadline" ? value : "importance";
  } catch {
    return "importance";
  }
}

export function saveProjectSortMode(
  mode: ProjectSortMode,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage === "undefined"
    ? null
    : localStorage,
): void {
  try {
    storage?.setItem(PROJECT_SORT_STORAGE_KEY, mode);
  } catch {
    // 排序偏好保存失败不阻断浏览
  }
}
