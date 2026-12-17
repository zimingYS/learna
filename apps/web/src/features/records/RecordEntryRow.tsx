import type { Project } from "../projects/api";
import { projectStatusLabel } from "../../shared/ui/StatusBadge";
import { inputClass, selectClass, smallDangerButtonClass, textareaClass } from "../../shared/ui/styles";
import type { RecordEntryDraft } from "./draft";

export function RecordEntryRow({
  entry,
  index,
  projects,
  usedProjectIds,
  canRemove,
  onChange,
  onRemove,
}: {
  entry: RecordEntryDraft;
  index: number;
  projects: Project[];
  usedProjectIds: Set<string>;
  canRemove: boolean;
  onChange: (next: RecordEntryDraft) => void;
  onRemove: () => void;
}) {
  const projectSelectId = `record-entry-project-${entry.key}`;
  const contentId = `record-entry-content-${entry.key}`;
  const minutesId = `record-entry-minutes-${entry.key}`;

  const availableProjects = projects.filter(
    (project) => project.id === entry.projectId || !usedProjectIds.has(project.id),
  );

  function patch(partial: Partial<RecordEntryDraft>) {
    onChange({ ...entry, ...partial });
  }

  return (
    <div className="rounded-2xl border border-slate-200 bg-slate-50/50 p-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="text-sm font-semibold text-slate-800">条目 {index + 1}</h3>
        <button
          type="button"
          onClick={onRemove}
          disabled={!canRemove}
          className={smallDangerButtonClass}
        >
          删除条目
        </button>
      </div>

      <div className="mt-3 grid gap-3 sm:grid-cols-[minmax(0,1fr)_160px]">
        <div>
          <label htmlFor={projectSelectId} className="mb-1.5 block text-xs font-medium text-slate-600">
            所属项目
          </label>
          <select
            id={projectSelectId}
            value={entry.projectId}
            onChange={(event) => patch({ projectId: event.target.value })}
            className={selectClass}
          >
            <option value="">请选择项目</option>
            {availableProjects.map((project) => (
              <option key={project.id} value={project.id}>
                {project.name}（{projectStatusLabel(project.status)}）
              </option>
            ))}
          </select>
        </div>
        <div>
          <label htmlFor={minutesId} className="mb-1.5 block text-xs font-medium text-slate-600">
            本条时长（分钟）
          </label>
          <input
            id={minutesId}
            type="number"
            min={1}
            step={1}
            value={entry.minutes}
            onChange={(event) => patch({ minutes: event.target.value })}
            placeholder="例如 45"
            className={inputClass}
          />
        </div>
      </div>

      <div className="mt-3">
        <label htmlFor={contentId} className="mb-1.5 block text-xs font-medium text-slate-600">
          学习内容
        </label>
        <textarea
          id={contentId}
          value={entry.content}
          onChange={(event) => patch({ content: event.target.value })}
          rows={3}
          placeholder="这次在这个项目里具体学了什么？"
          className={textareaClass}
        />
      </div>

      <label className="mt-3 inline-flex items-center gap-2 text-xs text-slate-600">
        <input
          type="checkbox"
          checked={entry.aiExcluded}
          onChange={(event) => patch({ aiExcluded: event.target.checked })}
          className="h-4 w-4 rounded border-slate-300 text-emerald-600"
        />
        本条不参与 AI
      </label>
    </div>
  );
}
