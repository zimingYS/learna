<script setup lang="ts">
import {computed, onMounted} from "vue";
import {RouterLink} from "vue-router";

import AnalysisResultPanel from "../components/ai/AnalysisResultPanel.vue";
import {
  ANALYSIS_TYPE_OPTIONS,
  PERIOD_OPTIONS,
  useAiStore,
} from "../stores/ai";

const store = useAiStore();

const canRun = computed(() => !store.running && store.status?.available === true);
const notConfigured = computed(() => store.status?.reason?.includes("未配置") ?? false);

function refreshStatus(): void {
  void store.loadStatus();
}

onMounted(async () => {
  await Promise.all([store.loadStatus(), store.loadProjects()]);
});
</script>

<template>
  <main class="ai-page">
    <div class="ai-container">
      <header class="page-header">
        <div>
          <h1>AI 助手</h1>
          <p>
            基于你真实的学习活动、学习内容与证据，生成结构化的观察、问题与建议。
            AI 只读不写：它不会修改你的学习记录、内容或掌握度，是否采纳由你决定。
          </p>
        </div>

        <button
          class="ghost-btn"
          :disabled="store.statusLoading"
          type="button"
          @click="refreshStatus"
        >
          {{ store.statusLoading ? "检测中…" : "重新检测" }}
        </button>
      </header>

      <p
        v-if="!store.statusLoading && store.status && !store.status.available"
        class="status-banner"
      >
        <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
             stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
          <path d="M12 9v4M12 17h.01"/>
          <path d="M10.3 3.9 2.6 17a2 2 0 0 0 1.7 3h15.4a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z"/>
        </svg>

        <span>
          <strong>{{ notConfigured ? "AI 服务尚未配置。" : "AI 服务暂不可用。" }}</strong>
          {{ store.status.reason }}
          学习记录、项目、内容等核心功能不受影响。
          <RouterLink class="status-link" to="/settings">前往设置查看</RouterLink>
        </span>
      </p>

      <p v-else-if="store.status?.available" class="status-banner status-banner--ok">
        <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
             stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
          <path d="M20 6 9 17l-5-5"/>
        </svg>

        <span>模型 <strong>{{ store.status.model }}</strong> 已就绪。</span>
      </p>

      <p v-if="store.error" class="error-banner" role="alert">{{ store.error }}</p>

      <div class="ai-body">
        <article class="control-card">
          <h2 class="card-title">分析类型</h2>

          <div class="type-grid">
            <button
              v-for="option in ANALYSIS_TYPE_OPTIONS"
              :key="option.value"
              class="type-btn"
              :class="{ 'type-btn--active': store.analysisType === option.value }"
              type="button"
              @click="store.setType(option.value)"
            >
              <span class="type-label">{{ option.label }}</span>
              <span class="type-hint">{{ option.hint }}</span>
            </button>
          </div>

          <h2 class="card-title card-title--spaced">数据范围</h2>

          <div class="field-row">
            <label class="field">
              <span>时间范围</span>
              <select v-model.number="store.periodDays">
                <option v-for="days in PERIOD_OPTIONS" :key="days" :value="days">
                  最近 {{ days }} 天
                </option>
              </select>
            </label>

            <label class="field">
              <span>限定项目</span>
              <select v-model="store.projectId">
                <option value="">全部项目</option>
                <option v-for="project in store.projects" :key="project.id" :value="project.id">
                  {{ project.name }}
                </option>
              </select>
            </label>
          </div>

          <p class="data-note">
            将读取：所选时间范围内的学习活动记录、学习内容与证据、相关任务；AI 不会写入或修改任何业务数据。
          </p>

          <label class="field">
            <span>额外关注点（可选）</span>
            <input
              v-model="store.focus"
              maxlength="200"
              placeholder="例如：只想看 408 的推进情况"
              type="text"
            />
          </label>

          <button class="run-btn" :disabled="!canRun" type="button" @click="store.run()">
            {{ store.running ? "分析中，请稍候…" : "开始分析" }}
          </button>

          <p class="control-hint">
            分析会把上述范围内的学习数据发送给你配置的模型服务。结果不落库，
            也不覆盖任何业务数据——需要留存请自行记入「学习活动」。
          </p>
        </article>

        <AnalysisResultPanel v-if="store.result" :result="store.result"/>

        <div
          v-else-if="store.status && !store.status.available"
          class="empty-card empty-card--blocked"
        >
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
               stroke-linejoin="round" stroke-width="1.5" viewBox="0 0 24 24">
            <path d="M12 9v4M12 17h.01"/>
            <path d="M10.3 3.9 2.6 17a2 2 0 0 0 1.7 3h15.4a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z"/>
          </svg>

          <p class="empty-title">AI 服务尚未配置</p>
          <p class="empty-desc">
            {{ store.status.reason }}
            AI 不可用不影响学习记录、项目、复习与练习。
          </p>
          <RouterLink class="empty-action" to="/settings">前往设置查看</RouterLink>
        </div>

        <div v-else class="empty-card">
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
               stroke-linejoin="round" stroke-width="1.5" viewBox="0 0 24 24">
            <path d="M12 3v2M12 19v2M5 12H3M21 12h-2"/>
            <circle cx="12" cy="12" r="4"/>
            <path d="m17.7 6.3-1.4 1.4M7.7 16.3l-1.4 1.4M17.7 17.7l-1.4-1.4M7.7 7.7 6.3 6.3"/>
          </svg>

          <p class="empty-title">
            {{ store.running ? "正在生成分析…" : "还没有分析结果" }}
          </p>
          <p class="empty-desc">
            选择左侧的分析类型与时间范围后点击「开始分析」，首次调用通常需要 10~30 秒。
          </p>
        </div>
      </div>
    </div>
  </main>
