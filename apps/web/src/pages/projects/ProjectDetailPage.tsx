import { useParams } from "react-router-dom";

import { PlaceholderPage } from "../../shared/ui/PlaceholderPage";

export function ProjectDetailPage() {
  const { projectId } = useParams<{ projectId: string }>();

  return (
    <PlaceholderPage
      title="项目详情"
      description={`项目 ${
        projectId ?? "—"
      } 的概览、目标进度与统计将在 PoC P2–P3 阶段接入。`}
    />
  );
}
