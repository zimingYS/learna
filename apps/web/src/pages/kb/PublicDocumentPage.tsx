import { useParams } from "react-router-dom";

import { DocumentWorkspace } from "../../features/kb/DocumentWorkspace";

export function PublicDocumentPage() {
  const { documentId = "" } = useParams<{ documentId: string }>();

  return <DocumentWorkspace documentId={documentId} publicMode />;
}
