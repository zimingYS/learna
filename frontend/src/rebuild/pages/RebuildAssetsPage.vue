<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useRoute, useRouter} from "vue-router";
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
  deleteCollection,
  deleteNode,
  detachNodeContent,
  fetchCollection,
  fetchCollectionProjects,
  fetchCollections,
  fetchNodeResources,
  fetchNodeTree,
  linkCollectionProject,
  unlinkCollectionProject,
  updateCollection,
  updateNode,
  type KnowledgeCollection,
  type KnowledgeNode,
  type KnowledgeResource,
  type NodeKind,
  type ProjectLinkItem,
} from "../../api/knowledge";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {fetchQuestions, type QuestionSummary} from "../../api/question";
import {CONTENT_TYPE_LABELS, CONTENT_TYPE_OPTIONS} from "../../views/contents/contents-rules";
import KnowledgeCollectionGrid from "../components/KnowledgeCollectionGrid.vue";
import KnowledgeContentPane from "../components/KnowledgeContentPane.vue";
import KnowledgeNodeTree from "../components/KnowledgeNodeTree.vue";
import KnowledgeResourcePane from "../components/KnowledgeResourcePane.vue";
import KnowledgeUsageDialog from "../components/KnowledgeUsageDialog.vue";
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

const route = useRoute();
const router = useRouter();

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
const collectionProjects = ref<ProjectLinkItem[]>([]);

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


const mobileSideOpen = ref(false);
const usageOpen = ref(false);
const usageContentId = ref<string | null>(null);
const usageContentTitle = ref("");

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


interface FlatNode {
  node: KnowledgeNode;
  depth: number;
}

interface ImportPreviewNode {
  title: string;
  kind: NodeKind;
  children: ImportPreviewNode[];
}

interface ImportPreviewFlat {
  title: string;
  kind: NodeKind;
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
    .filter((entry) => entry.node.node_kind === "folder" && !excluded.has(entry.node.id))
    .map((entry) => ({
      value: entry.node.id,
      label: "　".repeat(entry.depth) + entry.node.title,
    }));
  return [{value: "__root__", label: "（根级）"}, ...options];
});
const filteredTree = computed(() => filterTree(tree.value, treeKeyword.value.trim().toLowerCase()));
const workspaceSummary = computed(() => {
  const folders = flatNodes.value.filter((entry) => entry.node.node_kind === "folder").length;
  const sections = flatNodes.value.filter((entry) => entry.node.node_kind === "section").length;
  return `${folders} 个目录 · ${sections} 个学习小节 · ${selectedCollection.value?.content_count ?? 0} 份学习文档 · 关联 ${collectionProjects.value.length} 个项目`;
});
const selectedNodeStats = computed(() => {
  const node = selectedNode.value;
  const children = node?.children ?? [];
  let descendantSections = 0;
  const countSections = (items: KnowledgeNode[]): void => {
    for (const item of items) {
      if (item.node_kind === "section") descendantSections += 1;
      countSections(item.children);
    }
  };
  countSections(children);
  return {
    directFolders: children.filter((item) => item.node_kind === "folder").length,
    directSections: children.filter((item) => item.node_kind === "section").length,
    descendantSections,
    projects: collectionProjects.value.length,
  };
});
const nodePathLabel = computed(() => {
  const collectionName = selectedCollection.value?.name ?? "知识库";
  return selectedNode.value ? `${collectionName} / ${nodePath(selectedNode.value)}` : collectionName;
});
const nodeParentLabel = computed(() => {
  if (nodeForm.value.parent_id === "__root__") return "根级";
  const parent = flatNodes.value.find((entry) => entry.node.id === nodeForm.value.parent_id)?.node;
  return parent?.title ?? "—";
});

