import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { badgeClass, smallButtonClass, selectClass } from "../../shared/ui/styles";
import {
  attachTag,
  detachTag,
  listEntityTags,
  listTags,
  type EntityType,
  type Tag,
} from "./api";

export function EntityTags({
  entityType,
  entityId,
  projectId,
  canEdit = true,
}: {
  entityType: EntityType;
  entityId: string;
  projectId?: string | null;
  canEdit?: boolean;
}) {
  const queryClient = useQueryClient();
  const [picking, setPicking] = useState(false);
  const [selectedTagId, setSelectedTagId] = useState("");
  const [error, setError] = useState<string | null>(null);

  const tagsQuery = useQuery({
    queryKey: ["entityTags", entityType, entityId],
    queryFn: () => listEntityTags(entityType, entityId),
  });

  const availableQuery = useQuery({
    queryKey: ["tagsForEntity", projectId ?? "public"],
    enabled: picking,
    queryFn: async (): Promise<Tag[]> => {
      const publicTags = await listTags({ scope: "public" });
      if (!projectId) return publicTags;
      const projectTags = await listTags({ scope: "project", projectId });
      return [...publicTags, ...projectTags];
    },
  });

  const refresh = async () => {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["entityTags", entityType, entityId] }),
      queryClient.invalidateQueries({ queryKey: ["search"] }),
    ]);
  };

  const attachMutation = useMutation({
    mutationFn: (tagId: string) => attachTag(entityType, entityId, { tagId }),
    onSuccess: async () => {
      setSelectedTagId("");
      setError(null);
      await refresh();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  const detachMutation = useMutation({
    mutationFn: (tagId: string) => detachTag(entityType, entityId, tagId),
    onSuccess: async () => {
      setError(null);
      await refresh();
    },
    onError: (caught) => setError(errorMessage(caught)),
  });

  const attached = tagsQuery.data ?? [];
  const attachedIds = new Set(attached.map((tag) => tag.id));
  const candidates = (availableQuery.data ?? []).filter((tag) => !attachedIds.has(tag.id));

  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {attached.map((tag) => (
        <span
          key={tag.id}
          className={`${badgeClass} gap-1 bg-sky-50 text-sky-800 ring-1 ring-inset ring-sky-100`}
        >
          {tag.scope === "public" ? "公共 · " : ""}
          {tag.name}
          {canEdit ? (
            <button
              type="button"
              aria-label={`移除标签 ${tag.name}`}
              onClick={() => detachMutation.mutate(tag.id)}
              disabled={detachMutation.isPending}
              className="ml-0.5 text-sky-500 transition-colors hover:text-sky-900"
            >
              ×
            </button>
          ) : null}
        </span>
      ))}
      {canEdit ? (
        <button
          type="button"
          onClick={() => setPicking((value) => !value)}
          className={smallButtonClass}
          aria-expanded={picking}
        >
          {picking ? "收起" : "＋标签"}
        </button>
      ) : null}
      {picking ? (
        <span className="flex items-center gap-1">
          <label className="sr-only" htmlFor={`tag-picker-${entityType}-${entityId}`}>
            选择标签
          </label>
          <select
            id={`tag-picker-${entityType}-${entityId}`}
            value={selectedTagId}
            onChange={(event) => setSelectedTagId(event.target.value)}
            className={`${selectClass} w-40 py-1 text-xs`}
          >
            <option value="">
              {availableQuery.isLoading ? "加载中…" : candidates.length ? "选择标签" : "暂无可用标签"}
            </option>
            {candidates.map((tag) => (
              <option key={tag.id} value={tag.id}>
                {tag.scope === "public" ? "[公共] " : "[项目] "}
                {tag.name}
              </option>
            ))}
          </select>
          <button
            type="button"
            disabled={!selectedTagId || attachMutation.isPending}
            onClick={() => attachMutation.mutate(selectedTagId)}
            className={smallButtonClass}
          >
            添加
          </button>
        </span>
      ) : null}
      {error ? (
        <span role="alert" className="w-full text-xs text-rose-700">
          {error}
        </span>
      ) : null}
    </div>
  );
}
