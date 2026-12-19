import { useEffect, useState, type FormEvent } from "react";
import { useQuery } from "@tanstack/react-query";
import { Link, useSearchParams } from "react-router-dom";

import { formatDateTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import {
  badgeClass,
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  selectClass,
} from "../../shared/ui/styles";
import { EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { useAuth } from "../../features/auth/AuthProvider";
import {
  listProjects,
  type Project,
} from "../../features/projects/api";
import { search, type SearchEntityType, type SearchResultItem } from "../../features/search/api";
import { listTags, type Tag } from "../../features/tags/api";

const ENTITY_TYPES: Array<{ value: SearchEntityType; label: string }> = [
  { value: "project", label: "项目" },
  { value: "stage", label: "阶段" },
  { value: "goal", label: "目标" },
  { value: "task", label: "任务" },
  { value: "record_entry", label: "记录" },
  { value: "kb_document", label: "知识库文档" },
  { value: "analysis_report", label: "分析报告" },
  { value: "attachment", label: "附件" },
];

const ENTITY_LABELS: Record<SearchEntityType, string> = {
  project: "项目",
  stage: "阶段",
  goal: "目标",
  task: "任务",
  record_entry: "记录",
  kb_document: "知识库文档",
  analysis_report: "分析报告",
  attachment: "附件",
};

const ENTITY_BADGE_CLASSES: Record<SearchEntityType, string> = {
  project: "bg-emerald-100 text-emerald-800",
  stage: "bg-violet-100 text-violet-800",
  goal: "bg-sky-100 text-sky-800",
  task: "bg-amber-100 text-amber-800",
  record_entry: "bg-rose-100 text-rose-800",
  kb_document: "bg-slate-100 text-slate-700",
  analysis_report: "bg-indigo-100 text-indigo-800",
  attachment: "bg-teal-100 text-teal-800",
};

interface AppliedSearch {
  q: string;
  types?: SearchEntityType[];
  projectId?: string;
  tagId?: string;
}

function resultPath(item: SearchResultItem): string {
  if (item.entityType === "project") {
    return `/projects/${item.id}`;
  }
  if (item.entityType === "attachment") {
    return "/attachments";
  }
  if (item.entityType === "kb_document") {
    if (!item.projectId) return `/knowledge/documents/${item.id}`;
    return `/projects/${item.projectId}/kb/documents/${item.id}`;
  }
  return `/projects/${item.projectId}`;
}

export function SearchPage() {
  const { user } = useAuth();
  const timezone = user?.timezone ?? "UTC";
  const [searchParams, setSearchParams] = useSearchParams();
  const urlQuery = searchParams.get("q")?.trim() ?? "";
  const [input, setInput] = useState(urlQuery);
  const [types, setTypes] = useState<SearchEntityType[]>([]);
  const [projectId, setProjectId] = useState("");
  const [tagId, setTagId] = useState("");
  const [applied, setApplied] = useState<AppliedSearch | null>(
    urlQuery ? { q: urlQuery } : null,
  );

  useEffect(() => {
    setInput(urlQuery);
    if (!urlQuery) {
      setApplied(null);
      return;
    }
    setApplied((current) => ({
      q: urlQuery,
      types: current?.types,
      projectId: current?.projectId,
      tagId: current?.tagId,
    }));
  }, [urlQuery]);

  const projectsQuery = useQuery({
    queryKey: ["projects"],
    queryFn: () => listProjects(),
  });
  const tagsQuery = useQuery({ queryKey: ["tags"], queryFn: () => listTags() });

  const searchQuery = useQuery({
    queryKey: ["search", applied],
    queryFn: () => search(applied ?? { q: "" }),
    enabled: Boolean(applied?.q),
  });

  function toggleType(value: SearchEntityType) {
    setTypes((current) =>
      current.includes(value)
        ? current.filter((item) => item !== value)
        : [...current, value],
    );
  }

  function handleSubmit(event: FormEvent) {
    event.preventDefault();
    const query = input.trim();
    if (!query) {
      setSearchParams({}, { replace: true });
      setApplied(null);
      return;
    }
    setSearchParams({ q: query }, { replace: true });
    setApplied({
      q: query,
      types: types.length > 0 ? types : undefined,
      projectId: projectId || undefined,
      tagId: tagId || undefined,
    });
  }

  function resetFilters() {
    setSearchParams({}, { replace: true });
    setInput("");
    setTypes([]);
    setProjectId("");
    setTagId("");
    setApplied(null);
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="搜索"
        description="搜索项目、阶段、目标、任务、学习记录条目与当前知识库文档。标签与项目过滤可以进一步缩小结果。"
        actions={
          <Link to="/settings#tags" className={secondaryButtonClass}>
            管理标签与分类
          </Link>
        }
      />

      <form onSubmit={handleSubmit} className={`${cardClass} space-y-4`}>
        <div className="flex flex-col gap-2 sm:flex-row">
          <label className="sr-only" htmlFor="search-query">
            搜索关键词
          </label>
          <div className="relative min-w-0 sm:flex-1">
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeLinecap="round"
              strokeLinejoin="round"
              className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-400"
            >
              <circle cx="11" cy="11" r="7" />
              <path d="m20 20-4-4" />
            </svg>
            <input
              id="search-query"
              value={input}
              onChange={(event) => setInput(event.target.value)}
              maxLength={100}
              enterKeyHint="search"
              placeholder="输入关键词，例如：复盘、函数、错题…"
              className={`${inputClass} pl-10`}
            />
          </div>
          <button type="submit" className={primaryButtonClass}>
            搜索
          </button>
          <button type="button" onClick={resetFilters} className={secondaryButtonClass}>
            清空
          </button>
        </div>

        <div>
          <p className="mb-2 text-xs font-medium text-slate-600">实体类型（不选则搜索全部）</p>
          <div className="flex flex-wrap gap-2">
            {ENTITY_TYPES.map((entity) => {
              const checked = types.includes(entity.value);
              return (
                <label
                  key={entity.value}
                  className={`inline-flex cursor-pointer items-center gap-1.5 whitespace-nowrap rounded-full border px-3 py-1.5 text-xs font-medium transition-colors duration-150 ${
                    checked
                      ? "border-emerald-300 bg-emerald-50 text-emerald-800"
                      : "border-slate-300 bg-white text-slate-600 hover:border-slate-400 hover:bg-slate-50 hover:text-slate-900"
                  }`}
                >
                  <input
                    type="checkbox"
                    checked={checked}
                    onChange={() => toggleType(entity.value)}
                    className="l-chip-check"
                  />
                  {entity.label}
                </label>
              );
            })}
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <div>
            <label htmlFor="search-project" className="mb-1.5 block text-xs font-medium text-slate-600">
              限定项目
            </label>
            <select
              id="search-project"
              value={projectId}
              onChange={(event) => setProjectId(event.target.value)}
              className={selectClass}
            >
              <option value="">全部项目</option>
              {(projectsQuery.data ?? []).map((project: Project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label htmlFor="search-tag" className="mb-1.5 block text-xs font-medium text-slate-600">
              按标签过滤
            </label>
            <select
              id="search-tag"
              value={tagId}
              onChange={(event) => setTagId(event.target.value)}
              className={selectClass}
            >
              <option value="">全部标签</option>
              {(tagsQuery.data ?? []).map((tag: Tag) => (
                <option key={tag.id} value={tag.id}>
                  {tag.name}
                  {tag.scope === "project" ? "（项目标签）" : ""}
                  {tag.categoryName ? ` · ${tag.categoryName}` : ""}
                </option>
              ))}
            </select>
          </div>
        </div>
      </form>

      {!applied ? (
        <EmptyState
          title="开始搜索"
          description="输入关键词后点击搜索。搜索只返回当前账户可访问的数据。"
        />
      ) : searchQuery.isPending ? (
        <LoadingState label="正在搜索…" />
      ) : searchQuery.isError ? (
        <ErrorState message={errorMessage(searchQuery.error)} onRetry={() => void searchQuery.refetch()} />
      ) : searchQuery.data.items.length === 0 ? (
        <EmptyState
          title="没有匹配结果"
          description={`没有找到与「${applied.q}」匹配的内容。可以换一个关键词，或取消部分过滤条件。`}
        />
      ) : (
        <section className="space-y-3">
          <p className="text-sm text-slate-500">
            找到 {searchQuery.data.items.length} 条与「{searchQuery.data.query}」相关的内容
          </p>
          <ul className="space-y-3">
            {searchQuery.data.items.map((item) => (
              <li key={`${item.entityType}-${item.id}`} className={cardClass}>
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <span
                        className={`${badgeClass} ${ENTITY_BADGE_CLASSES[item.entityType]}`}
                      >
                        {ENTITY_LABELS[item.entityType]}
                      </span>
                      <Link
                        to={resultPath(item)}
                        className="break-words text-sm font-semibold text-slate-950 underline decoration-slate-300 underline-offset-2 hover:decoration-emerald-500"
                      >
                        {item.title}
                      </Link>
                    </div>
                    <p className="mt-1 text-xs text-slate-500">项目：{item.projectName}</p>
                    {item.snippet ? (
                      <p className="mt-2 break-words text-sm leading-6 text-slate-600">
                        {item.snippet}
                      </p>
                    ) : null}
                  </div>
                  <span className="shrink-0 text-xs text-slate-400">
                    {formatDateTime(item.updatedAt, timezone)}
                  </span>
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
