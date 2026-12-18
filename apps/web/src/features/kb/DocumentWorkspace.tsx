import { useEffect } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "react-router-dom";

import { errorMessage, notFoundMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import { ErrorState, LoadingState } from "../../shared/ui/states";
import { secondaryButtonClass } from "../../shared/ui/styles";
import {
  deleteDocument,
  getDocument,
  getKbTree,
  getPublicKbTree,
  updateDocument,
  type KbFolder,
} from "./api";
import { DocumentEditor } from "./DocumentEditor";
import { DocumentExtras } from "./DocumentExtras";
import { Link } from "react-router-dom";

interface DocumentWorkspaceProps {
  documentId: string;
  projectId?: string;
  publicMode?: boolean;
}

export function DocumentWorkspace({
  documentId,
  projectId,
  publicMode = false,
}: DocumentWorkspaceProps) {
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const backPath = publicMode ? "/knowledge" : `/projects/${projectId ?? ""}/kb`;

  const documentQuery = useQuery({
    queryKey: ["kb", "document", documentId],
    queryFn: () => getDocument(documentId),
    enabled: Boolean(documentId),
  });

  const document = documentQuery.data;

  const treeQuery = useQuery({
    queryKey: [
      "kb",
      "doctree",
      document?.scope === "public" ? "public" : (projectId ?? "none"),
      documentId,
    ],
    queryFn: () =>
      document?.scope === "public" ? getPublicKbTree() : getKbTree(projectId ?? ""),
    enabled: Boolean(document) && (document?.scope === "public" || Boolean(projectId)),
  });

  const refresh = () => {
    void queryClient.invalidateQueries({ queryKey: ["kb", "document", documentId] });
    void queryClient.invalidateQueries({ queryKey: ["kb", "versions", documentId] });
    if (document?.scope === "public") {
      void queryClient.invalidateQueries({ queryKey: ["kb", "publicTree"] });
    }
    if (projectId) {
      void queryClient.invalidateQueries({ queryKey: ["kb", "tree", projectId] });
    }
  };

  const saveMutation = useMutation({
    mutationFn: (input: {
      title: string;
      folderId: string | null;
      contentMd: string;
      aiExcluded: boolean;
    }) => updateDocument(documentId, input),
    onSuccess: (saved) => {
      queryClient.setQueryData(["kb", "document", documentId], saved);
      void queryClient.invalidateQueries({
        queryKey: ["kb", "doctree", "public", documentId],
      });
      void treeQuery.refetch();
      if (projectId) {
        void queryClient.invalidateQueries({ queryKey: ["kb", "tree", projectId] });
      }
    },
  });

  const deleteMutation = useMutation({
    mutationFn: () => deleteDocument(documentId),
    onSuccess: () => {
      queryClient.removeQueries({ queryKey: ["kb", "document", documentId] });
      void queryClient.invalidateQueries({ queryKey: ["kb", "tree", projectId] });
      void queryClient.invalidateQueries({ queryKey: ["kb", "publicTree"] });
      navigate(backPath);
    },
  });

  useEffect(() => {
    if (!document) {
      return;
    }
    if (publicMode && document.scope !== "public" && document.projectId) {
      navigate(`/projects/${document.projectId}/kb/documents/${document.id}`, { replace: true });
      return;
    }
    if (!publicMode && document.scope !== "public" && projectId && document.projectId !== projectId) {
      navigate(`/projects/${document.projectId ?? ""}/kb/documents/${document.id}`, {
        replace: true,
      });
    }
  }, [document, navigate, publicMode, projectId]);

  if (documentQuery.isPending || (document && treeQuery.isPending)) {
    return <LoadingState label="正在加载文档…" />;
  }

  if (documentQuery.isError) {
    return (
      <div className="space-y-4">
        <PageHeader eyebrow="知识库文档" title="无法打开文档" />
        <ErrorState
          message={notFoundMessage(documentQuery.error)}
          onRetry={() => void documentQuery.refetch()}
        />
        <Link to={backPath} className={secondaryButtonClass}>
          返回知识库
        </Link>
      </div>
    );
  }

  if (!document) {
    return (
      <div className="space-y-4">
        <PageHeader eyebrow="知识库文档" title="无法打开文档" />
        <ErrorState message="文档数据为空。" />
        <Link to={backPath} className={secondaryButtonClass}>
          返回知识库
        </Link>
      </div>
    );
  }

  if (treeQuery.isError) {
    return (
      <div className="space-y-4">
        <PageHeader eyebrow="知识库文档" title="无法加载文件夹" />
        <ErrorState
          message={errorMessage(treeQuery.error)}
          onRetry={() => void treeQuery.refetch()}
        />
        <button type="button" onClick={() => navigate(backPath)} className={secondaryButtonClass}>
          返回知识库
        </button>
      </div>
    );
  }

  const folders: KbFolder[] = treeQuery.data?.folders ?? [];

  return (
    <DocumentEditor
      key={document.id}
      document={document}
      folders={folders}
      saving={saveMutation.isPending}
      deleting={deleteMutation.isPending}
      saveError={saveMutation.error ? errorMessage(saveMutation.error) : null}
      deleteError={deleteMutation.error ? errorMessage(deleteMutation.error) : null}
      onSave={(input) => saveMutation.mutate(input)}
      onDelete={() => deleteMutation.mutate()}
      onCancelDelete={() => deleteMutation.reset()}
      onBack={() => navigate(backPath)}
      eyebrow={
        publicMode || document.scope === "public" ? "公共知识库文档" : "项目知识库文档"
      }
      backLabel="返回知识库"
      extra={
        <DocumentExtras
          document={document}
          contextProjectId={publicMode ? undefined : projectId}
          onRefresh={refresh}
          onDeleted={() => {
            queryClient.removeQueries({ queryKey: ["kb", "document", documentId] });
            void queryClient.invalidateQueries({ queryKey: ["kb", "publicTree"] });
            if (projectId) {
              void queryClient.invalidateQueries({ queryKey: ["kb", "tree", projectId] });
            }
            navigate(backPath);
          }}
        />
      }
    />
  );
}
