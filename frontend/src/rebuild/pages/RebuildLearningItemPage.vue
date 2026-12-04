<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {fetchContent, fetchProjectContents, type ContentDetailItem, type ProjectContentItem} from "../../api/contents";
import {createAssessment, fetchAssessments, type MasteryAssessmentItem} from "../../api/mastery";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {formatDateTime} from "../../lib/datetime";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import {showLrToast} from "../components/lrToast";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const projectContentId = computed(() => String(route.params.projectContentId ?? ""));
const project = ref<ProjectItem | null>(null);
const link = ref<ProjectContentItem | null>(null);
const content = ref<ContentDetailItem | null>(null);
const assessments = ref<MasteryAssessmentItem[]>([]);
const loading = ref(true);
const error = ref("");
const dialogOpen = ref(false);
const saving = ref(false);
const level = ref("2");
const reason = ref("");

const selfAssessment = computed(() => assessments.value.find((item) => item.self_level !== null) ?? null);
const systemAssessment = computed(() => assessments.value.find((item) => item.system_level !== null) ?? null);
const currentLevel = computed(() => {
  const confirmed = assessments.value.find((item) => item.confirmed_at !== null && item.recognized_level !== null);
  return confirmed?.recognized_level ?? null;
});

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, linksData, assessmentsData] = await Promise.all([
      fetchProject(projectId.value),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
      fetchAssessments({project_content_id: projectContentId.value, page: 1, page_size: 100}),
    ]);
    project.value = projectData;
    link.value = linksData.items.find((item) => item.id === projectContentId.value) ?? null;
    assessments.value = assessmentsData.items;
    if (link.value) content.value = await fetchContent(link.value.content_id);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function submitAssessment(): Promise<void> {
  if (saving.value) return;
  saving.value = true;
  try {
    await createAssessment({
      project_content_id: projectContentId.value,
      self_level: Number(level.value),
      assessment_reason: reason.value.trim() || null,
    });
    dialogOpen.value = false;
    reason.value = "";
    showLrToast("自评已记录；当前认定不会被自动覆盖");
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    saving.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="item-loading">
      <LrSkeleton :height="22" width="260px"/>
      <LrSkeleton :height="150" width="100%"/>
    </div>
    <LrErrorState v-else-if="error" :message="error" @retry="load"/>
    <template v-else-if="project && link">
      <LrPageHeader
        :eyebrow="`${project.name} · 学习项`"
        :title="content?.title ?? '学习项详情'"
        :description="content?.description ?? '暂无内容说明。'"
      >
        <template #actions>
          <LrButton variant="primary" @click="dialogOpen = true">新增自评</LrButton>
        </template>
      </LrPageHeader>

      <div class="level-grid">
        <LrCard padding="lg">
          <span class="lr-caption">我的自评</span>
          <strong class="level-value">{{ selfAssessment?.self_level !== null && selfAssessment?.self_level !== undefined ? `L${selfAssessment.self_level}` : "—" }}</strong>
          <p class="lr-caption">{{ selfAssessment ? formatDateTime(selfAssessment.assessed_at) : "还没有自评" }}</p>
        </LrCard>
        <LrCard padding="lg">
          <span class="lr-caption">系统评价</span>
          <strong class="level-value">{{ systemAssessment?.system_level !== null && systemAssessment?.system_level !== undefined ? `L${systemAssessment.system_level}` : "—" }}</strong>
          <p class="lr-caption">{{ systemAssessment ? formatDateTime(systemAssessment.assessed_at) : "暂无系统评价" }}</p>
        </LrCard>
        <LrCard padding="lg">
          <span class="lr-caption">当前认定</span>
          <strong class="level-value">{{ currentLevel !== null ? `L${currentLevel}` : "未认定" }}</strong>
          <p class="lr-caption">{{ currentLevel !== null ? "由有效认定事件产生" : "需要用户确认后才产生" }}</p>
        </LrCard>
      </div>

      <LrCard padding="lg">
        <div class="history-head"><h2>评价历史</h2><span class="lr-caption">只读 · 只追加不覆盖</span></div>
        <LrEmptyState v-if="assessments.length === 0" title="还没有评价记录" description="先记录一次自评，系统评价不会自动改变当前认定。" compact/>
        <ol v-else class="history-list">
          <li v-for="item in assessments" :key="item.id">
            <span class="history-dot" aria-hidden="true"/>
            <div>
              <strong>{{ item.assessment_method }} · 自评 {{ item.self_level ?? "—" }} / 系统 {{ item.system_level ?? "—" }} / 认定 {{ item.recognized_level ?? "—" }}</strong>
              <p>{{ formatDateTime(item.assessed_at) }}{{ item.assessment_reason ? ` · ${item.assessment_reason}` : "" }}</p>
            </div>
            <LrBadge :tone="item.confirmed_at ? 'success' : item.rejected_at ? 'danger' : 'warning'">
              {{ item.confirmed_at ? "已确认" : item.rejected_at ? "已拒绝" : "待确认" }}
            </LrBadge>
          </li>
        </ol>
      </LrCard>

      <LrCard padding="lg">
        <h2>学习内容预览</h2>
        <pre class="content-preview">{{ content?.body || "暂无正文。" }}</pre>
      </LrCard>
    </template>

    <LrDialog :open="dialogOpen" title="新增自评" description="自评只追加评价事件，不直接改变当前认定。" confirm-label="记录自评" :prevent-close="saving" @close="dialogOpen = false" @confirm="submitAssessment">
      <div class="assessment-form">
        <label class="lr-field"><span class="lr-field__label">自评等级</span><select v-model="level" class="lr-select"><option v-for="value in 5" :key="value" :value="String(value - 1)">L{{ value - 1 }}</option></select></label>
        <label class="lr-field"><span class="lr-field__label">理由</span><textarea v-model="reason" class="lr-textarea" rows="3" placeholder="为什么给自己这个等级？"/></label>
      </div>
    </LrDialog>
  </div>
</template>

<style scoped>
.item-loading { display: flex; flex-direction: column; gap: 14px; }
.level-grid { display: grid; gap: 16px; grid-template-columns: repeat(3, minmax(0, 1fr)); }
.level-value { display: block; margin: 8px 0 3px; color: var(--lr-ink); font-size: var(--lr-text-3xl); font-weight: 500; line-height: 1; }
.history-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; }
.history-head h2, .lr-card h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-md); font-weight: 700; }
.history-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 12px 0 0; list-style: none; }
.history-list li { display: flex; align-items: flex-start; gap: 9px; padding: 10px 0; border-bottom: 1px solid var(--lr-border-soft); }
.history-list li:last-child { border-bottom: 0; }
.history-dot { width: 7px; height: 7px; flex-shrink: 0; margin-top: 6px; border-radius: 50%; background: var(--lr-brand); }
.history-list li > div { min-width: 0; flex: 1; }
.history-list strong { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.history-list p { margin: 2px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.content-preview { max-height: 240px; overflow: auto; padding: 12px; margin: 12px 0 0; border-radius: var(--lr-radius-sm); background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font: inherit; font-size: var(--lr-text-sm); line-height: 1.7; white-space: pre-wrap; }
.assessment-form { display: flex; flex-direction: column; gap: 12px; }
.lr-field { display: flex; flex-direction: column; gap: 5px; }
.lr-field__label { color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
.lr-select, .lr-textarea { width: 100%; min-height: 40px; padding: 0 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-base); }
.lr-textarea { padding: 9px 10px; }
@media (max-width: 700px) { .level-grid { grid-template-columns: 1fr; } }
</style>
