<script setup lang="ts">
import {computed, ref, watch} from "vue";
import {
  createArtifact,
  updateArtifact,
  type ArtifactDetail,
  type ArtifactLinkInput,
  type ArtifactType,
  type CreateArtifactInput,
  type UpdateArtifactInput,
} from "../../api/artifact";
import {describeError} from "../../api/http";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import ModalDialog from "../ui/ModalDialog.vue";
import {
  ARTIFACT_LINK_TYPE_OPTIONS,
  ARTIFACT_TYPE_OPTIONS,
  validateArtifactDraft,
} from "../../views/artifact/artifact-rules";

const props = defineProps<{
  open: boolean;
  artifact: ArtifactDetail | null;
}>();

const emit = defineEmits<{close: []; saved: []}>();

const projects = ref<ProjectItem[]>([]);
const projectId = ref("");
const title = ref("");
const description = ref("");
const artifactType = ref<ArtifactType>("code_project");
const links = ref<ArtifactLinkInput[]>([{link_type: "git_repo", url: "", title: ""}]);
const loading = ref(false);
const error = ref("");

const isEditing = computed(() => props.artifact !== null);

watch(
  () => props.open,
  async (open) => {
    if (!open) return;
    error.value = "";
    await loadProjects();
    resetForm();
  },
);

async function loadProjects(): Promise<void> {
  try {
    const data = await fetchProjects({page: 1, page_size: 100});
    projects.value = data.items;
  } catch (err: unknown) {
    error.value = describeError(err);
  }
}

function resetForm(): void {
  const artifact = props.artifact;
  if (artifact === null) {
    projectId.value = "";
    title.value = "";
    description.value = "";
    artifactType.value = "code_project";
    links.value = [{link_type: "git_repo", url: "", title: ""}];
    return;
  }
  projectId.value = artifact.project_id;
  title.value = artifact.title;
  description.value = artifact.description ?? "";
  artifactType.value = artifact.artifact_type;
  links.value = artifact.links.map((link) => ({
    link_type: link.link_type,
    url: link.url,
    title: link.title ?? "",
  }));
}

function addLink(): void {
  if (links.value.length >= 20) return;
  links.value = [...links.value, {link_type: "other", url: "", title: ""}];
}

function removeLink(index: number): void {
  if (links.value.length <= 1) return;
  links.value = links.value.filter((_, current) => current !== index);
}

async function submit(): Promise<void> {
  error.value = "";
  const invalid = validateArtifactDraft(title.value, links.value);
  if (invalid !== null) {
    error.value = invalid;
    return;
  }
  if (props.artifact === null && projectId.value === "") {
    error.value = "请选择所属项目";
    return;
  }

  const normalizedLinks = links.value.map((link) => ({
    link_type: link.link_type,
    url: link.url.trim(),
    title: link.title?.trim() || undefined,
  }));

  loading.value = true;
  try {
    if (props.artifact === null) {
      const input: CreateArtifactInput = {
        project_id: projectId.value,
        title: title.value.trim(),
        description: description.value.trim() || undefined,
        artifact_type: artifactType.value,
        links: normalizedLinks,
      };
      await createArtifact(input);
    } else {
      const input: UpdateArtifactInput = {
        title: title.value.trim(),
        description: description.value.trim() || null,
        artifact_type: artifactType.value,
        links: normalizedLinks,
      };
      await updateArtifact(props.artifact.id, input);
    }
    emit("saved");
    emit("close");
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <ModalDialog
    :open="open"
    :title="isEditing ? '编辑成果' : '新建成果'"
    description="Phase 1 支持链接类成果：Git 仓库、Commit、PR、演示链接等；附件将在存储层就绪后开放。"
    @close="emit('close')"
  >
    <form class="pf-form" @submit.prevent="submit">
      <div class="pf-row">
        <label class="pf-group">
          <span class="pf-label">所属项目<span class="pf-required">*</span></span>
          <select v-model="projectId" class="pf-input" :disabled="isEditing">
            <option value="">请选择项目</option>
            <option v-for="project in projects" :key="project.id" :value="project.id">
              {{ project.name }}
            </option>
          </select>
        </label>

        <label class="pf-group">
          <span class="pf-label">成果类型</span>
          <select v-model="artifactType" class="pf-input">
            <option v-for="item in ARTIFACT_TYPE_OPTIONS" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
          </select>
        </label>
      </div>

      <label class="pf-group">
        <span class="pf-label">标题<span class="pf-required">*</span></span>
        <input v-model="title" class="pf-input" maxlength="200" placeholder="例如：Rust 学习仓库第 1 阶段">
      </label>

      <label class="pf-group">
        <span class="pf-label">说明（可选）</span>
        <textarea v-model="description" class="pf-input" rows="3" maxlength="5000" placeholder="这个成果包含什么、对应哪段实践"/>
      </label>

      <fieldset class="link-fieldset">
        <legend>外部链接（1–20 条）</legend>
        <div v-for="(link, index) in links" :key="index" class="link-row">
          <select v-model="link.link_type" class="pf-input link-type">
            <option v-for="item in ARTIFACT_LINK_TYPE_OPTIONS" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
          </select>
          <input v-model="link.url" class="pf-input link-url" placeholder="https://github.com/…" maxlength="2048">
          <input v-model="link.title" class="pf-input link-title" placeholder="链接标题（可选）" maxlength="200">
          <button
            class="icon-btn"
            type="button"
            :disabled="links.length <= 1"
            title="删除链接"
            @click="removeLink(index)"
          >
            ×
          </button>
        </div>
        <button class="pf-btn pf-btn--ghost" type="button" :disabled="links.length >= 20" @click="addLink">
          添加链接
        </button>
      </fieldset>

      <p v-if="error" class="pf-error" role="alert">{{ error }}</p>

      <div class="pf-actions">
        <button class="pf-btn pf-btn--ghost" type="button" @click="emit('close')">取消</button>
        <button class="pf-btn pf-btn--primary" type="submit" :disabled="loading">
          {{ loading ? "保存中…" : "保存" }}
        </button>
      </div>
    </form>
  </ModalDialog>
</template>

<style scoped>
.link-fieldset {
  margin: 0;
  padding: 14px 16px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.link-fieldset legend {
  padding: 0 6px;
  color: var(--ink-2);
  font-size: 12.5px;
  font-weight: 600;
}

.link-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}

.link-type {
  width: 130px;
  flex-shrink: 0;
}

.link-url {
  flex: 1;
}

.link-title {
  width: 170px;
  flex-shrink: 0;
}

.icon-btn {
  width: 26px;
  height: 26px;
  border: 1px solid var(--line);
  border-radius: 50%;
  background: var(--surface);
  color: var(--ink-3);
  line-height: 1;
  cursor: pointer;
}

.icon-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

@media (max-width: 700px) {
  .link-row {
    flex-wrap: wrap;
  }

  .link-type,
  .link-title {
    width: 100%;
  }
}
</style>