</template>

<style scoped>
.ai-page {
  min-height: 100%;
  color: var(--ink-1);
}

.ai-container {
  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
}

.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 20px;

  margin-bottom: 18px;
}

.page-header h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: 28px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.page-header p {
  max-width: 76ch;
  margin: 9px 0 0;

  color: var(--ink-3);
  font-size: 14px;
  line-height: 1.6;
}

.ghost-btn {
  flex-shrink: 0;

  height: 34px;
  padding: 0 14px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);

  background: var(--surface);
  color: var(--ink-2);

  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;

  transition: border-color 0.18s var(--ease), color 0.18s var(--ease);
}

.ghost-btn:hover:not(:disabled) {
  border-color: var(--brand);
  color: var(--brand);
}

.ghost-btn:disabled {
  opacity: 0.6;
  cursor: default;
}

.status-banner {
  display: flex;
  align-items: flex-start;
  gap: 10px;

  padding: 12px 15px;
  margin: 0 0 16px;

  border: 1px solid #f3e3c3;
  border-radius: var(--radius-md);

  background: var(--amber-soft);
  color: var(--amber-ink);

  font-size: 12.5px;
  line-height: 1.65;
}

.status-banner svg {
  flex-shrink: 0;

  width: 17px;
  height: 17px;
  margin-top: 1px;
}

.status-banner strong {
  font-weight: 700;
}

.status-link {
  margin-left: 6px;
  color: inherit;
  font-weight: 700;
  text-decoration: underline;
}

.data-note {
  margin: 0 0 12px;
  color: var(--ink-4);
  font-size: 11.5px;
  line-height: 1.7;
}

.status-banner--ok {
  border-color: #cdeed9;
  background: var(--green-soft);
  color: var(--green-ink);
}

.error-banner {
  padding: 11px 14px;
  margin: 0 0 16px;

  border: 1px solid var(--rose-line);
  border-radius: 10px;

  background: var(--rose-soft);
  color: var(--rose-ink);

  font-size: 13px;
  line-height: 1.6;
}

.ai-body {
  display: grid;
  gap: 16px;
  align-items: start;
  grid-template-columns: minmax(0, 380px) minmax(0, 1fr);
}

