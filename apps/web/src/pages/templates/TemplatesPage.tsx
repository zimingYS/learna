import { useMemo, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { formatDateTime } from "../../shared/lib/date";
import { errorMessage } from "../../shared/lib/errors";
import { ConfirmDialog } from "../../shared/ui/Modal";
import { PageHeader } from "../../shared/ui/PageHeader";
import {
  badgeClass,
  cardClass,
  primaryButtonClass,
  secondaryButtonClass,
  smallButtonClass,
  smallDangerButtonClass,
} from "../../shared/ui/styles";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { useAuth } from "../../features/auth/AuthProvider";
import { ProjectCreateDialog } from "../../features/projects/ProjectCreateDialog";
import { projectTypeLabels } from "../../features/projects/labels";
import { TemplateEditorDialog } from "../../features/templates/TemplateEditorDialog";
import {
  deleteTemplate,
  getTemplate,
  listTemplates,
  type TemplateDetail,
  type TemplateSummary,
} from "../../features/templates/api";

export function TemplatesPage() {
  const { user } = useAuth();
  const timezone = user?.timezone ?? "UTC";
  const queryClient = useQueryClient();
  const [createOpen, setCreateOpen] = useState(false);
  const [editTemplate, setEditTemplate] = useState<TemplateDetail | null>(null);
  const [viewTemplate, setViewTemplate] = useState<TemplateDetail | null>(null);
  const [useTemplateId, setUseTemplateId] = useState<string | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<TemplateSummary | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);

  const query = useQuery({ queryKey: ["templates"], queryFn: listTemplates });
  const deleteMutation = useMutation({
    mutationFn: (templateId: string) => deleteTemplate(templateId),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["templates"] }),
        queryClient.invalidateQueries({ queryKey: ["projects"] }),
      ]);
      setDeleteTarget(null);
    },
  });

  const templates = useMemo(() => {
    const items = query.data ?? [];
    return [...items].sort((left, right) => {
      if (left.isBuiltin !== right.isBuiltin) {
        return left.isBuiltin ? -1 : 1;
      }
      return right.updatedAt.localeCompare(left.updatedAt);
    });
  }, [query.data]);

  async function openDetail(templateId: string, readOnly: boolean) {
    setActionError(null);
    try {
      const detail = await getTemplate(templateId);
      if (readOnly) {
        setViewTemplate(detail);
      } else {
        setEditTemplate(detail);
      }
    } catch (caught) {
      setActionError(errorMessage(caught));
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="模板"
        description="内置模板只读可用。你也可以把自己的项目结构另存为模板，后续开始新项目时复用阶段、目标和任务骨架。模板不会包含真实记录、档案、证据或进度。"
        actions={
          <button type="button" onClick={() => setCreateOpen(true)} className={primaryButtonClass}>
            新建模板
          </button>
        }
      />

      {actionError ? <Alert>{actionError}</Alert> : null}

      {query.isPending ? (
        <LoadingState label="加载模板…" />
      ) : query.isError ? (
        <ErrorState message={errorMessage(query.error)} onRetry={() => void query.refetch()} />
      ) : templates.length === 0 ? (
        <EmptyState
          title="还没有模板"
          description="创建一个空白模板，或在项目详情页把已有项目另存为模板。"
          action={
            <button type="button" onClick={() => setCreateOpen(true)} className={secondaryButtonClass}>
              新建模板
            </button>
          }
        />
      ) : (
        <div className="grid gap-4 md:grid-cols-2">
          {templates.map((template) => (
            <article key={template.id} className={cardClass}>
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <h2 className="break-words text-base font-semibold text-slate-950">
                      {template.name}
                    </h2>
                    <span
                      className={`${badgeClass} ${
                        template.isBuiltin
                          ? "bg-emerald-100 text-emerald-800"
                          : "bg-slate-100 text-slate-600"
                      }`}
                    >
                      {template.isBuiltin ? "内置" : "我的"}
                    </span>
                    <span className={`${badgeClass} bg-sky-100 text-sky-800`}>
                      {projectTypeLabels[template.projectType]}
                    </span>
                  </div>
                  {template.description ? (
                    <p className="mt-2 break-words text-sm leading-6 text-slate-600">
                      {template.description}
                    </p>
                  ) : (
                    <p className="mt-2 text-sm text-slate-400">没有填写模板说明</p>
                  )}
                </div>
                <span className={`${badgeClass} shrink-0 bg-slate-100 text-slate-600`}>
                  v{template.currentVersion}
                </span>
              </div>

              <div className="mt-4 flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  onClick={() => setUseTemplateId(template.id)}
                  className={smallButtonClass}
                >
                  使用模板
                </button>
                {template.isBuiltin ? (
                  <button
                    type="button"
                    onClick={() => void openDetail(template.id, true)}
                    className={smallButtonClass}
                  >
                    查看结构
                  </button>
                ) : (
                  <>
                    <button
                      type="button"
                      onClick={() => void openDetail(template.id, false)}
                      className={smallButtonClass}
                    >
                      编辑
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        deleteMutation.reset();
                        setDeleteTarget(template);
                      }}
                      className={smallDangerButtonClass}
                    >
                      删除
                    </button>
                  </>
                )}
              </div>

              <p className="mt-3 text-xs text-slate-400">
                {template.isBuiltin ? "只读 · " : ""}
                更新于 {formatDateTime(template.updatedAt, timezone)}
              </p>
            </article>
          ))}
        </div>
      )}

      <TemplateEditorDialog
        open={createOpen}
        onClose={() => setCreateOpen(false)}
      />
      <TemplateEditorDialog
        open={Boolean(editTemplate)}
        template={editTemplate}
        onClose={() => setEditTemplate(null)}
      />
      <TemplateEditorDialog
        open={Boolean(viewTemplate)}
        template={viewTemplate}
        readOnly
        onClose={() => setViewTemplate(null)}
      />
      <ProjectCreateDialog
        open={Boolean(useTemplateId)}
        initialMode="template"
        initialTemplateId={useTemplateId ?? undefined}
        onClose={() => setUseTemplateId(null)}
      />
      <ConfirmDialog
        open={Boolean(deleteTarget)}
        title="删除模板"
        message={`删除「${deleteTarget?.name ?? ""}」后，已由它创建的项目不受影响，但之后不能再从模板列表中使用它。`}
        confirmLabel="删除"
        pending={deleteMutation.isPending}
        error={deleteMutation.isError ? errorMessage(deleteMutation.error) : null}
        onCancel={() => {
          deleteMutation.reset();
          setDeleteTarget(null);
        }}
        onConfirm={() => {
          if (deleteTarget) {
            deleteMutation.mutate(deleteTarget.id);
          }
        }}
      />
    </div>
  );
}
