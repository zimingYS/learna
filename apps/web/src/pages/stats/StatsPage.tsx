import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Link } from "react-router-dom";

import { progressCountText } from "../../features/projects/labels";
import {
  getOverviewStats,
  type EstimateVariance,
  type OverviewGoal,
  type PeriodStats,
  type PlanAdjustment,
} from "../../features/stats/api";
import { ProjectMinutesChart } from "../../features/stats/ProjectMinutesChart";
import { formatMinutes } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { MetricCard } from "../../shared/ui/MetricCard";
import { PageHeader } from "../../shared/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { ProgressBar } from "../../shared/ui/StatusBadge";
import {
  cardClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
} from "../../shared/ui/styles";

type StatRange = "week" | "last30Days";

function formatPercent(percent: number | null): string {
  return percent === null ? "—" : `${percent}%`;
}

function formatRange(from: string, to: string): string {
  return from === to ? from : `${from} 至 ${to}`;
}

function groupGoals(goals: OverviewGoal[]): Array<{
  projectId: string;
  projectName: string;
  goals: OverviewGoal[];
}> {
  const groups = new Map<
    string,
    { projectId: string; projectName: string; goals: OverviewGoal[] }
  >();

  for (const goal of goals) {
    const existing = groups.get(goal.projectId);
    if (existing) {
      existing.goals.push(goal);
    } else {
      groups.set(goal.projectId, {
        projectId: goal.projectId,
        projectName: goal.projectName,
        goals: [goal],
      });
    }
  }

  return [...groups.values()].sort((left, right) =>
    left.projectName.localeCompare(right.projectName, "zh-Hans-CN"),
  );
}

function periodLabel(range: StatRange): string {
  return range === "week" ? "本周" : "近 30 天";
}

function PlanCompletionRow({
  label,
  period,
}: {
  label: string;
  period: PeriodStats;
}) {
  const { done, planned, percent } = period.planCompletion;

  return (
    <div>
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <span className="text-sm text-slate-600">{label}</span>
        <span className="text-sm font-semibold text-slate-900">
          {planned === 0 ? "—" : `${formatPercent(percent)} · ${done}/${planned} 项`}
        </span>
      </div>
      {planned > 0 ? (
        <div className="mt-2">
          <ProgressBar percent={percent ?? 0} tone="emerald" />
        </div>
      ) : (
        <p className="mt-1 text-xs text-slate-500">这个周期暂无可统计的计划项。</p>
      )}
    </div>
  );
}

function PlanAdjustmentRow({
  label,
  adjustment,
}: {
  label: string;
  adjustment: PlanAdjustment;
}) {
  const { adjusted, planned, percent } = adjustment;

  return (
    <div>
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <span className="text-sm text-slate-600">{label}</span>
        <span className="text-sm font-semibold text-slate-900">
          {planned === 0
            ? "—"
            : `${formatPercent(percent)} · ${adjusted}/${planned} 项`}
        </span>
      </div>
      {planned > 0 ? (
        <div className="mt-2">
          <ProgressBar percent={percent ?? 0} tone="amber" />
        </div>
      ) : (
        <p className="mt-1 text-xs text-slate-500">这个周期暂无可统计的初始计划。</p>
      )}
    </div>
  );
}

function EstimateVarianceRow({
  label,
  variance,
}: {
  label: string;
  variance: EstimateVariance;
}) {
  return (
    <div className="flex flex-wrap items-baseline justify-between gap-2">
      <span className="text-sm text-slate-600">{label}</span>
      <span className="text-sm font-semibold text-slate-900">
        {variance.sampleCount === 0 || variance.medianRatio == null
          ? "—"
          : `${variance.medianRatio.toFixed(2)}× · ${variance.sampleCount} 个样本`}
      </span>
    </div>
  );
}

