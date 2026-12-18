import { useParams } from "react-router-dom";

import { DocumentWorkspace } from "../../features/kb/DocumentWorkspace";

export function KnowledgeDocumentPage() {
  const { projectId = "", documentId = "" } = useParams<{
    projectId: string;
    documentId: string;
  }>();

  return <DocumentWorkspace documentId={documentId} projectId={projectId} />;
}
