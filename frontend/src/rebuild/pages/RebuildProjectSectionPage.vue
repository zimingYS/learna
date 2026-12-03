<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {RouterLink, useRoute} from "vue-router";
import {fetchProjectContents, fetchContents, type ContentItem, type ProjectContentItem} from "../../api/contents";
import {fetchGoals, fetchRoadmaps, fetchStages, fetchTasks, applyStageAction, type GoalItem, type RoadmapItem, type StageItem, type TaskAction, type TaskItem} from "../../api/planning";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {fetchReviewItems, type ReviewItem} from "../../api/review";
import {acceptProposal, fetchProposals, rejectProposal, type ProposalItem} from "../../api/proposals";
import {describeError} from "../../api/http";
import {formatMinutes} from "../../views/schedule/schedule-rules";
import {PROJECT_STATUS_LABELS, PROJECT_TYPE_LABELS} from "../../views/projects/project-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const section = computed(() => {
  const value = String(route.name ?? "").replace(/^rebuild-project-/, "").replace(/^project-/, "");
  return value === "task-detail" ? "tasks" : value;
});
const project = ref<ProjectItem | null>(null);
const goals = ref<GoalItem[]>([]);
const roadmaps = ref<RoadmapItem[]>([]);
const stages = ref<StageItem[]>([]);
const tasks = ref<TaskItem[]>([]);
const projectContents = ref<ProjectContentItem[]>([]);
const contents = ref<ContentItem[]>([]);
const reviews = ref<ReviewItem[]>([]);
const proposals = ref<ProposalItem[]>([]);
const loading = ref(true);
const error = ref("");
const actionId = ref("");

const sectionTitle = computed(() => ({
  goals: "目标与阶段",
  tasks: "任务",
  mastery: "掌握度",
  reviews: "复习",
  "ai-drafts": "AI 建议",
}[section.value] ?? "项目"));

const contentTitle = computed(() => new Map(contents.value.map((item) => [item.id, item.title])));
const activeRoadmap = computed(() => roadmaps.value.find((item) => item.status === "active") ?? null);
const progress = computed(() => {
  const total = tasks.value.length;
  const done = tasks.value.filter((task) => task.status === "completed").length;
  return {total, done};
});

