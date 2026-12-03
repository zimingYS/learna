<script setup lang="ts">
import {confirmAction} from "../../lib/confirm";
import {onMounted, ref, watch} from "vue";
import {
  deleteArtifactAsset,
  downloadArtifactAsset,
  fetchArtifactAssets,
  uploadArtifactAsset,
  type ArtifactAsset,
  type ArtifactAssetRole,
} from "../../api/artifact";
import {describeError} from "../../api/http";

const props = defineProps<{artifactId: string}>();

const assets = ref<ArtifactAsset[]>([]);
const loading = ref(false);
const uploading = ref(false);
const error = ref("");
const role = ref<ArtifactAssetRole | "">("");

const ROLE_LABELS: Record<ArtifactAssetRole, string> = {
  screenshot: "截图",
  document: "文档",
  audio: "音频",
  video: "视频",
  archive: "压缩包",
  other: "其他",
};

function formatSize(size: number): string {
  if (size >= 1024 * 1024) {
    return `${(size / 1024 / 1024).toFixed(1)} MB`;
  }
  if (size >= 1024) {
    return `${(size / 1024).toFixed(1)} KB`;
  }
  return `${size} B`;
}

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchArtifactAssets(props.artifactId);
    assets.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function onFileChange(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) {
    return;
  }
  if (file.size > 20 * 1024 * 1024) {
    error.value = "附件不能超过 20 MB";
    input.value = "";
    return;
  }

  uploading.value = true;
  error.value = "";
  try {
    await uploadArtifactAsset(props.artifactId, file, role.value || undefined);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    uploading.value = false;
    input.value = "";
  }
}

async function download(asset: ArtifactAsset): Promise<void> {
  error.value = "";
  try {
    const blob = await downloadArtifactAsset(props.artifactId, asset.id);
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = asset.file_name ?? "attachment";
    anchor.click();
    URL.revokeObjectURL(url);
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

async function remove(asset: ArtifactAsset): Promise<void> {
  if (!await confirmAction({title: "删除确认", message: `删除附件「${asset.file_name ?? asset.id}」？`, tone: "danger"})) {
    return;
  }
  error.value = "";
  try {
    await deleteArtifactAsset(props.artifactId, asset.id);
    await load();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

onMounted(() => {
  void load();
});

watch(
  () => props.artifactId,
  () => {
    void load();
  },
);
</script>

<template>
  <div class="attachments">
    <div class="attach-head">
      <h3>附件</h3>
      <span class="hint">单文件 ≤ 20MB；支持图片、文档、音频、视频与 zip</span>
    </div>

    <p v-if="error" class="pf-error" role="alert">{{ error }}</p>
    <p v-if="loading" class="muted">加载中…</p>
    <p v-else-if="assets.length === 0" class="muted">暂无附件</p>

    <ul v-else class="asset-list">
      <li v-for="asset in assets" :key="asset.id" class="asset-item">
        <div class="asset-main">
          <span class="asset-role">{{ ROLE_LABELS[asset.asset_role] }}</span>
          <span class="asset-name">{{ asset.file_name ?? "未命名附件" }}</span>
          <span class="asset-size">{{ formatSize(asset.size_bytes) }}</span>
        </div>
        <div class="asset-actions">
          <button class="text-btn" type="button" @click="download(asset)">下载</button>
          <button class="text-btn text-btn--danger" type="button" @click="remove(asset)">删除</button>
        </div>
      </li>
    </ul>

    <div class="upload-row">
      <select v-model="role" class="role-select">
        <option value="">按文件类型推断</option>
        <option v-for="(label, value) in ROLE_LABELS" :key="value" :value="value">{{ label }}</option>
      </select>
      <label class="upload-btn">
        {{ uploading ? "上传中…" : "上传附件" }}
        <input :disabled="uploading" type="file" hidden @change="onFileChange">
      </label>
    </div>
  </div>
</template>

<style scoped>
.attach-head {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin-bottom: 8px;
}

.attach-head h3 {
  margin: 0;
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 650;
}

.hint,
.muted {
  color: var(--ink-3);
  font-size: 11.5px;
}

.asset-list {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 0;
  margin: 10px 0;
  list-style: none;
}

.asset-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
}

.asset-main {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 8px;
}

.asset-role {
  padding: 1px 7px;
  border-radius: 999px;
  background: var(--brand-soft);
  color: var(--brand);
  font-size: 11px;
}

.asset-name {
  overflow: hidden;
  max-width: 240px;
  color: var(--ink-1);
  font-size: 12.5px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.asset-size {
  color: var(--ink-4);
  font-size: 11px;
}

.asset-actions {
  display: flex;
  flex-shrink: 0;
  gap: 8px;
}

.text-btn {
  border: 0;
  background: transparent;
  color: var(--brand);
  font-size: 11.5px;
  cursor: pointer;
}

.text-btn--danger {
  color: var(--rose-ink);
}

.upload-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 10px;
}

.role-select {
  min-height: 32px;
  padding: 0 8px;
  border: 1px solid var(--line-strong);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink-2);
  font-size: 12px;
}

.upload-btn {
  padding: 7px 12px;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);
  color: var(--ink-2);
  font-size: 12px;
  cursor: pointer;
}
</style>
