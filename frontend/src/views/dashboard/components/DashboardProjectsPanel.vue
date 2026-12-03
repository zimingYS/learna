<script setup lang="ts">
import {computed} from "vue";
import {RouterLink} from "vue-router";
import type {ProjectItem, ProjectType} from "../../../api/projects";
import type {SessionItem} from "../../../api/sessions";
import {daysUntil, PROJECT_STATUS_LABELS, PROJECT_TYPE_LABELS} from "../../projects/project-rules";

const props = defineProps<{
  projects: ProjectItem[];
  sessions: SessionItem[];
  loading: boolean;
}>();

const PROJECT_ICON_PATHS: Record<ProjectType, string[]> = {
  study: [
    "M4 19.5A2.5 2.5 0 0 1 6.5 17H20",
    "M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2Z",
  ],
  skill_development: ["m9 8-4 4 4 4", "m15 8 4 4-4 4"],
  challenge: ["M4 21V4", "M4 4h11l-1.5 4L15 12H4"],
  deliverable: ["M21 8 12 3 3 8l9 5 9-5Z", "M3 8v8l9 5 9-5V8", "M12 13v8"],
};

const liveProjects = computed(() => props.projects.filter((item) => item.status !== "archived"));
const featuredProjects = computed(() => liveProjects.value.slice(0, 4));

const projectMinutes = computed(() => {
  const map = new Map<string, number>();
  for (const session of props.sessions) {
    if (session.primary_project_id === null) continue;
    map.set(
      session.primary_project_id,
      (map.get(session.primary_project_id) ?? 0) + session.duration_minutes,
    );
  }
  return map;
});
const projectMaxMinutes = computed(() =>
  Math.max(...featuredProjects.value.map((project) => projectMinutes.value.get(project.id) ?? 0), 1),
);

function projectRatio(project: ProjectItem): number {
  return Math.round(((projectMinutes.value.get(project.id) ?? 0) / projectMaxMinutes.value) * 100);
}

function projectDeadline(project: ProjectItem): string {
  const days = daysUntil(project.deadline_at);
  if (days === null) return "无截止日期";
  if (days < 0) return `已逾期 ${Math.abs(days)} 天`;
  return days === 0 ? "今天截止" : `距截止 ${days} 天`;
}
</script>

<template>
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
</template>

<style scoped>
.panel {
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.panel-head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
}

.panel-title {
  display: flex;
  align-items: center;
  gap: 9px;
}

.panel-title h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 680;
}

.panel-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: 9px;
}

.panel-icon svg {
  width: 17px;
  height: 17px;
}

.panel-icon--green {
  background: var(--green-soft);
  color: var(--green-ink);
}

.panel-link {
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
  text-decoration: none;
}

.skeleton-list {
  display: grid;
  gap: 8px;
  margin-top: 12px;
}

.skeleton-row {
  height: 34px;
  border-radius: var(--radius-control);
  background: var(--surface-muted);
}

.project-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 10px 0 0;
  list-style: none;
}

.project-row {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 9px 8px;
  border-radius: var(--radius-control);
  color: inherit;
  text-decoration: none;
  transition: background-color 0.18s var(--ease);
}

.project-row:hover {
  background: var(--surface-muted);
}

.project-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border-radius: 9px;
}

.project-icon svg {
  width: 17px;
  height: 17px;
}

.project-icon--study {
  background: var(--brand-soft);
  color: var(--brand);
}

.project-icon--skill_development {
  background: var(--violet-soft);
  color: var(--violet-ink);
}

.project-icon--challenge {
  background: var(--amber-soft);
  color: var(--amber-ink);
}

.project-icon--deliverable {
  background: var(--green-soft);
  color: var(--green-ink);
}

.project-body {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 3px;
}

.project-name {
  overflow: hidden;
  color: var(--ink-1);
  font-size: 12.5px;
  font-weight: 650;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.project-meta {
  color: var(--ink-4);
  font-size: 10.5px;
}

.project-bar {
  display: block;
  overflow: hidden;
  height: 4px;
  margin-top: 2px;
  border-radius: var(--radius-pill);
  background: var(--surface-sunken);
}

.project-bar span {
  display: block;
  height: 100%;
  border-radius: inherit;
}

.project-bar--study span {
  background: var(--brand);
}

.project-bar--skill_development span {
  background: var(--violet);
}

.project-bar--challenge span {
  background: var(--amber);
}

.project-bar--deliverable span {
  background: var(--green);
}

.project-caption {
  color: var(--ink-4);
  font-size: 10.5px;
}

.project-rate {
  flex-shrink: 0;
  color: var(--ink-3);
  font-size: 10.5px;
  font-variant-numeric: tabular-nums;
}

.panel-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 20px 10px 8px;
  color: var(--ink-3);
  font-size: 12px;
  text-align: center;
}

.empty-btn {
  padding: 6px 13px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 600;
  text-decoration: none;
}
</style>
