import { useMemo, useState, type FormEvent } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { errorMessage } from "../../shared/lib/errors";
import { ConfirmDialog, Modal } from "../../shared/ui/Modal";
import {
  Alert,
  EmptyState,
  ErrorState,
  LoadingState,
} from "../../shared/ui/states";
import {
  badgeClass,
  cardClass,
  inputClass,
  primaryButtonClass,
  secondaryButtonClass,
  selectClass,
  smallButtonClass,
  smallDangerButtonClass,
} from "../../shared/ui/styles";
import { listProjects } from "../projects/api";

import {
  createTag,
  createTagCategory,
  deleteTag,
  deleteTagCategory,
  listTagCategories,
  listTags,
  updateTag,
  updateTagCategory,
  type CreateTagInput,
  type Tag,
  type TagCategory,
  type TagListFilters,
  type TagScope,
  type UpdateTagInput,
} from "./api";

export function TagManager() {
  const queryClient = useQueryClient();
  const [success, setSuccess] = useState<string | null>(null);
  const [categoryError, setCategoryError] = useState<string | null>(null);
  const [deleteError, setDeleteError] = useState<string | null>(null);

  const [newCategoryName, setNewCategoryName] = useState("");
  const [editingCategoryId, setEditingCategoryId] = useState<string | null>(null);
  const [editingCategoryName, setEditingCategoryName] = useState("");
  const [deletingCategory, setDeletingCategory] = useState<TagCategory | null>(null);

  const [scopeFilter, setScopeFilter] = useState<"" | TagScope>("");
  const [projectFilter, setProjectFilter] = useState("");
  const [categoryFilter, setCategoryFilter] = useState("");
  const [keyword, setKeyword] = useState("");

  const [tagModalOpen, setTagModalOpen] = useState(false);
  const [editingTag, setEditingTag] = useState<Tag | null>(null);
  const [tagName, setTagName] = useState("");
  const [tagScope, setTagScope] = useState<TagScope>("public");
  const [tagProjectId, setTagProjectId] = useState("");
  const [tagCategoryId, setTagCategoryId] = useState("");
  const [tagError, setTagError] = useState<string | null>(null);
  const [deletingTag, setDeletingTag] = useState<Tag | null>(null);

  const categoriesQuery = useQuery({
    queryKey: ["tag-categories"],
    queryFn: listTagCategories,
  });
  const projectsQuery = useQuery({
    queryKey: ["projects", "all"],
    queryFn: () => listProjects(),
  });

  const filters = useMemo<TagListFilters>(() => {
    const next: TagListFilters = {};
    if (scopeFilter) next.scope = scopeFilter;
    if (projectFilter) next.projectId = projectFilter;
    if (categoryFilter) next.categoryId = categoryFilter;
    const trimmed = keyword.trim();
    if (trimmed) next.q = trimmed;
    return next;
  }, [scopeFilter, projectFilter, categoryFilter, keyword]);

  const tagsQuery = useQuery({
    queryKey: ["tags", filters],
    queryFn: () => listTags(filters),
  });

  async function invalidateTagViews() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["tags"] }),
      queryClient.invalidateQueries({ queryKey: ["tag-categories"] }),
      queryClient.invalidateQueries({ queryKey: ["entityTags"] }),
      queryClient.invalidateQueries({ queryKey: ["tagsForEntity"] }),
    ]);
  }

  const createCategoryMutation = useMutation({
    mutationFn: (name: string) => createTagCategory({ name }),
    onSuccess: async () => {
      setNewCategoryName("");
      setCategoryError(null);
      setSuccess("标签分类已创建。");
      await invalidateTagViews();
    },
    onError: (caught) => setCategoryError(errorMessage(caught)),
  });

  const updateCategoryMutation = useMutation({
    mutationFn: (payload: { id: string; name: string }) =>
      updateTagCategory(payload.id, { name: payload.name }),
    onSuccess: async () => {
      setEditingCategoryId(null);
      setEditingCategoryName("");
      setCategoryError(null);
      setSuccess("标签分类已更新。");
      await invalidateTagViews();
    },
    onError: (caught) => setCategoryError(errorMessage(caught)),
  });

  const deleteCategoryMutation = useMutation({
    mutationFn: (categoryId: string) => deleteTagCategory(categoryId),
    onSuccess: async () => {
      setDeletingCategory(null);
      setDeleteError(null);
      setSuccess("标签分类已删除，相关标签已变为未分类。");
      await invalidateTagViews();
    },
    onError: (caught) => setDeleteError(errorMessage(caught)),
  });

  const createTagMutation = useMutation({
    mutationFn: (input: CreateTagInput) => createTag(input),
    onSuccess: async () => {
      closeTagModal();
      setSuccess("标签已创建。");
      await invalidateTagViews();
    },
    onError: (caught) => setTagError(errorMessage(caught)),
  });

  const updateTagMutation = useMutation({
    mutationFn: (payload: { id: string; input: UpdateTagInput }) =>
      updateTag(payload.id, payload.input),
    onSuccess: async () => {
      closeTagModal();
      setSuccess("标签已更新。");
      await invalidateTagViews();
    },
    onError: (caught) => setTagError(errorMessage(caught)),
  });

  const deleteTagMutation = useMutation({
    mutationFn: (tagId: string) => deleteTag(tagId),
    onSuccess: async () => {
      setDeletingTag(null);
      setDeleteError(null);
      setSuccess("标签已删除并解除所有挂载。");
      await invalidateTagViews();
    },
    onError: (caught) => setDeleteError(errorMessage(caught)),
  });

  const categories = categoriesQuery.data ?? [];
  const projects = projectsQuery.data ?? [];
  const tags = tagsQuery.data ?? [];
  const projectNames = useMemo(
    () => new Map(projects.map((project) => [project.id, project.name])),
    [projects],
  );

  const loading =
    categoriesQuery.isPending || tagsQuery.isPending || projectsQuery.isPending;
  const loadError =
    categoriesQuery.error ?? tagsQuery.error ?? projectsQuery.error;

  function closeTagModal() {
    if (createTagMutation.isPending || updateTagMutation.isPending) {
      return;
    }
    setTagModalOpen(false);
    setEditingTag(null);
    setTagError(null);
  }

  function openCreateTag() {
    setEditingTag(null);
    setTagName("");
    setTagScope(scopeFilter === "project" || projectFilter ? "project" : "public");
    setTagProjectId(projectFilter);
    setTagCategoryId(categoryFilter);
    setTagError(null);
    setTagModalOpen(true);
  }

  function openEditTag(tag: Tag) {
    setEditingTag(tag);
    setTagName(tag.name);
    setTagScope(tag.scope);
    setTagProjectId(tag.projectId ?? "");
    setTagCategoryId(tag.categoryId ?? "");
    setTagError(null);
    setTagModalOpen(true);
  }

  function handleCreateCategory(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const name = newCategoryName.trim();
    if (!name) {
      setCategoryError("分类名称不能为空。");
      return;
    }
    setCategoryError(null);
    setSuccess(null);
    createCategoryMutation.mutate(name);
  }

  function handleUpdateCategory(category: TagCategory) {
    const name = editingCategoryName.trim();
    if (!name) {
      setCategoryError("分类名称不能为空。");
      return;
    }
    setCategoryError(null);
    setSuccess(null);
    updateCategoryMutation.mutate({ id: category.id, name });
  }

  function handleTagSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const name = tagName.trim();
    if (!name) {
      setTagError("标签名称不能为空。");
      return;
    }
    if (name.length > 60) {
      setTagError("标签名称不能超过 60 个字符。");
      return;
    }
    if (!editingTag && tagScope === "project" && !tagProjectId) {
      setTagError("项目标签需要选择所属项目。");
      return;
    }
    setTagError(null);
    setSuccess(null);
    if (editingTag) {
      updateTagMutation.mutate({
        id: editingTag.id,
        input: {
          name,
          categoryId: tagCategoryId || null,
        },
      });
    } else {
      createTagMutation.mutate({
        name,
        scope: tagScope,
        categoryId: tagCategoryId || null,
        projectId: tagScope === "project" ? tagProjectId : null,
      });
    }
  }

  function projectLabel(projectId: string | null) {
    if (!projectId) {
      return "";
    }
    return projectNames.get(projectId) ?? "未知项目";
  }

  if (loading) {
    return (
      <section className={cardClass}>
        <LoadingState label="加载标签与分类…" />
      </section>
    );
  }

  if (loadError) {
    return (
      <section className={cardClass}>
        <ErrorState
          message={errorMessage(loadError)}
          onRetry={() => {
            void Promise.all([
              categoriesQuery.refetch(),
              tagsQuery.refetch(),
              projectsQuery.refetch(),
            ]);
          }}
        />
      </section>
    );
  }

  const tagPending = createTagMutation.isPending || updateTagMutation.isPending;

  return (
    <section id="tags" className={`${cardClass} max-w-4xl scroll-mt-24`}>
      <div>
        <h2 className="text-base font-semibold text-slate-950">标签与分类</h2>
        <p className="mt-1 text-sm leading-6 text-slate-600">
          公共标签可跨项目使用；项目标签只能在所属项目内挂载。分类用于整理标签，删除分类不会删除标签。
        </p>
      </div>

      {success ? (
        <div className="mt-4">
          <Alert tone="success">{success}</Alert>
        </div>
      ) : null}

      <div className="mt-5 grid gap-4 lg:grid-cols-[minmax(0,320px)_minmax(0,1fr)]">
        <div className="rounded-xl border border-slate-200 p-4">
          <h3 className="text-sm font-semibold text-slate-900">标签分类</h3>
          <p className="mt-1 text-xs leading-5 text-slate-500">
            分类为账户级共享，供公共标签与项目标签共同使用。
          </p>

          {categoryError ? (
            <div className="mt-3">
              <Alert>{categoryError}</Alert>
            </div>
          ) : null}

          <form onSubmit={handleCreateCategory} className="mt-3 flex gap-2">
            <input
              value={newCategoryName}
              onChange={(event) => {
                setNewCategoryName(event.target.value);
                setCategoryError(null);
              }}
              placeholder="新分类名称"
              maxLength={60}
              aria-label="新标签分类名称"
              className={inputClass}
            />
            <button
              type="submit"
              disabled={createCategoryMutation.isPending}
              className={primaryButtonClass}
            >
              {createCategoryMutation.isPending ? "创建中…" : "新建分类"}
            </button>
          </form>

          <div className="mt-4">
            {categories.length === 0 ? (
              <EmptyState
                title="还没有标签分类"
                description="可以先建一个「学科」或「来源」分类，再创建标签。"
              />
            ) : (
              <ul className="space-y-2">
                {categories.map((category) => (
                  <li
                    key={category.id}
                    className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-200 px-3 py-2"
                  >
                    {editingCategoryId === category.id ? (
                      <div className="flex min-w-0 flex-1 flex-wrap items-center gap-2">
                        <input
                          value={editingCategoryName}
                          onChange={(event) =>
                            setEditingCategoryName(event.target.value)
                          }
                          maxLength={60}
                          aria-label="修改分类名称"
                          className={`${inputClass} min-w-0 flex-1`}
                        />
                        <button
                          type="button"
                          onClick={() => handleUpdateCategory(category)}
                          disabled={updateCategoryMutation.isPending}
                          className={smallButtonClass}
                        >
                          保存
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            setEditingCategoryId(null);
                            setEditingCategoryName("");
                            setCategoryError(null);
                          }}
                          className={smallButtonClass}
                        >
                          取消
                        </button>
                      </div>
                    ) : (
                      <>
                        <span className="min-w-0 break-words text-sm font-medium text-slate-800">
                          {category.name}
                        </span>
                        <div className="flex shrink-0 gap-2">
                          <button
                            type="button"
                            onClick={() => {
                              setEditingCategoryId(category.id);
                              setEditingCategoryName(category.name);
                              setCategoryError(null);
                            }}
                            className={smallButtonClass}
                          >
                            改名
                          </button>
                          <button
                            type="button"
                            onClick={() => {
                              setDeleteError(null);
                              setDeletingCategory(category);
                            }}
                            className={smallDangerButtonClass}
                          >
                            删除
                          </button>
                        </div>
                      </>
                    )}
                  </li>
                ))}
              </ul>
            )}
          </div>
        </div>

        <div className="rounded-xl border border-slate-200 p-4">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div>
              <h3 className="text-sm font-semibold text-slate-900">标签</h3>
              <p className="mt-1 text-xs leading-5 text-slate-500">
                同一作用域内标签名唯一；项目标签不能与公共标签重名。单个实体最多挂载 20 个标签。
              </p>
            </div>
            <button
              type="button"
              onClick={openCreateTag}
              className={secondaryButtonClass}
            >
              新建标签
            </button>
          </div>

          <div className="mt-4 grid gap-3 sm:grid-cols-2">
            <label className="block">
              <span className="mb-1.5 block text-xs font-medium text-slate-600">
                作用域
              </span>
              <select
                value={scopeFilter}
                onChange={(event) => {
                  const nextScope = event.target.value as "" | TagScope;
                  setScopeFilter(nextScope);
                  if (nextScope !== "project") {
                    setProjectFilter("");
                  }
                }}
                className={selectClass}
              >
                <option value="">全部作用域</option>
                <option value="public">公共标签</option>
                <option value="project">项目标签</option>
              </select>
            </label>

            <label className="block">
              <span className="mb-1.5 block text-xs font-medium text-slate-600">
                所属项目
              </span>
              <select
                value={projectFilter}
                onChange={(event) => setProjectFilter(event.target.value)}
                className={selectClass}
              >
                <option value="">全部项目</option>
                {projects.map((project) => (
                  <option key={project.id} value={project.id}>
                    {project.name}
                  </option>
                ))}
              </select>
            </label>

            <label className="block">
              <span className="mb-1.5 block text-xs font-medium text-slate-600">
                分类
              </span>
              <select
                value={categoryFilter}
                onChange={(event) => setCategoryFilter(event.target.value)}
                className={selectClass}
              >
                <option value="">全部分类</option>
                {categories.map((category) => (
                  <option key={category.id} value={category.id}>
                    {category.name}
                  </option>
                ))}
              </select>
            </label>

            <label className="block">
              <span className="mb-1.5 block text-xs font-medium text-slate-600">
                搜索标签
              </span>
              <input
                value={keyword}
                onChange={(event) => setKeyword(event.target.value)}
                placeholder="按名称搜索"
                maxLength={60}
                className={inputClass}
              />
            </label>
          </div>

          <p className="mt-4 text-xs text-slate-500">
            共 {tags.length} 个标签
          </p>

          <div className="mt-2">
            {tags.length === 0 ? (
              <EmptyState
                title="没有符合条件的标签"
                description="调整筛选条件，或点击「新建标签」创建一个。"
              />
            ) : (
              <ul className="space-y-2">
                {tags.map((tag) => (
                  <li
                    key={tag.id}
                    className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-200 px-3 py-2.5"
                  >
                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="break-words text-sm font-medium text-slate-800">
                          {tag.name}
                        </span>
                        <span
                          className={`${badgeClass} ${
                            tag.scope === "public"
                              ? "bg-emerald-100 text-emerald-800"
                              : "bg-sky-100 text-sky-800"
                          }`}
                        >
                          {tag.scope === "public"
                            ? "公共"
                            : `项目 · ${projectLabel(tag.projectId)}`}
                        </span>
                        <span className="text-xs text-slate-500">
                          {tag.categoryName ?? "未分类"}
                        </span>
                      </div>
                    </div>
                    <div className="flex shrink-0 gap-2">
                      <button
                        type="button"
                        onClick={() => openEditTag(tag)}
                        className={smallButtonClass}
                      >
                        编辑
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          setDeleteError(null);
                          setDeletingTag(tag);
                        }}
                        className={smallDangerButtonClass}
                      >
                        删除
                      </button>
                    </div>
                  </li>
                ))}
              </ul>
            )}
          </div>
        </div>
      </div>

      <Modal
        open={tagModalOpen}
        title={editingTag ? "编辑标签" : "新建标签"}
        description={
          editingTag
            ? "标签作用域与所属项目创建后不可修改。"
            : "标签创建后可在实体详情中挂载。"
        }
        onClose={closeTagModal}
        footer={
          <>
            <button
              type="button"
              onClick={closeTagModal}
              disabled={tagPending}
              className={smallButtonClass}
            >
              取消
            </button>
            <button
              type="submit"
              form="tag-manager-form"
              disabled={tagPending}
              className={primaryButtonClass}
            >
              {tagPending ? "保存中…" : editingTag ? "保存标签" : "创建标签"}
            </button>
          </>
        }
      >
        <form id="tag-manager-form" onSubmit={handleTagSubmit} className="space-y-4">
          {tagError ? <Alert>{tagError}</Alert> : null}

          <label className="block">
            <span className="mb-1.5 block text-sm font-medium text-slate-700">
              标签名称
            </span>
            <input
              value={tagName}
              onChange={(event) => {
                setTagName(event.target.value);
                setTagError(null);
              }}
              maxLength={60}
              required
              autoFocus
              className={inputClass}
            />
          </label>

          <div className="grid gap-3 sm:grid-cols-2">
            <label className="block">
              <span className="mb-1.5 block text-sm font-medium text-slate-700">
                作用域
              </span>
              <select
                value={tagScope}
                onChange={(event) => {
                  const nextScope = event.target.value as TagScope;
                  setTagScope(nextScope);
                  if (nextScope !== "project") {
                    setTagProjectId("");
                  }
                }}
                disabled={Boolean(editingTag)}
                className={selectClass}
              >
                <option value="public">公共标签</option>
                <option value="project">项目标签</option>
              </select>
            </label>

            <label className="block">
              <span className="mb-1.5 block text-sm font-medium text-slate-700">
                所属项目
              </span>
              <select
                value={tagProjectId}
                onChange={(event) => setTagProjectId(event.target.value)}
                disabled={Boolean(editingTag) || tagScope !== "project"}
                className={selectClass}
              >
                <option value="">
                  {tagScope === "project" ? "请选择项目" : "公共标签无需项目"}
                </option>
                {projects.map((project) => (
                  <option key={project.id} value={project.id}>
                    {project.name}
                  </option>
                ))}
              </select>
            </label>
          </div>

          <label className="block">
            <span className="mb-1.5 block text-sm font-medium text-slate-700">
              分类（可选）
            </span>
            <select
              value={tagCategoryId}
              onChange={(event) => setTagCategoryId(event.target.value)}
              className={selectClass}
            >
              <option value="">未分类</option>
              {categories.map((category) => (
                <option key={category.id} value={category.id}>
                  {category.name}
                </option>
              ))}
            </select>
          </label>
        </form>
      </Modal>

      <ConfirmDialog
        open={deletingCategory !== null}
        title="删除标签分类"
        message={
          deletingCategory
            ? `删除分类「${deletingCategory.name}」后，已有标签会变为未分类，但标签本身不会删除。`
            : ""
        }
        confirmLabel="删除分类"
        pending={deleteCategoryMutation.isPending}
        error={deleteError}
        onCancel={() => {
          if (!deleteCategoryMutation.isPending) {
            setDeletingCategory(null);
            setDeleteError(null);
          }
        }}
        onConfirm={() => {
          if (deletingCategory) {
            deleteCategoryMutation.mutate(deletingCategory.id);
          }
        }}
      />

      <ConfirmDialog
        open={deletingTag !== null}
        title="删除标签"
        message={
          deletingTag
            ? `删除标签「${deletingTag.name}」会同时解除它在所有项目、目标、任务、记录与知识库文档上的挂载，且无法恢复。`
            : ""
        }
        confirmLabel="删除标签"
        pending={deleteTagMutation.isPending}
        error={deleteError}
        onCancel={() => {
          if (!deleteTagMutation.isPending) {
            setDeletingTag(null);
            setDeleteError(null);
          }
        }}
        onConfirm={() => {
          if (deletingTag) {
            deleteTagMutation.mutate(deletingTag.id);
          }
        }}
      />
    </section>
  );
}
