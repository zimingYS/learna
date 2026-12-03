<script setup lang="ts">
import {onMounted, ref, watch} from "vue";
import {fetchContents, type ContentItem} from "../../api/contents";
import {describeError} from "../../api/http";
import {
  startPractice,
  type PracticeMode,
  type PracticeStartData,
  type StartPracticeInput,
} from "../../api/practice";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {
  fetchQuestions,
  fetchQuestionSets,
  type QuestionSetSummary,
  type QuestionSummary,
} from "../../api/question";
import {PHASE1_PRACTICE_MODES} from "../../views/practice/practice-rules";

const props = defineProps<{presetProjectId?: string}>();
const emit = defineEmits<{started: [data: PracticeStartData]}>();

const mode = ref<PracticeMode>("random");
const contentId = ref("");
const projectId = ref("");
const questionCount = ref(20);
const customIds = ref<string[]>([]);
const questionSetId = ref("");
const timeLimitSeconds = ref(300);

const contents = ref<ContentItem[]>([]);
const projects = ref<ProjectItem[]>([]);
const questions = ref<QuestionSummary[]>([]);
const questionSets = ref<QuestionSetSummary[]>([]);
const loading = ref(false);
const error = ref("");

onMounted(async () => {
  if (props.presetProjectId !== undefined && props.presetProjectId !== "") {
    projectId.value = props.presetProjectId;
  }
  await Promise.all([loadContents(), loadProjects(), loadQuestions(), loadQuestionSets()]);
});

watch(mode, async (value) => {
  error.value = "";
  if (value === "custom" && questions.value.length === 0) {
    await loadQuestions();
  }
  if (value === "question_set" || value === "timed") {
    if (questionSets.value.length === 0) {
      await loadQuestionSets();
    }
  }
});

