<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {
  fetchContent,
  fetchContents,
  updateContent,
  type ContentDetailItem,
  type ContentItem,
  type ContentType,
} from "../../api/contents";
import {fetchArtifacts, type ArtifactSummary} from "../../api/artifact";
import {describeError} from "../../api/http";
import {
  attachNodeContent,
  createCollection,
  createNode,
  createNodeContent,
  createResource,
  deleteCollection,
  deleteNode,
  deleteResource,
  detachNodeContent,
  downloadResource,
  fetchCollection,
  fetchCollectionProjects,
  fetchCollections,
  fetchNodeResources,
  fetchNodeTree,
  linkCollectionProject,
  unlinkCollectionProject,
  updateCollection,
  updateNode,
  uploadResource,
  type KnowledgeCollection,
  type KnowledgeNode,
  type KnowledgeResource,
  type NodeKind,
  type ProjectLinkItem,
  type ResourceType,
} from "../../api/knowledge";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {fetchQuestions, type QuestionSummary} from "../../api/question";
import {CONTENT_TYPE_LABELS, CONTENT_TYPE_OPTIONS} from "../../views/contents/contents-rules";
import KnowledgeNodeTree from "../components/KnowledgeNodeTree.vue";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrInput from "../components/LrInput.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSearchField from "../components/LrSearchField.vue";
import LrSelect from "../components/LrSelect.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrTabs from "../components/LrTabs.vue";
import {showLrToast} from "../components/lrToast";

const tab = ref("collections");
const keyword = ref("");
const statusFilter = ref("active");
const collections = ref<KnowledgeCollection[]>([]);
const loading = ref(true);
const error = ref("");
const questions = ref<QuestionSummary[]>([]);
const artifacts = ref<ArtifactSummary[]>([]);
const assetsLoading = ref(true);

const selectedCollectionId = ref<string | null>(null);
const selectedCollection = ref<KnowledgeCollection | null>(null);
const tree = ref<KnowledgeNode[]>([]);
const treeLoading = ref(false);
const treeError = ref("");
const treeKeyword = ref("");
const selectedNodeId = ref<string | null>(null);
const contentDetail = ref<ContentDetailItem | null>(null);
const contentLoading = ref(false);
const contentError = ref("");
const resources = ref<KnowledgeResource[]>([]);
const resourceLoading = ref(false);
const resourceError = ref("");

const collectionDialog = ref(false);
const collectionEditId = ref<string | null>(null);
const collectionForm = ref({name: "", description: "", cover_color: "#0E9F6E"});
const collectionSaving = ref(false);
const collectionError = ref("");

const deleteCollectionDialog = ref(false);
const deleteCollectionTarget = ref<KnowledgeCollection | null>(null);
const deletePurge = ref(false);
const deleteCollectionSaving = ref(false);
const deleteCollectionError = ref("");

const nodeDialog = ref(false);
const nodeEditId = ref<string | null>(null);
const nodeForm = ref<{title: string; node_kind: NodeKind; parent_id: string}>({
  title: "",
  node_kind: "section",
  parent_id: "__root__",
});
const nodeSaving = ref(false);
const nodeError = ref("");

const nodeDeleteDialog = ref(false);
const nodeDeleteTarget = ref<KnowledgeNode | null>(null);
const nodeDeleteSaving = ref(false);
const nodeDeleteError = ref("");

const contentDialog = ref(false);
const contentEditId = ref<string | null>(null);
const contentForm = ref<{
  title: string;
  content_type: ContentType;
  description: string;
  body: string;
  body_format: "markdown" | "plain_text";
}>({
  title: "",
  content_type: "knowledge_point",
  description: "",
  body: "",
  body_format: "markdown",
});
const contentSaving = ref(false);
const contentFormError = ref("");

const attachDialog = ref(false);
const attachKeyword = ref("");
const attachResults = ref<ContentItem[]>([]);
const attachLoading = ref(false);
const attachSaving = ref(false);
const attachError = ref("");

const importDialog = ref(false);
const importText = ref("");
const importSaving = ref(false);
const importError = ref("");

const projectDialog = ref(false);
const projects = ref<ProjectItem[]>([]);
const projectLinks = ref<ProjectLinkItem[]>([]);
const projectLoading = ref(false);
const projectSaving = ref(false);
const projectError = ref("");
const newProjectId = ref("");

const resourceForm = ref<{type: "link" | "video" | "note"; title: string; url: string; description: string}>({
  type: "link",
  title: "",
  url: "",
  description: "",
});
const resourceSaving = ref(false);
const resourceFormError = ref("");
const mobileSideOpen = ref(false);

const tabs = [
  {value: "collections", label: "知识库"},
  {value: "questions", label: "题库"},
  {value: "artifacts", label: "成果档案"},
];

const statusOptions = [
  {value: "active", label: "进行中"},
  {value: "archived", label: "已归档"},
  {value: "all", label: "全部状态"},
];

const nodeKindOptions = [
  {value: "folder", label: "目录"},
  {value: "section", label: "小节"},
];

const resourceTypeOptions = [
  {value: "link", label: "链接"},
  {value: "video", label: "视频"},
  {value: "note", label: "笔记"},
];

const sourceLabels: Record<string, string> = {
  manual: "手动创建",
  import: "目录导入",
  ai_confirmed: "AI 确认",
};

const resourceTypeLabels: Record<ResourceType, string> = {
  link: "链接",
  video: "视频",
  note: "笔记",
  file: "文件",
};

interface FlatNode {
  node: KnowledgeNode;
  depth: number;
}

function flatten(nodes: KnowledgeNode[], depth = 0): FlatNode[] {
  const result: FlatNode[] = [];
  for (const node of nodes) {
    result.push({node, depth});
    result.push(...flatten(node.children, depth + 1));
  }
  return result;
}

