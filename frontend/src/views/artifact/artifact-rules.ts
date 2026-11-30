import type {ArtifactLinkType, ArtifactType, Contribution} from "../../api/artifact";

export const ARTIFACT_TYPE_OPTIONS: {value: ArtifactType; label: string}[] = [
  {value: "code_project", label: "代码项目"},
  {value: "running_result", label: "运行成果"},
  {value: "design_work", label: "设计作品"},
  {value: "writing", label: "写作"},
  {value: "audio", label: "音频"},
  {value: "certificate", label: "证书"},
  {value: "other", label: "其他"},
];

export const ARTIFACT_TYPE_LABELS: Record<ArtifactType, string> = {
  code_project: "代码项目",
  running_result: "运行成果",
  design_work: "设计作品",
  writing: "写作",
  audio: "音频",
  certificate: "证书",
  other: "其他",
};

export const ARTIFACT_LINK_TYPE_OPTIONS: {value: ArtifactLinkType; label: string}[] = [
  {value: "git_repo", label: "Git 仓库"},
  {value: "commit", label: "Commit"},
  {value: "pull_request", label: "Pull Request"},
  {value: "demo", label: "演示链接"},
  {value: "other", label: "其他"},
];

export const ARTIFACT_LINK_TYPE_LABELS: Record<ArtifactLinkType, string> = {
  git_repo: "Git 仓库",
  commit: "Commit",
  pull_request: "Pull Request",
  demo: "演示链接",
  other: "其他",
};

export const CONTRIBUTION_LABELS: Record<Contribution, string> = {
  primary: "主要展示",
  supporting: "附带涉及",
};

/// 与服务端一致：只允许 http/https，不校验可达性。
export function validateArtifactUrl(value: string): string | null {
  const url = value.trim();
  if (url.length === 0) {
    return "链接不能为空";
  }
  if (url.length > 2048) {
    return "链接不能超过 2048 字符";
  }
  if (/\s/.test(url)) {
    return "链接不能包含空白字符";
  }
  const lower = url.toLowerCase();
  if (!lower.startsWith("http://") && !lower.startsWith("https://")) {
    return "链接必须以 http:// 或 https:// 开头";
  }
  const rest = lower.startsWith("https://") ? url.slice(8) : url.slice(7);
  const host = rest.split("/")[0];
  if (host === "") {
    return "链接必须包含有效 host";
  }
  return null;
}

export function validateArtifactDraft(
  title: string,
  links: {url: string}[],
): string | null {
  if (title.trim().length === 0) {
    return "成果标题不能为空";
  }
  if (links.length === 0) {
    return "至少添加 1 个链接";
  }
  if (links.length > 20) {
    return "链接不能超过 20 条";
  }
  for (const link of links) {
    const error = validateArtifactUrl(link.url);
    if (error !== null) {
      return error;
    }
  }
  return null;
}

export function formatArtifactDate(value: string): string {
  return new Date(value).toLocaleString("zh-CN", {hour12: false});
}
