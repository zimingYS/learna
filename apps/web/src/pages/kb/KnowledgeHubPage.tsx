import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import {
  createPublicDocument,
  createPublicFolder,
  deleteFolder,
  getPublicKbTree,
  listRecycle,
  purgeDocument,
  restoreFromRecycle,
  updateFolder,
  type KbDocumentSummary,
  type KbFolder,
} from "../../features/kb/api";
import { DocumentDialog } from "../../features/kb/DocumentDialog";
import { FolderDialog } from "../../features/kb/FolderDialog";
import { FolderTree } from "../../features/kb/FolderTree";
import { LibraryTabs } from "../../features/kb/LibraryTabs";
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
  smallButtonClass,
  smallDangerButtonClass,
} from "../../shared/ui/styles";

interface FolderDialogState {
  folder: KbFolder | null;
  parentId: string | null;
}

export function KnowledgeHubPage() {
  const { user } = useAuth();
  const timeZone = user?.timezone ?? "UTC";
  const navigate = useNavigate();
  const queryClient = useQueryClient();

  const [selectedFolderId, setSelectedFolderId] = useState<string | null>(null);
  const [searchInput, setSearchInput] = useState("");
  const [folderDialog, setFolderDialog] = useState<FolderDialogState | null>(null);
  const [documentDialogOpen, setDocumentDialogOpen] = useState(false);
  const [documentFolderId, setDocumentFolderId] = useState<string | null>(null);
  const [folderToDelete, setFolderToDelete] = useState<KbFolder | null>(null);
  const [deleteError, setDeleteError] = useState<string | null>(null);
  const [recycleToPurge, setRecycleToPurge] = useState<KbDocumentSummary | null>(null);
  const [purgeError, setPurgeError] = useState<string | null>(null);

  const treeQuery = useQuery({
    queryKey: ["kb", "publicTree"],
    queryFn: getPublicKbTree,
  });
  const recycleQuery = useQuery({
    queryKey: ["kb", "recycle"],
    queryFn: listRecycle,
  });

  const invalidate = () => {
    void queryClient.invalidateQueries({ queryKey: ["kb", "publicTree"] });
    void queryClient.invalidateQueries({ queryKey: ["kb", "recycle"] });
  };

  const createFolderMutation = useMutation({
    mutationFn: (input: { name: string; parentId: string | null }) => createPublicFolder(input),
    onSuccess: () => {
      setFolderDialog(null);
      invalidate();
    },
  });
  const updateFolderMutation = useMutation({
    mutationFn: (input: {
      folderId: string;
      input: { name: string; parentId: string | null };
    }) => updateFolder(input.folderId, input.input),
    onSuccess: () => {
      setFolderDialog(null);
      invalidate();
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
      invalidate();
    },
    onError: (error) => setDeleteError(errorMessage(error)),
  });
  const createDocumentMutation = useMutation({
    mutationFn: (input: { title: string; folderId: string | null; aiExcluded: boolean }) =>
      createPublicDocument(input),
    onSuccess: (document) => {
      setDocumentDialogOpen(false);
      invalidate();
      navigate(`/knowledge/documents/${document.id}`);
    },
  });
  const restoreMutation = useMutation({
    mutationFn: (documentId: string) => restoreFromRecycle(documentId),
    onSuccess: invalidate,
  });
  const purgeMutation = useMutation({
    mutationFn: (documentId: string) => purgeDocument(documentId),
    onSuccess: () => {
      setRecycleToPurge(null);
      setPurgeError(null);
      invalidate();
    },
    onError: (error) => setPurgeError(errorMessage(error)),
  });

  const folders = treeQuery.data?.folders ?? [];
  const documents = treeQuery.data?.documents ?? [];
  const references = treeQuery.data?.references ?? [];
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

  const searchTerm = searchInput.trim().toLowerCase();
  const visibleDocuments = [...documents]
    .sort((left, right) => right.updatedAt.localeCompare(left.updatedAt))
    .filter((document) => selectedFolderId === null || document.folderId === selectedFolderId)
    .filter((document) => !searchTerm || document.title.toLowerCase().includes(searchTerm));

  function folderName(folderId: string | null): string {
    if (folderId === null) return "根目录";
    return folders.find((folder) => folder.id === folderId)?.name ?? "未分类";
  }

  function openCreateFolder(parentId: string | null) {
    createFolderMutation.reset();
    updateFolderMutation.reset();
    setFolderDialog({ folder: null, parentId });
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
        title="笔记"
        description="公共文档可被任意项目引用，项目文档仍归各自项目所有；这里也管理文档回收站与引用关系。"
        actions={
          <>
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
              onClick={() => {
                createDocumentMutation.reset();
                setDocumentFolderId(selectedFolderId);
                setDocumentDialogOpen(true);
              }}
            >
              新建文档
            </button>
          </>
        }
      />
      <LibraryTabs />

      {treeQuery.isPending ? (
        <LoadingState label="正在加载公共知识库…" />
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
              onEditFolder={(folder) => {
                createFolderMutation.reset();
                updateFolderMutation.reset();
                setFolderDialog({ folder, parentId: folder.parentId });
              }}
              onDeleteFolder={(folder) => {
                setDeleteError(null);
                setFolderToDelete(folder);
              }}
            />
            <p className="mt-4 border-t border-slate-100 px-1 pt-3 text-xs text-slate-500">
              {folders.length} 个文件夹 · {documents.length} 篇公共文档
            </p>
          </aside>

          <section className="min-w-0 space-y-4">
            <div className={`${cardClass} space-y-4`}>
              <header className="flex flex-wrap items-end justify-between gap-3">
                <div>
                  <h2 className="text-base font-semibold text-slate-950">
                    {selectedFolder ? selectedFolder.name : "全部公共文档"}
                  </h2>
                  <p className="mt-1 text-sm text-slate-500">
                    {visibleDocuments.length} 篇 · 公共文档不会自动出现在项目 AI 上下文，需项目引用后才会生效。
                  </p>
                </div>
                <input
                  className={`${inputClass} sm:max-w-xs`}
                  value={searchInput}
                  onChange={(event) => setSearchInput(event.target.value)}
                  placeholder="按标题筛选…"
                  aria-label="筛选公共文档"
                />
              </header>

              {visibleDocuments.length === 0 ? (
                <EmptyState
                  title={searchTerm ? "没有匹配的文档" : "还没有公共文档"}
                  description="公共文档适合长期复用的知识；项目专属内容可继续放在项目知识库。"
                  action={
                    <button
                      type="button"
                      className={primaryButtonClass}
                      onClick={() => {
                        createDocumentMutation.reset();
                        setDocumentFolderId(selectedFolderId);
                        setDocumentDialogOpen(true);
                      }}
                    >
                      新建公共文档
                    </button>
                  }
                />
              ) : (
                <ul className="divide-y divide-slate-100">
                  {visibleDocuments.map((document) => (
                    <li key={document.id}>
                      <Link
                        to={`/knowledge/documents/${document.id}`}
                        className="block rounded-xl px-2 py-3 transition-colors hover:bg-slate-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500"
                      >
                        <div className="flex flex-wrap items-center gap-2">
                          <span className="font-medium text-slate-900">{document.title}</span>
                          {document.aiExcluded ? <AiExcludedBadge /> : null}
                          {document.currentVersion === null ? (
                            <span className="text-xs text-amber-700">仅草稿</span>
                          ) : (
                            <span className="text-xs text-emerald-700">
                              当前 v{document.currentVersion}
                            </span>
                          )}
                        </div>
                        <div className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-slate-500">
                          <span>文件夹：{folderName(document.folderId)}</span>
                          <span>更新于 {formatDateTime(document.updatedAt, timeZone)}</span>
                        </div>
                      </Link>
                    </li>
                  ))}
                </ul>
              )}
            </div>

            {references.length > 0 ? (
              <div className={`${cardClass} space-y-3`}>
                <h2 className="text-base font-semibold text-slate-950">项目引用的公共文档</h2>
                <ul className="divide-y divide-slate-100">
                  {references.map((reference) => (
                    <li key={reference.id} className="flex flex-wrap items-center justify-between gap-2 py-2">
                      <div>
                        <Link
                          to={`/knowledge/documents/${reference.documentId}`}
                          className="font-medium text-emerald-700 hover:underline"
                        >
                          {reference.title}
                        </Link>
                        <span className="ml-2 text-xs text-slate-500">
                          {reference.currentVersion === null
                            ? "尚未发布"
                            : `v${reference.currentVersion}`}
                          {reference.sourceAvailable ? "" : " · 原文档不可用"}
                        </span>
                      </div>
                    </li>
                  ))}
                </ul>
              </div>
            ) : null}

            <div className={`${cardClass} space-y-3`}>
              <header className="flex flex-wrap items-center justify-between gap-2">
                <div>
                  <h2 className="text-base font-semibold text-slate-950">回收站</h2>
                  <p className="mt-1 text-xs text-slate-500">
                    已删除的公共/项目文档会先进入回收站；恢复后回到原项目或公共知识库。
                  </p>
                </div>
                <button
                  type="button"
                  className={smallButtonClass}
                  onClick={() => void recycleQuery.refetch()}
                  disabled={recycleQuery.isFetching}
                >
                  {recycleQuery.isFetching ? "刷新中…" : "刷新"}
                </button>
              </header>
              {recycleQuery.isPending ? (
                <LoadingState label="正在加载回收站…" />
              ) : recycleQuery.isError ? (
                <ErrorState
                  message={errorMessage(recycleQuery.error)}
                  onRetry={() => void recycleQuery.refetch()}
                />
              ) : (recycleQuery.data ?? []).length === 0 ? (
                <p className="text-sm text-slate-600">回收站为空。</p>
              ) : (
                <ul className="divide-y divide-slate-100">
                  {(recycleQuery.data ?? []).map((document) => (
                    <li key={document.id} className="flex flex-wrap items-center justify-between gap-3 py-2">
                      <div>
                        <p className="font-medium text-slate-900">{document.title}</p>
                        <p className="mt-0.5 text-xs text-slate-500">
                          {document.scope === "public" ? "公共知识库" : "项目知识库"} · 删除于{" "}
                          {formatDateTime(document.updatedAt, timeZone)}
                        </p>
                      </div>
                      <div className="flex items-center gap-2">
                        <button
                          type="button"
                          className={smallButtonClass}
                          disabled={restoreMutation.isPending}
                          onClick={() => restoreMutation.mutate(document.id)}
                        >
                          恢复
                        </button>
                        <button
                          type="button"
                          className={smallDangerButtonClass}
                          onClick={() => {
                            setPurgeError(null);
                            setRecycleToPurge(document);
                          }}
                        >
                          彻底删除
                        </button>
                      </div>
                    </li>
                  ))}
                </ul>
              )}
              {restoreMutation.error ? (
                <p role="alert" className="text-sm text-rose-700">
                  {errorMessage(restoreMutation.error)}
                </p>
              ) : null}
            </div>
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
          if (folderToDelete) deleteFolderMutation.mutate(folderToDelete.id);
        }}
      />

      <ConfirmDialog
        open={recycleToPurge !== null}
        title="彻底删除文档"
        message={
          recycleToPurge
            ? `确认彻底删除“${recycleToPurge.title}”？正文、所有历史版本与关联批注将永久移除，无法恢复。`
            : ""
        }
        confirmLabel="永久删除"
        pending={purgeMutation.isPending}
        error={purgeError}
        onCancel={() => {
          setRecycleToPurge(null);
          setPurgeError(null);
        }}
        onConfirm={() => {
          if (recycleToPurge) purgeMutation.mutate(recycleToPurge.id);
        }}
      />
    </div>
  );
}
