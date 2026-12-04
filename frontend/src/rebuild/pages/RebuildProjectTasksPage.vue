<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {fetchContents, fetchProjectContents, type ContentItem, type ProjectContentItem} from "../../api/contents";
import {fetchScheduledActivities, type ScheduledActivity} from "../../api/schedule";
import {addTaskContent} from "../../api/taskContents";
import {createTask, deleteTask, fetchRoadmaps, fetchStages, fetchTasks, updateTask, type RoadmapItem, type StageItem, type TaskItem, type TaskStatus} from "../../api/planning";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {businessDateOf, businessToday} from "../../lib/business-date";
import {PRIORITY_LABELS} from "../../views/planning/planning-rules";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import RebuildScheduleDialog from "../components/RebuildScheduleDialog.vue";
import RebuildTaskCard from "../components/RebuildTaskCard.vue";
import {showLrToast} from "../components/lrToast";

type ViewMode = "list" | "kanban";
type TaskFilter = "all" | TaskStatus;

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const tasks = ref<TaskItem[]>([]);
const roadmaps = ref<RoadmapItem[]>([]);
const stages = ref<StageItem[]>([]);
const projectContents = ref<ProjectContentItem[]>([]);
const contents = ref<ContentItem[]>([]);
const todayActivities = ref<ScheduledActivity[]>([]);
const loading = ref(true);
const error = ref("");
const statusFilter = ref<TaskFilter>("all");
const search = ref("");
const viewMode = ref<ViewMode>("list");
const dragTaskId = ref("");
const taskDialogOpen = ref(false);
const editingTask = ref<TaskItem | null>(null);
const deleteTarget = ref<TaskItem | null>(null);
const saving = ref(false);
const advancedOpen = ref(false);
const scheduleOpen = ref(false);
const scheduleTaskId = ref("");
const form = ref({
  title: "",
  description: "",
  stage_id: "",
  priority: "3",
  due_date: "",
  estimated_minutes: "",
  project_content_id: "",
});

const today = businessToday();
const activeRoadmap = computed(() => roadmaps.value.find((item) => item.status === "active") ?? null);
const stageOptions = computed(() => [
  {value: "", label: "不指定阶段"},
  ...stages.value.map((stage) => ({value: stage.id, label: stage.name})),
]);
const priorityOptions = Array.from({length: 5}, (_, index) => ({value: String(index + 1), label: PRIORITY_LABELS[index + 1] ?? `P${index + 1}`}));
const contentTitle = computed(() => new Map(contents.value.map((item) => [item.id, item.title])));
const contentOptions = computed(() => [
  {value: "", label: "暂不关联学习内容"},
  ...projectContents.value.map((item) => ({
    value: item.id,
    label: contentTitle.value.get(item.content_id) ?? "未命名内容",
  })),
]);
const stageName = computed(() => new Map(stages.value.map((stage) => [stage.id, stage.name])));

const activeTasks = computed(() => tasks.value.filter((task) => task.status !== "cancelled"));
const unfinishedCount = computed(() => activeTasks.value.filter((task) => task.status !== "completed").length);
const todayScheduledTasks = computed(() =>
  todayActivities.value.filter((activity) => activity.activity_type === "task" && activity.status !== "cancelled"),
);
const todayTaskIds = computed(() => new Set(todayScheduledTasks.value.map((activity) => activity.task_id).filter((id): id is string => Boolean(id))));
const overdueCount = computed(() => activeTasks.value.filter((task) => task.due_at && businessDateOf(task.due_at) < today && task.status !== "completed").length);
const weekDoneCount = computed(() => {
  const now = new Date(`${today}T00:00:00+08:00`);
  const monday = new Date(now);
  monday.setDate(now.getDate() - ((now.getDay() + 6) % 7));
  return tasks.value.filter((task) => {
    if (task.status !== "completed" || !task.completed_at) return false;
    const completedDate = businessDateOf(task.completed_at);
    return completedDate >= monday.toISOString().slice(0, 10) && completedDate <= today;
  }).length;
});

