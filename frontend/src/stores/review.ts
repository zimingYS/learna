import {defineStore} from "pinia";
import {computed, ref} from "vue";

import {
  archiveReview,
  createReviewItem,
  fetchReviewItems,
  fetchReviewRecords,
  pauseReview,
  resumeReview,
  submitReview,
  rescheduleReview,
  acceptProposal,
  type CreateReviewItemInput,
  type ReviewItem,
  type ReviewRecord,
  type SubmitReviewInput,
  type ReviewItemQuery,
} from "../api/review";
import {describeError} from "../api/http";

export const useReviewStore = defineStore("review", () => {
  const items = ref<ReviewItem[]>([]);
  const total = ref(0);
  const loading = ref(false);
  const loadingMore = ref(false);
  const page = ref(1);
  const pageSize = 50;
  const error = ref("");

  const selectedId = ref("");
  const selectedItem = ref<ReviewItem | null>(null);
  const records = ref<ReviewRecord[]>([]);
  const recordsTotal = ref(0);
  const loadingRecords = ref(false);

  const submitting = ref(false);

  // 当前过滤条件
  const filterDue = ref<"today" | "overdue" | "upcoming" | "all">("all");
  const filterStatus = ref<string>("");
  const filterProjectId = ref("");

  const selected = computed(
    () => items.value.find((item) => item.id === selectedId.value) ?? null,
  );

  /** 今日到期 + 逾期 = 今日复习队列 */
  const todayCount = computed(
    () => items.value.filter((i) => i.status === "active" && i.next_review_at !== null).length,
  );

  async function loadItems(): Promise<void> {
    loading.value = true;
    page.value = 1;
    error.value = "";

    try {
      const query: ReviewItemQuery = {
        page: page.value,
        page_size: pageSize,
        due: filterDue.value === "all" ? undefined : filterDue.value,
        project_id: filterProjectId.value || undefined,
      };
      if (filterStatus.value !== "") {
        query.status = filterStatus.value as ReviewItem["status"];
      }

      const data = await fetchReviewItems(query);
      items.value = data.items;
      total.value = data.total;

      // 主从布局默认选中第一条；筛选后原选中项不在队列里时同步切换，避免右侧残留旧详情。
      if (items.value.length > 0 && !items.value.some((item) => item.id === selectedId.value)) {
        selectedId.value = items.value[0].id;
        await loadRecords();
      } else if (items.value.length === 0) {
        selectedId.value = "";
        records.value = [];
        recordsTotal.value = 0;
      }
    } catch (e: unknown) {
      error.value = describeError(e);
    } finally {
      loading.value = false;
    }
  }

  async function loadMore(): Promise<void> {
    if (loading.value || loadingMore.value || items.value.length >= total.value) return;

    loadingMore.value = true;
    page.value += 1;

    try {
      const query: ReviewItemQuery = {
        page: page.value,
        page_size: pageSize,
        due: filterDue.value === "all" ? undefined : filterDue.value,
        project_id: filterProjectId.value || undefined,
      };
      if (filterStatus.value !== "") {
        query.status = filterStatus.value as ReviewItem["status"];
      }
      const data = await fetchReviewItems(query);
      items.value = [...items.value, ...data.items];
      total.value = data.total;
    } catch (e: unknown) {
      page.value -= 1;
      error.value = describeError(e);
    } finally {
      loadingMore.value = false;
    }
  }

  async function selectItem(id: string): Promise<void> {
    selectedId.value = id;
    await loadRecords();
  }

  async function loadRecords(): Promise<void> {
    if (selectedId.value === "") {
      records.value = [];
      return;
    }

    loadingRecords.value = true;

    try {
      const data = await fetchReviewRecords(selectedId.value, 1, 50);
      records.value = data.items;
      recordsTotal.value = data.total;
    } catch (e: unknown) {
      error.value = describeError(e);
      records.value = [];
    } finally {
      loadingRecords.value = false;
    }
  }

  async function createItem(input: CreateReviewItemInput): Promise<{ok: boolean; message: string}> {
    if (submitting.value) return {ok: false, message: ""};
    submitting.value = true;
    error.value = "";

    try {
      await createReviewItem(input);
      await loadItems();
      return {ok: true, message: "复习队列项已创建"};
    } catch (e: unknown) {
      const message = describeError(e);
      error.value = message;
      return {ok: false, message};
    } finally {
      submitting.value = false;
    }
  }

  async function submit(
    id: string,
    input: SubmitReviewInput,
  ): Promise<{ok: boolean; message: string}> {
    if (submitting.value) return {ok: false, message: ""};
    submitting.value = true;
    error.value = "";

    try {
      await submitReview(id, input);
      const keep = selectedId.value;
      await loadItems();
      selectedId.value = keep;
      await loadRecords();
      return {ok: true, message: "复习已完成，下次复习时间已更新"};
    } catch (e: unknown) {
      const message = describeError(e);
      error.value = message;
      return {ok: false, message};
    } finally {
      submitting.value = false;
    }
  }

  async function pause(id: string): Promise<{ok: boolean; message: string}> {
    return manageAction(id, pauseReview, "已暂停");
  }

  async function resume(id: string): Promise<{ok: boolean; message: string}> {
    return manageAction(id, resumeReview, "已恢复");
  }

  async function archive(id: string): Promise<{ok: boolean; message: string}> {
    return manageAction(id, archiveReview, "已归档");
  }

  async function reschedule(
    id: string,
    newDate: string,
    reason?: string,
  ): Promise<{ok: boolean; message: string}> {
    return manageAction(id, (itemId) => rescheduleReview(itemId, {new_next_review_at: newDate, reason}), "已延期");
  }

  async function accept(
    id: string,
    suggestedDate: string,
    reason?: string,
  ): Promise<{ok: boolean; message: string}> {
    return manageAction(
      id,
      (itemId) => acceptProposal(itemId, {suggested_next_review_at: suggestedDate, reason}),
      "已接受重排建议",
    );
  }

  async function manageAction(
    id: string,
    fn: (id: string) => Promise<ReviewItem>,
    successMsg: string,
  ): Promise<{ok: boolean; message: string}> {
    if (submitting.value) return {ok: false, message: ""};
    submitting.value = true;
    error.value = "";

    try {
      await fn(id);
      await loadItems();
      return {ok: true, message: successMsg};
    } catch (e: unknown) {
      const message = describeError(e);
      error.value = message;
      return {ok: false, message};
    } finally {
      submitting.value = false;
    }
  }

  function setFilter(due: typeof filterDue.value, status: string): void {
    filterDue.value = due;
    filterStatus.value = status;
    void loadItems();
  }

  return {
    items,
    total,
    loading,
    loadingMore,
    error,
    selectedId,
    selectedItem,
    selected,
    records,
    recordsTotal,
    loadingRecords,
    submitting,
    filterDue,
    filterStatus,
    filterProjectId,
    todayCount,
    loadItems,
    loadMore,
    selectItem,
    loadRecords,
    createItem,
    submit,
    pause,
    resume,
    archive,
    reschedule,
    accept,
    setFilter,
  };
});
