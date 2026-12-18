import { useEffect, useState, type FormEvent } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate, useParams } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import {
  addKbReference,
  createDocument,
  createFolder,
  deleteFolder,
  getKbTree,
  getPublicKbTree,
  removeKbReference,
  searchKb,
  updateFolder,
  type KbFolder,
} from "../../features/kb/api";
import { DocumentDialog } from "../../features/kb/DocumentDialog";
import { FolderDialog } from "../../features/kb/FolderDialog";
import { FolderTree } from "../../features/kb/FolderTree";
import { formatDateTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { ConfirmDialog } from "../../shared/ui/Modal";
import { PageHeader } from "../../shared/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { AiExcludedBadge } from "../../shared/ui/StatusBadge";
import {
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
} from "../../shared/ui/styles";

interface FolderDialogState {
  folder: KbFolder | null;
  parentId: string | null;
}

export function KnowledgePage() {
  const { projectId = "" } = useParams<{ projectId: string }>();
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";
  const navigate = useNavigate();
  const queryClient = useQueryClient();

  const [selectedFolderId, setSelectedFolderId] = useState<string | null>(null);
  const [searchInput, setSearchInput] = useState("");
  const [searchQuery, setSearchQuery] = useState("");
  const [folderDialog, setFolderDialog] = useState<FolderDialogState | null>(null);
  const [documentDialogOpen, setDocumentDialogOpen] = useState(false);
  const [documentFolderId, setDocumentFolderId] = useState<string | null>(null);
  const [folderToDelete, setFolderToDelete] = useState<KbFolder | null>(null);
  const [deleteError, setDeleteError] = useState<string | null>(null);
  const [referenceDocumentId, setReferenceDocumentId] = useState("");

  const treeQuery = useQuery({
    queryKey: ["kb", "tree", projectId],
    queryFn: () => getKbTree(projectId),
    enabled: Boolean(projectId),
  });
  const publicTreeQuery = useQuery({
    queryKey: ["kb", "publicTree"],
    queryFn: getPublicKbTree,
  });

  const searchResultsQuery = useQuery({
    queryKey: ["kb", "search", projectId, searchQuery],
    queryFn: () => searchKb(projectId, searchQuery),
    enabled: Boolean(projectId) && searchQuery.length > 0,
  });

  const invalidateTree = () =>
    queryClient.invalidateQueries({ queryKey: ["kb", "tree", projectId] });

  const createFolderMutation = useMutation({
    mutationFn: (input: { name: string; parentId: string | null }) =>
      createFolder(projectId, input),
    onSuccess: () => {
      setFolderDialog(null);
      void invalidateTree();
    },
  });

  const updateFolderMutation = useMutation({
    mutationFn: ({
      folderId,
      input,
    }: {
      folderId: string;
      input: { name: string; parentId: string | null };
    }) => updateFolder(folderId, input),
    onSuccess: () => {
      setFolderDialog(null);
      void invalidateTree();
    },
  });

  const deleteFolderMutation = useMutation({
    mutationFn: (folderId: string) => deleteFolder(folderId),
    onSuccess: (_, folderId) => {
      setFolderToDelete(null);
      setDeleteError(null);
      if (selectedFolderId === folderId) {
        setSelectedFolderId(null);
      }
      void invalidateTree();
    },
    onError: (error) => {
      setDeleteError(errorMessage(error));
    },
  });

  const createDocumentMutation = useMutation({
    mutationFn: (input: {
      title: string;
      folderId: string | null;
      aiExcluded: boolean;
    }) => createDocument(projectId, input),
    onSuccess: (document) => {
      setDocumentDialogOpen(false);
      void invalidateTree();
      navigate(`/projects/${projectId}/kb/documents/${document.id}`);
    },
  });
  const addReferenceMutation = useMutation({
    mutationFn: (documentId: string) => addKbReference(projectId, documentId),
    onSuccess: () => {
      setReferenceDocumentId("");
      void invalidateTree();
    },
  });
  const removeReferenceMutation = useMutation({
    mutationFn: (documentId: string) => removeKbReference(projectId, documentId),
    onSuccess: () => void invalidateTree(),
  });

  const folders = treeQuery.data?.folders ?? [];
  const documents = treeQuery.data?.documents ?? [];
  const references = treeQuery.data?.references ?? [];
  const referencedDocumentIds = new Set(references.map((reference) => reference.documentId));
  const availablePublicDocuments = (publicTreeQuery.data?.documents ?? []).filter(
    (document) => !referencedDocumentIds.has(document.id),
  );
  const selectedFolder = folders.find((folder) => folder.id === selectedFolderId) ?? null;

  useEffect(() => {
    if (
      selectedFolderId &&
      treeQuery.data &&
      !treeQuery.data.folders.some((folder) => folder.id === selectedFolderId)
    ) {
      setSelectedFolderId(null);
    }
  }, [selectedFolderId, treeQuery.data]);

  const sortedDocuments = [...documents].sort((left, right) =>
    right.updatedAt.localeCompare(left.updatedAt),
  );
  const visibleDocuments =
    selectedFolderId === null
      ? sortedDocuments
      : sortedDocuments.filter((document) => document.folderId === selectedFolderId);

  function folderName(folderId: string | null): string {
    if (folderId === null) {
      return "根目录";
    }

    return folders.find((folder) => folder.id === folderId)?.name ?? "未分类";
  }

  function openCreateFolder(parentId: string | null) {
    createFolderMutation.reset();
    updateFolderMutation.reset();
    setFolderDialog({ folder: null, parentId });
  }

  function openEditFolder(folder: KbFolder) {
    createFolderMutation.reset();
    updateFolderMutation.reset();
    setFolderDialog({ folder, parentId: folder.parentId });
  }

  function openCreateDocument(folderId: string | null) {
    createDocumentMutation.reset();
    setDocumentFolderId(folderId);
    setDocumentDialogOpen(true);
  }

  function handleSearch(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSearchQuery(searchInput.trim());
  }

  function clearSearch() {
    setSearchInput("");
    setSearchQuery("");
  }

  const folderSubmitting = folderDialog?.folder
    ? updateFolderMutation.isPending
    : createFolderMutation.isPending;
  const folderError = folderDialog?.folder
    ? updateFolderMutation.error
      ? errorMessage(updateFolderMutation.error)
      : null
    : createFolderMutation.error
      ? errorMessage(createFolderMutation.error)
      : null;

  return (
    <div className="space-y-6">
      <PageHeader
        eyebrow="项目知识库"
        title="知识库"
        description="项目私有文档与引用的公共文档：文件夹、Markdown 笔记、版本发布与关键词搜索。"
        actions={
          <>
            <Link to="/knowledge" className={secondaryButtonClass}>
              公共知识库
            </Link>
            <Link to={`/projects/${projectId}`} className={secondaryButtonClass}>
              返回项目
            </Link>
            <button
              type="button"
              className={secondaryButtonClass}
              onClick={() => openCreateFolder(selectedFolderId)}
            >
              新建文件夹
            </button>
            <button
              type="button"
              className={primaryButtonClass}
              onClick={() => openCreateDocument(selectedFolderId)}
            >
              新建文档
            </button>
          </>
        }
      />

      {treeQuery.isPending ? (
        <LoadingState label="正在加载知识库…" />
      ) : treeQuery.isError ? (
        <ErrorState
          message={errorMessage(treeQuery.error)}
          onRetry={() => void treeQuery.refetch()}
        />
      ) : (
        <div className="grid gap-5 lg:grid-cols-[16rem_minmax(0,1fr)] xl:grid-cols-[18rem_minmax(0,1fr)]">
          <aside className={`${cardClass} h-fit p-4`}>
            <FolderTree
              folders={folders}
              selectedFolderId={selectedFolderId}
              onSelectFolder={setSelectedFolderId}
              onCreateFolder={openCreateFolder}
              onEditFolder={openEditFolder}
              onDeleteFolder={(folder) => {
                setDeleteError(null);
                setFolderToDelete(folder);
              }}
            />
            <p className="mt-4 border-t border-slate-100 px-1 pt-3 text-xs text-slate-500">
              {folders.length} 个文件夹 · {documents.length} 篇文档
            </p>
          </aside>

          <section className="min-w-0 space-y-4">
            <div className={`${cardClass} space-y-3`}>
              <header>
                <h2 className="text-base font-semibold text-slate-950">引用的公共文档</h2>
                <p className="mt-1 text-xs leading-5 text-slate-500">
                  引用不会复制文档；公共文档更新当前版本后，项目内看到的就是最新版本，批注只属于当前项目。
                </p>
              </header>
              {references.length === 0 ? (
                <p className="text-sm text-slate-600">尚未引用任何公共文档。</p>
              ) : (
                <ul className="divide-y divide-slate-100">
                  {references.map((reference) => (
                    <li
                      key={reference.id}
                      className="flex flex-wrap items-center justify-between gap-2 py-2"
                    >
                      <div>
                        <Link
                          to={`/projects/${projectId}/kb/documents/${reference.documentId}`}
                          className="font-medium text-emerald-700 hover:underline"
                        >
                          {reference.title}
                        </Link>
                        <span className="ml-2 text-xs text-slate-500">
                          {reference.currentVersion === null
                            ? "尚未发布版本"
                            : `v${reference.currentVersion}`}
                          {reference.sourceAvailable ? "" : " · 原文档不可用"}
                        </span>
                      </div>
                      <button
                        type="button"
                        className="rounded-lg px-2 py-1 text-xs font-medium text-rose-700 hover:bg-rose-50 disabled:opacity-50"
                        disabled={removeReferenceMutation.isPending}
                        onClick={() => removeReferenceMutation.mutate(reference.documentId)}
                      >
                        移除引用
                      </button>
                    </li>
                  ))}
                </ul>
              )}
              {removeReferenceMutation.error ? (
                <p role="alert" className="text-xs text-rose-700">
                  {errorMessage(removeReferenceMutation.error)}
                </p>
              ) : null}
              <div className="flex flex-wrap items-center gap-2 border-t border-slate-100 pt-3">
                <label className="sr-only" htmlFor="add-public-reference">
                  选择要引用的公共文档
                </label>
                <select
                  id="add-public-reference"
                  className={`${inputClass} sm:max-w-md`}
                  value={referenceDocumentId}
                  onChange={(event) => setReferenceDocumentId(event.target.value)}
                >
                  <option value="">
                    {publicTreeQuery.isPending ? "加载公共文档…" : "选择要引用的公共文档"}
                  </option>
                  {availablePublicDocuments.map((document) => (
                    <option key={document.id} value={document.id}>
                      {document.title}
                      {document.currentVersion !== null ? ` · v${document.currentVersion}` : " · 仅草稿"}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  className={secondaryButtonClass}
                  disabled={!referenceDocumentId || addReferenceMutation.isPending}
                  onClick={() => addReferenceMutation.mutate(referenceDocumentId)}
                >
                  {addReferenceMutation.isPending ? "引用中…" : "引用"}
                </button>
              </div>
              {addReferenceMutation.error ? (
                <p role="alert" className="text-xs text-rose-700">
                  {errorMessage(addReferenceMutation.error)}
                </p>
              ) : null}
            </div>

            <form
              onSubmit={handleSearch}
              className={`${cardClass} flex flex-col gap-2 p-4 sm:flex-row sm:items-center`}
            >
              <label className="sr-only" htmlFor="kb-search">
                搜索知识库
              </label>
              <input
                id="kb-search"
                className={inputClass}
                value={searchInput}
                onChange={(event) => setSearchInput(event.target.value)}
                placeholder="搜索标题与正文关键词…"
              />
              <div className="flex shrink-0 items-center gap-2">
                <button type="submit" className={secondaryButtonClass}>
                  搜索
                </button>
                {searchQuery ? (
                  <button type="button" className={secondaryButtonClass} onClick={clearSearch}>
                    清除
                  </button>
                ) : null}
              </div>
            </form>

            {searchQuery ? (
              <div className={`${cardClass} space-y-4`}>
                <header>
                  <h2 className="text-base font-semibold text-slate-950">
                    搜索“{searchQuery}”
                  </h2>
                  <p className="mt-1 text-sm text-slate-500">
                    仅搜索当前项目知识库的标题与正文。
                  </p>
                </header>

                {searchResultsQuery.isPending ? (
                  <LoadingState label="正在搜索…" />
                ) : searchResultsQuery.isError ? (
                  <ErrorState
                    message={errorMessage(searchResultsQuery.error)}
                    onRetry={() => void searchResultsQuery.refetch()}
                  />
                ) : searchResultsQuery.data.length === 0 ? (
                  <EmptyState
                    title="没有找到匹配的文档"
                    description="换一个关键词，或清除搜索回到知识库浏览。"
                  />
                ) : (
                  <ul className="divide-y divide-slate-100">
                    {searchResultsQuery.data.map((item) => (
                      <li key={item.id}>
                        <Link
                          to={`/projects/${projectId}/kb/documents/${item.id}`}
                          className="block rounded-xl px-2 py-3 transition-colors hover:bg-slate-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500"
                        >
                          <div className="flex flex-wrap items-center justify-between gap-2">
                            <span className="font-medium text-slate-900">{item.title}</span>
                            <span className="text-xs text-slate-500">
                              {formatDateTime(item.updatedAt, timeZone)}
                            </span>
                          </div>
                          <p className="mt-1 line-clamp-2 text-sm leading-6 text-slate-600">
                            {item.snippet}
                          </p>
                        </Link>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            ) : (
              <div className={`${cardClass} space-y-4`}>
                <header className="flex flex-wrap items-end justify-between gap-3">
                  <div>
                    <h2 className="text-base font-semibold text-slate-950">
                      {selectedFolder ? selectedFolder.name : "全部文档"}
                    </h2>
                    <p className="mt-1 text-sm text-slate-500">
                      {selectedFolder
                        ? `当前文件夹下的文档 · ${visibleDocuments.length} 篇`
                        : `当前项目的全部文档 · ${visibleDocuments.length} 篇`}
                    </p>
                  </div>
                  <button
                    type="button"
                    className={primaryButtonClass}
                    onClick={() => openCreateDocument(selectedFolderId)}
                  >
                    新建文档
                  </button>
                </header>

                {visibleDocuments.length === 0 ? (
                  <EmptyState
                    title={selectedFolder ? "这个文件夹还没有文档" : "还没有文档"}
                    description="用 Markdown 记录知识要点、例题与复盘；内容会出现在当前项目的 AI 上下文中（未设置为不参与 AI 时）。"
                    action={
                      <button
                        type="button"
                        className={primaryButtonClass}
                        onClick={() => openCreateDocument(selectedFolderId)}
                      >
                        新建文档
                      </button>
                    }
                  />
                ) : (
                  <ul className="divide-y divide-slate-100">
                    {visibleDocuments.map((document) => (
                      <li key={document.id}>
                        <Link
                          to={`/projects/${projectId}/kb/documents/${document.id}`}
                          className="block rounded-xl px-2 py-3 transition-colors hover:bg-slate-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500"
                        >
                          <div className="flex flex-wrap items-center gap-2">
                            <span className="font-medium text-slate-900">{document.title}</span>
                            {document.aiExcluded ? <AiExcludedBadge /> : null}
                          </div>
                          <div className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-slate-500">
                            {selectedFolderId === null ? (
                              <span>文件夹：{folderName(document.folderId)}</span>
                            ) : null}
                            <span>更新于 {formatDateTime(document.updatedAt, timeZone)}</span>
                          </div>
                        </Link>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            )}
          </section>
        </div>
      )}

      {folderDialog ? (
        <FolderDialog
          key={folderDialog.folder?.id ?? `new-${folderDialog.parentId ?? "root"}`}
          folder={folderDialog.folder}
          folders={folders}
          initialParentId={folderDialog.parentId}
          pending={folderSubmitting}
          error={folderError}
          onClose={() => setFolderDialog(null)}
          onSubmit={(input) => {
            if (folderDialog.folder) {
              updateFolderMutation.mutate({ folderId: folderDialog.folder.id, input });
            } else {
              createFolderMutation.mutate(input);
            }
          }}
        />
      ) : null}

      {documentDialogOpen ? (
        <DocumentDialog
          key={`new-doc-${documentFolderId ?? "root"}`}
          folders={folders}
          initialFolderId={documentFolderId}
          pending={createDocumentMutation.isPending}
          error={
            createDocumentMutation.error ? errorMessage(createDocumentMutation.error) : null
          }
          onClose={() => setDocumentDialogOpen(false)}
          onSubmit={(input) => createDocumentMutation.mutate(input)}
        />
      ) : null}

      <ConfirmDialog
        open={folderToDelete !== null}
        title="删除文件夹"
        message={
          folderToDelete
            ? `确认删除文件夹“${folderToDelete.name}”？仅空文件夹可以删除；其中的文档不会自动迁移。`
            : ""
        }
        confirmLabel="删除"
        pending={deleteFolderMutation.isPending}
        error={deleteError}
        onCancel={() => {
          setFolderToDelete(null);
          setDeleteError(null);
        }}
        onConfirm={() => {
          if (folderToDelete) {
            deleteFolderMutation.mutate(folderToDelete.id);
          }
        }}
      />
    </div>
  );
}
