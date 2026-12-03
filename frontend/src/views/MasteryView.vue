<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {useRoute} from "vue-router";

import AssessmentHistory from "../components/mastery/AssessmentHistory.vue";
import LevelBadge from "../components/mastery/LevelBadge.vue";
import ProjectSectionTabs from "../components/projects/ProjectSectionTabs.vue";
import {useMasteryStore} from "../stores/mastery";
import {CONTENT_TYPE_LABELS, PROJECT_STATUS_LABELS} from "./contents/contents-rules";
import {
  formatAssessedAt,
  levelLabel,
  MASTERY_LEVEL_OPTIONS,
  validateSelfAssessment,
} from "./mastery/mastery-rules";

const route = useRoute();
const store = useMasteryStore();
const projectId =
  typeof route.params.projectId === "string" ? route.params.projectId : "";

const sectionTabs = [
  {label: "掌握", to: `/projects/${projectId}/mastery`},
  {label: "复习", to: `/projects/${projectId}/reviews`},
];

const formLevel = ref<number | null>(null);
const formReason = ref("");
const formEvidence = ref<string[]>([]);
const declareAchieved = ref(false);

const formError = ref("");
const message = ref("");

// 系统评价 / AI 建议生成结果的临时消息
const suggestionMessage = ref("");
const suggestionError = ref("");

const targetLevel = computed(() => store.selectedRow?.link.target_mastery_level ?? null);
// 没设目标才允许显式宣告达标；设了目标就由等级自动判定（后端同样会 422）
const canDeclare = computed(() => targetLevel.value === null);

// 薄弱内容：尚无认定，或认定低于目标等级的内容
const weakRows = computed(() =>
  store.rows.filter((row) => {
    const recognized = store.recognizedByLink[row.link.id] ?? null;
    if (recognized === null) return true;
    const target = row.link.target_mastery_level;
    if (target === null) return false;
    return recognized < target;
  }),
);

onMounted(async () => {
  await store.loadProjects();
  if (projectId !== "") {
    await store.selectProject(projectId);
  }
  await store.loadEvidenceOptions();
});

// 换内容时清空草稿，避免把上一条内容的理由与等级带过去
watch(
  () => store.selectedId,
  () => {
    formLevel.value = null;
    formReason.value = "";
    formEvidence.value = [];
    declareAchieved.value = false;
    formError.value = "";
    message.value = "";
    suggestionMessage.value = "";
    suggestionError.value = "";
  },
);

function onProjectChange(event: Event): void {
  void store.selectProject((event.target as HTMLSelectElement).value);
}

function toggleEvidence(id: string): void {
  formEvidence.value = formEvidence.value.includes(id)
    ? formEvidence.value.filter((item) => item !== id)
    : [...formEvidence.value, id];
}

async function submit(): Promise<void> {
  const invalid = validateSelfAssessment(formLevel.value, formReason.value);

  if (invalid !== "") {
    formError.value = invalid;
    return;
  }

  if (formLevel.value === null) {
    return;
  }

  formError.value = "";

  const result = await store.submitSelfAssessment({
    self_level: formLevel.value,
    assessment_reason: formReason.value.trim() === "" ? null : formReason.value.trim(),
    evidence_ids: formEvidence.value,
    declare_achieved: canDeclare.value ? declareAchieved.value : false,
  });

  if (result.ok) {
    message.value = result.message;
    formLevel.value = null;
    formReason.value = "";
    formEvidence.value = [];
    declareAchieved.value = false;
  } else if (result.message !== "") {
    formError.value = result.message;
  }
}

async function generateSystemEvaluation(): Promise<void> {
  suggestionMessage.value = "";
  suggestionError.value = "";

  const result = await store.generateSuggestion("system");

  if (result.ok) {
    suggestionMessage.value = result.message;
  } else if (result.message !== "") {
    // 证据不足也算「正常返回」——原样展示，不伪装成错误
    suggestionMessage.value = result.message;
  }
}

async function generateAiSuggestion(): Promise<void> {
  suggestionMessage.value = "";
  suggestionError.value = "";

  const result = await store.generateSuggestion("ai");

  if (result.ok) {
    suggestionMessage.value = result.message;
  } else if (result.message !== "") {
    suggestionError.value = result.message;
  }
}

async function onConfirm(id: string): Promise<void> {
  suggestionMessage.value = "";
  suggestionError.value = "";

  const result = await store.confirmSuggestion(id);

  if (result.ok) {
    suggestionMessage.value = result.message;
  } else if (result.message !== "") {
    suggestionError.value = result.message;
  }
}