const importPreview = computed(() => {
  const text = importText.value.trim();
  if (!text) {
    return {roots: [] as ImportPreviewNode[], flat: [] as ImportPreviewFlat[], folderCount: 0, sectionCount: 0, maxDepth: 0, error: ""};
  }
  try {
    let roots: ImportPreviewNode[];
    if (text.startsWith("[") || text.startsWith("{")) {
      const parsed: unknown = JSON.parse(text);
      const list = Array.isArray(parsed) ? parsed : [parsed];
      roots = list.map((item, index) => toImportNode(item, index));
    } else {
      roots = parseIndentedTree(text);
    }
    return summarizeImport(roots);
  } catch (cause: unknown) {
    return {
      roots: [] as ImportPreviewNode[],
      flat: [] as ImportPreviewFlat[],
      folderCount: 0,
      sectionCount: 0,
      maxDepth: 0,
      error: cause instanceof Error ? cause.message : "目录文本解析失败",
    };
  }
});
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
    const [treeData, collection, links] = await Promise.all([
      fetchNodeTree(collectionId),
      fetchCollection(collectionId),
      fetchCollectionProjects(collectionId),
    ]);
    tree.value = treeData.items;
    selectedCollection.value = collection;
    collectionProjects.value = links.items;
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
  collectionProjects.value = [];
  clearSelection();
  await reloadWorkspace();
}