async function loadContents(): Promise<void> {
  try {
    const data = await fetchContents({page: 1, page_size: 100, status: "active"});
    contents.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadProjects(): Promise<void> {
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
    projects.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadQuestions(): Promise<void> {
  try {
    const data = await fetchQuestions({page: 1, page_size: 100});
    questions.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function loadQuestionSets(): Promise<void> {
  try {
    const data = await fetchQuestionSets({page: 1, page_size: 100});
    questionSets.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

async function start(): Promise<void> {
  error.value = "";
  const input: StartPracticeInput = {
    mode: mode.value,
    project_id: projectId.value || undefined,
    question_count: questionCount.value,
  };

  if (mode.value === "knowledge_point") {
    if (contentId.value === "") {
      error.value = "知识点专项练习需要先选择知识点";
      return;
    }
    input.content_id = contentId.value;
  }
  if (mode.value === "custom") {
    if (customIds.value.length === 0) {
      error.value = "请至少选择 1 道题";
      return;
    }
    input.question_ids = customIds.value;
    input.question_count = undefined;
  }
  if (mode.value === "question_set" || mode.value === "timed") {
    if (questionSetId.value === "") {
      error.value = "请选择题组";
      return;
    }
    input.question_set_id = questionSetId.value;
    input.question_count = undefined;
  }
  if (mode.value === "timed") {
    if (timeLimitSeconds.value <= 0) {
      error.value = "限时时间必须大于 0";
      return;
    }
    input.time_limit_seconds = timeLimitSeconds.value;
  }

  loading.value = true;
  try {
    const data = await startPractice(input);
    emit("started", data);
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <section class="setup-panel">
    <header class="panel-head">
      <h2>开始练习</h2>
      <p>支持知识点专项、随机、错题重练、自定义练习、题组练习与限时测试；主观题练习后由用户自评。</p>
    </header>

    <p v-if="error" class="pf-error" role="alert">{{ error }}</p>

    <div class="mode-grid">
      <label
        v-for="item in PHASE1_PRACTICE_MODES"
        :key="item.value"
        class="mode-card"
        :class="{'mode-card--active': mode === item.value}"
      >
        <input v-model="mode" type="radio" :value="item.value">
        <span class="mode-label">{{ item.label }}</span>
        <span class="mode-hint">{{ item.hint }}</span>
      </label>
    </div>

    <div class="setup-fields">
      <label v-if="mode === 'knowledge_point'" class="pf-group">
        <span class="pf-label">知识点<span class="pf-required">*</span></span>
        <select v-model="contentId" class="pf-input">
          <option value="">请选择知识点</option>
          <option v-for="content in contents" :key="content.id" :value="content.id">
            {{ content.title }}
          </option>
        </select>
      </label>

      <label class="pf-group">
        <span class="pf-label">关联项目（可选，用于计入掌握度统计）</span>
        <select v-model="projectId" class="pf-input">
          <option value="">不关联项目</option>
          <option v-for="project in projects" :key="project.id" :value="project.id">
            {{ project.name }}
          </option>
        </select>
      </label>

      <label
        v-if="mode === 'question_set' || mode === 'timed'"
        class="pf-group"
      >
        <span class="pf-label">题组<span class="pf-required">*</span></span>
        <select v-model="questionSetId" class="pf-input">
          <option value="">请选择题组</option>
          <option v-for="item in questionSets" :key="item.id" :value="item.id">
            {{ item.title }}（{{ item.item_count }} 题）
          </option>
        </select>
      </label>

      <label v-if="mode === 'timed'" class="pf-group">
        <span class="pf-label">限时（秒）<span class="pf-required">*</span></span>
        <input v-model.number="timeLimitSeconds" class="pf-input" type="number" min="1" max="86400">
      </label>

      <label
        v-if="mode !== 'custom' && mode !== 'question_set' && mode !== 'timed'"
        class="pf-group"
      >
        <span class="pf-label">题目数量</span>
        <input v-model.number="questionCount" class="pf-input" type="number" min="1" max="100">
      </label>
    </div>

    <div v-if="mode === 'custom'" class="custom-picker">
      <h3>选择题库中的题目（允许未审核题作临时练习）</h3>
      <p v-if="questions.length === 0" class="pf-hint">题库为空，请先到「题库」创建题目。</p>
      <label v-for="question in questions" :key="question.id" class="custom-item">
        <input v-model="customIds" type="checkbox" :value="question.id">
        <span class="custom-stem">{{ question.stem }}</span>
      </label>
    </div>

    <div class="setup-actions">
      <button class="pf-btn pf-btn--primary" type="button" :disabled="loading" @click="start">
        {{ loading ? "准备题目中…" : "开始练习" }}
      </button>
    </div>
  </section>
</template>

<style scoped>
.setup-panel {
  padding: 22px;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 17px;
  font-weight: 650;
}

.panel-head p {
  margin: 6px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.6;
}

.mode-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
  margin: 18px 0;
}

.mode-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  cursor: pointer;
  transition: border-color 0.18s var(--ease), background-color 0.18s var(--ease);
}

.mode-card input {
  display: none;
}

.mode-card--active {
  border-color: var(--brand);
  background: var(--brand-soft);
}

.mode-label {
  color: var(--ink-1);
  font-size: 13px;
  font-weight: 650;
}

.mode-hint {
  color: var(--ink-3);
  font-size: 11.5px;
  line-height: 1.5;
}

.setup-fields {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.custom-picker {
  max-height: 220px;
  margin-top: 16px;
  padding: 14px;
  overflow-y: auto;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.custom-picker h3 {
  margin: 0 0 8px;
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 600;
}

.custom-item {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 6px 0;
  color: var(--ink-2);
  font-size: 12.5px;
  cursor: pointer;
}

.custom-item input {
  margin-top: 3px;
}

.custom-stem {
  line-height: 1.55;
}

.setup-actions {
  margin-top: 20px;
}

@media (max-width: 900px) {
  .mode-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .setup-fields {
    grid-template-columns: 1fr;
  }
}
</style>
