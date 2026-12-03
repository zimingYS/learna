<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {
  fetchContents,
  fetchProjectContents,
  type ContentItem,
  type ProjectContentItem,
} from "../../api/contents";
import {describeError} from "../../api/http";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {
  createReviewItem,
  fetchPolicies,
  fetchRescheduleHistory,
  shareReview,
  upsertPolicy,
  type RescheduleHistory,
  type ReviewItem,
  type ReviewPolicy,
  type ReviewPolicyScopeType,
  type ReviewRecord,
  type ReviewType,
} from "../../api/review";
import ModalDialog from "../ui/ModalDialog.vue";

const POLICY_SCOPE_LABELS: Record<ReviewPolicyScopeType, string> = {
  global: "全局",
  project: "项目",
  content: "内容",
};

const props = defineProps<{
  selected: ReviewItem | null;
  records: ReviewRecord[];
  projectId?: string;
}>();

const emit = defineEmits<{refreshed: []}>();

type DialogKind = "create" | "policy" | "share" | "history" | null;

const dialog = ref<DialogKind>(null);
const error = ref("");
const notice = ref("");
const loading = ref(false);

const contents = ref<ContentItem[]>([]);
const projects = ref<ProjectItem[]>([]);
const projectContents = ref<ProjectContentItem[]>([]);
const policies = ref<ReviewPolicy[]>([]);
const history = ref<RescheduleHistory[]>([]);

const createContentId = ref("");
const createProjectContentId = ref("");
const createReviewType = ref<ReviewType>("spaced_repetition");
const scopedProjectContents = ref<ProjectContentItem[]>([]);

const globalEnabled = ref(true);
const globalAlgorithm = ref("sm2-lite-v1");

const shareRecordId = ref("");
const shareTargetId = ref("");
const shareType = ref("evidence_only");

const contentTitles = computed(() => {
  const map = new Map<string, string>();
  contents.value.forEach((item) => map.set(item.id, item.title));
  return map;
});

const projectNames = computed(() => {
  const map = new Map<string, string>();
  projects.value.forEach((item) => map.set(item.id, item.name));
  return map;
});

const shareTargets = computed(() =>
  projectContents.value.map((item) => {
    const title = contentTitles.value.get(item.content_id) ?? item.content_id.slice(0, 8);
    const project = projectNames.value.get(item.project_id) ?? "项目";
    return {id: item.id, label: `${title} · ${project}`};
  }),
);

const projectScoped = computed(() => (props.projectId ?? "") !== "");

const scopedCreateOptions = computed(() =>
  scopedProjectContents.value.map((item) => {
    const title = contentTitles.value.get(item.content_id) ?? item.content_id.slice(0, 8);
    return {id: item.id, title};
  }),
);

function open(kind: DialogKind): void {
  error.value = "";
  notice.value = "";
  dialog.value = kind;
}

function openCreate(): void {
  open("create");
}

defineExpose({openCreate});

watch(dialog, async (kind) => {
  error.value = "";
  notice.value = "";
  if (kind === "create") {
    await Promise.all([loadContents(), loadScopedProjectContents()]);
  } else if (kind === "policy") {
    await loadPolicies();
  } else if (kind === "share") {
    await Promise.all([loadContents(), loadProjects(), loadProjectContents()]);
    shareRecordId.value = props.records[0]?.id ?? "";
    shareTargetId.value = "";
    shareType.value = "evidence_only";
  } else if (kind === "history" && props.selected) {
    await loadHistory(props.selected.id);
  }
});