const filteredTasks = computed(() => {
  const query = search.value.trim().toLowerCase();
  return tasks.value.filter((task) => {
    if (statusFilter.value !== "all" && task.status !== statusFilter.value) return false;
    if (query === "") return true;
    return task.title.toLowerCase().includes(query) || (task.description ?? "").toLowerCase().includes(query);
  });
});
const todayFiltered = computed(() => filteredTasks.value.filter((task) => todayTaskIds.value.has(task.id)));
const otherFiltered = computed(() => filteredTasks.value.filter((task) => !todayTaskIds.value.has(task.id)));

const kanbanColumns = computed(() => [
  {key: "todo", label: "待开始", statuses: ["todo", "blocked"] as TaskStatus[]},
  {key: "in_progress", label: "进行中", statuses: ["in_progress"] as TaskStatus[]},
  {key: "completed", label: "已完成", statuses: ["completed"] as TaskStatus[]},
].map((column) => ({...column, tasks: filteredTasks.value.filter((task) => column.statuses.includes(task.status))})));

const filterTabs: {value: TaskFilter; label: string}[] = [
  {value: "all", label: "全部"},
  {value: "todo", label: "待开始"},
  {value: "in_progress", label: "进行中"},
  {value: "completed", label: "已完成"},
];

function scheduledTextOf(task: TaskItem): string {
  const activity = todayScheduledTasks.value.find((item) => item.task_id === task.id);
  if (!activity) return "";
  const time = activity.starts_at ? activity.starts_at.slice(11, 16) : "未定时间";
  return `今天 ${time} · ${activity.planned_minutes} 分钟`;
}

function openSchedule(task: TaskItem): void {
  scheduleTaskId.value = task.id;
  scheduleOpen.value = true;
}

function openScheduleForToday(): void {
  scheduleTaskId.value = "";
  scheduleOpen.value = true;
}

function openCreate(): void {
  editingTask.value = null;
  advancedOpen.value = false;
  form.value = {title: "", description: "", stage_id: "", priority: "3", due_date: "", estimated_minutes: "", project_content_id: ""};
  taskDialogOpen.value = true;
}

function openEdit(task: TaskItem): void {
  editingTask.value = task;
  advancedOpen.value = true;
  form.value = {
    title: task.title,
    description: task.description ?? "",
    stage_id: task.stage_id ?? "",
    priority: String(task.priority),
    due_date: task.due_at ? businessDateOf(task.due_at) : "",
    estimated_minutes: task.estimated_minutes === null ? "" : String(task.estimated_minutes),
    project_content_id: "",
  };
  taskDialogOpen.value = true;
}