export function StatsPage() {
  const [range, setRange] = useState<StatRange>("week");
  const statsQuery = useQuery({
    queryKey: ["stats", "overview"],
    queryFn: getOverviewStats,
  });

  if (statsQuery.isPending) {
    return <LoadingState label="正在汇总学习数据…" />;
  }

  if (statsQuery.isError) {
    return (
      <div className="space-y-4">
        <PageHeader title="统计" description="口径统一的学习时长、计划完成与目标进度。" />
        <ErrorState
          message={errorMessage(statsQuery.error)}
          onRetry={() => void statsQuery.refetch()}
        />
      </div>
    );
  }

  const overview = statsQuery.data;
  const currentPeriod = overview[range];
  const goalGroups = groupGoals(overview.goals);
  const periodTotal = currentPeriod.totalMinutes;

  return (
    <div className="space-y-6">
      <PageHeader
        eyebrow="反馈"
        title="统计"
        description={
          <>
            账户时区 {overview.timezone} · 4:00 切日，实时汇总学习时长、计划完成与稳定性、目标进度。
          </>
        }
        actions={
          <Link to="/records/new" className={primaryButtonClass}>
            记一笔
          </Link>
        }
      />

      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard
          label="本周学习时长"
          value={formatMinutes(overview.week.totalMinutes)}
          hint={formatRange(overview.week.from, overview.week.to)}
        />
        <MetricCard
          label="近 30 天学习时长"
          value={formatMinutes(overview.last30Days.totalMinutes)}
          hint={formatRange(overview.last30Days.from, overview.last30Days.to)}
        />
        <MetricCard
          label="本周计划完成率"
          value={formatPercent(overview.week.planCompletion.percent)}
          hint={
            overview.week.planCompletion.planned === 0
              ? "本周暂无计划项"
              : `${overview.week.planCompletion.done}/${overview.week.planCompletion.planned} 项`
          }
        />
        <MetricCard
          label="近 7 天活跃天数"
          value={`${overview.activeDays7} 天`}
          hint="至少有一条学习记录的学习日"
        />
      </div>

      <div className="grid gap-4 lg:grid-cols-[minmax(0,1.4fr)_minmax(18rem,1fr)]">
        <section className={`${cardClass} space-y-4`}>
          <header className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="text-base font-semibold text-slate-950">项目时长分摊</h2>
              <p className="mt-1 text-sm text-slate-500">
                {periodLabel(range)} · {formatRange(currentPeriod.from, currentPeriod.to)}
              </p>
            </div>
            <div className="flex items-center gap-2" role="group" aria-label="统计周期">
              {(["week", "last30Days"] as const).map((option) => (
                <button
                  key={option}
                  type="button"
                  onClick={() => setRange(option)}
                  aria-pressed={range === option}
                  className={
                    range === option
                      ? `${smallButtonClass} border-emerald-600 bg-emerald-50 text-emerald-700`
                      : smallButtonClass
                  }
                >
                  {periodLabel(option)}
                </button>
              ))}
            </div>
          </header>

          {currentPeriod.byProject.length === 0 ? (
            <EmptyState
              title="这个周期还没有学习记录"
              description="记录一次学习后，这里会按项目显示时长分摊。"
              action={
                <Link to="/records/new" className={secondaryButtonClass}>
                  记一笔
                </Link>
              }
            />
          ) : (
            <>
              <div className="flex flex-wrap items-baseline gap-2">
                <span className="text-2xl font-semibold tracking-tight text-slate-950">
                  {formatMinutes(periodTotal)}
                </span>
                <span className="text-sm text-slate-500">
                  由 {currentPeriod.byProject.length} 个项目分摊
                </span>
              </div>
              <ProjectMinutesChart items={currentPeriod.byProject} />
            </>
          )}
        </section>

        <section className={`${cardClass} space-y-5`}>
          <div>
            <h2 className="text-base font-semibold text-slate-950">计划完成</h2>
            <p className="mt-1 text-sm text-slate-500">
              计划完成率按日最终计划结算，排除取消项。
            </p>
          </div>
          <PlanCompletionRow label="本周" period={overview.week} />
          <PlanCompletionRow label="近 30 天" period={overview.last30Days} />

          <div className="border-t border-slate-200 pt-4">
            <h3 className="text-sm font-semibold text-slate-900">计划调整率</h3>
            <p className="mt-1 text-xs leading-5 text-slate-500">
              周期内初始计划中，发生顺延或取消的比例。
            </p>
            <div className="mt-3 space-y-3">
              <PlanAdjustmentRow
                label="本周"
                adjustment={overview.week.planAdjustment}
              />
              <PlanAdjustmentRow
                label="近 30 天"
                adjustment={overview.last30Days.planAdjustment}
              />
            </div>
          </div>

          <div className="border-t border-slate-200 pt-4">
            <h3 className="text-sm font-semibold text-slate-900">估时偏差</h3>
            <p className="mt-1 text-xs leading-5 text-slate-500">
              已完成任务的实际用时 ÷ 估时中位数；大于 1 表示估时偏短。
            </p>
            <div className="mt-3 space-y-1.5">
              <EstimateVarianceRow
                label="本周"
                variance={overview.week.estimateVariance}
              />
              <EstimateVarianceRow
                label="近 30 天"
                variance={overview.last30Days.estimateVariance}
              />
            </div>
          </div>
        </section>
      </div>

      <section className={`${cardClass} space-y-4`}>
        <div>
          <h2 className="text-base font-semibold text-slate-950">目标进度</h2>
          <p className="mt-1 text-sm text-slate-500">
            按项目分组展示；进度按目标的标准类型计算，未知标准不计入平均。
          </p>
        </div>

        {goalGroups.length === 0 ? (
          <EmptyState
            title="还没有目标"
            description="在项目里创建目标并关联任务后，这里会显示进度汇总。"
            action={
              <Link to="/projects" className={secondaryButtonClass}>
                查看项目
              </Link>
            }
          />
        ) : (
          <div className="grid gap-4 lg:grid-cols-2">
            {goalGroups.map((group) => (
              <article
                key={group.projectId}
                className="rounded-xl border border-slate-200 bg-slate-50/60 p-4"
              >
                <header className="flex flex-wrap items-center justify-between gap-2">
                  <Link
                    to={`/projects/${group.projectId}`}
                    className="text-sm font-semibold text-slate-900 transition-colors hover:text-emerald-700"
                  >
                    {group.projectName}
                  </Link>
                  <span className="text-xs text-slate-500">
                    {group.goals.length} 个目标
                  </span>
                </header>
                <ul className="mt-3 space-y-4">
                  {group.goals.map((goal) => (
                    <li key={goal.goalId}>
                      <div className="flex flex-wrap items-baseline justify-between gap-2">
                        <span className="text-sm text-slate-700">{goal.title}</span>
                        <span className="text-sm font-semibold text-slate-900">
                          {formatPercent(goal.progress.percent)}
                        </span>
                      </div>
                      <div className="mt-2">
                        <ProgressBar percent={goal.progress.percent} tone="sky" />
                      </div>
                      <p className="mt-1 text-xs text-slate-500">
                        {progressCountText(goal.progress)}
                        {goal.progress.totalCount > goal.progress.computableCount
                          ? ` · ${goal.progress.totalCount - goal.progress.computableCount} 项标准待接入`
                          : ""}
                      </p>
                    </li>
                  ))}
                </ul>
              </article>
            ))}
          </div>
        )}
      </section>

      <p className="text-xs leading-5 text-slate-500">
        统计只展示当前账户在对应学习日内的数据；修改记录后会实时反映。V0.2 使用固定统计周期，不提供自定义时间范围与导出。
      </p>
    </div>
  );
}