async function onReject(id: string): Promise<void> {
  suggestionMessage.value = "";
  suggestionError.value = "";

  // 简单拒绝：不弹窗要求理由（可选），直接拒绝
  const result = await store.rejectSuggestion(id);

  if (result.ok) {
    suggestionMessage.value = result.message;
  } else if (result.message !== "") {
    suggestionError.value = result.message;
  }
}
</script>

<template>
  <main class="mastery-page">
    <div class="mastery-container">
      <ProjectSectionTabs v-if="projectId" :items="sectionTabs"/>
      <header class="page-header">
        <div>
          <h1 :class="{'page-title--compact': projectId !== ''}">掌握度评价</h1>
          <p>
            对每个项目里的学习内容做 L0–L4 自评。自评等级、系统评价等级与当前认定等级分开保存：
            系统评价暂缺时以自评作为认定，后续系统评价只生成建议，需你确认才改认定。
          </p>
        </div>

        <label v-if="projectId === ''" class="project-field">
          <span>学习项目</span>
          <select :value="store.projectId" @change="onProjectChange">
            <option v-if="store.projects.length === 0" value="">暂无项目</option>
            <option v-for="project in store.projects" :key="project.id" :value="project.id">
              {{ project.name }}
            </option>
          </select>
        </label>
      </header>

      <p v-if="store.error" class="error-banner" role="alert">{{ store.error }}</p>

      <div class="mastery-body">
        <section class="panel list-panel">
          <header class="panel-head">
            <h2>项目内容</h2>
            <p>状态是项目级的：同一份内容在另一个项目里可以是另一个等级。</p>
          </header>

          <p v-if="store.loadingRows" class="panel-state">加载中…</p>
          <p v-else-if="store.rows.length === 0" class="panel-state">
            这个项目还没有关联学习内容。
            <router-link v-if="projectId" class="empty-link" :to="`/projects/${projectId}/contents`">
              去添加学习内容
            </router-link>
            <span v-else>先到「学习内容」页把内容加入项目。</span>
          </p>

          <div v-if="weakRows.length > 0" class="weak-block">
            <span class="weak-title">薄弱内容（{{ weakRows.length }}）</span>
            <ul class="weak-list">
              <li v-for="row in weakRows" :key="row.link.id">
                <button class="weak-chip" type="button" @click="store.selectRow(row.link.id)">
                  {{ row.title }}
                </button>
              </li>
            </ul>
          </div>

          <ul v-else class="row-list">
            <li v-for="row in store.rows" :key="row.link.id">
              <button
                class="row-item"
                :class="{'row-item--active': row.link.id === store.selectedId}"
                type="button"
                @click="store.selectRow(row.link.id)"
              >
                <span class="row-title">{{ row.title }}</span>

                <span class="row-meta">
                  <span v-if="row.contentType" class="row-type">
                    {{ CONTENT_TYPE_LABELS[row.contentType] }}
                  </span>
                  <span class="row-status">{{ PROJECT_STATUS_LABELS[row.link.current_status] }}</span>
                </span>

                <span class="row-levels">
                  <span class="row-target">目标 {{ levelLabel(row.link.target_mastery_level) }}</span>
                  <LevelBadge :level="store.recognizedByLink[row.link.id] ?? null"/>
                </span>
              </button>
            </li>
          </ul>
        </section>

        <section v-if="store.selectedRow" class="panel detail-panel">
          <header class="panel-head">
            <h2>{{ store.selectedRow.title }}</h2>
            <p>
              当前状态 {{ PROJECT_STATUS_LABELS[store.selectedRow.link.current_status] }}
              <template v-if="store.selectedRow.link.achieved_at">
                · 首次达成 {{ formatAssessedAt(store.selectedRow.link.achieved_at) }}
              </template>
            </p>
          </header>

          <div class="level-grid">
            <div class="level-card">
              <span class="level-name">用户自评</span>
              <LevelBadge :level="store.history[0]?.self_level ?? null"/>
              <span class="level-hint">最近一次自评怎么说</span>
            </div>

            <div class="level-card">
              <span class="level-name">系统评价</span>
              <LevelBadge :level="store.history[0]?.system_level ?? null"/>
              <span class="level-hint">规则引擎或 AI 根据证据分析</span>
            </div>

            <div class="level-card level-card--accent">
              <span class="level-name">当前认定</span>
              <LevelBadge :level="store.current?.recognized_level ?? null"/>
              <span class="level-hint">决定是否达标的那一个</span>
            </div>
          </div>

          <p v-if="targetLevel === null" class="target-note">
            该项目未设置目标掌握等级，因此任何自评都不会自动判定为已达成；需要时可在下方显式宣告。
          </p>
          <p v-else class="target-note">
            目标掌握等级 {{ levelLabel(targetLevel) }}：认定达到它时，内容状态会自动置为「已达成」；
            认定回落到目标以下时退回「学习中」。
          </p>

          <!-- 系统评价 / AI 建议生成入口 -->
          <div class="suggest-bar">
            <button
              :disabled="store.submitting"
              class="suggest-btn"
              type="button"
              @click="generateSystemEvaluation"
            >
              {{ store.submitting ? "生成中…" : "生成系统评价" }}
            </button>
            <button
              :disabled="store.submitting"
              class="suggest-btn suggest-btn--ai"
              type="button"
              @click="generateAiSuggestion"
            >
              {{ store.submitting ? "生成中…" : "生成 AI 建议" }}
            </button>
            <span class="suggest-hint">基于已有学习记录与证据自动分析，生成的建议需你确认后才会更新认定等级。</span>
          </div>

          <p v-if="suggestionMessage" class="suggest-message">{{ suggestionMessage }}</p>
          <p v-if="suggestionError" class="suggest-error" role="alert">{{ suggestionError }}</p>

          <form class="assess-form" @submit.prevent="submit">
            <h3>记录一次自评</h3>
            <p class="form-hint">
              自评会立刻成为当前认定等级；也可以先用上方按钮生成系统评价或 AI 建议，作为参考。
            </p>

            <fieldset class="level-picker">
              <legend>这次达到哪一级</legend>

              <label
                v-for="option in MASTERY_LEVEL_OPTIONS"
                :key="option.value"
                class="level-option"
                :class="{'level-option--active': formLevel === option.value}"
              >
                <input v-model="formLevel" :value="option.value" type="radio"/>
                <span>{{ option.label }}</span>
              </label>
            </fieldset>

            <label class="field">
              <span>评价理由（可选）</span>
              <textarea
                v-model="formReason"
                maxlength="2000"
                placeholder="例如：能独立做完常规题，但换元后经常漏项"
                rows="3"
              />
            </label>

            <div v-if="store.evidenceOptions.length > 0" class="evidence-block">
              <span class="evidence-title">相关证据（可选，最多 20 条）</span>

              <ul class="evidence-list">
                <li v-for="evidence in store.evidenceOptions" :key="evidence.id">
                  <label class="evidence-item">
                    <input
                      :checked="formEvidence.includes(evidence.id)"
                      type="checkbox"
                      @change="toggleEvidence(evidence.id)"
                    />
                    <span class="evidence-type">{{ evidence.evidence_type }}</span>
                    <span class="evidence-text">
                      {{ evidence.title ?? evidence.description ?? "（无标题证据）" }}
                    </span>
                  </label>
                </li>
              </ul>
            </div>

            <label v-if="canDeclare" class="declare-field">
              <input v-model="declareAchieved" type="checkbox"/>
              <span>同时宣告该内容已达成（仅在未设目标时可用）</span>
            </label>

            <p v-if="formError" class="form-error" role="alert">{{ formError }}</p>
            <p v-if="message" class="form-ok">{{ message }}</p>

            <button :disabled="store.submitting" class="submit-btn" type="submit">
              {{ store.submitting ? "提交中…" : "保存这次自评" }}
            </button>
          </form>

          <AssessmentHistory
            :items="store.history"
            :loading="store.loadingHistory"
            @confirm="onConfirm"
            @reject="onReject"
          />
        </section>

        <section v-else class="panel detail-panel panel-state">
          左侧选择一条学习内容，查看它的评价历史并记录自评。
        </section>
      </div>
    </div>
  </main>
