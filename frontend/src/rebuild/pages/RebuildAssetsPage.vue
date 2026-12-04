<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {fetchArtifacts, type ArtifactSummary} from "../../api/artifact";
import {createContent, fetchContents, type ContentItem, type ContentType} from "../../api/contents";
import {fetchQuestions, type QuestionSummary} from "../../api/question";
import {describeError} from "../../api/http";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSearchField from "../components/LrSearchField.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrTabs from "../components/LrTabs.vue";
import {showLrToast} from "../components/lrToast";

const tab = ref("contents");
const keyword = ref("");
const contents = ref<ContentItem[]>([]);
const questions = ref<QuestionSummary[]>([]);
const artifacts = ref<ArtifactSummary[]>([]);
const loading = ref(true);
const error = ref("");
const createOpen = ref(false);
const creating = ref(false);
const createError = ref("");
const newContent = ref<{
  title: string;
  content_type: ContentType;
  description: string;
  body: string;
}>({
  title: "",
  content_type: "knowledge_point",
  description: "",
  body: "",
});

const contentTypeOptions = [
  {value: "knowledge_point", label: "知识点"},
  {value: "skill_point", label: "技能点"},
  {value: "language_item", label: "语言项"},
];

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
  knowledge_point: "知识点",
  skill_point: "技能点",
  language_item: "语言项",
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

function openCreate(): void {
  createError.value = "";
  newContent.value = {title: "", content_type: "knowledge_point", description: "", body: ""};
  createOpen.value = true;
}

async function submitCreate(): Promise<void> {
  if (creating.value) return;
  if (!newContent.value.title.trim()) {
    createError.value = "请输入内容标题";
    return;
  }
  creating.value = true;
  createError.value = "";
  try {
    await createContent({
      title: newContent.value.title.trim(),
      content_type: newContent.value.content_type,
      description: newContent.value.description.trim() || null,
      body: newContent.value.body.trim() || null,
    });
    createOpen.value = false;
    tab.value = "contents";
    await load();
    showLrToast("学习内容已创建");
  } catch (cause: unknown) {
    createError.value = describeError(cause);
  } finally {
    creating.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader eyebrow="学习资产" title="学习资产" description="集中查看知识库、题库与成果档案。">
      <template #actions>
        <LrButton variant="primary" @click="openCreate">+ 新建内容</LrButton>
      </template>
    </LrPageHeader>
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

    <LrDialog
      :open="createOpen"
      title="新建学习内容"
      description="创建后可在项目掌握度中添加到项目，参与学习与复习。"
      confirm-label="创建内容"
      :prevent-close="creating"
      @close="createOpen = false"
      @confirm="submitCreate"
    >
      <div class="create-content-form">
        <LrInput id="new-content-title" v-model="newContent.title" label="内容标题" required placeholder="例如：Rust 所有权规则"/>
        <LrSelect id="new-content-type" v-model="newContent.content_type" label="内容类型" :options="contentTypeOptions"/>
        <label class="lr-field"><span class="lr-field__label">内容说明</span><textarea v-model="newContent.description" class="content-textarea" rows="2" placeholder="可选说明"/></label>
        <label class="lr-field"><span class="lr-field__label">正文</span><textarea v-model="newContent.body" class="content-textarea" rows="5" placeholder="可选正文，支持 Markdown"/></label>
        <p v-if="createError" class="create-error" role="alert">{{ createError }}</p>
      </div>
    </LrDialog>
  </div>
</template>

<style scoped>
.create-content-form { display: flex; flex-direction: column; gap: 12px; }
.content-textarea { width: 100%; padding: 9px 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-base); resize: vertical; }
.create-error { margin: 0; color: var(--lr-danger); font-size: var(--lr-text-sm); }
.assets-toolbar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; }
.assets-loading { display: flex; flex-direction: column; gap: 12px; margin-top: 14px; }
.group-head { display: flex; align-items: baseline; justify-content: space-between; padding-bottom: 6px; border-bottom: 1px solid var(--lr-border-soft); }
.group-head h2 { margin: 0; color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 700; }
.group-head span { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.asset-list { display: flex; flex-direction: column; gap: 2px; padding: 0; margin: 8px 0 0; list-style: none; }
.asset-list li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; padding: 10px 6px; border-bottom: 1px solid var(--lr-border-soft); }
.asset-list li:last-child { border-bottom: 0; }
.asset-list strong { color: var(--lr-ink); font-size: var(--lr-text-sm); font-weight: 500; }
.asset-list p { width: 100%; margin: 2px 0 0; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.asset-badge { padding: 2px 6px; border-radius: 4px; background: var(--lr-surface-muted); color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); }
</style>
