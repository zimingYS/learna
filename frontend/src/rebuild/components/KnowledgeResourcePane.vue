<script setup lang="ts">
import {computed, ref} from "vue";
import type {ContentDetailItem, ContentType} from "../../api/contents";
import {describeError} from "../../api/http";
import {
  createResource,
  deleteResource,
  downloadResource,
  uploadResource,
  type KnowledgeCollection,
  type KnowledgeNode,
  type KnowledgeResource,
  type ProjectLinkItem,
  type ResourceType,
} from "../../api/knowledge";
import {CONTENT_TYPE_LABELS} from "../../views/contents/contents-rules";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import {showLrToast} from "../components/lrToast";

const props = defineProps<{
  collection: KnowledgeCollection | null;
  node: KnowledgeNode | null;
  path: string;
  contentDetail: ContentDetailItem | null;
  resources: KnowledgeResource[];
  loading: boolean;
  error: string;
  stats: {
    directFolders: number;
    directSections: number;
    descendantSections: number;
    projects: number;
  };
  projectLinks: ProjectLinkItem[];
}>();

const emit = defineEmits<{
  changed: [];
  "open-projects": [];
  "open-usage": [];
  retry: [];
  close: [];
}>();

const isDirectory = computed(
  () => props.node !== null && (props.node.node_kind === "folder" || props.node.children.length > 0),
);
const paneTitle = computed(() => {
  if (!props.node) return "知识库信息";
  return isDirectory.value ? "目录信息" : "小节资料";
});
const paneCount = computed(() => {
  if (!props.node) return `${props.collection?.node_count ?? 0} 个节点`;
  return isDirectory.value ? `${props.node.children.length} 项下级` : `${props.resources.length} 份资料`;
});

const resourceTypeOptions = [
  {value: "link", label: "链接"},
  {value: "video", label: "视频"},
  {value: "note", label: "笔记"},
];

const resourceTypeLabels: Record<ResourceType, string> = {
  link: "链接",
  video: "视频",
  note: "笔记",
  file: "文件",
};

const resourceForm = ref<{
  type: "link" | "video" | "note";
  title: string;
  url: string;
  description: string;
}>({
  type: "link",
  title: "",
  url: "",
  description: "",
});
const resourceSaving = ref(false);
const resourceFormError = ref("");

function resetForm(): void {
  resourceForm.value = {type: "link", title: "", url: "", description: ""};
}

function contentTypeLabel(type: ContentType): string {
  return CONTENT_TYPE_LABELS[type];
}

function resourceTypeLabel(type: ResourceType): string {
  return resourceTypeLabels[type];
}

function formatDate(value: string): string {
  return new Date(value).toLocaleDateString("zh-CN");
}

async function addResource(): Promise<void> {
  const node = props.node;
  if (!node || resourceSaving.value) return;
  if (!resourceForm.value.title.trim()) {
    resourceFormError.value = "请输入资料标题";
    return;
  }
  if (resourceForm.value.type !== "note" && !resourceForm.value.url.trim()) {
    resourceFormError.value = "链接或视频资料必须填写地址";
    return;
  }
  if (resourceForm.value.type === "note" && !resourceForm.value.description.trim()) {
    resourceFormError.value = "笔记资料必须填写内容";
    return;
  }
  resourceSaving.value = true;
  resourceFormError.value = "";
  try {
    await createResource(node.id, {
      title: resourceForm.value.title.trim(),
      resource_type: resourceForm.value.type,
      url: resourceForm.value.type === "note" ? null : resourceForm.value.url.trim(),
      description: resourceForm.value.description.trim() || null,
    });
    resetForm();
    showLrToast("学习资料已添加");
    emit("changed");
  } catch (cause: unknown) {
    resourceFormError.value = describeError(cause);
  } finally {
    resourceSaving.value = false;
  }
}

async function onUploadFile(event: Event): Promise<void> {
  const node = props.node;
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!node || !file) return;
  resourceSaving.value = true;
  resourceFormError.value = "";
  try {
    await uploadResource(node.id, file, resourceForm.value.title || file.name);
    input.value = "";
    showLrToast("文件资料已上传");
    emit("changed");
  } catch (cause: unknown) {
    resourceFormError.value = describeError(cause);
  } finally {
    resourceSaving.value = false;
  }
}

async function removeResource(resource: KnowledgeResource): Promise<void> {
  try {
    await deleteResource(resource.id);
    showLrToast("资料已删除");
    emit("changed");
  } catch (cause: unknown) {
    showLrToast(describeError(cause));
  }
}

