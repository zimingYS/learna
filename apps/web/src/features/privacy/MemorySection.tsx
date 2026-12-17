import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { errorMessage } from "../../shared/lib/errors";
import { Alert, EmptyState, ErrorState, LoadingState } from "../../shared/ui/states";
import { primaryButtonClass, smallButtonClass } from "../../shared/ui/styles";

import { createMemory, deleteMemory, listMemories } from "./api";

export function MemorySection() {
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState("");
  const [success, setSuccess] = useState<string | null>(null);
  const memoriesQuery = useQuery({
    queryKey: ["aiMemories"],
    queryFn: () => listMemories(),
  });
  const createMutation = useMutation({
    mutationFn: () => createMemory({ content: draft }),
    onSuccess: async () => {
      setDraft("");
      setSuccess("记忆已保存。");
      await queryClient.invalidateQueries({ queryKey: ["aiMemories"] });
    },
  });
  const deleteMutation = useMutation({
    mutationFn: (id: string) => deleteMemory(id),
    onSuccess: async () => {
      setSuccess("记忆已删除。");
      await queryClient.invalidateQueries({ queryKey: ["aiMemories"] });
    },
  });

  return (
    <section className="max-w-2xl rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
      <h2 className="text-base font-semibold text-slate-950">AI 长期记忆</h2>
      <p className="mt-1 text-sm leading-6 text-slate-600">
        只有你明确保存的内容才会作为长期偏好提供给 AI。对话本身不会自动变成事实记录。
      </p>
      {success ? <Alert tone="success">{success}</Alert> : null}
      {createMutation.isError ? <Alert>{errorMessage(createMutation.error)}</Alert> : null}
      {deleteMutation.isError ? <Alert>{errorMessage(deleteMutation.error)}</Alert> : null}
      <div className="mt-4 flex gap-2">
        <input
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          maxLength={500}
          placeholder="例如：我早上更适合背诵，晚上适合做题"
          className="min-w-0 flex-1 rounded-xl border border-slate-300 px-3 py-2 text-sm"
        />
        <button
          type="button"
          disabled={!draft.trim() || createMutation.isPending}
          onClick={() => {
            setSuccess(null);
            createMutation.mutate();
          }}
          className={primaryButtonClass}
        >
          添加
        </button>
      </div>
      {memoriesQuery.isPending ? <LoadingState /> : null}
      {memoriesQuery.isError ? (
        <ErrorState message={errorMessage(memoriesQuery.error)} onRetry={() => void memoriesQuery.refetch()} />
      ) : null}
      {memoriesQuery.data && memoriesQuery.data.items.length === 0 ? (
        <EmptyState title="还没有长期记忆" description="添加偏好后，AI 会在对话中参考这些内容。" />
      ) : null}
      <ul className="mt-4 space-y-2">
        {memoriesQuery.data?.items.map((memory) => (
          <li
            key={memory.id}
            className="flex items-start justify-between gap-3 rounded-xl border border-slate-200 p-3 text-sm"
          >
            <span className="leading-6 text-slate-700">{memory.content}</span>
            <button
              type="button"
              disabled={deleteMutation.isPending}
              onClick={() => {
                setSuccess(null);
                deleteMutation.mutate(memory.id);
              }}
              className={smallButtonClass}
            >
              删除
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
