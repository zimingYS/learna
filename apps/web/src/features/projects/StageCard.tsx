import { badgeClass, smallButtonClass } from "../../shared/ui/styles";
import { ProgressBar } from "../../shared/ui/StatusBadge";
import { EntityTags } from "../tags/EntityTags";
import type { Stage } from "./api";
import { progressSummary } from "./labels";

export function StageCard({
  stage,
  goalCount,
  onEdit,
  onAddGoal,
}: {
  stage: Stage;
  goalCount: number;
  onEdit: (stage: Stage) => void;
  onAddGoal: (stage: Stage) => void;
}) {
  const totalCount = stage.progress.totalCount;
  const unknownCount = totalCount - stage.progress.computableCount;

  return (
    <article className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h3 className="break-words text-sm font-semibold text-slate-950">{stage.name}</h3>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              {stage.isRequired ? "必需阶段" : "可选阶段"}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              权重 {stage.weight}
            </span>
            <span className={`${badgeClass} bg-slate-100 text-slate-600`}>
              优先级 P{stage.effectivePriority}
            </span>
            {unknownCount > 0 ? (
              <span className={`${badgeClass} bg-amber-100 text-amber-800`}>
                {unknownCount} 项目标标准待接入
              </span>
            ) : null}
          </div>
          {stage.description ? (
            <p className="mt-2 text-xs leading-5 text-slate-500">{stage.description}</p>
          ) : null}
          <p className="mt-2 text-xs text-slate-500">
            {goalCount} 个直接目标
            {stage.startDate || stage.dueDate
              ? ` · ${stage.startDate ?? "未设开始"} → ${stage.dueDate ?? "未设截止"}`
              : ""}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <button type="button" onClick={() => onAddGoal(stage)} className={smallButtonClass}>
            添加目标
          </button>
          <button type="button" onClick={() => onEdit(stage)} className={smallButtonClass}>
            编辑阶段
          </button>
        </div>
      </div>
      <div className="mt-4 space-y-2">
        <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500">
          <span>{progressSummary(stage.progress)}</span>
        </div>
        <ProgressBar percent={stage.progress.percent} />
      </div>
      <div className="mt-3 flex flex-wrap items-center gap-2 border-t border-slate-100 pt-3">
        <span className="text-xs font-medium text-slate-500">标签</span>
        <EntityTags entityType="stage" entityId={stage.id} projectId={stage.projectId} />
      </div>
    </article>
  );
}