async function downloadFile(resource: KnowledgeResource): Promise<void> {
  try {
    await downloadResource(resource);
  } catch (cause: unknown) {
    showLrToast(describeError(cause));
  }
}
</script>

<template>
  <button class="kb-side-close" type="button" aria-label="关闭" @click="emit('close')">×</button>
  <LrCard padding="lg">
    <div class="pane-head">
      <h2>{{ paneTitle }}</h2>
      <span>{{ paneCount }}</span>
    </div>

    <!-- 未选择：知识库信息 + 整体项目关联 -->
    <template v-if="!node">
      <p class="kb-muted">
        {{ collection?.description || "这个知识库还没有填写说明。" }}
      </p>
      <dl class="info-list">
        <div><dt>目录节点</dt><dd>{{ collection?.node_count ?? 0 }} 个</dd></div>
        <div><dt>学习文档</dt><dd>{{ collection?.content_count ?? 0 }} 份</dd></div>
        <div><dt>来源</dt><dd>{{ collection?.source === "import" ? "目录导入" : collection?.source === "ai_confirmed" ? "AI 确认" : "手动创建" }}</dd></div>
        <div><dt>创建时间</dt><dd>{{ collection ? formatDate(collection.created_at) : "—" }}</dd></div>
      </dl>

      <div class="section-head">
        <h3>知识库关联项目</h3>
        <span>{{ projectLinks.length }} 个</span>
      </div>
      <LrEmptyState
        v-if="projectLinks.length === 0"
        title="还没有关联项目"
        description="关联项目后，知识库中的学习内容会进入项目，但不会复制资产。"
        compact
      />
      <ul v-else class="project-list">
        <li v-for="link in projectLinks" :key="link.project_id">
          <span>{{ link.project_name }}</span>
          <LrBadge tone="success">已关联</LrBadge>
        </li>
      </ul>
      <div class="side-footer">
        <LrButton variant="secondary" size="sm" @click="emit('open-projects')">管理项目关联</LrButton>
      </div>
    </template>

    <!-- 选中目录：目录信息 + 子级统计 + 关联范围 -->
    <template v-else-if="isDirectory">
      <p class="kb-muted">{{ path }}</p>
      <dl class="info-list">
        <div><dt>类型</dt><dd>目录</dd></div>
        <div><dt>直接子目录</dt><dd>{{ stats.directFolders }} 个</dd></div>
        <div><dt>直接小节</dt><dd>{{ stats.directSections }} 个</dd></div>
        <div><dt>全部学习小节</dt><dd>{{ stats.descendantSections }} 个</dd></div>
        <div><dt>知识库关联项目</dt><dd>{{ stats.projects }} 个</dd></div>
      </dl>
      <div class="section-head">
        <h3>项目关联范围</h3>
        <span>知识库级</span>
      </div>
      <p class="kb-muted">
        当前关联作用于整个知识库；目录级与“自动纳入新增子级”属于后续范围配置能力。
      </p>
      <ul v-if="projectLinks.length > 0" class="project-list">
        <li v-for="link in projectLinks" :key="link.project_id">
          <span>{{ link.project_name }}</span>
          <LrBadge tone="success">已关联</LrBadge>
        </li>
      </ul>
      <div class="side-footer">
        <LrButton variant="secondary" size="sm" @click="emit('open-projects')">管理项目关联</LrButton>
      </div>
    </template>

    <!-- 选中小节：内容信息 + 资料管理 -->
    <template v-else>
      <dl class="info-list">
        <div>
          <dt>内容类型</dt>
          <dd>{{ contentDetail ? contentTypeLabel(contentDetail.content_type) : "尚未挂载学习文档" }}</dd>
        </div>
        <div><dt>个人掌握情况</dt><dd>尚未评价</dd></div>
        <div><dt>资料数量</dt><dd>{{ resources.length }} 份</dd></div>
      </dl>

      <div v-if="contentDetail" class="side-footer side-footer--tight">
        <LrButton variant="secondary" size="sm" @click="emit('open-usage')">学习去向与任务关联</LrButton>
      </div>

      <div class="section-head">
        <h3>关联资料</h3>
        <span>文档正文属于小节自身</span>
      </div>
      <div class="resource-form">
        <LrSelect
          id="resource-type"
          :model-value="resourceForm.type"
          label="资料类型"
          :options="resourceTypeOptions"
          @update="resourceForm.type = $event as 'link' | 'video' | 'note'"
        />
        <LrInput id="resource-title" v-model="resourceForm.title" label="资料标题" placeholder="例如：官方文档"/>
        <LrInput
          v-if="resourceForm.type !== 'note'"
          id="resource-url"
          v-model="resourceForm.url"
          label="资料地址"
          placeholder="https://..."
        />
        <label v-else class="lr-field">
          <span class="lr-field__label">笔记内容</span>
          <textarea v-model="resourceForm.description" class="kb-textarea" rows="3" placeholder="记录链接说明或摘录"/>
        </label>
        <div class="resource-form__actions">
          <LrButton variant="secondary" size="sm" :loading="resourceSaving" @click="addResource">添加资料</LrButton>
          <label class="upload-label">
            <span>上传文件</span>
            <input type="file" :disabled="resourceSaving" @change="onUploadFile">
          </label>
        </div>
        <p v-if="resourceFormError" class="form-error" role="alert">{{ resourceFormError }}</p>
      </div>

      <div v-if="loading" class="assets-loading">
        <LrSkeleton :height="30" width="100%"/>
        <LrSkeleton :height="30" width="100%"/>
      </div>
      <LrErrorState v-else-if="error" :message="error" @retry="emit('retry')"/>
      <ul v-else-if="resources.length > 0" class="resource-list">
        <li v-for="resource in resources" :key="resource.id">
          <div class="resource-row">
            <LrBadge tone="info">{{ resourceTypeLabel(resource.resource_type) }}</LrBadge>
            <strong>{{ resource.title }}</strong>
          </div>
          <p v-if="resource.description" class="kb-muted">{{ resource.description }}</p>
          <p v-if="resource.file_name" class="kb-muted">
            {{ resource.file_name }} · {{ Math.round((resource.size_bytes ?? 0) / 1024) }} KB
          </p>
          <a
            v-if="resource.url"
            :href="resource.url"
            target="_blank"
            rel="noopener noreferrer"
            class="resource-link"
          >
            {{ resource.url }}
          </a>
          <div class="resource-actions">
            <LrButton
              v-if="resource.resource_type === 'file'"
              variant="ghost"
              size="sm"
              @click="downloadFile(resource)"
            >
              下载
            </LrButton>
            <LrButton variant="ghost" size="sm" @click="removeResource(resource)">删除</LrButton>
          </div>
        </li>
      </ul>
      <p v-else class="kb-muted">还没有资料。</p>
    </template>
  </LrCard>
