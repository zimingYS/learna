<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {attachContent, detachContent, fetchContents, fetchProjectContents, updateProjectContent, type ContentItem, type ContentType, type ProjectContentItem} from "../../api/contents";
import {fetchProject, type ProjectItem} from "../../api/projects";
import {describeError} from "../../api/http";
import {formatDateTime} from "../../lib/datetime";
import {CONTENT_TYPE_LABELS, PROJECT_STATUS_LABELS} from "../../views/contents/contents-rules";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import RebuildProjectHeader from "../components/RebuildProjectHeader.vue";
import {showLrToast} from "../components/lrToast";

const route = useRoute();
const projectId = computed(() => String(route.params.projectId ?? ""));
const project = ref<ProjectItem | null>(null);
const relations = ref<ProjectContentItem[]>([]);
const library = ref<ContentItem[]>([]);
const loading = ref(true);
const error = ref("");
const attachOpen = ref(false);
const attaching = ref(false);
const selectedContentId = ref("");
const search = ref("");
const typeFilter = ref<"all" | ContentType>("all");

const contentById = computed(() => new Map(library.value.map((item) => [item.id, item])));
const attachable = computed(() => {
  const linked = new Set(relations.value.map((item) => item.content_id));
  return library.value.filter((item) => !linked.has(item.id));
});
const attachOptions = computed(() => attachable.value.map((item) => ({value: item.id, label: item.title})));
const filteredRelations = computed(() => {
  const query = search.value.trim().toLowerCase();
  return relations.value.filter((relation) => {
    const content = contentById.value.get(relation.content_id);
    if (typeFilter.value !== "all" && content?.content_type !== typeFilter.value) return false;
    if (!query) return true;
    return (content?.title ?? "").toLowerCase().includes(query);
  });
});
const groups = computed(() => [
  {key: "knowledge_point", label: "知识点", items: filteredRelations.value.filter((relation) => contentById.value.get(relation.content_id)?.content_type === "knowledge_point")},
  {key: "skill_point", label: "技能点", items: filteredRelations.value.filter((relation) => contentById.value.get(relation.content_id)?.content_type === "skill_point")},
  {key: "language_item", label: "语言项", items: filteredRelations.value.filter((relation) => contentById.value.get(relation.content_id)?.content_type === "language_item")},
].filter((group) => group.items.length > 0));
const typeOptions = [
  {value: "all", label: "全部类型"},
  ...Object.entries(CONTENT_TYPE_LABELS).map(([value, label]) => ({value, label})),
];

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, relationData, libraryData] = await Promise.all([
      fetchProject(projectId.value),
      fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
      fetchContents({page: 1, page_size: 100}),
    ]);
    project.value = projectData;
    relations.value = relationData.items;
    library.value = libraryData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

function openAttach(): void {
  selectedContentId.value = attachable.value[0]?.id ?? "";
  attachOpen.value = true;
}

async function submitAttach(): Promise<void> {
  if (!selectedContentId.value || attaching.value) return;
  attaching.value = true;
  error.value = "";
  try {
    await attachContent({project_id: projectId.value, content_id: selectedContentId.value});
    attachOpen.value = false;
    await load();
    showLrToast("已加入项目学习内容");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    attaching.value = false;
  }
}

