<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {fetchArtifacts, type ArtifactSummary} from "../../api/artifact";
import {fetchContents, type ContentItem} from "../../api/contents";
import {fetchQuestions, type QuestionSummary} from "../../api/question";
import {describeError} from "../../api/http";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSearchField from "../components/LrSearchField.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrTabs from "../components/LrTabs.vue";

const tab = ref("contents");
const keyword = ref("");
const contents = ref<ContentItem[]>([]);
const questions = ref<QuestionSummary[]>([]);
const artifacts = ref<ArtifactSummary[]>([]);
const loading = ref(true);
const error = ref("");

const tabs = [
  {value: "contents", label: "知识库"},
  {value: "questions", label: "题库"},
  {value: "artifacts", label: "成果档案"},
];

const filteredContents = computed(() => {
  const query = keyword.value.trim().toLowerCase();
  if (!query) return contents.value;
  return contents.value.filter(
    (item) =>
      item.title.toLowerCase().includes(query) ||
      (item.description ?? "").toLowerCase().includes(query),
  );
});
const filteredQuestions = computed(() => {
  const query = keyword.value.trim().toLowerCase();
  if (!query) return questions.value;
  return questions.value.filter((item) => item.stem.toLowerCase().includes(query));
});
const filteredArtifacts = computed(() => {
  const query = keyword.value.trim().toLowerCase();
  if (!query) return artifacts.value;
  return artifacts.value.filter((item) => item.title.toLowerCase().includes(query));
});

const contentTypes: Record<string, string> = {
  concept: "概念",
  skill: "技能",
  fact: "事实",
  procedure: "流程",
  principle: "原理",
  other: "其他",
};
const artifactTypes: Record<string, string> = {
  project: "项目成果",
  practice: "练习成果",
  note: "笔记成果",
  other: "其他",
};

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [contentData, questionData, artifactData] = await Promise.all([
      fetchContents({page: 1, page_size: 100}),
      fetchQuestions({page: 1, page_size: 100}),
      fetchArtifacts({page: 1, page_size: 100}),
    ]);
    contents.value = contentData.items;
    questions.value = questionData.items;
    artifacts.value = artifactData.items;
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
    <LrPageHeader eyebrow="学习资产" title="学习资产" description="集中查看知识库、题库与成果档案。"/>
    <LrErrorState v-if="error" :message="error" @retry="load"/>
    <template v-else>
      <LrCard padding="lg">
        <div class="assets-toolbar">
          <LrTabs :tabs="tabs" :model-value="tab" aria-label="学习资产分区" @update="tab = $event"/>
          <LrSearchField :model-value="keyword" placeholder="在当前分类中搜索" @update="keyword = $event"/>
        </div>
      </LrCard>

      <div v-if="loading" class="assets-loading">
        <LrSkeleton :height="60" width="100%"/>
        <LrSkeleton :height="60" width="100%"/>
      </div>

      <LrCard v-else-if="tab === 'contents'" padding="lg">
        <div class="group-head"><h2>知识库</h2><span>{{ filteredContents.length }} 项</span></div>
        <LrEmptyState v-if="filteredContents.length === 0" title="暂无学习内容" description="在项目内容或知识库中创建学习内容后会出现在这里。" compact/>
        <ul v-else class="asset-list">
          <li v-for="item in filteredContents" :key="item.id">
            <strong>{{ item.title }}</strong>
            <span class="asset-badge">{{ contentTypes[item.content_type] ?? item.content_type }}</span>
            <p v-if="item.description">{{ item.description }}</p>
          </li>
        </ul>
      </LrCard>

      <LrCard v-else-if="tab === 'questions'" padding="lg">
        <div class="group-head"><h2>题库</h2><span>{{ filteredQuestions.length }} 项</span></div>
        <LrEmptyState v-if="filteredQuestions.length === 0" title="暂无题目" description="在项目练习或题库中创建题目后会出现在这里。" compact/>
        <ul v-else class="asset-list">
          <li v-for="item in filteredQuestions" :key="item.id">
            <strong>{{ item.stem }}</strong>
            <span class="asset-badge">{{ item.question_type }} · 难度 {{ item.difficulty ?? "—" }}</span>
          </li>
        </ul>
      </LrCard>

      <LrCard v-else padding="lg">
        <div class="group-head"><h2>成果档案</h2><span>{{ filteredArtifacts.length }} 项</span></div>
        <LrEmptyState v-if="filteredArtifacts.length === 0" title="暂无成果" description="项目成果会归档在这里。" compact/>
        <ul v-else class="asset-list">
          <li v-for="item in filteredArtifacts" :key="item.id">
            <strong>{{ item.title }}</strong>
            <span class="asset-badge">{{ artifactTypes[item.artifact_type] ?? item.artifact_type }}</span>
            <p>{{ item.link_count }} 个关联 · {{ item.content_count }} 个内容</p>
          </li>
        </ul>
      </LrCard>
    </template>
  </div>
</template>

<style scoped>
.assets-toolbar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; }
.assets-loading { display: flex; flex-direction: column; gap: 12px; margin-top: 14px; }
.group-head { display: flex; align-items: baseline; justify-content: space-between; padding-bottom: 6px; border-bottom: 1px solid var(--lr-border-soft); }
.group-head h2 { margin: 0; color: var(--lr-ink); font-size: 14px; font-weight: 500; }
.group-head span { color: var(--lr-ink-tertiary); font-size: 11px; }
.asset-list { display: flex; flex-direction: column; gap: 2px; padding: 0; margin: 8px 0 0; list-style: none; }
.asset-list li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; padding: 10px 6px; border-bottom: 1px solid var(--lr-border-soft); }
.asset-list li:last-child { border-bottom: 0; }
.asset-list strong { color: var(--lr-ink); font-size: 12.5px; font-weight: 500; }
.asset-list p { width: 100%; margin: 2px 0 0; color: var(--lr-ink-tertiary); font-size: 11px; }
.asset-badge { padding: 2px 6px; border-radius: 4px; background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: 10px; }
</style>