.control-card {
  padding: 20px 22px;

  border: 1px solid var(--line);
  border-radius: var(--radius-lg);

  background: var(--surface);
}

.card-title {
  margin: 0 0 11px;

  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 700;
  letter-spacing: 0.3px;
}

.card-title--spaced {
  margin-top: 20px;
}

.type-grid {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.type-btn {
  display: flex;
  flex-direction: column;
  gap: 3px;

  padding: 10px 12px;

  border: 1px solid var(--line);
  border-radius: var(--radius-sm);

  background: var(--surface);
  text-align: left;
  cursor: pointer;

  transition: border-color 0.18s var(--ease), background-color 0.18s var(--ease);
}

.type-btn:hover {
  border-color: var(--line-strong);
  background: var(--surface-muted);
}

.type-btn--active {
  border-color: var(--brand);
  background: var(--brand-soft);
  box-shadow: 0 0 0 3px var(--brand-ring);
}

.type-label {
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 650;
}

.type-btn--active .type-label {
  color: var(--brand-strong);
}

.type-hint {
  color: var(--ink-4);
  font-size: 11.5px;
  line-height: 1.5;
}

.field-row {
  display: grid;
  gap: 10px;
  grid-template-columns: 1fr 1fr;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 5px;

  margin-bottom: 10px;
}

.field > span {
  color: var(--ink-3);
  font-size: 11.5px;
  font-weight: 600;
}

.field select,
.field input {
  width: 100%;
  height: 36px;
  padding: 0 10px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-sm);

  background: var(--surface);
  color: var(--ink-1);

  font-family: inherit;
  font-size: 13px;
}

.field select:focus,
.field input:focus {
  border-color: var(--brand);
  box-shadow: 0 0 0 3px var(--brand-ring);
  outline: none;
}

.run-btn {
  width: 100%;
  height: 42px;

  margin-top: 6px;

  border: none;
  border-radius: var(--radius-sm);

  background: var(--brand-grad);
  color: #fff;

  font-family: inherit;
  font-size: 13.5px;
  font-weight: 650;
  cursor: pointer;

  transition: filter 0.18s var(--ease), opacity 0.18s var(--ease);
}

.run-btn:hover:not(:disabled) {
  filter: brightness(1.06);
}

.run-btn:disabled {
  background: var(--line-strong);
  color: var(--ink-4);
  cursor: default;
}

.control-hint {
  margin: 11px 0 0;

  color: var(--ink-4);
  font-size: 11.5px;
  line-height: 1.7;
}

.empty-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;

  min-height: 320px;
  padding: 36px 28px;

  border: 1px dashed var(--line-strong);
  border-radius: var(--radius-lg);

  background: rgb(255 255 255 / 62%);
  text-align: center;
}

.empty-card svg {
  width: 34px;
  height: 34px;

  color: var(--ink-4);
}

.empty-card--blocked {
  border-color: var(--amber-line);
  background: var(--amber-soft);
}

.empty-card--blocked svg {
  color: var(--amber-ink);
}

.empty-card--blocked .empty-title {
  color: var(--amber-ink);
}

.empty-card--blocked .empty-desc {
  color: var(--amber-ink);
}

.empty-action {
  margin-top: 4px;
  padding: 7px 15px;

  border-radius: var(--radius-pill);

  background: var(--surface);
  color: var(--brand-strong);

  font-size: 12.5px;
  font-weight: 650;
  text-decoration: none;
}

.empty-title {
  margin: 0;

  color: var(--ink-2);
  font-size: 14px;
  font-weight: 650;
}

.empty-desc {
  max-width: 46ch;
  margin: 0;

  color: var(--ink-4);
  font-size: 12.5px;
  line-height: 1.7;
}

@media (max-width: 1080px) {
  .ai-body {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 768px) {
  .page-header {
    flex-direction: column;
    gap: 12px;
  }

  .control-card {
    padding: 18px 16px;
  }

  .field-row {
    grid-template-columns: 1fr;
  }
}
</style>
