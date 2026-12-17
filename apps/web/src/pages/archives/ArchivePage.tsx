import { useQuery } from "@tanstack/react-query";
import { Link, useNavigate, useParams } from "react-router-dom";

import { useAuth } from "../../features/auth/AuthProvider";
import { getArchive } from "../../features/records/api";
import { EntityTags } from "../../features/tags/EntityTags";
import { addDays, formatMinutes, formatTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { PageHeader } from "../../shared/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { AiExcludedBadge } from "../../shared/ui/StatusBadge";
import {
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
} from "../../shared/ui/styles";

const datePattern = /^\d{4}-\d{2}-\d{2}$/;

export function ArchivePage() {
  const { date = "" } = useParams();
  const navigate = useNavigate();
  const { user, currentLearningDate } = useAuth();
  const today = currentLearningDate ?? "";
  const timezone = user?.timezone ?? "UTC";

  const validDate = datePattern.test(date);
  const futureDate = validDate && Boolean(today) && date > today;
  const archiveQuery = useQuery({
    queryKey: ["archive", date],
    queryFn: () => getArchive(date),
    enabled: validDate && !futureDate && Boolean(today),
  });

  const previousDate = validDate ? addDays(date, -1) : today;
  const nextDate = validDate ? addDays(date, 1) : today;
  const datePicker = (
    <div className="flex flex-wrap items-center gap-2">
      <label htmlFor="archive-date" className="sr-only">
        选择学习日
      </label>
      <input
        id="archive-date"
        type="date"
        value={validDate ? date : today}
        max={today || undefined}
        onChange={(event) => {
          const next = event.target.value;
          if (next) {
            navigate(`/archives/${next}`);
          }
        }}
        className={`${inputClass} w-auto`}
        disabled={!today}
      />
      {validDate ? (
        <>
          <Link to={`/archives/${previousDate}`} className={secondaryButtonClass}>
            ← 前一天
          </Link>
          {date < today ? (
            <Link to={`/archives/${nextDate}`} className={secondaryButtonClass}>
              后一天 →
            </Link>
          ) : null}
          {date !== today ? (
            <Link to={`/archives/${today}`} className={secondaryButtonClass}>
              回到今天
            </Link>
          ) : null}
        </>
      ) : null}
    </div>
  );

  if (!today) {
    return <LoadingState label="正在确定当前学习日…" />;
  }

  if (!validDate || futureDate) {
    return (
      <div className="space-y-6">
        <PageHeader
          eyebrow="每日档案"
          title="每日档案"
          description="按账户学习时区 4:00 切日，查看当天所有项目的学习记录。"
          actions={
            <Link to="/records/new" className={primaryButtonClass}>
              记一笔
            </Link>
          }
        />
        {datePicker}
        <ErrorState
          message={
            futureDate ? "不能查看未来的学习档案，请选择今天或更早的日期。" : "日期格式无效。"
          }
        />
        <Link to={`/archives/${today}`} className={secondaryButtonClass}>
          查看今天的学习档案
        </Link>
      </div>
    );
  }

  const archive = archiveQuery.data;
  const entryCount =
    archive?.sections.reduce((sum, section) => sum + section.entries.length, 0) ?? 0;

  return (
    <div className="space-y-6">
      <PageHeader
        eyebrow="每日档案"
        title="每日档案"
        description="按账户学习时区 4:00 切日，查看当天所有项目的学习记录。"
        actions={
          <Link to="/records/new" className={primaryButtonClass}>
            记一笔
          </Link>
        }
      />
      {datePicker}

      {archiveQuery.isPending ? (
        <LoadingState label="正在加载这一天的学习档案…" />
      ) : archiveQuery.isError ? (
        <ErrorState
          message={errorMessage(archiveQuery.error)}
          onRetry={() => void archiveQuery.refetch()}
        />
      ) : archive ? (
        <>
          <section className={`${cardClass} flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between`}>
            <div>
              <p className="text-sm text-slate-500">学习日 {archive.date}</p>
              <p className="mt-1 text-3xl font-semibold tracking-tight text-slate-950">
                {formatMinutes(archive.totalMinutes)}
              </p>
            </div>
            <div className="text-sm text-slate-500">
              {archive.date === today ? "今天" : "历史学习日"} · {archive.sections.length} 个项目 ·{" "}
              {entryCount} 条学习内容
            </div>
          </section>

          {archive.sections.length === 0 ? (
            <EmptyState
              title="这一天还没有学习记录"
              description="把今天学到的内容记下来，它们会按学习日和项目整理进这里。"
              action={
                <Link to="/records/new" className={primaryButtonClass}>
                  记一笔
                </Link>
              }
            />
          ) : (
            <div className="space-y-4">
              {archive.sections.map((section) => (
                <section key={section.project.id} className={cardClass}>
                  <header className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-3">
                    <Link
                      to={`/projects/${section.project.id}`}
                      className="text-base font-semibold text-slate-900 transition-colors hover:text-emerald-700"
                    >
                      {section.project.name}
                    </Link>
                    <span className="text-sm font-medium text-slate-600">
                      {formatMinutes(section.totalMinutes)}
                    </span>
                  </header>
                  <ul className="divide-y divide-slate-100">
                    {section.entries.map((entry) => (
                      <li
                        key={entry.id}
                        className="flex flex-col gap-3 py-3 sm:flex-row sm:items-start sm:justify-between"
                      >
                        <div className="min-w-0">
                          <p className="whitespace-pre-wrap break-words text-sm leading-6 text-slate-800">
                            {entry.content}
                          </p>
                          <div className="mt-1 flex flex-wrap items-center gap-2 text-xs text-slate-500">
                            <span>{formatTime(entry.occurredAt, timezone)}</span>
                            <span aria-hidden="true">·</span>
                            <span>{entry.minutes} 分钟</span>
                            {entry.aiExcluded ? <AiExcludedBadge /> : null}
                          </div>
                          <div className="mt-2 flex flex-wrap items-center gap-2">
                            <span className="text-xs font-medium text-slate-500">标签</span>
                            <EntityTags
                              entityType="record_entry"
                              entityId={entry.id}
                              projectId={section.project.id}
                            />
                          </div>
                        </div>
                        <Link
                          to={`/records/${entry.recordId}/edit`}
                          className={smallButtonClass}
                        >
                          编辑该次记录
                        </Link>
                      </li>
                    ))}
                  </ul>
                </section>
              ))}
              <p className="text-xs leading-5 text-slate-500">
                “编辑该次记录”会打开整条记录；一次记录包含多个项目条目时，修改会影响该次记录的全部条目。
              </p>
            </div>
          )}
        </>
      ) : null}
    </div>
  );
}