async function loadContents(): Promise<void> {
  try {
    const data = await fetchContents({page: 1, page_size: 100, status: "active"});
    contents.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function loadProjects(): Promise<void> {
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
    projects.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function loadProjectContents(): Promise<void> {
  try {
    const data = await fetchProjectContents({page: 1, page_size: 100});
    projectContents.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function loadScopedProjectContents(): Promise<void> {
  if (!projectScoped.value) {
    scopedProjectContents.value = [];
    return;
  }
  try {
    const data = await fetchProjectContents({
      page: 1,
      page_size: 100,
      project_id: props.projectId,
    });
    scopedProjectContents.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function loadPolicies(): Promise<void> {
  try {
    policies.value = await fetchPolicies();
    const global = policies.value.find((item) => item.scope_type === "global");
    globalEnabled.value = global?.enabled ?? true;
    globalAlgorithm.value = global?.algorithm_type ?? "sm2-lite-v1";
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function loadHistory(id: string): Promise<void> {
  loading.value = true;
  try {
    history.value = await fetchRescheduleHistory(id);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function submitCreate(): Promise<void> {
  if (projectScoped.value && createProjectContentId.value === "") {
    error.value = "请选择当前项目的学习内容";
    return;
  }
  if (!projectScoped.value && createContentId.value === "") {
    error.value = "请选择学习内容";
    return;
  }

  loading.value = true;
  error.value = "";
  try {
    await createReviewItem(
      projectScoped.value
        ? {project_content_id: createProjectContentId.value, review_type: createReviewType.value}
        : {content_id: createContentId.value, review_type: createReviewType.value},
    );
    notice.value = "复习项已创建";
    emit("refreshed");
    createContentId.value = "";
    createProjectContentId.value = "";
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function savePolicy(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    await upsertPolicy({
      scope_type: "global",
      enabled: globalEnabled.value,
      algorithm_type: globalAlgorithm.value.trim() || "sm2-lite-v1",
    });
    notice.value = "复习策略偏好已保存（当前调度算法固定为 sm2-lite-v1）";
    await loadPolicies();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function submitShare(): Promise<void> {
  if (shareRecordId.value === "" || shareTargetId.value === "") {
    error.value = "请选择复习记录与目标项目内容";
    return;
  }

  loading.value = true;
  error.value = "";
  try {
    await shareReview({
      source_review_record_id: shareRecordId.value,
      target_project_content_id: shareTargetId.value,
      share_type: shareType.value,
    });
    notice.value = "复习结果已共享为参考证据";
    emit("refreshed");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function formatDate(value: string | null): string {
  if (value === null) {
    return "—";
  }
  return new Date(value).toLocaleString("zh-CN", {hour12: false});
}
</script>

<template>
  <div class="review-tools">
    <button class="pf-btn pf-btn--ghost" type="button" @click="open('create')">新建复习项</button>
    <button class="pf-btn pf-btn--ghost" type="button" @click="open('policy')">复习策略</button>
    <button
      class="pf-btn pf-btn--ghost"
      type="button"
      :disabled="selected === null"
      @click="open('history')"
    >
      改期历史
    </button>
    <button
      class="pf-btn pf-btn--ghost"
      type="button"
      :disabled="selected === null || records.length === 0"
      @click="open('share')"
    >
      分享复习
    </button>

    <ModalDialog
      :open="dialog === 'create'"
      title="新建复习项"
      :description="projectScoped ? '在当前项目下创建间隔重复复习项，作用域绑定到该项目的学习内容。' : '把一份学习内容加入间隔重复队列；个人级复习不需要项目上下文。'"
      @close="dialog = null"
    >
      <form class="pf-form" @submit.prevent="submitCreate">
        <label v-if="projectScoped" class="pf-group">
          <span class="pf-label">项目学习内容<span class="pf-required">*</span></span>
          <select v-model="createProjectContentId" class="pf-input">
            <option value="">请选择该项目的内容</option>
            <option v-for="opt in scopedCreateOptions" :key="opt.id" :value="opt.id">
              {{ opt.title }}
            </option>
          </select>
        </label>
        <label v-else class="pf-group">
          <span class="pf-label">学习内容<span class="pf-required">*</span></span>
          <select v-model="createContentId" class="pf-input">
            <option value="">请选择内容</option>
            <option v-for="content in contents" :key="content.id" :value="content.id">
              {{ content.title }}
            </option>
          </select>
        </label>

        <label class="pf-group">
          <span class="pf-label">复习类型</span>
          <select v-model="createReviewType" class="pf-input">
            <option value="spaced_repetition">间隔重复</option>
            <option value="manual">手动复习</option>
          </select>
        </label>

        <p v-if="error" class="pf-error" role="alert">{{ error }}</p>
        <p v-if="notice" class="notice">{{ notice }}</p>

        <div class="pf-actions">
          <button class="pf-btn pf-btn--ghost" type="button" @click="dialog = null">关闭</button>
          <button class="pf-btn pf-btn--primary" type="submit" :disabled="loading">
            {{ loading ? "创建中…" : "创建复习项" }}
          </button>
        </div>
      </form>
    </ModalDialog>

    <ModalDialog
      :open="dialog === 'policy'"
      title="复习策略"
      description="当前调度算法固定为 sm2-lite-v1；此处保存的策略偏好会被记录，但暂不改变自动排期。"
      @close="dialog = null"
    >
      <form class="pf-form" @submit.prevent="savePolicy">
        <label class="inline-option">
          <input v-model="globalEnabled" type="checkbox">
          启用全局自动复习调度
        </label>

        <label class="pf-group">
          <span class="pf-label">调度算法</span>
          <input v-model="globalAlgorithm" class="pf-input" maxlength="60" type="text">
        </label>

        <div v-if="policies.length > 0" class="policy-list">
          <p class="policy-title">已配置策略</p>
          <ul>
            <li v-for="policy in policies" :key="policy.id">
              <span>{{ POLICY_SCOPE_LABELS[policy.scope_type] }}</span>
              <span>{{ policy.enabled ? "已启用" : "已停用" }}</span>
              <span>{{ policy.algorithm_type }}</span>
            </li>
          </ul>
        </div>

        <p v-if="error" class="pf-error" role="alert">{{ error }}</p>
        <p v-if="notice" class="notice">{{ notice }}</p>

        <div class="pf-actions">
          <button class="pf-btn pf-btn--ghost" type="button" @click="dialog = null">关闭</button>
          <button class="pf-btn pf-btn--primary" type="submit" :disabled="loading">
            {{ loading ? "保存中…" : "保存全局策略" }}
          </button>
        </div>
      </form>
    </ModalDialog>

    <ModalDialog
      :open="dialog === 'share'"
      title="分享复习结果"
      description="共享结果默认作为目标项目的参考证据，不会静默覆盖对方复习状态。"
      @close="dialog = null"
    >
      <form class="pf-form" @submit.prevent="submitShare">
        <label class="pf-group">
          <span class="pf-label">来源复习记录</span>
          <select v-model="shareRecordId" class="pf-input">
            <option v-for="record in records" :key="record.id" :value="record.id">
              {{ formatDate(record.reviewed_at) }} · {{ record.performance }}
            </option>
          </select>
        </label>

        <label class="pf-group">
          <span class="pf-label">目标项目内容</span>
          <select v-model="shareTargetId" class="pf-input">
            <option value="">请选择目标项目内容</option>
            <option v-for="target in shareTargets" :key="target.id" :value="target.id">
              {{ target.label }}
            </option>
          </select>
        </label>

        <label class="pf-group">
          <span class="pf-label">共享方式</span>
          <select v-model="shareType" class="pf-input">
            <option value="evidence_only">仅作为参考证据</option>
            <option value="propose_schedule_update">建议更新目标复习计划</option>
          </select>
        </label>

        <p v-if="error" class="pf-error" role="alert">{{ error }}</p>
        <p v-if="notice" class="notice">{{ notice }}</p>

        <div class="pf-actions">
          <button class="pf-btn pf-btn--ghost" type="button" @click="dialog = null">关闭</button>
          <button class="pf-btn pf-btn--primary" type="submit" :disabled="loading">
            {{ loading ? "共享中…" : "共享复习结果" }}
          </button>
        </div>
      </form>
    </ModalDialog>

    <ModalDialog
      :open="dialog === 'history'"
      title="改期历史"
      :description="selected ? `${selected.content_title} 的延期与建议记录` : ''"
      @close="dialog = null"
    >
      <div class="history-body">
        <p v-if="loading" class="history-state">加载中…</p>
        <p v-else-if="history.length === 0" class="history-state">还没有改期记录</p>
        <ol v-else class="history-list">
          <li v-for="item in history" :key="item.id">
            <div class="history-head">
              <span>{{ formatDate(item.created_at) }}</span>
              <span class="history-source">{{ item.operation_source }}</span>
            </div>
            <p>原定 {{ formatDate(item.original_next_review_at) }}</p>
            <p v-if="item.suggested_next_review_at">
              建议 {{ formatDate(item.suggested_next_review_at) }}
            </p>
            <p v-if="item.confirmed_next_review_at">
              确认 {{ formatDate(item.confirmed_next_review_at) }}
            </p>
            <p v-if="item.postpone_reason" class="history-reason">{{ item.postpone_reason }}</p>
          </li>
        </ol>
        <p v-if="error" class="pf-error" role="alert">{{ error }}</p>
      </div>
    </ModalDialog>
  </div>
</template>

<style scoped>
.review-tools {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.inline-option {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  color: var(--ink-2);
  font-size: 13px;
}

.notice {
  margin: 0;
  color: var(--success-ink);
  font-size: 12.5px;
}

.policy-list {
  padding: 12px 14px;
  border-radius: var(--radius-sm);
  background: var(--surface-muted);
}

.policy-title {
  margin: 0 0 8px;
  color: var(--ink-3);
  font-size: 12px;
  font-weight: 600;
}

.policy-list ul {
  display: grid;
  gap: 6px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.policy-list li {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  color: var(--ink-2);
  font-size: 12px;
}

.history-state {
  margin: 0;
  color: var(--ink-3);
  font-size: 13px;
}

.history-list {
  display: grid;
  gap: 10px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.history-list li {
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-sm);
}

.history-head {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  color: var(--ink-3);
  font-size: 11.5px;
}

.history-source {
  color: var(--brand);
}

.history-list p {
  margin: 4px 0 0;
  color: var(--ink-2);
  font-size: 12px;
}

.history-reason {
  color: var(--ink-3) !important;
}
</style>