</template>

<style scoped>
.mastery-page {
  min-height: 100%;
  padding: 26px 30px 48px;

  background: var(--canvas-grad);
}

.mastery-container {
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.page-header {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;

  margin-bottom: 18px;
}

.page-header h1 {
  margin: 0;

  color: var(--ink-1);
  font-size: 22px;
  font-weight: 700;
  letter-spacing: 0.2px;
}

.page-header h1.page-title--compact {
  font-size: 20px;
  letter-spacing: 0;
}

.page-header p {
  max-width: 720px;
  margin: 6px 0 0;

  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.project-field {
  display: grid;
  gap: 5px;
}

.project-field span {
  color: var(--ink-3);
  font-size: 12px;
}

.project-field select {
  min-width: 180px;
  padding: 7px 10px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-sm);

  background: var(--surface);
  color: var(--ink-1);

  font-size: 13px;
}

.error-banner {
  padding: 11px 14px;
  margin: 0 0 16px;

  border: 1px solid var(--rose-line);
  border-radius: var(--radius-sm);

  background: var(--rose-soft);
  color: var(--rose-ink);

  font-size: 13px;
  line-height: 1.6;
}

.mastery-body {
  display: grid;
  align-items: start;
  gap: 16px;
  grid-template-columns: minmax(0, 340px) minmax(0, 1fr);
}

.panel {
  padding: 18px 20px;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.panel-head h2 {
  margin: 0;

  color: var(--ink-1);
  font-size: 15px;
  font-weight: 700;
}

.panel-head p {
  margin: 5px 0 0;

  color: var(--ink-3);
  font-size: 12px;
  line-height: 1.6;
}

.panel-state {
  margin: 16px 0 0;

  color: var(--ink-3);
  font-size: 13px;
  line-height: 1.7;
}

.empty-link {
  margin-left: 4px;
  color: var(--brand-strong);
  font-weight: 600;
  text-decoration: none;
}

.empty-link:hover {
  text-decoration: underline;
}

.weak-block {
  margin: 14px 0 0;
  padding: 10px 12px;

  border: 1px solid var(--line);
  border-radius: var(--radius-sm);

  background: var(--surface-sunken);
}

.weak-title {
  display: block;
  margin-bottom: 8px;

  color: var(--ink-3);
  font-size: 12px;
  font-weight: 600;
}

.weak-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;

  margin: 0;
  padding: 0;
  list-style: none;
}

.weak-chip {
  padding: 3px 9px;

  border: 1px solid var(--amber-line);
  border-radius: var(--radius-pill);

  background: var(--amber-soft);
  color: var(--amber-ink);

  font-size: 11.5px;
  cursor: pointer;
}

.weak-chip:hover {
  border-color: #d9a54a;
}

.row-list {
  display: grid;
  gap: 8px;

  margin: 14px 0 0;
  padding: 0;
  list-style: none;
}

.row-item {
  display: grid;
  gap: 6px;

  width: 100%;
  padding: 11px 12px;

  border: 1px solid var(--line);
  border-radius: var(--radius-sm);

  background: var(--surface-muted);
  color: inherit;
  text-align: left;

  cursor: pointer;
  transition: border-color 0.18s var(--ease), background 0.18s var(--ease);
}

.row-item:hover {
  border-color: var(--line-strong);
  background: var(--surface);
}

.row-item--active {
  border-color: var(--brand);
  background: var(--brand-soft);
}

.row-title {
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 600;
}

.row-meta {
  display: flex;
  gap: 8px;

  color: var(--ink-3);
  font-size: 11.5px;
}

.row-type {
  padding: 1px 7px;

  border-radius: var(--radius-pill);

  background: var(--slate-soft);
}

.row-levels {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;

  color: var(--ink-3);
  font-size: 11.5px;
}

.level-grid {
  display: grid;
  gap: 10px;
  grid-template-columns: repeat(3, minmax(0, 1fr));

  margin: 16px 0 0;
}

.level-card {
  display: grid;
  justify-items: start;
  gap: 6px;

  padding: 12px 14px;

  border: 1px solid var(--line);
  border-radius: var(--radius-md);

  background: var(--surface-muted);
}

.level-card--accent {
  border-color: #d9dcfb;
  background: var(--brand-soft);
}

.level-name {
  color: var(--ink-2);
  font-size: 12px;
  font-weight: 600;
}

.level-hint {
  color: var(--ink-4);
  font-size: 11px;
  line-height: 1.5;
}

.target-note {
  margin: 12px 0 0;
  padding: 10px 13px;

  border: 1px solid var(--line);
  border-radius: var(--radius-sm);

  background: var(--surface-sunken);
  color: var(--ink-2);

  font-size: 12.5px;
  line-height: 1.65;
}

.suggest-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;

  margin: 14px 0 0;
  padding: 12px 14px;

  border: 1px solid var(--line);
  border-radius: var(--radius-md);

  background: var(--surface-muted);
}