function stageTasks(stageId: string): TaskItem[] {
  return tasks.value.filter((task) => task.stage_id === stageId);
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, goalData, roadmapData, contentData, contentList, taskData, reviewData, proposalData] = await Promise.all([
      fetchProject(projectId.value),
      fetchGoals(projectId.value, 1, 50),
      fetchRoadmaps(projectId.value, 1, 50),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
      fetchContents({page: 1, page_size: 100}),
      fetchTasks(projectId.value, {page: 1, page_size: 100}),
      fetchReviewItems({page: 1, page_size: 100, project_id: projectId.value}),
      fetchProposals({page: 1, page_size: 100, project_id: projectId.value}),
    ]);
    project.value = projectData;
    goals.value = goalData.items;
    roadmaps.value = roadmapData.items;
    projectContents.value = contentData.items;
    contents.value = contentList.items;
    tasks.value = taskData.items;
    reviews.value = reviewData.items;
    proposals.value = proposalData.items;
    if (activeRoadmap.value) stages.value = (await fetchStages(projectId.value, activeRoadmap.value.id)).items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function moveStage(id: string, action: TaskAction): Promise<void> {
  if (actionId.value !== "" || !activeRoadmap.value) return;
  actionId.value = id;
  try {
    await applyStageAction(projectId.value, activeRoadmap.value.id, id, action);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function accept(item: ProposalItem): Promise<void> {
  if (actionId.value !== "") return;
  actionId.value = item.id;
  try {
    await acceptProposal(item.id);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

async function reject(item: ProposalItem): Promise<void> {
  if (actionId.value !== "") return;
  actionId.value = item.id;
  try {
    await rejectProposal(item.id);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    actionId.value = "";
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="section-loading">
      <LrSkeleton :height="22" width="220px"/>
      <LrSkeleton :height="110" width="100%"/>
    </div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="project">
      <LrPageHeader :eyebrow="`${PROJECT_TYPE_LABELS[project.project_type]} · ${PROJECT_STATUS_LABELS[project.status]}`" :title="project.name" :description="sectionTitle">
        <template #actions>
          <RouterLink class="lr-link" :to="`/projects/${project.id}`">← 返回概览</RouterLink>
        </template>
      </LrPageHeader>

      <nav class="section-tabs" aria-label="项目分区">
        <RouterLink :to="`/projects/${project.id}`">概览</RouterLink>
        <RouterLink :to="`/projects/${project.id}/goals`">目标与阶段</RouterLink>
        <RouterLink :to="`/projects/${project.id}/tasks`">任务</RouterLink>
        <RouterLink :to="`/projects/${project.id}/sessions`">学习记录</RouterLink>
        <RouterLink :to="`/projects/${project.id}/mastery`">掌握度</RouterLink>
        <RouterLink :to="`/projects/${project.id}/reviews`">复习</RouterLink>
        <RouterLink :to="`/projects/${project.id}/ai-drafts`">AI 建议</RouterLink>
      </nav>

      <template v-if="section === 'goals'">
        <div class="lr-grid-2">
          <LrCard padding="lg">
            <h2>目标</h2>
            <ul v-if="goals.length" class="simple-list">
              <li v-for="goal in goals" :key="goal.id"><strong>{{ goal.title }}</strong><span>{{ goal.status }}</span></li>
            </ul>
            <p v-else class="lr-caption">还没有目标。</p>
          </LrCard>
          <LrCard padding="lg">
            <h2>当前路线</h2>
            <p class="lr-muted">{{ activeRoadmap ? (activeRoadmap.change_summary || `路线版本 v${activeRoadmap.version}`) : "尚未建立路线版本" }}</p>
            <p class="lr-caption">任务 {{ progress.done }}/{{ progress.total }} 已完成</p>
          </LrCard>
        </div>
        <LrCard padding="lg">
          <h2>阶段</h2>
          <div v-if="stages.length" class="stage-list">
            <article v-for="stage in stages" :key="stage.id" class="stage-row">
              <div>
                <strong>{{ stage.name }}</strong>
                <p>{{ stage.description || "暂无阶段说明" }} · 任务 {{ stageTasks(stage.id).length }}</p>
              </div>
              <div class="stage-actions">
                <LrBadge :tone="stage.status === 'completed' ? 'success' : stage.status === 'active' ? 'info' : 'neutral'">{{ stage.status }}</LrBadge>
                <LrButton v-if="activeRoadmap && stage.status === 'pending'" size="sm" variant="secondary" @click="moveStage(stage.id, 'start')">开始</LrButton>
                <LrButton v-if="stage.status === 'active'" size="sm" variant="secondary" @click="moveStage(stage.id, 'complete')">完成</LrButton>
              </div>
            </article>
          </div>
          <p v-else class="lr-caption">当前路线还没有阶段。</p>
        </LrCard>
      </template>

      <LrCard v-else-if="section === 'tasks'" padding="lg">
        <div class="section-head"><h2>任务</h2><span class="lr-caption">{{ tasks.length }} 个任务</span></div>
        <ul v-if="tasks.length" class="task-list">
          <li v-for="task in tasks" :key="task.id">
            <div><strong>{{ task.title }}</strong><p>{{ task.status }} · P{{ task.priority }} · {{ task.estimated_minutes ? formatMinutes(task.estimated_minutes) : "未估时" }}</p></div>
            <RouterLink class="lr-link" :to="`/projects/${project.id}/execute?task_id=${task.id}`">去学习 →</RouterLink>
          </li>
        </ul>
        <LrEmptyState v-else title="还没有任务" description="先在目标与阶段中建立阶段，再添加执行任务。" compact/>
      </LrCard>

      <LrCard v-else-if="section === 'mastery'" padding="lg">
        <div class="section-head"><h2>项目学习项</h2><span class="lr-caption">{{ projectContents.length }} 项内容</span></div>
        <ul v-if="projectContents.length" class="content-list">
          <li v-for="item in projectContents" :key="item.id">
            <div>
              <strong>{{ contentTitle.get(item.content_id) ?? "内容" }}</strong>
              <p>{{ item.current_status }} · 目标 L{{ item.target_mastery_level ?? "—" }} · 优先级 P{{ item.priority }}</p>
            </div>
            <RouterLink class="lr-link" :to="`/projects/${project.id}/mastery/${item.id}`">查看掌握度 →</RouterLink>
          </li>
        </ul>
        <LrEmptyState v-else title="还没有学习内容" description="把内容加入项目后，才能记录自评与掌握度。" compact/>
      </LrCard>

      <LrCard v-else-if="section === 'reviews'" padding="lg">
        <div class="section-head"><h2>本项目复习</h2><span class="lr-caption">{{ reviews.length }} 项</span></div>
        <ul v-if="reviews.length" class="content-list">
          <li v-for="item in reviews" :key="item.id">
            <div><strong>{{ item.content_title }}</strong><p>{{ item.status }} · {{ item.next_review_at ? `下次 ${item.next_review_at.slice(0, 10)}` : "未排期" }}</p></div>
            <LrBadge :tone="item.status === 'active' ? 'info' : 'neutral'">{{ item.record_count }} 次复习</LrBadge>
          </li>
        </ul>
        <LrEmptyState v-else title="本项目暂无复习项" description="学习后可将项目内容加入复习队列。" compact/>
      </LrCard>

      <LrCard v-else-if="section === 'ai-drafts'" padding="lg">
        <div class="section-head"><h2>项目 AI 建议</h2><span class="lr-caption">{{ proposals.length }} 份草案</span></div>
        <div v-if="proposals.length" class="proposal-list">
          <article v-for="item in proposals" :key="item.id" class="proposal-row">
            <div><strong>{{ item.proposal_type }}</strong><p>{{ item.reason }}</p><small>{{ item.status }}</small></div>
            <div v-if="item.status === 'pending'" class="proposal-actions">
              <LrButton size="sm" variant="primary" :disabled="actionId === item.id" @click="accept(item)">确认写入</LrButton>
              <LrButton size="sm" variant="ghost" :disabled="actionId === item.id" @click="reject(item)">拒绝</LrButton>
            </div>
          </article>
        </div>
        <LrEmptyState v-else title="暂无 AI 草案" description="AI 只生成草案，确认后才写入业务事实。" compact/>
      </LrCard>
    </template>
  </div>
</template>

<style scoped>
.section-loading { display: flex; flex-direction: column; gap: 12px; }
.section-tabs { display: flex; flex-wrap: wrap; gap: 2px; padding: 4px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.section-tabs a { padding: 7px 11px; border-radius: 6px; color: var(--lr-ink-secondary); font-size: 12.5px; text-decoration: none; }
.section-tabs a:hover { background: var(--lr-surface-muted); }
.section-tabs a.router-link-active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 500; }
.lr-card h2, .section-head h2 { margin: 0 0 12px; color: var(--lr-ink); font-size: 15px; font-weight: 500; }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.simple-list, .task-list, .content-list, .proposal-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 0; list-style: none; }
.simple-list li, .task-list li, .content-list li, .proposal-row { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; padding: 10px 0; border-bottom: 1px solid var(--lr-border-soft); }
.simple-list li:last-child, .task-list li:last-child, .content-list li:last-child, .proposal-row:last-child { border-bottom: 0; }
.simple-list strong, .task-list strong, .content-list strong, .proposal-row strong { display: block; color: var(--lr-ink); font-size: 12.5px; font-weight: 500; }
.simple-list span, .task-list p, .content-list p, .proposal-row p, .proposal-row small { margin: 2px 0 0; color: var(--lr-ink-tertiary); font-size: 11px; line-height: 1.55; }
.stage-list { display: flex; flex-direction: column; gap: 8px; }
.stage-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 11px 12px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.stage-row strong { color: var(--lr-ink); font-size: 13px; font-weight: 500; }
.stage-row p { margin: 3px 0 0; color: var(--lr-ink-tertiary); font-size: 11px; }
.stage-actions, .proposal-actions { display: flex; flex-shrink: 0; align-items: center; gap: 6px; }
@media (max-width: 700px) { .stage-row, .task-list li, .content-list li, .proposal-row { flex-direction: column; } }
</style>