async function saveTask(): Promise<void> {
  if (saving.value) return;
  if (form.value.title.trim() === "") {
    error.value = "请输入任务名称";
    return;
  }
  saving.value = true;
  error.value = "";
  const isCreate = editingTask.value === null;
  try {
    const input = {
      title: form.value.title.trim(),
      description: form.value.description.trim() || undefined,
      stage_id: form.value.stage_id || null,
      priority: Number(form.value.priority),
      due_at: form.value.due_date ? `${form.value.due_date}T23:59:00+08:00` : undefined,
      estimated_minutes: form.value.estimated_minutes ? Number(form.value.estimated_minutes) : undefined,
    };
    const saved = isCreate
      ? await createTask(projectId.value, input)
      : await updateTask(projectId.value, editingTask.value!.id, input);

    taskDialogOpen.value = false;
    await load();

    // 任务已创建但附加步骤失败时，明确告知并保留任务，避免用户重复创建
    if (isCreate && form.value.project_content_id !== "") {
      try {
        await addTaskContent(projectId.value, saved.id, {
          project_content_id: form.value.project_content_id,
          relation_type: "required",
          sequence_no: 1,
        });
        await load();
      } catch {
        showLrToast(`任务「${saved.title}」已创建，但关联学习内容失败，请在任务详情中重试。`);
      }
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

async function toggleTask(task: TaskItem): Promise<void> {
  await changeStatus(task, task.status === "completed" ? "todo" : "completed");
}

async function changeStatus(task: TaskItem, status: TaskStatus): Promise<void> {
  try {
    await updateTask(projectId.value, task.id, {status});
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function dropTask(status: TaskStatus): Promise<void> {
  const task = tasks.value.find((item) => item.id === dragTaskId.value);
  dragTaskId.value = "";
  if (!task) return;
  if (task.status === status) return;
  await changeStatus(task, status);
}

async function confirmDelete(): Promise<void> {
  if (!deleteTarget.value) return;
  try {
    await deleteTask(projectId.value, deleteTarget.value.id);
    deleteTarget.value = null;
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, taskData, roadmapData, contentData, contentList, activityData] = await Promise.all([
      fetchProject(projectId.value),
      fetchTasks(projectId.value, {page: 1, page_size: 200}),
      fetchRoadmaps(projectId.value, 1, 20),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
      fetchContents({page: 1, page_size: 100}),
      fetchScheduledActivities({from: today, to: today, project_id: projectId.value}).catch(() => ({items: []})),
    ]);
    project.value = projectData;
    tasks.value = taskData.items;
    roadmaps.value = roadmapData.items;
    projectContents.value = contentData.items;
    contents.value = contentList.items;
    todayActivities.value = activityData.items;
    if (activeRoadmap.value) {
      stages.value = (await fetchStages(projectId.value, activeRoadmap.value.id)).items;
    } else {
      stages.value = [];
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(async () => {
  await load();
  if (route.query.create === "1") openCreate();
});
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="task-loading">
      <LrSkeleton :height="22" width="180px"/>
      <LrSkeleton :height="100" width="100%"/>
      <LrSkeleton :height="260" width="100%"/>
    </div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="project">
      <RebuildProjectHeader
        :project="project"
        section="规划 · 任务"
        description="任务属于规划体系；这里管理需要完成什么，具体哪天执行由学习执行与今日计划负责。"
        :current-stage="stages.find((stage) => stage.status === 'active')?.name"
      >
        <template #actions>
          <LrButton variant="primary" @click="openCreate">+ 新建任务</LrButton>
        </template>
      </RebuildProjectHeader>

      <div class="task-workspace">
        <LrCard padding="lg" class="task-panel">
        <div class="task-toolbar">
          <div class="filter-tabs" role="tablist" aria-label="任务状态筛选">
            <button
              v-for="tab in filterTabs"
              :key="tab.value"
              :class="['filter-tab', {'filter-tab--active': statusFilter === tab.value}]"
              type="button"
              role="tab"
              :aria-selected="statusFilter === tab.value"
              @click="statusFilter = tab.value"
            >
              {{ tab.label }}
            </button>
          </div>
          <div class="toolbar-right">
            <input v-model="search" class="task-search" type="search" placeholder="搜索任务名称" aria-label="搜索任务名称">
            <div class="view-switch" role="group" aria-label="任务视图">
              <button :class="{'view-switch__active': viewMode === 'list'}" type="button" @click="viewMode = 'list'">列表</button>
              <button :class="{'view-switch__active': viewMode === 'kanban'}" type="button" @click="viewMode = 'kanban'">看板</button>
            </div>
          </div>
        </div>

        <LrEmptyState v-if="tasks.length === 0" title="还没有任务" description="创建任务并安排到阶段后开始学习。" compact>
          <template #actions><LrButton variant="primary" @click="openCreate">新建任务</LrButton></template>
        </LrEmptyState>
        <LrEmptyState v-else-if="filteredTasks.length === 0" title="当前筛选下没有任务" description="换个状态或清除搜索条件。" compact/>

        <div v-else-if="viewMode === 'list'" class="task-list-view">
          <section v-if="todayFiltered.length > 0" class="task-group">
            <div class="task-group-head"><h3>今日任务</h3><span>{{ todayFiltered.length }}</span></div>
            <div class="task-stack">
              <RebuildTaskCard v-for="task in todayFiltered" :key="task.id" :task="task" :stage-name="stageName.get(task.stage_id ?? '') ?? ''" :scheduled-text="scheduledTextOf(task)" @toggle="toggleTask" @edit="openEdit" @change-status="changeStatus" @schedule="openSchedule" @delete="deleteTarget = $event"/>
            </div>
          </section>
          <section v-if="otherFiltered.length > 0" class="task-group">
            <div class="task-group-head"><h3>其他任务</h3><span>{{ otherFiltered.length }}</span></div>
            <div class="task-stack">
              <RebuildTaskCard v-for="task in otherFiltered" :key="task.id" :task="task" :stage-name="stageName.get(task.stage_id ?? '') ?? ''" :scheduled-text="scheduledTextOf(task)" @toggle="toggleTask" @edit="openEdit" @change-status="changeStatus" @schedule="openSchedule" @delete="deleteTarget = $event"/>
            </div>
          </section>
        </div>

        <div v-else class="kanban-view">
          <section
            v-for="column in kanbanColumns"
            :key="column.key"
            class="kanban-column"
            @dragover.prevent
            @drop="dropTask(column.statuses[0])"
          >
            <header><h3>{{ column.label }}</h3><span>{{ column.tasks.length }}</span></header>
            <div class="kanban-stack">
              <RebuildTaskCard
                v-for="task in column.tasks"
                :key="task.id"
                :task="task"
                :stage-name="stageName.get(task.stage_id ?? '') ?? ''"
                variant="kanban"
                @dragstart="dragTaskId = $event"
                @toggle="toggleTask"
                @edit="openEdit"
                @change-status="changeStatus"
                @schedule="openSchedule"
                @delete="deleteTarget = $event"
              />
              <p v-if="column.tasks.length === 0" class="kanban-empty">拖拽任务到这里</p>
            </div>
          </section>
        </div>
        </LrCard>

        <aside class="task-side">
          <LrCard padding="lg" class="focus-card">
            <div class="side-head">
              <div><p class="side-kicker">今天</p><h2>今日聚焦</h2></div>
              <LrButton size="sm" variant="secondary" @click="openScheduleForToday">+ 安排</LrButton>
            </div>
            <ul v-if="todayScheduledTasks.length > 0" class="focus-list">
              <li v-for="activity in todayScheduledTasks" :key="activity.id">
                <span class="focus-dot" aria-hidden="true"/>
                <div>
                  <strong>{{ activity.title || "计划任务" }}</strong>
                  <small>{{ activity.starts_at ? businessDateOf(activity.starts_at) : "未定时间" }} · {{ activity.planned_minutes }} 分钟</small>
                </div>
                <RouterLink class="lr-link" :to="`/projects/${project.id}/execute${activity.task_id ? `?task_id=${activity.task_id}` : ''}`">开始</RouterLink>
              </li>
            </ul>
            <p v-else class="side-empty">今天还没有安排任务。选一项加入今日计划，开始今天的节奏。</p>
          </LrCard>

          <LrCard padding="lg">
            <p class="side-kicker">任务健康度</p>
            <div class="side-metrics">
              <div><strong>{{ unfinishedCount }}</strong><span>未完成</span></div>
              <div><strong>{{ todayScheduledTasks.length }}</strong><span>今日安排</span></div>
              <div><strong :class="{'is-danger': overdueCount > 0}">{{ overdueCount }}</strong><span>已逾期</span></div>
              <div><strong class="is-success">{{ weekDoneCount }}</strong><span>本周完成</span></div>
            </div>
          </LrCard>

          <LrCard padding="lg" class="side-note">
            <strong>快速创建</strong>
            <p>任务只需填写名称即可创建，阶段、截止时间、优先级和关联内容都在「更多设置」里。</p>
          </LrCard>
        </aside>
      </div>
    </template>

    <LrDialog :open="taskDialogOpen" :title="editingTask ? '编辑任务' : '新建任务'" description="只需填写任务名称即可创建，其他属性可在更多设置中补充。" width="640px" confirm-label="保存任务" :prevent-close="saving" @close="taskDialogOpen = false" @confirm="saveTask">
      <div class="task-form">
        <LrInput id="task-name" v-model="form.title" label="任务名称" required placeholder="例如：复习 Rust 所有权"/>
        <label class="lr-field"><span class="lr-field__label">任务描述（可选）</span><textarea v-model="form.description" class="task-textarea" rows="3" placeholder="补充任务内容…"/></label>
        <button type="button" class="advanced-toggle" @click="advancedOpen = !advancedOpen">
          {{ advancedOpen ? "收起更多设置" : "更多设置：阶段、截止时间、优先级、预计耗时、关联学习内容" }}
        </button>
        <div v-if="advancedOpen" class="advanced-fields">
          <div class="form-row">
            <LrSelect id="task-stage" v-model="form.stage_id" label="所属阶段" :options="stageOptions" placeholder="不指定阶段"/>
            <LrSelect id="task-priority" v-model="form.priority" label="优先级" :options="priorityOptions" placeholder="选择优先级"/>
          </div>
          <div class="form-row">
            <LrInput id="task-due" v-model="form.due_date" label="截止日期" type="date"/>
            <LrInput id="task-minutes" v-model="form.estimated_minutes" label="预计耗时（分钟）" type="number"/>
          </div>
          <p class="form-hint">截止日期表示最晚完成时间；具体执行日期请在项目执行页或今日计划中安排。</p>
          <LrSelect v-if="!editingTask" id="task-content" v-model="form.project_content_id" label="关联学习内容" :options="contentOptions" placeholder="暂不关联"/>
        </div>
        <div v-if="editingTask" class="task-edit-footer">
          <LrButton size="sm" variant="danger" @click="deleteTarget = editingTask; taskDialogOpen = false">删除任务</LrButton>
        </div>
      </div>
    </LrDialog>

    <LrDialog :open="deleteTarget !== null" title="确认删除任务" :description="deleteTarget ? `删除「${deleteTarget.title}」后无法恢复。` : ''" confirm-label="删除" danger @close="deleteTarget = null" @confirm="confirmDelete"/>

    <RebuildScheduleDialog
      :open="scheduleOpen"
      :preset-task-id="scheduleTaskId"
      @close="scheduleOpen = false"
      @scheduled="load"
    />
  </div>
</template>

<style scoped>
.task-loading { display: flex; flex-direction: column; gap: 14px; }
.task-stats { display: grid; gap: 12px; grid-template-columns: repeat(4, minmax(0, 1fr)); }
.task-panel { margin-top: 2px; }
.task-toolbar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px; }
.filter-tabs { display: flex; flex-wrap: wrap; gap: 2px; padding: 4px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.filter-tab { min-height: 31px; padding: 0 10px; border: 0; border-radius: 6px; background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); cursor: pointer; }
.filter-tab--active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 500; }
.toolbar-right { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.task-search { width: 210px; min-height: 38px; padding: 0 11px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font-size: var(--lr-text-sm); }
.task-search:focus { border-color: var(--lr-brand); outline: none; box-shadow: 0 0 0 3px var(--lr-focus); }
.view-switch { display: flex; gap: 2px; padding: 3px; border: 1px solid var(--lr-border-soft); border-radius: var(--lr-radius-sm); background: var(--lr-surface); }
.view-switch button { min-height: 29px; padding: 0 10px; border: 0; border-radius: 5px; background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); cursor: pointer; }
.view-switch__active { background: var(--lr-surface-muted); color: var(--lr-ink) !important; font-weight: 500; }
.task-list-view { display: flex; flex-direction: column; gap: 18px; margin-top: 16px; }
.task-group-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding-bottom: 6px; border-bottom: 1px solid var(--lr-border-soft); }
.task-group-head h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.task-group-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.task-stack { display: flex; flex-direction: column; gap: 8px; margin-top: 10px; }
.kanban-view { display: grid; align-items: start; gap: 12px; grid-template-columns: repeat(3, minmax(0, 1fr)); margin-top: 16px; }
.kanban-column { min-height: 180px; padding: 10px; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); }
.kanban-column > header { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; padding: 2px 2px 8px; }
.kanban-column h3 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.kanban-column header span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.kanban-stack { display: flex; flex-direction: column; gap: 8px; }
.kanban-empty { padding: 12px 8px; margin: 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); text-align: center; }
.task-form { display: flex; flex-direction: column; gap: 13px; }
.form-row { display: grid; gap: 12px; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); }
.lr-field { display: flex; flex-direction: column; gap: 5px; }
.lr-field__label { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.task-textarea { width: 100%; padding: 9px 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-base); resize: vertical; }
.task-textarea:focus { border-color: var(--lr-brand); outline: none; box-shadow: 0 0 0 3px var(--lr-focus); }
.task-edit-footer { display: flex; justify-content: flex-start; padding-top: 4px; }
.advanced-toggle { padding: 6px 8px; border: 1px dashed var(--lr-border); border-radius: var(--lr-radius-sm); background: transparent; color: var(--lr-ink-secondary); font-size: var(--lr-text-sm); text-align: left; cursor: pointer; }
.advanced-toggle:hover { border-color: var(--lr-brand); color: var(--lr-brand-strong); }
.advanced-fields { display: flex; flex-direction: column; gap: 13px; }

.task-workspace { display: grid; align-items: start; gap: 16px; grid-template-columns: minmax(0, 1.65fr) minmax(280px, 0.75fr); }
.task-side { display: flex; flex-direction: column; gap: 16px; }
.side-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; }
.side-kicker { margin: 0 0 3px; color: var(--lr-brand-strong); font-size: var(--lr-text-xs); font-weight: 700; letter-spacing: 0.09em; text-transform: uppercase; }
.side-head h2, .task-side h2 { margin: 0; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.focus-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 12px 0 0; list-style: none; }
.focus-list li { display: flex; align-items: flex-start; gap: 9px; padding: 9px 0; border-bottom: 1px solid var(--lr-border-soft); }
.focus-list li:last-child { border-bottom: 0; }
.focus-dot { width: 8px; height: 8px; flex-shrink: 0; margin-top: 5px; border-radius: 50%; background: var(--lr-brand); }
.focus-list li > div { min-width: 0; flex: 1; }
.focus-list strong { display: block; overflow: hidden; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 600; text-overflow: ellipsis; white-space: nowrap; }
.focus-list small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.side-empty { margin: 10px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); line-height: 1.6; }
.side-metrics { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-top: 10px; }
.side-metrics div { padding: 10px; border-radius: 14px; background: var(--lr-surface-muted); }
.side-metrics strong { display: block; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-2xl); font-weight: 800; line-height: 1; }
.side-metrics span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.is-danger { color: var(--lr-danger) !important; }
.is-success { color: var(--lr-brand-strong) !important; }
.side-note strong { color: var(--lr-ink); font-size: var(--lr-text-base); }
.side-note p { margin: 6px 0 0; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); line-height: 1.65; }
@media (max-width: 1000px) { .task-workspace { grid-template-columns: 1fr; } .kanban-view { grid-template-columns: 1fr; } }
@media (max-width: 640px) { .task-toolbar { align-items: stretch; flex-direction: column; } .toolbar-right { align-items: stretch; flex-direction: column; } .task-search { width: 100%; } .form-row { grid-template-columns: 1fr; } }
</style>