function closeCollection(): void {
  selectedCollectionId.value = null;
  selectedCollection.value = null;
  tree.value = [];
  treeError.value = "";
  treeKeyword.value = "";
  collectionProjects.value = [];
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

function openCreateNode(kind: NodeKind, parentId: string | null = null): void {
  if (parentId) {
    const parent = flatNodes.value.find((entry) => entry.node.id === parentId)?.node;
    if (!parent || parent.node_kind !== "folder") {
      showLrToast("学习小节和子目录只能创建在目录下");
      return;
    }
  }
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
  const parentId = nodeForm.value.parent_id === "__root__" ? null : nodeForm.value.parent_id;
  if (parentId) {
    const parent = flatNodes.value.find((entry) => entry.node.id === parentId)?.node;
    if (!parent || parent.node_kind !== "folder") {
      nodeError.value = "学习小节和子目录只能创建在目录下";
      return;
    }
  }
  nodeSaving.value = true;
  nodeError.value = "";
  try {
    let created: KnowledgeNode | null = null;
    if (nodeEditId.value) {
      await updateNode(nodeEditId.value, {
        title: nodeForm.value.title.trim(),
        node_kind: nodeForm.value.node_kind,
        parent_id: parentId,
      });
      showLrToast("目录节点已更新");
    } else {
      created = await createNode(collectionId, {
        title: nodeForm.value.title.trim(),
        node_kind: nodeForm.value.node_kind,
        parent_id: parentId,
      });
      showLrToast(created.node_kind === "section" ? "学习小节已创建，请填写文档" : "目录节点已创建");
    }
    nodeDialog.value = false;
    if (created) selectedNodeId.value = created.id;
    await reloadWorkspace();
    if (created?.node_kind === "section") openCreateContent();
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

function openReader(): void {
  if (!selectedCollectionId.value || !selectedNodeId.value) return;
  void router.push({
    name: "learning-asset-reader",
    params: {collectionId: selectedCollectionId.value, nodeId: selectedNodeId.value},
  });
}

function openUsage(): void {
  if (!contentDetail.value) return;
  usageContentId.value = contentDetail.value.id;
  usageContentTitle.value = contentDetail.value.title;
  usageOpen.value = true;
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

function toImportNode(item: unknown, index: number): ImportPreviewNode {
  if (typeof item === "string") {
    const title = item.trim();
    if (!title) throw new Error(`第 ${index + 1} 项名称为空`);
    return {title, kind: "section", children: []};
  }
  if (typeof item !== "object" || item === null) {
    throw new Error(`第 ${index + 1} 项不是合法的目录对象`);
  }
  const record = item as Record<string, unknown>;
  const title = typeof record.title === "string" ? record.title.trim() : "";
  if (!title) throw new Error(`第 ${index + 1} 项缺少 title`);
  const rawChildren = Array.isArray(record.children) ? record.children : [];
  const children = rawChildren.map((child, childIndex) => toImportNode(child, childIndex));
  return {title, kind: children.length > 0 ? "folder" : "section", children};
}

function parseIndentedTree(text: string): ImportPreviewNode[] {
  const roots: ImportPreviewNode[] = [];
  const stack: {level: number; node: ImportPreviewNode}[] = [];
  for (const raw of text.split(/\r?\n/)) {
    if (!raw.trim()) continue;
    const heading = raw.match(/^(#{1,6})\s+(.+)$/);
    let level: number;
    let title: string;
    if (heading) {
      level = heading[1]!.length - 1;
      title = heading[2]!.trim().replace(/^[-*]\s+/, "");
    } else {
      const normalized = raw.replace(/\t/g, "  ");
      const leading = normalized.length - normalized.trimStart().length;
      level = Math.floor(leading / 2);
      title = normalized.trim().replace(/^[-*]\s+/, "");
    }
    if (!title) continue;
    const node: ImportPreviewNode = {title, kind: "section", children: []};
    while (stack.length > 0 && stack[stack.length - 1]!.level >= level) {
      stack.pop();
    }
    if (stack.length > 0) {
      stack[stack.length - 1]!.node.children.push(node);
    } else {
      roots.push(node);
    }
    stack.push({level, node});
  }
  return roots;
}

function summarizeImport(roots: ImportPreviewNode[]) {
  const flat: ImportPreviewFlat[] = [];
  let folderCount = 0;
  let sectionCount = 0;
  let maxDepth = 0;
  const walk = (nodes: ImportPreviewNode[], depth: number): void => {
    for (const node of nodes) {
      maxDepth = Math.max(maxDepth, depth);
      if (node.children.length > 0) {
        node.kind = "folder";
        folderCount += 1;
      } else {
        node.kind = "section";
        sectionCount += 1;
      }
      flat.push({title: node.title, kind: node.kind, depth});
      walk(node.children, depth + 1);
    }
  };
  walk(roots, 1);
  return {roots, flat, folderCount, sectionCount, maxDepth, error: ""};
}

async function createImportedNodes(
  collectionId: string,
  nodes: ImportPreviewNode[],
  parentId: string | null,
): Promise<number> {
  let count = 0;
  for (const node of nodes) {
    const created = await createNode(collectionId, {
      title: node.title,
      node_kind: node.kind,
      parent_id: parentId,
    });
    count += 1;
    count += await createImportedNodes(collectionId, node.children, created.id);
  }
  return count;
}

async function submitImport(): Promise<void> {
  const collectionId = selectedCollectionId.value;
  if (!collectionId || importSaving.value) return;
  if (importPreview.value.error) {
    importError.value = importPreview.value.error;
    return;
  }
  if (importPreview.value.roots.length === 0) {
    importError.value = "请输入至少一行目录名称";
    return;
  }
  importSaving.value = true;
  importError.value = "";
  try {
    const imported = await createImportedNodes(collectionId, importPreview.value.roots, null);
    importDialog.value = false;
    showLrToast(`已导入 ${imported} 个目录节点，未生成讲解内容`);
    await reloadWorkspace();
  } catch (cause: unknown) {
    importError.value = `导入失败：${describeError(cause)}`;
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


onMounted(async () => {
  await Promise.all([loadCollections(), loadAssets()]);
  const targetCollection = typeof route.query.collection === "string" ? route.query.collection : "";
  const targetNode = typeof route.query.node === "string" ? route.query.node : "";
  if (!targetCollection) return;
  try {
    const collection = await fetchCollection(targetCollection);
    await openCollection(collection);
    if (targetNode) {
      const target = flatNodes.value.find((entry) => entry.node.id === targetNode);
      if (target) await selectNode(target.node);
    }
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
});
</script>

<template>
  <div class="lr-page kb-page">
    <LrPageHeader
      eyebrow="学习资产"
      :title="selectedCollection ? selectedCollection.name : '知识库'"
      :description="selectedCollection
        ? workspaceSummary
        : '先管理知识库，再进入目录组织学习内容；关联项目不复制资产。'"
    >
      <template #actions>
        <template v-if="selectedCollection">
          <LrButton variant="ghost" @click="closeCollection">← 返回知识库</LrButton>
          <template v-if="!selectedNode">
            <LrButton variant="secondary" @click="openCreateNode('folder', null)">+ 新建根目录</LrButton>
            <LrButton variant="secondary" @click="openImportDialog">导入目录</LrButton>
            <LrButton variant="secondary" @click="openProjectDialog">关联项目</LrButton>
            <LrButton variant="ghost" @click="openEditCollection">知识库设置</LrButton>
          </template>
          <template v-else-if="selectedNode.node_kind === 'folder' || selectedNode.children.length > 0">
            <LrButton variant="secondary" @click="openCreateNode('folder', selectedNode.id)">+ 新建子目录</LrButton>
            <LrButton variant="secondary" @click="openCreateNode('section', selectedNode.id)">+ 新建小节</LrButton>
            <LrButton variant="secondary" @click="openImportDialog">导入目录</LrButton>
            <LrButton variant="secondary" @click="openProjectDialog">关联项目</LrButton>
            <LrButton variant="ghost" @click="openEditCollection">知识库设置</LrButton>
          </template>
          <template v-else>
            <LrButton
              v-if="selectedNode.parent_id"
              variant="secondary"
              @click="openCreateNode('section', selectedNode.parent_id)"
            >
              + 新建小节
            </LrButton>
            <LrButton v-if="selectedNode.content" variant="primary" @click="openReader">开始阅读</LrButton>
            <LrButton variant="secondary" @click="selectedNode.content ? openEditContent() : openCreateContent()">
              {{ selectedNode.content ? "编辑文档" : "新建文档" }}
            </LrButton>
            <LrButton variant="secondary" @click="mobileSideOpen = true">添加资料</LrButton>
            <LrButton variant="danger" @click="openDeleteNode">删除小节</LrButton>
          </template>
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
        <KnowledgeCollectionGrid
          :collections="collections"
          @open="openCollection"
          @archive="openDeleteCollection"
          @restore="restoreCollection"
          @create="openCreateCollection"
        />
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
              :description="treeKeyword ? '换个关键词试试。' : '使用中间区域的“新建根目录”开始。'"
              compact
            />
            <KnowledgeNodeTree
              v-else
              :nodes="filteredTree"
              :selected-id="selectedNodeId"
              @select="selectNode"
            />
            <div class="tree-footer">
              <LrButton
                variant="secondary"
                size="sm"
                @click="openCreateNode('folder', selectedNode?.node_kind === 'folder' ? selectedNode.id : null)"
              >
                新建目录
              </LrButton>
              <LrButton
                v-if="selectedNode?.node_kind === 'folder'"
                variant="secondary"
                size="sm"
                @click="openCreateNode('section', selectedNode.id)"
              >
                新建小节
              </LrButton>
            </div>
          </LrCard>
        </aside>

        <section class="kb-main-pane">
          <KnowledgeContentPane
            :collection="selectedCollection"
            :node="selectedNode"
            :path="nodePathLabel"
            :content-detail="contentDetail"
            :loading="contentLoading"
            :error="contentError"
            :stats="selectedNodeStats"
            @create-root-folder="openCreateNode('folder', null)"
            @import-directory="openImportDialog"
            @create-child-folder="openCreateNode('folder', selectedNode?.id ?? null)"
            @create-child-section="openCreateNode('section', selectedNode?.id ?? null)"
            @select-node="selectNode"
            @edit-node="openEditNode"
            @delete-node="openDeleteNode"
            @edit-content="openEditContent"
            @detach-content="detachContent"
            @open-usage="openUsage"
            @read-content="openReader"
            @create-content="openCreateContent"
            @attach-content="openAttachDialog"
            @open-side="mobileSideOpen = true"
            @retry="loadNodeDetail"
          />
        </section>

        <button
          v-if="mobileSideOpen"
          class="kb-side-backdrop"
          type="button"
          aria-label="关闭资料与关联"
          @click="mobileSideOpen = false"
        />
        <aside :class="['kb-side-pane', {'kb-side-pane--open': mobileSideOpen}]">
          <KnowledgeResourcePane
            :collection="selectedCollection"
            :node="selectedNode"
            :path="nodePathLabel"
            :content-detail="contentDetail"
            :resources="resources"
            :loading="resourceLoading"
            :error="resourceError"
            :stats="selectedNodeStats"
            :project-links="collectionProjects"
            @changed="loadNodeDetail"
            @open-projects="openProjectDialog"
            @open-usage="openUsage"
            @retry="loadNodeDetail"
            @close="mobileSideOpen = false"
          />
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
          label="所属目录"
          :options="parentOptions"
        />
        <p class="kb-muted">当前所属目录：{{ nodeParentLabel }}</p>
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
      description="支持 Markdown 标题、缩进文本与 JSON；导入只创建目录层级，不生成讲解内容。"
      width="640px"
      :prevent-close="importSaving"
      confirm-label="确认导入"
      @close="importDialog = false"
      @confirm="submitImport"
    >
      <div class="form-stack">
        <label class="lr-field">
          <span class="lr-field__label">目录文本</span>
          <textarea
            v-model="importText"
            class="kb-textarea"
            rows="10"
            placeholder="# 第一章 计算机组成原理&#10;## 1.1 数据表示&#10;## 1.2 运算器&#10;# 第二章 操作系统"
          />
        </label>
        <p v-if="importPreview.error" class="form-error" role="alert">{{ importPreview.error }}</p>
        <template v-else-if="importPreview.roots.length > 0">
          <div class="import-stats">
            <span>根目录 {{ importPreview.roots.length }}</span>
            <span>目录 {{ importPreview.folderCount }}</span>
            <span>学习小节 {{ importPreview.sectionCount }}</span>
            <span>最大层级 {{ importPreview.maxDepth }}</span>
          </div>
          <ul class="import-preview-list">
            <li
              v-for="(item, index) in importPreview.flat"
              :key="`${item.depth}-${index}`"
              :style="{paddingLeft: `${(item.depth - 1) * 14}px`}"
            >
              <span aria-hidden="true">{{ item.kind === "folder" ? "▣" : "▤" }}</span>
              {{ item.title }}
            </li>
          </ul>
        </template>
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

    <KnowledgeUsageDialog
      :open="usageOpen"
      :content-id="usageContentId"
      :content-title="usageContentTitle"
      @close="usageOpen = false"
    />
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

.tree-footer {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 12px;
  padding-top: 10px;
  border-top: 1px solid var(--lr-border-soft);
}


.kb-muted {
  margin: 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-sm);
  line-height: 1.65;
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

.import-stats {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 14px;
  padding: 9px 10px;
  border-radius: var(--lr-radius-sm);
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-size: var(--lr-text-xs);
  font-weight: 600;
}

.import-preview-list {
  display: flex;
  overflow-y: auto;
  max-height: 220px;
  flex-direction: column;
  gap: 2px;
  padding: 6px 8px;
  margin: 0;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);
  list-style: none;
}

.import-preview-list li {
  display: flex;
  align-items: center;
  gap: 6px;
  min-height: 24px;
  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-sm);
}

.import-preview-list span {
  color: var(--lr-brand);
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

  }
</style>