.suggest-btn {
  padding: 7px 16px;

  border: 1px solid var(--brand);
  border-radius: var(--radius-pill);

  background: var(--brand);
  color: #fff;

  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.18s var(--ease);
}

.suggest-btn:hover:not(:disabled) {
  background: var(--brand-strong);
}

.suggest-btn:disabled {
  opacity: 0.65;
  cursor: default;
}

.suggest-btn--ai {
  border-color: var(--line-strong);
  background: var(--surface);
  color: var(--ink-2);
}

.suggest-btn--ai:hover:not(:disabled) {
  border-color: var(--brand);
  color: var(--brand-strong);
}

.suggest-hint {
  color: var(--ink-3);
  font-size: 11.5px;
  line-height: 1.5;
}

.suggest-message {
  margin: 10px 0 0;
  padding: 9px 13px;

  border: 1px solid var(--line);
  border-radius: var(--radius-sm);

  background: var(--surface-sunken);
  color: var(--ink-2);

  font-size: 12.5px;
  line-height: 1.6;
}

.suggest-error {
  margin: 10px 0 0;
  padding: 9px 13px;

  border: 1px solid var(--rose-line);
  border-radius: var(--radius-sm);

  background: var(--rose-soft);
  color: var(--rose-ink);

  font-size: 12.5px;
  line-height: 1.6;
}