const flatNodes = computed(() => flatten(tree.value));
const selectedNode = computed(
  () => flatNodes.value.find((entry) => entry.node.id === selectedNodeId.value)?.node ?? null,
);
const parentOptions = computed(() => {
  const excluded = nodeEditId.value ? subtreeIds(nodeEditId.value) : new Set<string>();
  const options = flatten(tree.value)
    .filter((entry) => !excluded.has(entry.node.id))
    .map((entry) => ({
      value: entry.node.id,
      label: "　".repeat(entry.depth) + entry.node.title,
    }));
  return [{value: "__root__", label: "（根级）"}, ...options];
});
const filteredTree = computed(() => filterTree(tree.value, treeKeyword.value.trim().toLowerCase()));
const availableProjects = computed(() =>
  projects.value.filter((project) => !projectLinks.value.some((link) => link.project_id === project.id)),
);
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

function subtreeIds(nodeId: string): Set<string> {
  const ids = new Set<string>();
  const collect = (nodes: KnowledgeNode[]): void => {
    for (const node of nodes) {
      if (node.id === nodeId) {
        const mark = (items: KnowledgeNode[]): void => {
          for (const item of items) {
            ids.add(item.id);
            mark(item.children);
          }
        };
        mark([node]);
        return;
      }
      collect(node.children);
    }
  };
  collect(tree.value);
  return ids;
}

function filterTree(nodes: KnowledgeNode[], query: string): KnowledgeNode[] {
  if (!query) return nodes;
  return nodes
    .map((node) => ({...node, children: filterTree(node.children, query)}))
    .filter((node) => node.title.toLowerCase().includes(query) || node.children.length > 0);
}

function nodePath(node: KnowledgeNode | null): string {
  if (!node) return "";
  const parts: string[] = [];
  let current: KnowledgeNode | null = node;
  const guard = new Set<string>();
  while (current && !guard.has(current.id)) {
    guard.add(current.id);
    parts.unshift(current.title);
    current =
      current.parent_id === null
        ? null
        : (flatNodes.value.find((entry) => entry.node.id === current?.parent_id)?.node ?? null);
  }
  return parts.join(" / ");
}

function formatDate(value: string): string {
  return new Date(value).toLocaleDateString("zh-CN");
}

function contentTypeLabel(type: ContentType): string {
  return CONTENT_TYPE_LABELS[type];
}