</template>

<style scoped>
.pane-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 10px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.pane-head h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.pane-head span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.kb-muted {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
}

.info-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 10px 0 0;
}

.info-list div {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  padding: 7px 0;
  border-bottom: 1px solid var(--lr-border-soft);
}

.info-list dt {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.info-list dd {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  margin-top: 14px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.section-head h3 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.section-head span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.project-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 8px 0 0;
  list-style: none;
}

.project-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 8px 4px;
  border-bottom: 1px solid var(--lr-border-soft);
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
}

.side-footer {
  margin-top: 14px;
  padding-top: 12px;
  border-top: 1px solid var(--lr-border-soft);
}

.side-footer--tight {
  margin-top: 10px;
  padding-top: 0;
  border-top: 0;
}

.resource-form {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-top: 10px;
}

.resource-form__actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.upload-label {
  position: relative;
  display: inline-flex;
  min-height: 32px;
  align-items: center;
  padding: 0 11px;
  border: 1px dashed var(--lr-border);
  border-radius: var(--lr-radius-sm);
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  cursor: pointer;
}

.upload-label input {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  opacity: 0;
}

.kb-textarea {
  width: 100%;
  padding: 9px 10px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font: inherit;
  font-size: var(--lr-text-base);
  resize: vertical;
}

.kb-textarea:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

.form-error {
  margin: 0;
  color: var(--lr-danger);
  font-size: var(--lr-text-sm);
}

.resource-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 0;
  margin: 12px 0 0;
  list-style: none;
}

.resource-list li {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 10px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
}

.resource-row {
  display: flex;
  align-items: center;
  gap: 6px;
}

.resource-row strong {
  overflow: hidden;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.resource-link {
  overflow: hidden;
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.resource-actions {
  display: flex;
  justify-content: flex-end;
  gap: 4px;
}

.assets-loading {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-top: 14px;
}

.kb-side-close {
  display: none;
}

@media (max-width: 900px) {
  .kb-side-close {
    position: absolute;
    top: 14px;
    right: 14px;
    z-index: 1;
    display: inline-flex;
    width: 30px;
    height: 30px;
    align-items: center;
    justify-content: center;
    border: 0;
    border-radius: 6px;
    background: var(--lr-surface-muted);
    color: var(--lr-ink-secondary);
    font-size: var(--lr-text-lg);
    cursor: pointer;
  }
}
</style>