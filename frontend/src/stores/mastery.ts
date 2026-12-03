import {defineStore} from "pinia";
import {computed, ref} from "vue";

import {
  createAssessment,
  createAiSuggestion,
  createSystemEvaluation,
  confirmAssessment,
  fetchAssessments,
  rejectAssessment,
  type CreateMasteryAssessmentInput,
  type MasteryAssessmentItem,
  type SuggestionData,
} from "../api/mastery";
import {
  fetchContents,
  fetchProjectContents,
  type ContentItem,
  type ProjectContentItem,
} from "../api/contents";
import {describeError} from "../api/http";
import {fetchProjects, type ProjectItem} from "../api/projects";
import {fetchEvidence, fetchSessions, type EvidenceItem} from "../api/sessions";

/** 左栏一行：关联 + 内容标题（关联本身只有 content_id） */
export interface MasteryRow {
  link: ProjectContentItem;
  title: string;
  contentType: ContentItem["content_type"] | null;
}

export const useMasteryStore = defineStore("mastery", () => {
  const projects = ref<ProjectItem[]>([]);
  const projectId = ref("");

  const rows = ref<MasteryRow[]>([]);
  const loadingRows = ref(false);

  /** 左栏的「当前认定」：一次按项目拉全量历史再分组，避免每行发一次请求 */
  const recognizedByLink = ref<Record<string, number | null>>({});

  const selectedId = ref("");
  const history = ref<MasteryAssessmentItem[]>([]);
  const loadingHistory = ref(false);

  const evidenceOptions = ref<EvidenceItem[]>([]);
  const submitting = ref(false);
  const error = ref("");

  const selectedRow = computed(
    () => rows.value.find((row) => row.link.id === selectedId.value) ?? null,
  );

  // 当前认定 = 最近一条已确认的行；未确认的建议行只进历史，不参与认定
  const current = computed(
    () => history.value.find((item) => item.confirmed_at !== null) ?? null,
  );

  async function loadProjects(): Promise<void> {
    try {
      const data = await fetchProjects({page: 1, page_size: 100, include_archived: false});
      projects.value = data.items;

      if (projectId.value === "" && data.items.length > 0) {
        await selectProject(data.items[0].id);
      }
    } catch (e: unknown) {
      error.value = describeError(e);
    }
  }

  async function selectProject(id: string): Promise<void> {
    projectId.value = id;
    selectedId.value = "";
    history.value = [];
    await loadRows();
  }

  /** 该项目下已关联的内容；标题来自内容列表（关联里只有 content_id） */
  async function loadRows(): Promise<void> {
    if (projectId.value === "") {
      rows.value = [];
      return;
    }

    loadingRows.value = true;
    error.value = "";

    try {
      const [links, contents, assessments] = await Promise.all([
        fetchProjectContents({project_id: projectId.value, page: 1, page_size: 100}),
        fetchContents({page: 1, page_size: 100}),
        fetchAssessments({project_id: projectId.value, page: 1, page_size: 100}),
      ]);

      const byId = new Map(contents.items.map((item) => [item.id, item]));
      rows.value = links.items.map((link) => ({
        link,
        title: byId.get(link.content_id)?.title ?? "（内容已归档）",
        contentType: byId.get(link.content_id)?.content_type ?? null,
      }));

      // 历史按时间倒序，每个关联取第一条「已确认」即为当前认定；
      // recognized_level 可空（建议行快照），空时显示「暂无认定」
      const recognized: Record<string, number | null> = {};
      for (const item of assessments.items) {
        if (item.confirmed_at === null || recognized[item.project_content_id] !== undefined) {
          continue;
        }
        recognized[item.project_content_id] = item.recognized_level;
      }
      recognizedByLink.value = recognized;

      if (rows.value.length > 0 && selectedId.value === "") {
        await selectRow(rows.value[0].link.id);
      }

      if (selectedId.value !== "") {
        await loadHistory();
      }
    } catch (e: unknown) {
      error.value = describeError(e);
    } finally {
      loadingRows.value = false;
    }
  }

  async function selectRow(linkId: string): Promise<void> {
    selectedId.value = linkId;
    await loadHistory();
  }

  async function loadHistory(): Promise<void> {
    if (selectedId.value === "") {
      history.value = [];
      return;
    }

    loadingHistory.value = true;

    try {
      const data = await fetchAssessments({
        project_content_id: selectedId.value,
        page: 1,
        page_size: 100,
      });
      history.value = data.items;
    } catch (e: unknown) {
      error.value = describeError(e);
      history.value = [];
    } finally {
      loadingHistory.value = false;
    }
  }

  /** 可关联的证据：仅保留当前项目学习记录上的证据，以及未关联活动的独立证据。 */
  async function loadEvidenceOptions(): Promise<void> {
    try {
      const [evidenceData, sessionData] = await Promise.all([
        fetchEvidence({page: 1, page_size: 100}),
        projectId.value === ""
          ? Promise.resolve(null)
          : fetchSessions({page: 1, page_size: 100, primary_project_id: projectId.value}),
      ]);

      if (sessionData === null) {
        evidenceOptions.value = evidenceData.items;
        return;
      }

      const sessionIds = new Set(sessionData.items.map((item) => item.id));
      evidenceOptions.value = evidenceData.items.filter(
        (item) => item.session_id === null || sessionIds.has(item.session_id),
      );
    } catch {
      // 证据取不到不影响自评本身，只是不能挂证据
      evidenceOptions.value = [];
    }
  }

  /**
   * 提交一次自评。
   *
   * 成功后必须重拉列表：认定等级可能触发 `project_contents.current_status` 变化，
   * 而左栏显示的正是那个状态——只更新右栏会让两侧信息打架。
   */
  async function submitSelfAssessment(
    input: Omit<CreateMasteryAssessmentInput, "project_content_id">,
  ): Promise<{ok: boolean; message: string}> {
    if (selectedId.value === "") {
      return {ok: false, message: "请先选择一个学习内容"};
    }

    if (submitting.value) {
      return {ok: false, message: ""};
    }

    submitting.value = true;
    error.value = "";

    try {
      await createAssessment({...input, project_content_id: selectedId.value});

      const keep = selectedId.value;
      await loadRows();
      selectedId.value = keep;
      await loadHistory();

      return {ok: true, message: "评价已记录"};
    } catch (e: unknown) {
      const message = describeError(e);
      error.value = message;

      return {ok: false, message};
    } finally {
      submitting.value = false;
    }
  }

  /**
   * 生成系统评价（规则引擎）或 AI 建议。
   *
   * 两者返回同构的 `SuggestionData`：证据不足时 `assessment` 为 null 且带 message，
   * 不落行——前端必须把「证据不足」原样呈现，不能假装失败或给假等级。
   */
  async function generateSuggestion(
    kind: "system" | "ai",
  ): Promise<{ok: boolean; message: string; data: SuggestionData | null}> {
    if (selectedId.value === "") {
      return {ok: false, message: "请先选择一个学习内容", data: null};
    }
    if (submitting.value) {
      return {ok: false, message: "", data: null};
    }

    submitting.value = true;
    error.value = "";

    try {
      const data =
        kind === "system"
          ? await createSystemEvaluation(selectedId.value)
          : await createAiSuggestion(selectedId.value);

      if (data.assessment !== null) {
        const keep = selectedId.value;
        await loadRows();
        selectedId.value = keep;
        await loadHistory();
      }

      return {
        ok: data.assessment !== null,
        message:
          data.message ??
          (kind === "system" ? "系统评价已生成" : "AI 建议已生成，请查看后确认或拒绝"),
        data,
      };
    } catch (e: unknown) {
      const message = describeError(e);
      error.value = message;
      return {ok: false, message, data: null};
    } finally {
      submitting.value = false;
    }
  }

  /** 确认建议：追加认定行（可能联动项目状态），随后重拉两侧 */
  async function confirmSuggestion(
    id: string,
  ): Promise<{ok: boolean; message: string}> {
    return consumeSuggestion(id, "confirm");
  }

  /** 拒绝建议：只打消费标记，不改认定（坚持不同等级不需专门动作） */
  async function rejectSuggestion(
    id: string,
    reason?: string,
  ): Promise<{ok: boolean; message: string}> {
    return consumeSuggestion(id, "reject", reason);
  }

  async function consumeSuggestion(
    id: string,
    action: "confirm" | "reject",
    reason?: string,
  ): Promise<{ok: boolean; message: string}> {
    if (submitting.value) {
      return {ok: false, message: ""};
    }

    submitting.value = true;
    error.value = "";

    try {
      if (action === "confirm") {
        await confirmAssessment(id);
      } else {
        await rejectAssessment(id, reason);
      }

      const keep = selectedId.value;
      await loadRows();
      selectedId.value = keep;
      await loadHistory();

      return {
        ok: true,
        message: action === "confirm" ? "已确认，认定等级已更新" : "已拒绝，认定等级保持不变",
      };
    } catch (e: unknown) {
      const message = describeError(e);
      error.value = message;
      return {ok: false, message};
    } finally {
      submitting.value = false;
    }
  }

  return {
    projects,
    projectId,
    rows,
    loadingRows,
    recognizedByLink,
    selectedId,
    selectedRow,
    history,
    loadingHistory,
    current,
    evidenceOptions,
    submitting,
    error,
    loadProjects,
    selectProject,
    loadRows,
    selectRow,
    loadHistory,
    loadEvidenceOptions,
    submitSelfAssessment,
    generateSuggestion,
    confirmSuggestion,
    rejectSuggestion,
  };
});
