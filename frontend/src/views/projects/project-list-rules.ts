import type {ProjectItem, ProjectStatus} from "../../api/projects";

export type ProjectViewMode = "card" | "list";

export const PROJECT_VIEW_STORAGE_KEY = "learna.projects.view";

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

/** 项目列表排序：状态优先（进行中→草稿→暂停→完成→归档），同状态按重要程度/截止/名称。 */
export function sortProjects(items: ProjectItem[]): ProjectItem[] {
  return [...items].sort(
    (left, right) =>
      statusRank(left.status) - statusRank(right.status) ||
      right.importance_level - left.importance_level ||
      deadlineValue(left) - deadlineValue(right) ||
      left.name.localeCompare(right.name, "zh-CN"),
  );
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