.assess-form {
  margin: 18px 0 0;
  padding: 16px 18px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-md);

  background: var(--surface);
}

.assess-form h3 {
  margin: 0;

  color: var(--ink-1);
  font-size: 14px;
  font-weight: 700;
}

.form-hint {
  margin: 5px 0 12px;

  color: var(--ink-3);
  font-size: 12px;
  line-height: 1.6;
}

.level-picker {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;

  margin: 0 0 12px;
  padding: 0;
  border: 0;
}

.level-picker legend {
  margin-bottom: 7px;
  padding: 0;

  color: var(--ink-3);
  font-size: 12px;
}

.level-option {
  display: inline-flex;
  align-items: center;
  gap: 6px;

  padding: 6px 11px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);

  background: var(--surface-muted);
  color: var(--ink-2);

  font-size: 12.5px;
  cursor: pointer;
  transition: border-color 0.18s var(--ease), color 0.18s var(--ease);
}

.level-option input {
  display: none;
}

.level-option--active {
  border-color: var(--brand);
  background: var(--brand-soft);
  color: var(--brand-strong);
  font-weight: 600;
}

.field {
  display: grid;
  gap: 5px;
  margin-bottom: 12px;
}

.field span {
  color: var(--ink-3);
  font-size: 12px;
}

.field textarea {
  padding: 9px 11px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-sm);

  background: var(--surface-muted);
  color: var(--ink-1);

  font-family: inherit;
  font-size: 13px;
  line-height: 1.6;
  resize: vertical;
}

.evidence-block {
  margin-bottom: 12px;
}

.evidence-title {
  display: block;
  margin-bottom: 6px;

  color: var(--ink-3);
  font-size: 12px;
}

.evidence-list {
  display: grid;
  gap: 6px;

  max-height: 168px;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}

.evidence-item {
  display: flex;
  align-items: center;
  gap: 7px;

  padding: 5px 8px;

  border: 1px solid var(--line);
  border-radius: var(--radius-sm);

  background: var(--surface-muted);

  font-size: 12.5px;
  cursor: pointer;
}

.evidence-type {
  padding: 1px 6px;

  border-radius: 4px;

  background: var(--slate-soft);
  color: var(--ink-3);
  font-size: 11px;
}

.evidence-text {
  overflow: hidden;

  color: var(--ink-2);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.declare-field {
  display: flex;
  align-items: center;
  gap: 7px;

  margin-bottom: 12px;

  color: var(--ink-2);
  font-size: 12.5px;
}

.form-error {
  margin: 0 0 10px;

  color: var(--rose-ink);
  font-size: 12.5px;
}

.form-ok {
  margin: 0 0 10px;

  color: var(--green-ink);
  font-size: 12.5px;
}

.submit-btn {
  padding: 8px 16px;

  border: 1px solid var(--brand);
  border-radius: var(--radius-pill);

  background: var(--brand);
  color: #fff;

  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.18s var(--ease);
}

.submit-btn:hover:not(:disabled) {
  background: var(--brand-strong);
}

.submit-btn:disabled {
  opacity: 0.65;
  cursor: default;
}

@media (max-width: 960px) {
  .mastery-page {
    padding: 20px 16px 40px;
  }

  .mastery-body {
    grid-template-columns: minmax(0, 1fr);
  }

  .level-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