async function removeRelation(relation: ProjectContentItem): Promise<void> {
  try {
    await detachContent(relation.id);
    await load();
    showLrToast("已取消项目关联");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function updateTarget(relation: ProjectContentItem, value: string): Promise<void> {
  try {
    await updateProjectContent(relation.id, {
      target_mastery_level: value === "" ? null : Number(value),
    });
    await load();
    showLrToast("目标掌握等级已更新");
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

onMounted(load);
</script>

<template>
  <div class="lr-page">
    <div v-if="loading" class="content-loading"><LrSkeleton :height="28" width="240px"/><LrSkeleton :height="180" width="100%"/></div>
    <LrErrorState v-else-if="error && !project" :message="error" @retry="load"/>
    <template v-else-if="project">
      <RebuildProjectHeader :project="project" section="学习内容" description="项目需要掌握的知识点、技能点和资料。掌握情况在「掌握与复习」中评价。">
        <template #actions><LrButton variant="primary" @click="openAttach">+ 添加内容</LrButton></template>
      </RebuildProjectHeader>

      <p v-if="error" class="content-error" role="alert">{{ error }}</p>

      <LrCard padding="lg">
        <div class="content-head"><h2>项目学习内容</h2><span class="lr-caption">{{ relations.length }} 项</span></div>
        <div v-if="relations.length > 0" class="content-toolbar">
          <input v-model="search" type="search" placeholder="搜索项目学习内容" aria-label="搜索项目学习内容">
          <select v-model="typeFilter" aria-label="按内容类型筛选">
            <option v-for="option in typeOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
          </select>
          <span class="lr-caption">显示 {{ filteredRelations.length }} 项</span>
        </div>
        <LrEmptyState v-if="relations.length === 0" title="还没有项目学习内容" description="从知识库添加内容后，才能进行掌握度评价、练习和复习。">
          <template #actions><LrButton variant="primary" :disabled="attachable.length === 0" @click="openAttach">从知识库添加</LrButton></template>
        </LrEmptyState>
        <LrEmptyState v-else-if="filteredRelations.length === 0" title="没有匹配的学习内容" description="调整搜索关键词或类型筛选后再试。" compact/>
        <div v-else class="content-groups">
          <section v-for="group in groups" :key="group.key" class="content-group">
            <h3>{{ group.label }} <span class="lr-caption">{{ group.items.length }}</span></h3>
            <ul class="content-list">
              <li v-for="relation in group.items" :key="relation.id">
                <span class="content-mark" aria-hidden="true"/>
                <div class="content-copy">
                  <strong>{{ contentById.get(relation.content_id)?.title ?? "未命名内容" }}</strong>
                  <small>{{ contentById.get(relation.content_id) ? CONTENT_TYPE_LABELS[contentById.get(relation.content_id)!.content_type] : "内容" }} · 当前状态 {{ PROJECT_STATUS_LABELS[relation.current_status] }} · 加入于 {{ formatDateTime(relation.linked_at).slice(0, 10) }}</small>
                </div>
                <label class="content-target">
                  <span class="lr-caption">目标等级</span>
                  <select :value="relation.target_mastery_level ?? ''" @change="updateTarget(relation, ($event.target as HTMLSelectElement).value)">
                    <option value="">未设置</option>
                    <option v-for="level in [0, 1, 2, 3, 4]" :key="level" :value="String(level)">L{{ level }}</option>
                  </select>
                </label>
                <button type="button" class="content-remove" @click="removeRelation(relation)">取消关联</button>
              </li>
            </ul>
          </section>
        </div>
      </LrCard>

      <LrDialog :open="attachOpen" title="添加学习内容" description="从知识库选择要加入当前项目的内容。" confirm-label="添加" :prevent-close="attaching" @close="attachOpen = false" @confirm="submitAttach">
        <div class="attach-form">
          <LrEmptyState v-if="attachOptions.length === 0" title="知识库没有可添加内容" description="先在「学习资产」中新建学习内容。" compact/>
          <LrSelect v-else id="attach-content" v-model="selectedContentId" label="学习内容" :options="attachOptions"/>
        </div>
      </LrDialog>
    </template>
  </div>
</template>

<style scoped>
.content-loading { display: flex; flex-direction: column; gap: 14px; }
.content-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding-bottom: 8px; border-bottom: 1px solid var(--lr-border-soft); }
.content-toolbar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 10px 0; }
.content-toolbar input,
.content-toolbar select { min-height: 36px; padding: 0 10px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink); font: inherit; font-size: var(--lr-text-sm); }
.content-toolbar input { min-width: 220px; flex: 1; }
.content-groups { display: flex; flex-direction: column; gap: 16px; }
.content-group h3 { display: flex; align-items: baseline; gap: 6px; margin: 4px 0 0; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-base); font-weight: 700; }
.content-head h2 { margin: 0; color: var(--lr-ink); font-family: var(--lr-font-display); font-size: var(--lr-text-xl); font-weight: 800; }
.content-list { display: flex; flex-direction: column; gap: 0; padding: 0; margin: 8px 0 0; list-style: none; }
.content-list li { display: flex; align-items: flex-start; gap: 10px; padding: 12px 4px; border-bottom: 1px solid var(--lr-border-soft); }
.content-list li:last-child { border-bottom: 0; }
.content-mark { width: 10px; height: 10px; flex-shrink: 0; margin-top: 5px; border-radius: 50%; background: var(--lr-brand); }
.content-copy { display: flex; min-width: 0; flex: 1; flex-direction: column; gap: 2px; }
.content-copy strong { color: var(--lr-ink); font-size: var(--lr-text-base); font-weight: 700; }
.content-copy small { color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); }
.content-target { display: flex; flex-shrink: 0; align-items: center; gap: 5px; }
.content-target select { min-height: 32px; padding: 0 7px; border: 1px solid var(--lr-border); border-radius: var(--lr-radius-sm); background: var(--lr-surface); color: var(--lr-ink-secondary); font: inherit; font-size: var(--lr-text-xs); }
.content-remove { border: 0; background: transparent; color: var(--lr-ink-tertiary); font-size: var(--lr-text-xs); cursor: pointer; }
.content-remove:hover { color: var(--lr-danger); }
.content-error { margin: 0; color: var(--lr-danger); font-size: var(--lr-text-sm); }
.attach-form { display: flex; flex-direction: column; gap: 12px; }
</style>
