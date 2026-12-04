<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRoute, useRouter} from "vue-router";
import {fetchArtifacts, type ArtifactSummary} from "../../api/artifact";
import {fetchProjectContents} from "../../api/contents";
import {fetchQuestions, type QuestionSummary} from "../../api/question";
import {startPractice} from "../../api/practice";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrTabs from "../components/LrTabs.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";

const route = useRoute();
const router = useRouter();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const questions = ref<QuestionSummary[]>([]);
const artifacts = ref<ArtifactSummary[]>([]);
const tab = ref("questions");
const loading = ref(true);
const starting = ref(false);
const error = ref("");
const search = ref("");
const typeFilter = ref("all");
const difficultyFilter = ref("all");

const tabs = [
  {value: "questions", label: "题库"},
  {value: "artifacts", label: "成果档案"},
];

const questionTypeOptions = [
  {value: "all", label: "全部题型"},
  {value: "single_choice", label: "单选题"},
  {value: "multiple_choice", label: "多选题"},
  {value: "true_false", label: "判断题"},
  {value: "fill_blank", label: "填空题"},
  {value: "short_answer", label: "简答题"},
];
const difficultyOptions = [
  {value: "all", label: "全部难度"},
  {value: "1", label: "难度 1"},
  {value: "2", label: "难度 2"},
  {value: "3", label: "难度 3"},
  {value: "4", label: "难度 4"},
  {value: "5", label: "难度 5"},
];
const filteredQuestions = computed(() => {
  const query = search.value.trim().toLowerCase();
  return questions.value.filter((question) => {
    if (typeFilter.value !== "all" && question.question_type !== typeFilter.value) return false;
    if (difficultyFilter.value !== "all" && String(question.difficulty ?? "") !== difficultyFilter.value) return false;
    if (!query) return true;
    return question.stem.toLowerCase().includes(query);
  });
});

async function startSession(question?: QuestionSummary): Promise<void> {
  if (starting.value) return;
  starting.value = true;
  error.value = "";
  try {
    const data = await startPractice(
      question
        ? {mode: "custom", project_id: projectId.value, question_ids: [question.id]}
        : {mode: "random", project_id: projectId.value, question_count: 10},
    );
    await router.push(`/projects/${projectId.value}/practice/${data.session.id}`);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    starting.value = false;
  }
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, contentData, artifactData] = await Promise.all([
      fetchProject(projectId.value),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
      fetchArtifacts({project_id: projectId.value, page: 1, page_size: 100}),
    ]);
    project.value = projectData;
    artifacts.value = artifactData.items;
    const contentIds = contentData.items.map((item) => item.content_id).slice(0, 12);
    const groups = await Promise.all(
      contentIds.map((contentId) =>
        fetchQuestions({content_id: contentId, page: 1, page_size: 50}).catch(() => ({items: [] as QuestionSummary[]})),
      ),
    );
    const unique = new Map<string, QuestionSummary>();
    groups.forEach((group) => group.items.forEach((question) => unique.set(question.id, question)));
    questions.value = [...unique.values()];
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="practice-loading"><LrSkeleton :height="28" width="240px"/><LrSkeleton :height="180" width="100%"/></div>
    <LrErrorState v-else-if="error && !project" :message="error" @retry="load"/>
    <template v-else-if="project">
      <RebuildProjectHeader :project="project" section="练习与成果" description="用练习验证掌握情况，用成果档案沉淀可展示的作品与输出。">
        <template #actions>
          <LrButton variant="primary" :loading="starting" :disabled="questions.length === 0" @click="startSession()">开始练习</LrButton>
        </template>
      </RebuildProjectHeader>
      <LrCard padding="lg">
        <LrTabs :tabs="tabs" :model-value="tab" aria-label="练习与成果分区" @update="tab = $event"/>
      </LrCard>

      <LrCard v-if="tab === 'questions'" padding="lg">
        <div class="section-head"><h2>项目题库</h2><span class="lr-caption">{{ filteredQuestions.length }} / {{ questions.length }} 道</span></div>
        <div v-if="questions.length > 0" class="practice-toolbar">
          <input v-model="search" type="search" placeholder="搜索题干" aria-label="搜索题目">
          <select v-model="typeFilter" aria-label="按题型筛选">
            <option v-for="option in questionTypeOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
          </select>
          <select v-model="difficultyFilter" aria-label="按难度筛选">
            <option v-for="option in difficultyOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
          </select>
        </div>
        <p v-if="error" class="practice-error" role="alert">{{ error }}</p>
        <LrEmptyState v-if="questions.length === 0" title="还没有项目题目" description="题目会按项目学习内容关联；创建题目后在此汇总。" compact/>
        <LrEmptyState v-else-if="filteredQuestions.length === 0" title="没有匹配的题目" description="调整搜索、题型或难度筛选后再试。" compact/>
        <ul v-else class="practice-list">
          <li v-for="question in filteredQuestions" :key="question.id">
            <span class="practice-badge">{{ question.question_type }}</span>
            <strong>{{ question.stem }}</strong>
            <small>难度 {{ question.difficulty ?? "—" }} · 作答 {{ question.attempt_count }} 次 / 正确 {{ question.correct_count }} 次</small>
            <LrButton size="sm" variant="ghost" :loading="starting" @click="startSession(question)">练习此题</LrButton>
          </li>
        </ul>
      </LrCard>

      <LrCard v-else padding="lg">
        <div class="section-head"><h2>成果档案</h2><span class="lr-caption">{{ artifacts.length }} 项</span></div>
        <LrEmptyState v-if="artifacts.length === 0" title="还没有项目成果" description="完成一次实践或输出后，可在此归档链接和附件。" compact/>
        <ul v-else class="practice-list">
          <li v-for="artifact in artifacts" :key="artifact.id">
            <span class="practice-badge">{{ artifact.artifact_type }}</span>
            <strong>{{ artifact.title }}</strong>
            <small>{{ artifact.link_count }} 个链接 · {{ artifact.content_count }} 个内容</small>
          </li>
        </ul>
      </LrCard>
    </template>
  </div>
</template>

<style scoped>
.practice-loading { display: flex; flex-direction: column; gap: 14px; }
.section-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding-bottom: 8px; border-bottom: 1px solid var(--lr-border-soft); }
.section-head h2 { margin: 0; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.practice-toolbar { display: flex; flex-wrap: wrap; gap: 8px; padding: 10px 0; }
.practice-toolbar input,
.practice-toolbar select { min-height: 36px; padding: 0 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-sm); }
.practice-toolbar input { min-width: 220px; flex: 1; }
.practice-error { margin: 0 0 8px; color: var(--lr-danger); font-size: var(--lr-text-sm); }
.practice-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 8px 0 0; list-style: none; }
.practice-list li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; padding: 11px 4px; border-bottom: 1px solid var(--lr-border-soft); }
.practice-list li:last-child { border-bottom: 0; }
.practice-badge { padding: 2px 8px; border-radius: 999px; background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-size: var(--lr-text-xs); font-weight: 700; }
.practice-list strong { flex: 1; color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 700; }
.practice-list small { width: 100%; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
</style>
