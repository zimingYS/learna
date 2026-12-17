import { useEffect } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate, useParams } from "react-router-dom";

import {
  deleteDocument,
  getDocument,
  getKbTree,
  updateDocument,
} from "../../features/kb/api";
import { DocumentEditor } from "../../features/kb/DocumentEditor";
import { errorMessage, notFoundMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import { ErrorState, LoadingState } from "../../shared/ui/states";
import { secondaryButtonClass } from "../../shared/ui/styles";

export function KnowledgeDocumentPage() {
  const { projectId = "", documentId = "" } = useParams<{
    projectId: string;
    documentId: string;
  }>();
  const navigate = useNavigate();
  const queryClient = useQueryClient();

  const documentQuery = useQuery({
    queryKey: ["kb", "document", documentId],
    queryFn: () => getDocument(documentId),
    enabled: Boolean(documentId),
  });

  const treeQuery = useQuery({
    queryKey: ["kb", "tree", projectId],
    queryFn: () => getKbTree(projectId),
    enabled: Boolean(projectId),
  });

  const saveMutation = useMutation({
    mutationFn: (input: {
      title: string;
      folderId: string | null;
      contentMd: string;
      aiExcluded: boolean;
    }) => updateDocument(documentId, input),
    onSuccess: (saved) => {
      queryClient.setQueryData(["kb", "document", documentId], saved);
      void queryClient.invalidateQueries({ queryKey: ["kb", "tree", projectId] });
      void queryClient.invalidateQueries({ queryKey: ["kb", "search", projectId] });
    },
  });

  const deleteMutation = useMutation({
    mutationFn: () => deleteDocument(documentId),
    onSuccess: () => {
      queryClient.removeQueries({ queryKey: ["kb", "document", documentId] });
      void queryClient.invalidateQueries({ queryKey: ["kb", "tree", projectId] });
      void queryClient.invalidateQueries({ queryKey: ["kb", "search", projectId] });
      navigate(`/projects/${projectId}/kb`);
    },
  });

  useEffect(() => {
    const document = documentQuery.data;
    if (document && projectId && document.projectId !== projectId) {
      navigate(`/projects/${document.projectId}/kb/documents/${document.id}`, {
        replace: true,
      });
    }
  }, [documentQuery.data, navigate, projectId]);

  const backToLibrary = () => navigate(`/projects/${projectId}/kb`);

  if (documentQuery.isPending || treeQuery.isPending) {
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
        <Link to={`/projects/${projectId}/kb`} className={secondaryButtonClass}>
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
        <button type="button" onClick={backToLibrary} className={secondaryButtonClass}>
          返回知识库
        </button>
      </div>
    );
  }

  const document = documentQuery.data;
  if (!document) {
    return (
      <div className="space-y-4">
        <PageHeader eyebrow="知识库文档" title="无法打开文档" />
        <ErrorState message="文档数据为空。" />
        <Link to={`/projects/${projectId}/kb`} className={secondaryButtonClass}>
          返回知识库
        </Link>
      </div>
    );
  }

  const folders = treeQuery.data?.folders ?? [];

  return (
    <DocumentEditor
      key={document.id}
      document={document}
      folders={folders}
      saving={saveMutation.isPending}
      deleting={deleteMutation.isPending}
      saveError={
        saveMutation.error ? errorMessage(saveMutation.error) : null
      }
      deleteError={
        deleteMutation.error ? errorMessage(deleteMutation.error) : null
      }
      onSave={(input) => saveMutation.mutate(input)}
      onDelete={() => deleteMutation.mutate()}
      onCancelDelete={() => deleteMutation.reset()}
      onBack={backToLibrary}
    />
  );
}