async function loadCollections(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const status = statusFilter.value === "all" ? "all" : (statusFilter.value as "active" | "archived");
    const data = await fetchCollections({
      page: 1,
      page_size: 100,
      status,
      q: keyword.value.trim() || undefined,
    });
    collections.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function loadAssets(): Promise<void> {
  assetsLoading.value = true;
  try {
    const [questionData, artifactData] = await Promise.all([
      fetchQuestions({page: 1, page_size: 100}),
      fetchArtifacts({page: 1, page_size: 100}),
    ]);
    questions.value = questionData.items;
    artifacts.value = artifactData.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    assetsLoading.value = false;
  }
}

async function reloadWorkspace(): Promise<void> {
  const collectionId = selectedCollectionId.value;
  if (!collectionId) return;
  treeLoading.value = true;
  treeError.value = "";
  try {
    const [treeData, collection] = await Promise.all([
      fetchNodeTree(collectionId),
      fetchCollection(collectionId),
    ]);
    tree.value = treeData.items;
    selectedCollection.value = collection;
    if (selectedNodeId.value && !flatNodes.value.some((entry) => entry.node.id === selectedNodeId.value)) {
      clearSelection();
    } else if (selectedNodeId.value) {
      await loadNodeDetail();
    }
  } catch (cause: unknown) {
    treeError.value = describeError(cause);
  } finally {
    treeLoading.value = false;
  }
}

async function openCollection(collection: KnowledgeCollection): Promise<void> {
  selectedCollectionId.value = collection.id;
  selectedCollection.value = collection;
  clearSelection();
  await reloadWorkspace();
}

function closeCollection(): void {
  selectedCollectionId.value = null;
  selectedCollection.value = null;
  tree.value = [];
  treeError.value = "";
  treeKeyword.value = "";
  clearSelection();
}

function clearSelection(): void {
  selectedNodeId.value = null;
  contentDetail.value = null;
  resources.value = [];
  resourceError.value = "";
  mobileSideOpen.value = false;
}

async function selectNode(node: KnowledgeNode): Promise<void> {
  selectedNodeId.value = node.id;
  if (window.matchMedia("(max-width: 900px)").matches) {
    mobileSideOpen.value = true;
  }
  await loadNodeDetail();
}

async function loadNodeDetail(): Promise<void> {
  const node = selectedNode.value;
  if (!node) {
    contentDetail.value = null;
    resources.value = [];
    return;
  }
  contentLoading.value = true;
  contentError.value = "";
  resourceLoading.value = true;
  resourceError.value = "";
  try {
    if (node.content) {
      contentDetail.value = await fetchContent(node.content.id);
    } else {
      contentDetail.value = null;
    }
  } catch (cause: unknown) {
    contentError.value = describeError(cause);
  } finally {
    contentLoading.value = false;
  }
  try {
    const data = await fetchNodeResources(node.id);
    resources.value = data.items;
  } catch (cause: unknown) {
    resourceError.value = describeError(cause);
  } finally {
    resourceLoading.value = false;
  }
}

function openCreateCollection(): void {
  collectionEditId.value = null;
  collectionForm.value = {name: "", description: "", cover_color: "#0E9F6E"};
  collectionError.value = "";
  collectionDialog.value = true;
}

function openEditCollection(): void {
  const collection = selectedCollection.value;
  if (!collection) return;
  collectionEditId.value = collection.id;
  collectionForm.value = {
    name: collection.name,
    description: collection.description ?? "",
    cover_color: collection.cover_color ?? "#0E9F6E",
  };
  collectionError.value = "";
  collectionDialog.value = true;
}

async function submitCollection(): Promise<void> {
  if (collectionSaving.value) return;
  if (!collectionForm.value.name.trim()) {
    collectionError.value = "请输入知识库名称";
    return;
  }
  collectionSaving.value = true;
  collectionError.value = "";
  try {
    const payload = {
      name: collectionForm.value.name.trim(),
      description: collectionForm.value.description.trim() || null,
      cover_color: collectionForm.value.cover_color.trim() || null,
    };
    if (collectionEditId.value) {
      await updateCollection(collectionEditId.value, payload);
      showLrToast("知识库已更新");
    } else {
      const created = await createCollection(payload);
      showLrToast("知识库已创建");
      await openCollection(created);
    }
    collectionDialog.value = false;
    await loadCollections();
  } catch (cause: unknown) {
    collectionError.value = describeError(cause);
  } finally {
    collectionSaving.value = false;
  }
}

function openDeleteCollection(collection: KnowledgeCollection): void {
  deleteCollectionTarget.value = collection;
  deletePurge.value = false;
  deleteCollectionError.value = "";
  deleteCollectionDialog.value = true;
}

async function submitDeleteCollection(): Promise<void> {
  const target = deleteCollectionTarget.value;
  if (!target || deleteCollectionSaving.value) return;
  deleteCollectionSaving.value = true;
  deleteCollectionError.value = "";
  try {
    await deleteCollection(target.id, deletePurge.value);
    showLrToast(deletePurge.value ? "知识库已彻底删除" : "知识库已归档");
    if (selectedCollectionId.value === target.id) closeCollection();
    deleteCollectionDialog.value = false;
    await loadCollections();
  } catch (cause: unknown) {
    deleteCollectionError.value = describeError(cause);
  } finally {
    deleteCollectionSaving.value = false;
  }
}

async function restoreCollection(collection: KnowledgeCollection): Promise<void> {
  try {
    await updateCollection(collection.id, {status: "active"});
    showLrToast("知识库已恢复");
    await loadCollections();
  } catch (cause: unknown) {
    showLrToast(describeError(cause));
  }
}

function openCreateNode(kind: NodeKind, parentId: string | null = selectedNodeId.value): void {
  nodeEditId.value = null;
  nodeForm.value = {title: "", node_kind: kind, parent_id: parentId ?? "__root__"};
  nodeError.value = "";
  nodeDialog.value = true;
}

function openEditNode(): void {
  const node = selectedNode.value;
  if (!node) return;
  nodeEditId.value = node.id;
  nodeForm.value = {
    title: node.title,
    node_kind: node.node_kind,
    parent_id: node.parent_id ?? "__root__",
  };
  nodeError.value = "";
  nodeDialog.value = true;
}

async function submitNode(): Promise<void> {
  if (nodeSaving.value) return;
  const collectionId = selectedCollectionId.value;
  if (!collectionId) return;
  if (!nodeForm.value.title.trim()) {
    nodeError.value = "请输入节点名称";
    return;
  }
  nodeSaving.value = true;
  nodeError.value = "";
  try {
    const parentId = nodeForm.value.parent_id === "__root__" ? null : nodeForm.value.parent_id;
    if (nodeEditId.value) {
      await updateNode(nodeEditId.value, {
        title: nodeForm.value.title.trim(),
        node_kind: nodeForm.value.node_kind,
        parent_id: parentId,
      });
      showLrToast("目录节点已更新");
    } else {
      await createNode(collectionId, {
        title: nodeForm.value.title.trim(),
        node_kind: nodeForm.value.node_kind,
        parent_id: parentId,
      });
      showLrToast("目录节点已创建");
    }
    nodeDialog.value = false;
    await reloadWorkspace();
  } catch (cause: unknown) {
    nodeError.value = describeError(cause);
  } finally {
    nodeSaving.value = false;
  }
}

function openDeleteNode(): void {
  if (!selectedNode.value) return;
  nodeDeleteTarget.value = selectedNode.value;
  nodeDeleteError.value = "";
  nodeDeleteDialog.value = true;
}

async function submitDeleteNode(): Promise<void> {
  const target = nodeDeleteTarget.value;
  if (!target || nodeDeleteSaving.value) return;
  nodeDeleteSaving.value = true;
  nodeDeleteError.value = "";
  try {
    await deleteNode(target.id);
    showLrToast("目录节点已删除，学习文档仍保留在资产库");
    nodeDeleteDialog.value = false;
    if (selectedNodeId.value === target.id) clearSelection();
    await reloadWorkspace();
  } catch (cause: unknown) {
    nodeDeleteError.value = describeError(cause);
  } finally {
    nodeDeleteSaving.value = false;
  }
}

function openCreateContent(): void {
  contentEditId.value = null;
  contentForm.value = {
    title: "",
    content_type: "knowledge_point",
    description: "",
    body: "",
    body_format: "markdown",
  };
  contentFormError.value = "";
  contentDialog.value = true;
}

function openEditContent(): void {
  if (!contentDetail.value) return;
  contentEditId.value = contentDetail.value.id;
  contentForm.value = {
    title: contentDetail.value.title,
    content_type: contentDetail.value.content_type,
    description: contentDetail.value.description ?? "",
    body: contentDetail.value.body ?? "",
    body_format: contentDetail.value.body_format,
  };
  contentFormError.value = "";
  contentDialog.value = true;
}

async function submitContent(): Promise<void> {
  if (contentSaving.value) return;
  const node = selectedNode.value;
  if (!contentForm.value.title.trim()) {
    contentFormError.value = "请输入文档标题";
    return;
  }
  contentSaving.value = true;
  contentFormError.value = "";
  try {
    const common = {
      title: contentForm.value.title.trim(),
      description: contentForm.value.description.trim() || null,
      body: contentForm.value.body.trim() || null,
      body_format: contentForm.value.body_format,
    };
    if (contentEditId.value) {
      await updateContent(contentEditId.value, {
        title: common.title,
        description: common.description,
        body: common.body,
        body_format: common.body_format,
      });
      showLrToast("学习文档已保存");
    } else if (node) {
      await createNodeContent(node.id, {
        ...common,
        content_type: contentForm.value.content_type,
      });
      showLrToast("学习文档已创建并挂载");
    }
    contentDialog.value = false;
    await reloadWorkspace();
  } catch (cause: unknown) {
    contentFormError.value = describeError(cause);
  } finally {
    contentSaving.value = false;
  }
}

async function detachContent(): Promise<void> {
  const node = selectedNode.value;
  if (!node) return;
  try {
    await detachNodeContent(node.id);
    showLrToast("已从目录解除挂载，学习文档仍保留");
    await reloadWorkspace();
  } catch (cause: unknown) {
    showLrToast(describeError(cause));
  }
}

async function openAttachDialog(): Promise<void> {
  attachDialog.value = true;
  attachKeyword.value = "";
  await searchAttach();
}

async function searchAttach(): Promise<void> {
  attachLoading.value = true;
  attachError.value = "";
  try {
    const data = await fetchContents({
      page: 1,
      page_size: 30,
      status: "active",
      q: attachKeyword.value.trim() || undefined,
    });
    attachResults.value = data.items;
  } catch (cause: unknown) {
    attachError.value = describeError(cause);
  } finally {
    attachLoading.value = false;
  }
}

async function chooseAttach(item: ContentItem): Promise<void> {
  const node = selectedNode.value;
  if (!node || attachSaving.value) return;
  attachSaving.value = true;
  attachError.value = "";
  try {
    await attachNodeContent(node.id, item.id);
    attachDialog.value = false;
    showLrToast("已关联学习文档");
    await reloadWorkspace();
  } catch (cause: unknown) {
    attachError.value = describeError(cause);
  } finally {
    attachSaving.value = false;
  }
}

function openImportDialog(): void {
  importText.value = "";
  importError.value = "";
  importDialog.value = true;
}

function parseImportLines(text: string): {title: string; level: number}[] {
  const result: {title: string; level: number}[] = [];
  for (const raw of text.split(/\r?\n/)) {
    if (!raw.trim()) continue;
    const normalized = raw.replace(/\t/g, "  ");
    const leading = normalized.length - normalized.trimStart().length;
    const title = normalized.trim().replace(/^[-*#]+\s*/, "").trim();
    if (!title) continue;
    result.push({title, level: Math.floor(leading / 2)});
  }
  return result;
}

async function submitImport(): Promise<void> {
  const collectionId = selectedCollectionId.value;
  if (!collectionId || importSaving.value) return;
  const lines = parseImportLines(importText.value);
  if (lines.length === 0) {
    importError.value = "请输入至少一行目录名称";
    return;
  }
  importSaving.value = true;
  importError.value = "";
  const stack: {level: number; id: string}[] = [];
  let imported = 0;
  try {
    for (const line of lines) {
      while (stack.length > 0 && stack[stack.length - 1]!.level >= line.level) {
        stack.pop();
      }
      const parentId = stack.length > 0 ? stack[stack.length - 1]!.id : null;
      const created = await createNode(collectionId, {
        title: line.title,
        node_kind: "section",
        parent_id: parentId,
      });
      stack.push({level: Math.min(line.level, stack.length), id: created.id});
      imported += 1;
    }
    importDialog.value = false;
    showLrToast(`已导入 ${imported} 个目录节点`);
    await reloadWorkspace();
  } catch (cause: unknown) {
    importError.value = `已导入 ${imported} 项，随后失败：${describeError(cause)}`;
    await reloadWorkspace();
  } finally {
    importSaving.value = false;
  }
}

async function openProjectDialog(): Promise<void> {
  projectDialog.value = true;
  projectLoading.value = true;
  projectError.value = "";
  newProjectId.value = "";
  try {
    const collectionId = selectedCollectionId.value;
    if (!collectionId) return;
    const [projectData, linkData] = await Promise.all([
      fetchProjects({page: 1, page_size: 100}),
      fetchCollectionProjects(collectionId),
    ]);
    projects.value = projectData.items;
    projectLinks.value = linkData.items;
  } catch (cause: unknown) {
    projectError.value = describeError(cause);
  } finally {
    projectLoading.value = false;
  }
}

async function addProjectLink(): Promise<void> {
  const collectionId = selectedCollectionId.value;
  if (!collectionId || !newProjectId.value || projectSaving.value) return;
  projectSaving.value = true;
  projectError.value = "";
  try {
    await linkCollectionProject(collectionId, newProjectId.value);
    newProjectId.value = "";
    showLrToast("知识库已关联到项目，学习内容未复制");
    const data = await fetchCollectionProjects(collectionId);
    projectLinks.value = data.items;
  } catch (cause: unknown) {
    projectError.value = describeError(cause);
  } finally {
    projectSaving.value = false;
  }
}

async function removeProjectLink(link: ProjectLinkItem): Promise<void> {
  const collectionId = selectedCollectionId.value;
  if (!collectionId || projectSaving.value) return;
  projectSaving.value = true;
  projectError.value = "";
  try {
    await unlinkCollectionProject(collectionId, link.project_id);
    showLrToast("已解除项目关联，学习资产未被删除");
    const data = await fetchCollectionProjects(collectionId);
    projectLinks.value = data.items;
  } catch (cause: unknown) {
    projectError.value = describeError(cause);
  } finally {
    projectSaving.value = false;
  }
}

async function addResource(): Promise<void> {
  const node = selectedNode.value;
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
    resourceForm.value = {type: "link", title: "", url: "", description: ""};
    showLrToast("学习资料已添加");
    await loadNodeDetail();
  } catch (cause: unknown) {
    resourceFormError.value = describeError(cause);
  } finally {
    resourceSaving.value = false;
  }
}

async function onUploadFile(event: Event): Promise<void> {
  const node = selectedNode.value;
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!node || !file) return;
  resourceSaving.value = true;
  resourceFormError.value = "";
  try {
    await uploadResource(node.id, file, resourceForm.value.title || file.name);
    input.value = "";
    showLrToast("文件资料已上传");
    await loadNodeDetail();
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
    await loadNodeDetail();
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

onMounted(async () => {
  await Promise.all([loadCollections(), loadAssets()]);
});
</script>

<template>
  <div class="lr-page kb-page">
    <LrPageHeader
      eyebrow="学习资产"
      :title="selectedCollection ? selectedCollection.name : '知识库'"
      :description="selectedCollection
        ? '多级目录组织知识，小节承载学习文档，文件与链接作为资料。'
        : '先管理知识库，再进入目录组织学习内容；关联项目不复制资产。'"
    >
      <template #actions>
        <template v-if="selectedCollection">
          <LrButton variant="ghost" @click="closeCollection">← 返回知识库</LrButton>
          <LrButton variant="secondary" @click="openCreateNode('folder')">+ 新建目录</LrButton>
          <LrButton variant="secondary" @click="openCreateNode('section')">+ 新建小节</LrButton>
          <LrButton variant="secondary" @click="openImportDialog">导入目录</LrButton>
          <LrButton variant="secondary" @click="openProjectDialog">关联项目</LrButton>
          <LrButton variant="ghost" @click="openEditCollection">编辑</LrButton>
        </template>
        <LrButton v-else variant="primary" @click="openCreateCollection">+ 新建知识库</LrButton>
      </template>
    </LrPageHeader>

    <LrErrorState v-if="error" :message="error" @retry="loadCollections"/>

    <!-- 知识库列表 -->
    <template v-else-if="!selectedCollection">
      <LrCard padding="lg">
        <div class="assets-toolbar">
          <LrTabs :tabs="tabs" :model-value="tab" aria-label="学习资产分区" @update="tab = $event"/>
          <div class="assets-filters">
            <LrSearchField :model-value="keyword" placeholder="搜索知识库、题目或成果" @update="keyword = $event" @submit="loadCollections"/>
            <LrSelect
              v-if="tab === 'collections'"
              id="kb-status-filter"
              :model-value="statusFilter"
              :options="statusOptions"
              @update="statusFilter = $event; loadCollections()"
            />
          </div>
        </div>
      </LrCard>

      <div v-if="loading || assetsLoading" class="assets-loading">
        <LrSkeleton :height="88" width="100%"/>
        <LrSkeleton :height="88" width="100%"/>
      </div>

      <template v-else-if="tab === 'collections'">
        <LrEmptyState
          v-if="collections.length === 0"
          title="还没有知识库"
          description="知识库是学习内容的顶层容器；创建后可按学科、章节、小节继续组织。"
        >
          <template #actions>
            <LrButton variant="primary" @click="openCreateCollection">新建知识库</LrButton>
          </template>
        </LrEmptyState>
        <div v-else class="kb-grid-cards">
          <article v-for="collection in collections" :key="collection.id" class="kb-card">
            <div class="kb-card__top">
              <span class="kb-card__color" :style="{background: collection.cover_color || 'var(--lr-brand)'}"/>
              <div class="kb-card__copy">
                <h2>{{ collection.name }}</h2>
                <p v-if="collection.description">{{ collection.description }}</p>
                <p v-else class="kb-muted">未填写说明</p>
              </div>
              <LrBadge :tone="collection.status === 'active' ? 'success' : 'neutral'">
                {{ collection.status === "active" ? "进行中" : "已归档" }}
              </LrBadge>
            </div>
            <div class="kb-card__meta">
              <span>{{ collection.node_count }} 个目录节点</span>
              <span>{{ collection.content_count }} 份学习文档</span>
              <span>{{ sourceLabels[collection.source] ?? collection.source }}</span>
              <span>更新于 {{ formatDate(collection.updated_at) }}</span>
            </div>
            <div class="kb-card__actions">
              <LrButton variant="primary" size="sm" @click="openCollection(collection)">打开</LrButton>
              <LrButton variant="ghost" size="sm" @click="openDeleteCollection(collection)">归档/删除</LrButton>
              <LrButton
                v-if="collection.status === 'archived'"
                variant="secondary"
                size="sm"
                @click="restoreCollection(collection)"
              >
                恢复
              </LrButton>
            </div>
          </article>
        </div>
      </template>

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
            <span class="asset-badge">{{ item.artifact_type }}</span>
            <p>{{ item.link_count }} 个关联 · {{ item.content_count }} 个内容</p>
          </li>
        </ul>
      </LrCard>
    </template>

    <!-- 知识库工作空间 -->
    <template v-else>
      <LrErrorState v-if="treeError" :message="treeError" @retry="reloadWorkspace"/>
      <div v-else class="kb-workspace">
        <aside class="kb-tree-pane">
          <LrCard padding="lg">
            <div class="pane-head">
              <h2>目录</h2>
              <span>{{ tree.length }} 个根节点</span>
            </div>
            <LrSearchField v-model="treeKeyword" placeholder="筛选目录" aria-label="筛选目录"/>
            <div v-if="treeLoading" class="assets-loading">
              <LrSkeleton :height="34" width="100%"/>
              <LrSkeleton :height="34" width="100%"/>
            </div>
            <LrEmptyState
              v-else-if="filteredTree.length === 0"
              :title="treeKeyword ? '没有匹配的目录' : '还没有目录'"
              :description="treeKeyword ? '换个关键词试试。' : '先新建目录或导入目录结构，再把学习文档挂到小节。'"
              compact
            >
              <template #actions>
                <LrButton v-if="!treeKeyword" variant="primary" size="sm" @click="openCreateNode('folder')">
                  新建目录
                </LrButton>
              </template>
            </LrEmptyState>
            <KnowledgeNodeTree
              v-else
              :nodes="filteredTree"
              :selected-id="selectedNodeId"
              @select="selectNode"
            />
          </LrCard>
        </aside>

        <section class="kb-main-pane">
          <LrCard padding="lg">
            <LrEmptyState
              v-if="!selectedNode"
              title="从左侧选择一个目录或小节"
              description="目录负责组织，小节承载学习文档；右侧可管理资料与项目关联。"
              compact
            />
            <template v-else>
              <div class="node-head">
                <div>
                  <p class="kb-eyebrow">{{ nodePath(selectedNode) }}</p>
                  <h2>{{ selectedNode.title }}</h2>
                  <p class="kb-muted">
                    {{ selectedNode.node_kind === "folder" ? "目录节点" : "小节节点" }}
                    · 更新于 {{ formatDate(selectedNode.updated_at) }}
                  </p>
                </div>
                <div class="node-actions">
                  <LrButton class="kb-side-toggle" variant="secondary" size="sm" @click="mobileSideOpen = true">
                    资料与关联
                  </LrButton>
                  <LrButton variant="secondary" size="sm" @click="openEditNode">重命名/移动</LrButton>
                  <LrButton variant="ghost" size="sm" @click="openCreateNode('section', selectedNode.id)">
                    + 子节点
                  </LrButton>
                  <LrButton variant="danger" size="sm" @click="openDeleteNode">删除节点</LrButton>
                </div>
              </div>

              <div v-if="contentLoading" class="assets-loading">
                <LrSkeleton :height="20" width="40%"/>
                <LrSkeleton :height="120" width="100%"/>
              </div>
              <LrErrorState v-else-if="contentError" :message="contentError" @retry="loadNodeDetail"/>

              <template v-else-if="contentDetail">
                <div class="content-head">
                  <div>
                    <h3>{{ contentDetail.title }}</h3>
                    <p class="kb-muted">
                      {{ contentTypeLabel(contentDetail.content_type) }} ·
                      {{ contentDetail.status === "active" ? "有效" : "已归档" }}
                      · {{ contentDetail.body_format === "markdown" ? "Markdown" : "纯文本" }}
                    </p>
                    <p v-if="contentDetail.description" class="content-desc">{{ contentDetail.description }}</p>
                  </div>
                  <div class="node-actions">
                    <LrButton variant="secondary" size="sm" @click="openEditContent">编辑文档</LrButton>
                    <LrButton variant="ghost" size="sm" @click="detachContent">解除挂载</LrButton>
                  </div>
                </div>
                <pre v-if="contentDetail.body" class="kb-body">{{ contentDetail.body }}</pre>
                <p v-else class="kb-muted">这份文档还没有正文，点击“编辑文档”开始记录。</p>
              </template>

              <LrEmptyState
                v-else
                title="这个小节还没有学习文档"
                description="学习文档可编辑、可关联任务与项目，不会被当作附件。"
                compact
              >
                <template #actions>
                  <LrButton variant="primary" size="sm" @click="openCreateContent">新建学习文档</LrButton>
                  <LrButton variant="secondary" size="sm" @click="openAttachDialog">关联已有内容</LrButton>
                </template>
              </LrEmptyState>
            </template>
          </LrCard>
        </section>

        <button
          v-if="mobileSideOpen"
          class="kb-side-backdrop"
          type="button"
          aria-label="关闭资料与关联"
          @click="mobileSideOpen = false"
        />
        <aside :class="['kb-side-pane', {'kb-side-pane--open': mobileSideOpen}]">
          <button class="kb-side-close" type="button" aria-label="关闭" @click="mobileSideOpen = false">×</button>
          <LrCard padding="lg">
            <div class="pane-head">
              <h2>资料与关联</h2>
              <span v-if="selectedNode">{{ resources.length }} 份</span>
            </div>
            <template v-if="selectedNode">
              <LrEmptyState
                v-if="!selectedNode.content"
                title="先挂载学习文档"
                description="资料可以挂在没有正文的小节上；但要让小节参与学习与评价，需要先挂载学习文档。"
                compact
              />
              <p class="kb-muted">
                资源是学习的辅助材料，与学习文档分开管理。
              </p>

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

              <div v-if="resourceLoading" class="assets-loading">
                <LrSkeleton :height="30" width="100%"/>
                <LrSkeleton :height="30" width="100%"/>
              </div>
              <LrErrorState v-else-if="resourceError" :message="resourceError" @retry="loadNodeDetail"/>
              <ul v-else-if="resources.length > 0" class="resource-list">
                <li v-for="resource in resources" :key="resource.id">
                  <div class="resource-row">
                    <LrBadge tone="info">{{ resourceTypeLabels[resource.resource_type] }}</LrBadge>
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

              <div class="side-footer">
                <LrButton variant="secondary" size="sm" @click="openProjectDialog">管理项目关联</LrButton>
              </div>
            </template>
            <LrEmptyState
              v-else
              title="选择小节后管理资料"
              description="资料按小节归档；项目关联在知识库层级维护。"
              compact
            />
          </LrCard>
        </aside>
      </div>
    </template>

    <!-- 新建/编辑知识库 -->
    <LrDialog
      :open="collectionDialog"
      :title="collectionEditId ? '编辑知识库' : '新建知识库'"
      description="知识库是学习内容的顶层容器，可以包含任意层级的目录与小节。"
      :prevent-close="collectionSaving"
      :confirm-label="collectionEditId ? '保存' : '创建知识库'"
      @close="collectionDialog = false"
      @confirm="submitCollection"
    >
      <div class="form-stack">
        <LrInput id="collection-name" v-model="collectionForm.name" label="知识库名称" required placeholder="例如：408 计算机专业基础知识"/>
        <label class="lr-field">
          <span class="lr-field__label">说明</span>
          <textarea v-model="collectionForm.description" class="kb-textarea" rows="3" placeholder="这个知识库覆盖什么范围"/>
        </label>
        <LrInput id="collection-color" v-model="collectionForm.cover_color" label="标识色" placeholder="#0E9F6E"/>
        <p v-if="collectionError" class="form-error" role="alert">{{ collectionError }}</p>
      </div>
    </LrDialog>

    <!-- 归档/删除知识库 -->
    <LrDialog
      :open="deleteCollectionDialog"
      :title="deletePurge ? '彻底删除知识库' : '归档知识库'"
      :description="deleteCollectionTarget ? `目标：${deleteCollectionTarget.name}` : ''"
      :prevent-close="deleteCollectionSaving"
      :confirm-label="deletePurge ? '彻底删除' : '归档'"
      :danger="deletePurge"
      @close="deleteCollectionDialog = false"
      @confirm="submitDeleteCollection"
    >
      <div class="form-stack">
        <p class="kb-muted">归档可恢复；彻底删除会移除目录与资料，但不会删除已挂载的学习内容资产。</p>
        <label class="check-row">
          <input v-model="deletePurge" type="checkbox">
          <span>我确认彻底删除（仍关联项目时会被拒绝）</span>
        </label>
        <p v-if="deleteCollectionError" class="form-error" role="alert">{{ deleteCollectionError }}</p>
      </div>
    </LrDialog>

    <!-- 新建/编辑目录节点 -->
    <LrDialog
      :open="nodeDialog"
      :title="nodeEditId ? '编辑目录节点' : '新建目录节点'"
      description="目录负责组织知识，小节可以挂载一份学习文档。"
      :prevent-close="nodeSaving"
      :confirm-label="nodeEditId ? '保存' : '创建节点'"
      @close="nodeDialog = false"
      @confirm="submitNode"
    >
      <div class="form-stack">
        <LrInput id="node-title" v-model="nodeForm.title" label="节点名称" required placeholder="例如：第一章 计算机组成原理"/>
        <LrSelect
          id="node-kind"
          :model-value="nodeForm.node_kind"
          label="节点类型"
          :options="nodeKindOptions"
          @update="nodeForm.node_kind = $event as NodeKind"
        />
        <LrSelect
          id="node-parent"
          v-model="nodeForm.parent_id"
          label="上级节点"
          :options="parentOptions"
        />
        <p v-if="nodeError" class="form-error" role="alert">{{ nodeError }}</p>
      </div>
    </LrDialog>

    <!-- 删除节点 -->
    <LrDialog
      :open="nodeDeleteDialog"
      title="删除目录节点"
      :description="nodeDeleteTarget ? `目标：${nodeDeleteTarget.title}` : ''"
      :prevent-close="nodeDeleteSaving"
      confirm-label="删除节点"
      danger
      @close="nodeDeleteDialog = false"
      @confirm="submitDeleteNode"
    >
      <div class="form-stack">
        <p class="kb-muted">子节点会一起删除；已挂载的学习文档与资料不会被删除，只会解除与目录的位置关系。</p>
        <p v-if="nodeDeleteError" class="form-error" role="alert">{{ nodeDeleteError }}</p>
      </div>
    </LrDialog>

    <!-- 新建/编辑学习文档 -->
    <LrDialog
      :open="contentDialog"
      :title="contentEditId ? '编辑学习文档' : '新建学习文档'"
      description="学习文档是可复用的学习内容，不是附件。"
      width="640px"
      :prevent-close="contentSaving"
      :confirm-label="contentEditId ? '保存文档' : '创建并挂载'"
      @close="contentDialog = false"
      @confirm="submitContent"
    >
      <div class="form-stack">
        <LrInput id="content-title" v-model="contentForm.title" label="文档标题" required placeholder="例如：Rust 所有权规则"/>
        <LrSelect
          v-if="!contentEditId"
          id="content-type"
          :model-value="contentForm.content_type"
          label="内容类型"
          :options="CONTENT_TYPE_OPTIONS"
          @update="contentForm.content_type = $event as ContentType"
        />
        <label class="lr-field">
          <span class="lr-field__label">说明</span>
          <textarea v-model="contentForm.description" class="kb-textarea" rows="2" placeholder="可选说明"/>
        </label>
        <label class="lr-field">
          <span class="lr-field__label">正文（Markdown 源文本）</span>
          <textarea v-model="contentForm.body" class="kb-textarea" rows="12" placeholder="记录学习内容"/>
        </label>
        <LrSelect
          id="content-format"
          :model-value="contentForm.body_format"
          label="正文格式"
          :options="[{value: 'markdown', label: 'Markdown'}, {value: 'plain_text', label: '纯文本'}]"
          @update="contentForm.body_format = $event as 'markdown' | 'plain_text'"
        />
        <p v-if="contentFormError" class="form-error" role="alert">{{ contentFormError }}</p>
      </div>
    </LrDialog>

    <!-- 关联已有内容 -->
    <LrDialog
      :open="attachDialog"
      title="关联已有学习内容"
      description="关联复用同一份资产，不复制内容；它会替换该节点当前挂载的文档。"
      width="640px"
      :prevent-close="attachSaving"
      @close="attachDialog = false"
    >
      <div class="form-stack">
        <div class="attach-search">
          <LrSearchField v-model="attachKeyword" placeholder="按标题搜索学习内容" @submit="searchAttach"/>
          <LrButton variant="secondary" :loading="attachLoading" @click="searchAttach">搜索</LrButton>
        </div>
        <LrErrorState v-if="attachError" :message="attachError"/>
        <LrEmptyState v-else-if="!attachLoading && attachResults.length === 0" title="没有匹配的学习内容" description="可以先用“新建学习文档”创建。" compact/>
        <ul v-else class="attach-list">
          <li v-for="item in attachResults" :key="item.id">
            <div>
              <strong>{{ item.title }}</strong>
              <p class="kb-muted">{{ contentTypeLabel(item.content_type) }} · 更新于 {{ formatDate(item.updated_at) }}</p>
            </div>
            <LrButton variant="secondary" size="sm" :disabled="attachSaving" @click="chooseAttach(item)">关联</LrButton>
          </li>
        </ul>
      </div>
      <template #footer>
        <LrButton variant="ghost" @click="attachDialog = false">关闭</LrButton>
      </template>
    </LrDialog>

    <!-- 导入目录 -->
    <LrDialog
      :open="importDialog"
      title="导入目录结构"
      description="每行一个节点；用 2 个空格或 Tab 表示下一级。只创建目录与层级，不伪造讲解内容。"
      width="640px"
      :prevent-close="importSaving"
      confirm-label="导入目录"
      @close="importDialog = false"
      @confirm="submitImport"
    >
      <div class="form-stack">
        <label class="lr-field">
          <span class="lr-field__label">目录文本</span>
          <textarea
            v-model="importText"
            class="kb-textarea"
            rows="12"
            placeholder="第一章 计算机组成原理&#10;  1.1 数据表示&#10;  1.2 运算器&#10;第二章 操作系统"
          />
        </label>
        <p v-if="importError" class="form-error" role="alert">{{ importError }}</p>
      </div>
    </LrDialog>

    <!-- 项目关联 -->
    <LrDialog
      :open="projectDialog"
      title="关联项目"
      description="知识库可整体关联到项目；关联不复制内容，项目级目标掌握等级仍由项目独立设置。"
      width="640px"
      :prevent-close="projectSaving"
      @close="projectDialog = false"
    >
      <div class="form-stack">
        <LrErrorState v-if="projectError" :message="projectError"/>
        <div v-else-if="projectLoading" class="assets-loading">
          <LrSkeleton :height="32" width="100%"/>
          <LrSkeleton :height="32" width="100%"/>
        </div>
        <template v-else>
          <div class="attach-search">
            <LrSelect
              id="project-link-select"
              :model-value="newProjectId"
              label="选择项目"
              placeholder="选择要关联的项目"
              :options="availableProjects.map((project) => ({value: project.id, label: project.name}))"
              @update="newProjectId = $event"
            />
            <LrButton variant="secondary" :loading="projectSaving" :disabled="!newProjectId" @click="addProjectLink">
              关联
            </LrButton>
          </div>
          <ul v-if="projectLinks.length > 0" class="attach-list">
            <li v-for="link in projectLinks" :key="link.project_id">
              <div>
                <strong>{{ link.project_name }}</strong>
                <p class="kb-muted">关联于 {{ formatDate(link.linked_at) }}</p>
              </div>
              <LrButton variant="ghost" size="sm" :disabled="projectSaving" @click="removeProjectLink(link)">解除</LrButton>
            </li>
          </ul>
          <p v-else class="kb-muted">还没有关联项目。</p>
        </template>
      </div>
      <template #footer>
        <LrButton variant="ghost" @click="projectDialog = false">关闭</LrButton>
      </template>
    </LrDialog>
  </div>
</template>

<style scoped>
.kb-page {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.assets-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.assets-filters {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.assets-loading {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-top: 14px;
}

.kb-grid-cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 16px;
}

.kb-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 18px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
}

.kb-card__top {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

.kb-card__color {
  width: 10px;
  min-height: 44px;
  flex-shrink: 0;
  border-radius: 999px;
}

.kb-card__copy {
  min-width: 0;
  flex: 1;
}

.kb-card__copy h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.kb-card__copy p {
  margin: 5px 0 0;
  font-size: var(--lr-text-sm);
  line-height: 1.6;
}

.kb-card__meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 14px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.kb-card__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: auto;
}

.kb-workspace {
  display: grid;
  grid-template-columns: 260px minmax(0, 1fr) 340px;
  align-items: start;
  gap: 16px;
}

.kb-tree-pane,
.kb-side-pane {
  position: sticky;
  top: 12px;
}

.kb-side-toggle,
.kb-side-close,
.kb-side-backdrop {
  display: none;
}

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

.kb-tree-pane :deep(.lr-search) {
  width: 100%;
  margin-bottom: 10px;
}

.node-head,
.content-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.node-head h2 {
  margin: 2px 0 4px;
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-size: var(--lr-text-xl);
  font-weight: 800;
}

.content-head {
  margin-bottom: 12px;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.content-head h3 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-md);
  font-weight: 700;
}

.node-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 6px;
}

.kb-eyebrow {
  margin: 0;
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-weight: 600;
}

.kb-muted {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
}

.content-desc {
  margin: 6px 0 0;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
}

.kb-body {
  overflow-x: auto;
  margin: 10px 0 0;
  padding: 14px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
  font-family: "DM Sans", "Noto Sans SC", monospace;
  font-size: var(--lr-text-sm);
  line-height: 1.7;
  white-space: pre-wrap;
  word-break: break-word;
}

.resource-form {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-top: 10px;
  padding-top: 10px;
  border-top: 1px solid var(--lr-border-soft);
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

.side-footer {
  margin-top: 14px;
  padding-top: 12px;
  border-top: 1px solid var(--lr-border-soft);
}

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

.attach-search {
  display: flex;
  align-items: flex-end;
  gap: 8px;
}

.attach-search :deep(.lr-search) {
  width: 100%;
}

.attach-search :deep(.lr-field) {
  flex: 1;
}

.attach-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.attach-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 9px 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.attach-list li:last-child {
  border-bottom: 0;
}

.attach-list strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
}

.check-row {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.group-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.group-head h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.group-head span {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.asset-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 8px 0 0;
  list-style: none;
}

.asset-list li {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 8px;
  padding: 10px 6px;
  border-bottom: 1px solid var(--lr-border-soft);
}

.asset-list li:last-child {
  border-bottom: 0;
}

.asset-list strong {
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  font-weight: 500;
}

.asset-list p {
  width: 100%;
  margin: 2px 0 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.asset-badge {
  padding: 2px 6px;
  border-radius: 4px;
  background: var(--lr-surface-muted);
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
}

@media (max-width: 1180px) {
  .kb-workspace {
    grid-template-columns: 240px minmax(0, 1fr);
  }

  .kb-side-pane {
    position: static;
    grid-column: 1 / -1;
  }
}

@media (max-width: 900px) {
  .kb-workspace {
    grid-template-columns: 1fr;
  }

  .kb-tree-pane {
    position: static;
  }

  .kb-side-pane {
    position: fixed;
    z-index: 220;
    top: 0;
    right: 0;
    bottom: 0;
    width: min(88vw, 360px);
    overflow-y: auto;
    padding: 12px;
    background: var(--lr-surface);
    box-shadow: -8px 0 30px rgb(44 44 42 / 12%);
    transform: translateX(105%);
    transition: transform var(--lr-transition);
  }

  .kb-side-pane--open {
    transform: translateX(0);
  }

  .kb-side-pane :deep(.lr-card) {
    box-shadow: none;
  }

  .kb-side-backdrop {
    position: fixed;
    z-index: 210;
    inset: 0;
    display: block;
    border: 0;
    background: rgb(44 44 42 / 30%);
  }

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

  .kb-side-toggle {
    display: inline-flex;
  }

  .node-head {
    flex-direction: column;
  }

  .node-actions {
    justify-content: flex-start;
  }
}
</style>