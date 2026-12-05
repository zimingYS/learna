<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {fetchContents, type ContentItem} from "../../api/contents";
import {describeError} from "../../api/http";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import type {ActivityType} from "../../api/sessions";
import {useSessionTimerStore} from "../../stores/sessionTimer";
import LrDialog from "../components/LrDialog.vue";
import LrInput from "../components/LrInput.vue";
import LrSelect from "../components/LrSelect.vue";
import {showLrToast} from "../components/lrToast";

defineProps<{open: boolean}>();
const emit = defineEmits<{close: []; started: []}>();

const store = useSessionTimerStore();
const projects = ref<ProjectItem[]>([]);
const contents = ref<ContentItem[]>([]);
const loading = ref(false);
const saving = ref(false);
const error = ref("");
const form = ref({
  title: "",
  activity_type: "theory" as ActivityType,
  primary_project_id: "",
  content_id: "",
});

const projectOptions = computed(() => [
  {value: "", label: "不关联项目"},
  ...projects.value.map((item) => ({value: item.id, label: item.name})),
]);
const contentOptions = computed(() => [
  {value: "", label: "不关联学习内容"},
  ...contents.value.map((item) => ({value: item.id, label: item.title})),
]);
const activityOptions = [
  {value: "theory", label: "理论学习"},
  {value: "practice", label: "练习"},
  {value: "review", label: "复习"},
  {value: "mixed", label: "实践"},
  {value: "other", label: "其他"},
];

async function loadOptions(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData, contentData] = await Promise.all([
      fetchProjects({page: 1, page_size: 100}),
      fetchContents({page: 1, page_size: 100, status: "active"}),
    ]);
    projects.value = projectData.items;
    contents.value = contentData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function submit(): Promise<void> {
  if (saving.value) return;
  if (!form.value.title.trim()) {
    error.value = "请输入学习主题";
    return;
  }
  saving.value = true;
  error.value = "";
  try {
    const started = await store.start({
      title: form.value.title.trim(),
      activity_type: form.value.activity_type,
      primary_project_id: form.value.primary_project_id || null,
      content_ids: form.value.content_id ? [form.value.content_id] : [],
    });
    if (!started) {
      error.value = store.error || "开始学习失败";
      return;
    }
    showLrToast("已开始计时学习");
    emit("started");
    emit("close");
  } finally {
    saving.value = false;
  }
}

onMounted(loadOptions);

defineExpose({loadOptions});
</script>

<template>
  <LrDialog
    :open="open"
    title="开始学习"
    description="开始后计时器会在全局顶部持续运行，切换页面不会中断。"
    :prevent-close="saving"
    confirm-label="开始计时"
    @close="emit('close')"
    @confirm="submit"
  >
    <div class="form-stack">
      <LrInput id="start-title" v-model="form.title" label="学习主题" required placeholder="例如：掌握线性表基本操作"/>
      <LrSelect
        id="start-type"
        :model-value="form.activity_type"
        label="学习类型"
        :options="activityOptions"
        @update="form.activity_type = $event as ActivityType"
      />
      <LrSelect
        id="start-project"
        :model-value="form.primary_project_id"
        label="所属项目"
        :options="projectOptions"
        @update="form.primary_project_id = $event"
      />
      <LrSelect
        id="start-content"
        :model-value="form.content_id"
        label="关联学习内容"
        :options="contentOptions"
        @update="form.content_id = $event"
      />
      <p v-if="loading" class="lr-caption">正在加载项目与学习内容…</p>
      <p v-if="error" class="form-error" role="alert">{{ error }}</p>
    </div>
  </LrDialog>
</template>

<style scoped>
.form-stack {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.form-error {
  margin: 0;
  color: var(--lr-danger);
  font-size: var(--lr-text-sm);
}
</style>